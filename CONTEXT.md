# Verkstead

A single-user management platform for agentic coding. A web GUI drives
everything; a background orchestrator runs sandboxed coding sessions, puts
Question Sets and commits to the human, and works through task lists and staged
roadmaps unattended. The human answers from any device on the tailnet.

Terms are grouped by what they belong to. The workbench vocabulary is
Verkstead's own; the question-set vocabulary is inherited from askance and
still holds word for word, because the asking half is unchanged.

The capitals here mark a term as defined. On a screen the same words are
lowercase, and how they are written there is [docs/copy.md](docs/copy.md)'s.

## The workbench

**Repo**:
A git repository registered with Verkstead: an absolute path that is a
repository root with a default branch, anywhere the server can read.
Conversations attach to one — and while one is still a Draft with nothing checked
out, the Repo dropdown on its composer moves it onto another. Its files stay the
source of truth for task lists (`.tasks/`) and roadmaps (`docs/roadmaps/`) —
Verkstead parses and renders them, and never owns them.
**One is made or opened from the dropdown that lists them**, which is the only
place either is done: the settings page lists what is registered and has no
registration of its own. Two rows sit at the foot of that dropdown behind a rule,
wherever it is drawn — the compose page and a draft's composer both, it being one
control. **Open repo** registers a repository that already exists, over a path
field that browses, and a path already registered is the repository somebody
named rather than a refusal. On a Draft whose device is an **Annex** it first
asks where the repository is — on the Annex, or on its **Keeper** — the two
options labelled by the pair's platforms: the Annex's side browses there and
opens on the box's own login user's home, and the Keeper's side registers the
path on the Keeper and ends in a clone on the Annex, made the Draft's Repo
(ADR-0024, *Open repo asks where the repository is*).
**Create repo** makes one first: a directory under a parent that is browsed for,
`git init` onto `main`, a `README.md` naming it and one commit by its **Author** — an empty repository has no commit for a Conversation to take a base
from, which is why there is a README at all — and, where that Author has a token
and the tick is left on, a private repository of the same name with `origin` set
and `main` pushed. Both land on the one registry, and either way the Repo becomes
the draft's the moment it is there: the compose page's own state, or a move on a
saved draft. A create that made the
directory and then failed at GitHub is still a create — what it made is
registered and picked, and what failed is said.
**Registering one can be taken back, and that is an unregistering rather than a
delete**, on the settings page's **Repos** pane, which lists every one of them by
name, with the directory it was registered from under it and a Remove beside it,
and asks once before it acts. The path is on the row because a name is the
directory's own and two registered in different places may share one, and this
is the one list that puts them side by side behind a press that cannot be taken
back. Unregistering: Verkstead stops
offering it for new work — that list, the Repo dropdown on the compose page and
on a draft's composer, the roadmaps waiting to be adopted — while every
Conversation ever worked in it goes on naming it,
because a record that could not say which repository its work was done in would
be no record. The directory is untouched either way. Refused while a
Conversation that is neither Done nor Closed is on it — unlike removing an Agent
Profile, which is refused for nothing: a Repo is the directory a session is
standing in, where a Profile is only the account the next one would have been
launched under. Registering the same path again brings the same Repo back rather
than making a second one.
**And across a cluster, which of a member's Repos is this repository is a reading
rather than a press**: a Repo is one directory on this machine and the same
repository is another on the next, so a device that syncs what a member remembers
of this repository, or lands a branch of it there, has first to say which of that
machine's Repos it means. **Origin URL first** — the `origin` remote's URL, held
against the other end's after a trailing `.git`, a trailing slash and the
`scp`-style spelling of an SSH URL are taken out, those three and nothing else —
**then by name where neither end has an origin**, the name being the directory's
own. A Repo with an origin never matches one without: they are two repositories
until something says so, and a shared name is not that something. Nothing about
the registration is trusted for it — a registration records a path, a name and a
default branch and no origin at all — so both ends ask git afresh, and the far
end sends what git said while the device that asked applies the rule, which is
what keeps two Verksteads one version apart from disagreeing about which
repository the work is in. **No match is an answer** and the caller decides what
to do without one; **a device that is not answering is refused by name** instead,
those being two different things to say — one offers to clone the repository
there, as a **Clonable Repo**, and the other sends the human to the machine.
_Avoid_: project, codebase, checkout

**Author**:
Who a Repo's work is committed and pushed as: a git name, an email and a token
for each enabled **Forge** it is used on — one token per Forge per Author — the
human's own name on the work, where an **Agent
Profile** is the account the agent runs under, and the two are picked
independently. Keyed by a uuid, with an optional display name that falls back to
the git name: the uuid is what a Repo records and what every device of a cluster
agrees on, so the display name is free to change. Kept as a record in the
database, the tokens in `secrets.yaml` under the uuid — the split the GitHub
token and the MCP header values already follow — and read at the moment a
session is launched, so a change reaches the next session without a restart
([ADR-0025](docs/adr/0025-a-repo-has-an-author.md),
[ADR-0028](docs/adr/0028-records-are-the-clusters.md)).
**Every Repo has one**, picked at **Open repo** and **Create repo** where more
than one exists and recorded silently where there is one, and shown and changed
on the Repos pane. With one Author nothing on screen says so: the pickers, and
the display name beside a Repo on the Brief and on the Repos pane, are drawn
only once there are two. A session is handed its Repo's Author and nothing of
any other — the git configuration and the `GH_TOKEN` in its environment are
that Author's — which is what keeps the wrong name off a commit and the wrong
token out of an agent's reach. **The Profile is the channel it does not
close**: every harness login names its account, and a Profile whose memory is
shared carries the transcripts of every Repo it worked on, so keeping two
Authors apart takes a Profile per Author, its memory not shared across them —
said rather than refused. And everything Verkstead itself does on a Repo —
every call it makes on that Repo's Forge, every fetch and push of its own,
the GitHub repository
**Create repo** makes — authenticates as that Author's token, through the
credential helper publishing already hands one to; an Author with no token
for the Repo's Forge leaves git to the host's own credentials and the Forge
unasked, which the wrap-up and `verkstead done` read as the Forge out of reach
— no login the machine happens to hold ever stands in. A **Share** is published as its Repo's
Author too, the gist and the comment linking it alike, and an Author with no
token refuses the publish rather than lending it another's.
**Refused rather than mixed.** Repointing a Repo is refused while a Conversation
on it, or one holding it as a **Companion Repo**, is neither Done nor Closed —
the rule unregistering follows — naming each one, a Draft with no Worktree
aside, having committed nothing as anybody; removing an
Author is refused while a registered Repo of this device points at it; a Repo
whose Author is gone from the one list refuses a start by name and halts with a
**Notice** where nobody pressed; and a **Companion Repo** of another Author is
refused on the composer, read-only or read-write alike, a sandbox having one
environment.
**One list across a cluster**, every device holding every Author as a
**Replicated record** ([ADR-0028](docs/adr/0028-records-are-the-clusters.md))
under the uuid — no home device, nothing relayed, no device mark, and the
record in the database rather than `config.yaml`. Every device serves its whole
table of Authors behind the Member Gate, removed ones included, and pulls each
member's: at the start, on a member's Authors Nudge, when a member's Nudge
stream is taken up again and when the membership moves — so a device that was
off catches up when it comes back, an edit made after a removal stays removed,
and an Author whose writer is off or unlinked still reaches a newcomer through
whoever holds it. A member too old to serve them has its Devices row say so,
naming both releases, and its Authors are absent until it updates. The token
stays in `secrets.yaml` under the uuid and travels from whoever holds one: a
token set or cleared is a write to the record — whether one is held, and a
digest saying which — and after every pull a device without a copy of the
token the record names asks its members for it, the record's writer first; a
token cleared, or an Author removed, takes every copy away, and a member not
answering leaves a copy as it stands. A session carries its own Repo's
Author's token and none of the others this device holds.
A Repo is pointed at an Author made on another device the way it is at one made
here, and everything that reads a Repo's Author reads its name and email and
the token this device holds. Removal checks this device's Repos and every
reachable member's, naming each with its device and offering *Repoint them all
to…*; a member not answering is skipped and said, and a Repo of its left
pointing at an Author removed refuses its start under the rule above. An Author whose record says a token is held, and whose copy has not
arrived here, refuses a **Start** by name and halts a
pipeline step with a Notice, and nothing Verkstead does on its Repo falls back
to the host's own login meanwhile; a **Transfer** whose far Repo points at another
Author is refused by the **Preflight**, naming both; and **Create repo** on a
member offers the one list.
**On the settings page it is the Git section as it was**, with a dropdown at
its head picking which Author the fields are about and **Add author** at its
foot, the way the Repo dropdown carries its two presses. Every Author of the
cluster is a row of it and of every picker, wherever it was made, with no
machine on it; two with one name and email are two rows until the human removes
one. Add, edit and Remove are writes on the device pressed, a token verified
there through that Forge's own plugin, and the others pull them. The onboarding wizard
asks for one. The first start moves a single `git_author` and `github_token`
into the list as that one Author, and records every Repo as its, unregistered
ones included, so no Repo is ever without one.
_Avoid_: identity, persona, account (that is a Profile's), git user, committer,
credentials (the token is one part of an Author)

**Clonable Repo**:
A repository another **Member** has registered, by its origin, that this
device lacks — the rule above saying which of a member's Repos is this
repository is what says it is lacking. **The Repo dropdown lists them as a
second group after the device's own**, behind a rule and above the two rows
that act, each row the repository's name with where its origin is; a Repo
this device already matches is not among them, and a repository with no
origin anywhere is not clonable at all. **Picking one clones it on the device
the dropdown is for** — into the parent **Create repo** remembers there, over
a path field where none is remembered yet, as the **Author** the member's
Repo works as and with that Author's token — registers it as that Author,
and it is the draft's Repo from that moment, as a pick on a registered row
is. A member's Repo that names no Author is the one Author's here, and is
refused by name where there are several: a clone carries no picker. The **Transfer** dialog's **Preflight** offers the
same where it finds no match on the device picked, reading *clone it there*
rather than sending anybody to Open repo. And the Keeper side of an Annex's
**Open repo** ends in the same clone, driven by the origin the Keeper's
registration reports — there a card carries the picker, it being a
registration first (ADR-0024). Cluster-wide rather than an
**Annex**'s: the problem is the same on any device that is not this one. A
row taking a URL was rejected for this list — the cluster knows the origins,
so nobody types one (ADR-0024).
_Avoid_: remote repo, available repo, clone target

**Conversation**:
The core entity: a Repo, a base commit, a Brief, a **Process**, one branch and
one Worktree. Everything done about one piece of work hangs off it. Which
states it runs through is its Process's: a **Develop** Conversation runs Draft →
Grilling → Implementing → Wrapping → Done — a roadmap one passing straight from
Grilling to Wrapping, its building belonging to its Stages — and the other four
Processes each take a shorter way through the same states, set out under
**Process**. Closable from any of them, a **Steer** being the way back into a
Conversation that is closed and one of the two ways into one that is Done. There
is one move back down the ladder: a wrap-up whose review split its findings out
into a backlog returns to Implementing to build it, and its finish step wraps up
again on the pull request it already had, reviewed afresh. And one back up it: a
Done Conversation whose pull request has stopped merging returns to Wrapping at
one press, reviewed no further — see **Mergeable**. **Follow-up** sits beside
the ladder rather than on it, the way Closed does, with two ways in — a Steer,
the human taking something up about work that is already on a pull request, and
a **Tinker** Conversation starting there — and lands in the wrap-up when they
are finished with it, or in Done where nothing was built. **Investigating** sits
beside it the same way and with the same two ways in, the one working state of a
Process of its own, and ends where it was entered from.
*Blocked on you* is a condition of an active state, never a state of its own,
and *Waiting on checks* is a condition of Wrapping read the same way — where
**Closed** is a state of its own, off the ladder rather than on it: every other
state is somewhere the work has got to, and closing is the work stopping
wherever it was. Nothing about a Closed Conversation waits on the human:
closing shuts every Question Set it left open — those read *closed unanswered*
on the Timeline — and neither waiting mark is drawn over the stop it carries,
which stays on the record as history. Done is not Closed in this. A Done
Conversation's Sets are still there to be answered, so one left open goes on
drawing the marks: an answerable ask is still an ask.

**A close pressed over a run in flight is confirmed first**, and it is the one
press on the actions menu that is: closing ends the session along with
everything else it ends, and nothing else on that menu is both past taking back
and unaware of what it is ending — the two stops are about the run, and the
archives end nothing. Where nothing is running there is nothing to warn about,
and the press is the eager one it has always been.

**And it can be moved to another device of the cluster, from every state but
Draft and Closed.** *Transfer to…* on the actions menu — the pane's and the
sidebar card's alike — opens a card over the page with the device select and the
**Preflight** of whatever machine is picked, and Go is refused while that reading
holds anything. What Go does is write the move down: the turn the session is part
way through ends first, and the work goes then — see **Transfer**. A Draft is
moved by the device select on its own composer, there being a Brief and no work
to carry; a Closed Conversation has none left to move.

**What it is called is its branch, where anybody has named one.** A Conversation
is started on a name Verkstead invented, because there has to be a branch to cut
and nobody has thought about the work yet — and a name nobody chose says nothing
about the work, so while it is a Draft none of it is drawn anywhere: the sidebar
row, the pane header and the row read aloud all call it **Draft**, and the
branch field on the composer stands empty under *Automatically select*. Whose
the name is is kept in the record rather than read off the name's shape. Typing
one settles it, and it is the title from that moment; clearing the field hands
the naming back, and the name the Conversation started on stands again rather
than another being invented. Two drafts against one Repo both reading *Draft*
beside the same Repo name is what two drafts are: they are few, and they are
short-lived.

**An invented name is a prefill until the work starts, and only then a branch.**
Which is where it is made to be free: at the moment the branch is cut it is
checked against every repository it is about to be cut in — the Conversation's
own and each companion mirroring it — and where one of them already answers to
that name, another is invented out of the same words and that is what the work
goes on. What a repository answers to is its own branches and its remotes' both:
a name only origin holds can be cut locally, and the push behind it would be
into somebody's branch. A branch outlives the worktree it was worked in, so a
Repo worked in for a while holds plenty of them, and two Conversations landing on
one of a thousand names is a matter of when rather than whether. Nothing is
reported, because nothing had been drawn: whose the name is does not change with
it, and the first session still has one to replace. **A name the human typed is
refused instead** — that one they chose and meant, so a branch of somebody else's
work under it is something to tell them about rather than something to pick
around.

**And where nobody has named it, the work's first session is asked to.** The
press that starts the work leaves the naming to the session it starts —
whichever the **Process** launches, and the one a steered Draft starts — and
its prompt carries the instruction under the Brief: switch the branch to a short
kebab-case name taken from what the work is about, with git, before anything
lands on it. Nothing is asked back, a rename being read off the checkout the way
commits are. A Conversation the human named carries no such instruction, having
nothing to leave to anybody.

Which is why the **Draft** title outlives the Draft. Starting the work is not
what makes an invented name worth reading, so the sidebar row, the pane header
and the row read aloud go on saying *Draft* through the first minutes of
Grilling or Implementing — and say the branch the moment the name is settled.
Two things settle it and both are final: the session renames the branch and
Verkstead follows it, or the session ends having left the name alone, and the
name it left is the Conversation's. The composer is not part of this: the
branch is a plan while the Conversation drafts and a fact from the moment it is
cut, so the field goes when the pane does, whatever the name on it turns out to
be.
_Avoid_: task, session, job, thread, ticket

**Process**:
What kind of work a Conversation is for, and so which states it runs through:
picked on the composer between **Repo** and **Agent**, frozen when the work
starts exactly as the Pairings are, and kept in a side table of its own the way
a Direction is. Five in the first version. **Develop** is the ladder as it has
always run, the interview included — there is no *No grilling* any more, a
Brief that wants no interview being a different Process rather than a hole in
this one. **Investigate** answers questions about the code without changing it:
Draft to **Investigating** to Done, one session under the Implementation
Pairing shaped like a follow-up's — rounds of Question Sets, ended by the
human's **Nothing else** mark and the session's Done signal together — in a
writable Worktree it is told to commit nothing from, the signal accepted over
uncommitted scratch here and nowhere else, and no pull request ever asked for —
and a steered Investigating ends in the state it was steered from instead, see
**Investigating**.
**Review** is the wrap-up run over the pull request or branch it is pointed at:
Draft to Wrapping, reviewed under the Review Pairing, which it always has — no
*No review* row, a Review without a review being the last Process here. Over a
pull request, recording it is the move and the wrap-up runs from there; over a
bare branch there is nothing to record, so the take-up makes the move itself and
one `submitting` session is sent for the pull request nobody opened — told the
base picker's branch to open it against, and what it opens is written beside the
wrap-up rather than being what starts one.
**Tinker** is Follow-up entered from a Draft, on a fresh branch and primed with
the Brief: rounds for as long as the human wants, and on their Nothing-else mark
commits on the branch mean Wrapping — the pull request opened by the
`submitting` step — and none mean Done. It is what replaced *No grilling*.
**Fix Merge Issues** is a wrap-up narrowed to what GitHub refuses a merge for:
Draft to Wrapping with the review and the comments settled before it looks, so
only **Mergeable** and the checks are waited on; and it takes a whole stack, the
server walking the chain on GitHub both ways from what was named, recording
every pull request and sending one `addressing` session at the ordered list,
bottom up, synced with `gh stack sync` whatever the **resolution strategy**
says — a lone pull request follows the strategy as it always has.

**Review and Fix Merge Issues need a target**, and the **Target** field is
where it stands: drawn in the Repo panel under the Branch field for these two
alone, reading **Pull request or branch** and taking any of the three. A pull
request URL or `#number` is unambiguous in prose, so a Brief holding one fills
that field while it is the fill's — empty, or still holding what the Brief last
filled it with, so `#4` typed on the way to `#41` is corrected — and never over
what the human typed; nor is it emptied when the name leaves the Brief. A bare
branch is not readable out of prose, and is typed in. Start reads the field,
once, and is refused while it is empty.
**A Brief that is one pull request URL and nothing else** fills the **Repo** and
the **Process** by the same rule: the Repo with the registered one whose
`origin` is that URL's repository on GitHub — matched by origin alone, the one
already picked where two clones match, nothing moved where none does — and the
Process with Fix Merge Issues. Prose around the URL, and a bare `#n`, fill the
Target only. The same on the compose page and on a saved Draft.
A field of its own rather than the Branch field re-read, that one being a rename
and git refusing a URL as a ref: what the Conversation's branch is called is
take-up's to decide from the head, and what to take up is this. A pull request
hides the base picker, GitHub's base being the fact; a branch keeps it, and that
is what its pull request opens against. A **Draft** from before there were
Processes, started off the retired *Wrap up a pull request* level, has no field of
its own and reads the pull request it holds as its target — the weakest of the
three, so typing in the field wins over it.

**Which roles a Process uses is the Process's**: Develop the three, Review and
Tinker the Implementation and Review Pairings, Investigate and Fix Merge Issues
the Implementation Pairing alone. Develop is every new draft's default and is
never remembered, unlike the Pairings — it is the one thing about a
Conversation likeliest to differ from the last — except where the Brief is one
pull request URL and nothing else, which fills it with Fix Merge Issues while
nobody has picked one (see **Target**). Conversations from before this
read Develop, and one that adopted a pull request reads Review. Drawn on the
Brief's setup facts beside the Repo, the branch and the base — a fact about the
work rather than about the machine it was worked on, so a **Share** says it as
those three are said — and nowhere else: the state word already says where the
work is. Offered on the picker
only once its stage has landed, as an agent type is offered only once it can
launch the real thing. See ADR-0020.
**From the plugins roadmap on a Process is a Plugin**: its states, each running
an **Activity**, its transitions from each **Outcome**, its roles, the directions
it offers and its words all declared in the manifest, the five above bundled as
Plugins of that shape and a sixth installed. See ADR-0030.
_Avoid_: mode, kind, type, workflow, flow, template, Direction (that is how
Develop's building is run, and is picked inside it)
**Rank**:
Where a **Conversation** sits in the sidebar, and the whole of what the list is
ordered by: a **fractional-indexing key**, a separator, and the **Device Id** of
the device that issued it — `a0-aa00bb…`. Every Conversation has one from the
moment it is started, so there is no unranked row and no rule about where one
would go.
**A key between any two keys always exists**, which is what makes a drag between
two of this device's rows expressible wherever it lands: the keys are base62
strings with a head character saying how long the integer part is, so ranking
above the current top — which is what every start does — goes `a0`, `Zz`, `Zy`, …
and carries rather than running out. They grow only where somebody keeps dropping
cards in the one spot, and there is no bucket to size and no rebalance pass to
run. Jira-style lexorank was rejected for that pass, and a dense integer per row
for what it cost: the whole table rewritten on every drag, which is a sentence
that cannot be sent to two devices that each own part of the list.
**A start ranks above the whole Merged List**, every member's rows as well as
its own, as the device the start reaches holds that list — so a Conversation
started anywhere is first on every sidebar, however few rows its own device
has. **The device is suffixed because that held list can be behind.** It is a
Nudge behind each member, and not there at all for a member not yet reached, so
two devices starting a Conversation in that moment rank above the same top and
produce the *same* key — and two rows sorting equal would leave a merged order
ambiguous and a drag between them inexpressible, fractional indexing having no key strictly
between two equal ones. Suffixed, they are distinct by construction and no merge
needs a tiebreaker of its own. The separator sorts below every character of the
alphabet, which is what makes ordering the whole strings ordering by key and then
by device — and what keeps a key minted between two neighbours between them once
the suffixes are on. What it does not buy is room *between* two rows at one key:
those two sort apart, but every rank at that key names a device and the row being
moved carries its own, so nothing sorts between them and minting is refused.
Only a merged list reaches it — two devices' starts minted off a held list that
was behind, and every pair of first rows from before a start ranked above the
merged list — see *the gap is opened first* below.
**A drag writes one row.** The viewer says which Conversation moved and which row
it now sits under — nothing at all being the top of the list, and each of the two
named by **Device Id** and id, a bare id naming a row on no particular machine —
and the device the browser opened mints the key between that row's rank and the
rank under the gap, out of the merged list it holds. So the arithmetic exists
once, in one language, the viewer never learns what a key looks like, and a drag
on a list merged from several devices is a write to the device that owns the row
and to nobody else. A neighbour that has gone since the list was drawn is not a
refusal: there is nothing left to rank against, so the order stays as the rest of
the list says.
**The rank a row comes back with is its own device's**, whoever its neighbours
belong to: a device ranks its own Conversations, and a hub that computes a key for
somebody else's hands it to that device to write. What it hands over is the *rank*
rather than a neighbour — *this row, under that one* cannot cross a device
boundary, the neighbour being a row the far end may never have heard of — and the
hub tells itself the same way for its own rows, so there is one way a rank is
written.
**And into the one gap there is not, the gap is opened first.** Two devices each
ranking above a top held before the other's list landed mint the same key, so
their rows are two rows at one key, sitting at the top of the list where cards
are dropped most. A card
dropped between them lands where it was dropped all the same: the hub re-ranks the
*lower* of the pair through its own device — a key between the pair's shared one
and whatever is under that row — and then mints the dropped row into the gap that
opened. Two devices are written to in that one case and one in every other, and it
does not recur at that spot, the pair no longer sharing a key. Where the lower
row's own device cannot be reached the gap cannot be opened, so the drag is
refused and the sidebar says which device it was.
**Two drops into one gap are held apart on the hub**, a mint off a held merge
having no transaction around it. What that lock does not reach is a Conversation
*started* on a member while the hub is minting for that member: it is a second key
computed over there off the same top row and carrying the same suffix, so the two
rows can land at one rank. They are still drawn in a stated order, and a later drag
between them is refused the way any pair at one key is until one of them is
re-ranked. It is the price of serving the merge from memory rather than a round
trip per row.
_Avoid_: position, index, place, sort order, priority

**Birth Key**:
What names a piece of work across a whole cluster: the **Device Id** of the
device a **Conversation** was drafted on, and the id it was given there — stamped
at creation and never touched again (ADR-0020, *Transfer*). Every Conversation has
one from the moment it is started, and a Conversation written before there were
any is stamped with this device's id and its own local id, which is exactly what a
Conversation that has never moved has.
**It exists because a transfer copies rather than moves.** A Conversation handed
to another device is written into that device's own tables under ids that device
issued, and the device it came from keeps its copy — so one piece of work has a
row in several databases, none of which can name the others: ids are each
device's own and collide by construction. The birth key is the one thing every
copy of it says the same, which is what lets the **Merged List** draw the work
once however many machines hold a copy, and what lets a transfer back find the
row it is replacing. So it travels with the work rather than being invented by
whoever receives it: a Conversation that has moved twice still answers to the key
it was born under.
**Where it is not the Rank.** A rank tells one *row* from another and a birth key
tells one piece of *work* from another: two copies of one Conversation carry two
ranks and one birth key. Both ride out on the sidebar row, and both are opaque to
everything that reads them.
**And beside it, the mark saying a copy is not the live one**: the device holding
the record and the id it goes by there, written on the copy the work has left. A
Conversation wearing it is a **tombstone** — the Merged List does not draw it,
and its own URL leads to wherever the work is now, whether or not the device
holding it is answering. Nothing works on it; a **Stage**'s tombstone follows its
live copy's standing, which that copy reports to its home — the device the stage
was born on — so the roadmap is read there as it always was (ADR-0029, *Home
drives a roadmap across devices*), and a Stage that comes home keeps the places
in its roadmap's queue and chain the tombstone held. It is kept rather than
deleted so that every link anybody kept still leads to the work and so that a
transfer back has a row to replace under the id it already had. A forwarding stub with no record
behind it was the recommendation; keeping the copy was the human's call.
_Avoid_: global id, UUID, canonical id, origin, the stub

**Preflight**:
A reading of what another device lacks before a **Conversation** could be moved
onto it, drawn under the device select in the *Transfer to…* dialog and refusing
**Go** while it holds anything (ADR-0020, *Transfer*). Not a press and not a
promise: it is what the far end says about itself at the moment it is asked, and
what moves the work is the press after it.
**Asked of the far end, with one exception.** Which of that device's **Repo**s is
this repository is settled here rather than there, by the rule above — the far
end sends its registry and the device holding the work applies it, so two
Verksteads one version apart cannot disagree about which repository the work is
in. Everything else only that machine can look at, so it answers about itself:
which harnesses are on its `PATH`, and whether it is answering at all.
**What it holds is named rather than counted.** A repository with no match names
the repository and offers *clone it there*, cloning it on that device from the
origin read here — or, for a repository with no origin, which is not clonable,
points at **Open repo** on that device; a harness that is not there is named
against the **Pairing** that wants it, in the onboarding probe's own words; and
a device that answered nothing is *unreachable*, named. Each is a different
errand — a repository to clone or open over there, a harness to install over
there, or a machine to go and wake — and a count would be none of them.
**And *unreachable* is never *no match*.** A machine that said nothing has failed
none of the questions under it, so it is the whole of its own preflight: no match
offers to clone a repository onto a machine that may already have it, and a
machine that is asleep will answer perfectly well tomorrow.
_Avoid_: check, validation, dry run, health check

**Transfer**:
Moving a **Conversation** onto another device of the cluster, pressed from
*Transfer to…* on its actions menu and refused while the **Preflight** of the
machine picked holds anything (ADR-0020, *Transfer*). Allowed from every state
but Draft and Closed.
**The press writes down that the work is going rather than moving it.** The
session running for that Conversation is part way through a turn, and a move
that cut across it would leave the work wherever the agent had got to — so the
press is a request, the way **Stop** after the current task and `verkstead done`
are: whatever is running runs to its own end, nothing is started after it, and
the move runs once the session is out. Pressed with nothing running there is
nothing to see out and it runs where it stands. From the press until it lands
the head of the Timeline reads *Transferring to* that machine, by the name the
human gave it.
**What crosses is a copy, and the far end's confirmation is the commit point.**
The receiving device writes a row of its own — the **Repo** its own registry
matched, the branch, the state, the **Pairing**s as its own Profile ids and the
**Rank** and **Birth Key** verbatim, neither of which is any device's to invent —
and answers with the id it gave it; only then does the sending device mark its
own copy transferred. Which is what makes a failure safe: a move that falls over
before that answer leaves the Conversation live and **stopped** where it was,
with a Notice naming what failed, and whatever reached the far end is swept
rather than left as a half-record. The Worktree on the sending device is left
exactly where it is either way.
**And then the record itself, in a leg of its own.** Everything about *that
Conversation* and nothing about the machine it was on: the Timeline Events, the
Question Sets asked from them with their Responses and their deferrals and their
deliveries, the Captures, the Transcripts, the session names and Pairings and
endings, the Steers, the stops and escalations, the commits recorded, the pull
request and wrap-up bookkeeping, the unseen mark, the shares, the Companion
rows, and the Attachments — their rows in the record and their bytes beside it,
landing in the receiving device's own attachments directory under its own
Conversation id, so a session there is given the paths its own sandbox expects.
What stays behind is the device's own: its Repos, its Agent Profiles, what it
remembers of a Repo's Pairings, its Members, its joins, its push subscriptions,
its Remote access banner — and the Worktrees, which each machine cuts for
itself.
**Every id is renumbered as it lands**, because both ends issue their own and
every Verkstead has a Conversation 1: an Event id a Capture, a Transcript, a
session Pairing or a Set points at comes out naming the Event it actually landed
as, and a Set's own id moves with it — which is what leaves one still open
answerable on the far end, its Answers reaching a wait opened *there*. Two
ids are not the record's to renumber and are settled by the devices instead: the
Repos, by the same match that settled the Conversation's own, refused by name
where one has nowhere to land; and the Agent Profiles, named across the cluster
by the uuid each is the same record under, the column landing empty where the
far end holds no record of it — which is a Steer whose account was deleted a year
later rather than a Pairing anything is about to run under. A record is prose
and binary and can be large, so it crosses under a bound of its own and is
refused whole rather than in part, naming the Conversation that was too big to
move.
**And then the work, in a third leg after the record** — because a Worktree hangs
off a Conversation and the far end needs one to hang it from. The far end is
asked first what it already holds of the matched Repo, the tips of its refs, and
the branch is packed as a **git bundle** against exactly that: a machine that
cloned the same repository yesterday is sent the branch rather than the history
under it, and one standing on the branch's own tip is sent no bundle at all and
just writes the ref. Beside it go the working changes, which are two different
things. Tracked changes travel as a **binary patch** — `git diff --binary`
against `HEAD`, which is what carries a changed image or a compiled fixture, and
what the **Diff** a Question Set carries deliberately leaves out. Untracked files
git does not ignore travel as raw bytes, each by its path relative to the
Worktree; **ignored files stay behind** and the far end builds its own, and a
file the far end's *own* rules cover is not written there either. The far end
fetches the bundle, cuts the Worktree under its own Data Directory at a path it
names itself, applies the patch and writes the untracked files: nothing that
arrives is ever joined onto a directory there as a path, the way the memory sync
names its own parts. Line endings need nothing done to them — a binary patch is
index form, so `git apply` puts back whatever working-tree convention the far end
keeps, and untracked files are converted by neither end. **And the branch is
followed where a session renamed it**: what goes over is the name the checkout is
actually on rather than the name the record was written with, read off the
checkout before either leg is composed.
**Companions travel in the same leg**, each matched on the far end by the rule
the Conversation's own Repo is matched by and each cut beside the Conversation's
own checkout there. What differs between the two kinds is what travels: a
**read-write** Companion is a repository a session commits in and leaves
uncommitted work in, so it gets the whole of the above — its branch as a bundle
packed against what the far end holds of *that* repository, a binary patch and
its untracked unignored files — while a **read-only** one is checked out detached
and bound read-only and carries its commit and nothing else, a patch to one being
changes a session was never able to make. A Companion on the empty *mirroring*
setting moves with the Conversation's own branch, rename and all. It is all one
message and the far end makes every checkout or none: a Conversation whose own
checkout landed and whose Companion's did not is one no session could be launched
in, and a move that would leave one behind is refused by name with the work still
where it was.
**And the arrival, which is the leg after the mark.** The sending device marks its
own copy and only then tells the receiving one that the move is over: every leg in
front of that is in front of the commit point, and a session started in a checkout
that was about to be swept would be an agent working in a directory nobody could
account for. What the far end does with that word is two things. It puts a Notice
on the Timeline saying which machine the work came from — the sending device's own
copy carrying the matching one, saying where it went — so the record reads as one
story across two databases rather than as a Conversation that appeared from
nowhere. And it presses **Resume** for itself: the one standing way in, which asks
what *ought* to be running now from the state the Conversation is in and what the
branch has written, which is exactly the question a Conversation that has just
landed poses. What the *session* it starts is, is the **Carried Conversation**
below: the harness's own resume where there is one to reach for, and Verkstead's
own — a fresh session re-primed from the record — where there is not. The refusals
are Resume's own and land as a stop with a Notice naming the arrival. **A stop
somebody decided on crosses and is left
exactly where it stands**, the way a restart leaves one: moving work onto another
machine is not somebody deciding differently about a brake the human pulled. And
what a relaunched grilling does to the Sets the gone session was idling on, it does
here too — it locks them unanswered, the reader being on a machine the work has
left, and asks again what it still needs. **Unless the conversation itself is
carried on**, which is the one thing that takes the premise away: a **Carried
Conversation** brings that very reader back on this machine, so the Sets are held
open for it rather than locked, and the Note names each of them by the id it landed
under. Which of the two it is turns on the log having come across, and that is not
settled until the launch has run the **Memory sync** — so the relaunch holds off
and the launch locks them after all where the resume cannot be made. **Which of
the two it is, is asked the moment the Timeline has been read**, so that a
relaunch with nothing to hold locks as early as it ever did: everything after that
is a way a relaunch can give up without starting anything, and a Set locked any
later than that is one somebody could answer into a session that is never going to
exist. A relaunch that held and then started nothing locks them on its way out.
A **Deferred Ask** had nobody behind it to begin with and lands open either way,
answerable where the work now is.
**And a Conversation that has been on a device before comes home rather than
arriving.** The second time work moves it is usually coming back — drafted on the
laptop, worked on the desktop, home again — and the **Birth Key** is what says
the arriving Conversation and the copy the receiving device kept are one piece of
work. So that copy is written over wholesale, **under the id it already has**:
what the sending device holds is the live record and what is here is a stale copy
of it, so nothing is merged and nothing is reconciled. The id is the whole point
of doing it that way — a bookmark, a Timeline reference on another Conversation,
the URL in a Question Set answered months ago all name it, and a second
Conversation beside the first would leave every one of them pointing at a copy of
work that had come back. The record lands over the old one in the very
transaction that takes it out, the attached files with it; and the **Worktree**
that device cut the first time is the one the branch goes back into, rather than
a second one beside it. Its branch is brought up to date from the inside — git
refuses to fetch into a ref one of its own checkouts is standing on, so the
bundle lands under a holding ref and the branch and the tree are moved together —
the tree is forced onto the arriving commit, what the superseded copy left lying
about untracked is swept, and the **ignored files stay exactly where they are**,
which is what the directory was kept for: they never travelled, and a checkout
taken away and cut again would cost an hour of somebody's compiling every time
the work came home. Companions come home the same way, each to the checkout
beside the one the Conversation comes home to. The copy goes on wearing its mark
through every leg of the return, every one of those being in front of the
commit point, so a return that falls over leaves the tombstone it started as,
still pointing at the machine still doing the work; what takes the mark off is
the word that the move is over. From there the direction is simply reversed — the
device the work left keeps the copy, its URL redirects, and the merged list draws
one row — and a third leg lands on the same two ids and the same two checkouts
again.
**Before any of it, the account goes back.** A session under a Profile not bound
on its device runs from a mirror of its account's login and of this Repo's memory
entries and writes both back to the device they were fetched from as it ends — and the move runs at the turn's
end, which is exactly when that happens. So the ordering is the thing: the write-back
is the last thing a session's ending does before the word that it is over, the mover
waits for that word, and a launch that has been decided but has not reached the
register yet is waited for too. The account is written back before the slice and the bundle
leave, or the far end would launch under a login the source had not finished
returning.
**A Stage moved away is still driven from home** (ADR-0029, *Home drives a
roadmap across devices*) — the device it was born on, which holds its roadmap.
The live copy reports every lifecycle move to home, which writes it onto the
tombstone, so the roadmap's standings, places and chain are read there as they
always were; the far device starts nothing of a roadmap that is not its own; and
a finish over there asks home whether it may join and onto which branch,
waiting — said on the Timeline — while home is not answering. The work stays
where it is: the finish and the wrap-up run on the far device. A Stage that
comes home lands on its tombstone like any return and keeps the places home
held for it, first in the queue to join and in the chain where it joined, so
the round trip moves nothing; from there it reports to nobody, and its settle
starts what stood on it right there.
**A home that leaves the cluster leaves an Heir** (ADR-0029, *A roadmap's home
outlives its device*) — see **Heir**, which is home from then on to every Stage
born on the device that left.
**And Verkstead asks for one itself, for a task that wants another platform**
(ADR-0029, *Placing declared work*). A line of `.tasks/TODO.md` that says `on
linux`, `on macos` or `on windows` after its link is placed before every launch
of that task, a **Resume** included: where the device the work is on is not of
that platform, the Conversation is moved to the first permitted device of it —
the drafting device and then the ticks, in that order — whose **Preflight**
holds nothing, read off its member's OS word as the platform that word names
rather than as a string, so a *Linux (WSL)* member is a Linux device however it
is drawn on a screen. Nothing is running at that moment, so
the move runs where it stands and the far end's arrival launches the task. Both
Timelines name the task and the platform it wants beside the device, and the
agent never calls `verkstead transfer` for it. **The work stays where the move
left it**: the next undeclared task, the finish and the wrap-up run there, and
nothing moves it home. Where no permitted device of that platform can take it,
Verkstead asks or the task runs where it is — see **Notice**.
**And for an inline run whose proposal wants exactly one platform**, placed the
same way as the grilling hands off, before the implementation session starts:
the handoff is on the record by then and crosses with it, and the Timelines name
the inline run rather than a task. A proposal wanting several platforms, or
none, starts where it is and the agent moves itself as the work needs; and a
**Resume** of the run never places it, since once it has started where it is is
the agent's and the human's to decide.
**And for a Stage whose line declares a platform**, placed as it starts, whether
a settle started it or *Continue a roadmap* did: made and recorded at home as
every Stage is, then moved to the first permitted device of that platform whose
**Preflight** holds nothing, before its planning session launches — the far
end's arrival plans it, and home keeps the tombstone and drives it from there,
as above. The roadmap's Notice saying the Stage started names the device it is
moving to, and both Timelines name the Stage and the platform it wants. **Placed
once, where it starts**, as an inline run is: a **Resume** never places it
again, so a Stage moved home by hand stays home, and its declared tasks are
still placed one by one as any task is.
_Avoid_: migrate, hand off, sync, failover

**Heir**:
The device that keeps what a device that left the cluster kept — the home of
every roadmap **Stage** born there (ADR-0029, *A roadmap's home outlives its
device*). A Replicated record keyed by the device that left, so every member
reads the same heir: a stage away from home reports to it and asks it before
joining, and it drives the roadmaps as their home did. **The device that
unlinks is the heir**; where a home left with no heir named, the Stage held on
it asks the human with a Set of Verkstead's own whether its device keeps the
roadmap. An heir is a device's, never one roadmap's, and one that leaves in
turn is followed to its own. **The heir adopts** each Stage the first time its
live copy reports — making the tombstone the device that left would have held —
and a Stage that finished on that device and never moved is lost with it.
_Avoid_: owner, keeper (that is an **Annex**'s), new home, successor, failover

**Permitted Device**:
A device of the cluster the agent doing a **Conversation**'s work may move it
onto itself, ticked by the human under *May be transferred to* (ADR-0020, *The
agent's call*). The ticks stand at the foot of the device select's rows: on the
compose page, held with the rest of the page and sent with the draft; on a saved
draft's composer; and in the *Transfer to…* dialog afterwards, where ticking one
changes the list and moves nothing. Nothing is ticked by default.
**The ticks are the consent.** Nothing asks the human again when the agent calls
for a move to an awake ticked device, so the list is the whole of their say in
one — and a **Transfer** the human presses ignores it entirely.
**The call on a device that cannot be used yet is a request, not a refusal**
(ADR-0029, *Verkstead asks with a Question Set of its own*). `verkstead
transfer` naming a device that is linked but not ticked, or ticked and asleep, is
accepted. The Set goes up as the call is taken, a **Question Set** of
Verkstead's own, and the session ends at its turn's end. On an unticked device
it offers *Move to* that device against *Keep it here*; on a sleeping one,
*Keep it here* alone, and the device answering moves the work by itself.
*Move to* ticks the device and moves the work. *Keep it here* carries the
session on where it is, a **Carried Conversation** with a note saying the work
stays. A name that is nobody's or two devices', this device, a device that
answers lacking something, and a Verkstead in no cluster are still refused, in
the words they were before.
**The drafting device is always permitted and is never a tick**: the device in
the Conversation's **Birth Key**, so a session that has moved can always come
home. The device the work is on now is not offered either, being where the work
already is.
**Device Ids rather than anything renumbered**, which is what lets the list cross
with the record as it stands: an id names the same machine from every device of
the cluster, so the far end reads the same list, and the drafting device is still
implicit there because the birth key crossed too. A device that leaves the
cluster is taken off every Conversation's list by the unlink itself.
**A tick can also come with an answer**: an **Addition** picked under *May be
transferred to* on a waiting Question Set's Attach menu ticks the device when
the Set is answered, and restarts nothing, `verkstead transfer` reading the
list live (ADR-0028). The same ticks are drawn in the open under the Direction
chooser of a **Proposal** that `wants` a platform, devices of that platform
first with the reason beside them, and picked and applied at Submit just as
an Addition is (ADR-0029).
**Every session is told every device, permitted or not** (ADR-0029, *Consent
stays off by default, and is told*): the prompt of a session on a Conversation
of a clustered Verkstead names the device it runs on, with its OS word, and
every other member with whether it is permitted — so a session with nothing
ticked still knows the Windows machine exists, and asks the human for it.
**A roadmap's Stages inherit the roadmap Conversation's ticks** as each one
starts, through the one funnel that carries its Pairings and companions — and
its drafting device too, where that is not home: a Stage's **Birth Key** is
home's, so the device the roadmap was permitted by its own birth key would
otherwise be lost to it. Home is never written as a tick. A draft pressed into
the first Stage by *Continue a roadmap* is that Stage, and keeps its own ticks.
_Avoid_: allowed device, whitelist, target list

**Carried Conversation**:
The conversation a transferred agent was having, picked up on the device the work
landed on (ADR-0020, *Transfer*). A **Transfer** runs at the turn's end, so the
agent is part way through its own thinking when the work moves — and where its
harness has a resume of its own, the session started on arrival is that resume
rather than a fresh one: the same session id, against the log the **Memory sync**
carried over, primed with the note below and nothing else. Where it cannot be
made, Verkstead's own **Resume** stands exactly as it did.
**The harness's resume, and all four of them have one.** Claude's line, Grok
Build's and OpenCode's are the resume flag and the session id, written where the id
a fresh session would be named by goes: the two are mutually exclusive, a
conversation carried on keeping the id it already had. **Codex's is a subcommand**
rather than a flag, which changes the shape of the line rather than what is on the
end of it — the word comes straight after the binary and the session id and the
prompt are its positionals, with the model and every configuration override the
ordinary line carries come across onto it. What separates the four is not whether
they can be resumed but whether Verkstead knows the id to resume by, and whether
their store has to be put right first.
**And the id Codex resumes by is one Verkstead never picked.** It takes no session
id at launch, so nothing known before the session starts names its log — but a
rollout names *itself*, in the same opening line the Transcript search reads the
Worktree off. So the moment the log is found, that id goes on the record beside the
session where a named backend's would have gone, and a device that never ran the
session can resume by it. Its store needs nothing put right: codex files its
rollouts by the date they were written, so what the sync carries lands at the path
it left, and a resume by an explicit id is resolved against the whole store rather
than against the directory codex was started in. What the resume line carries
instead is the answer to the one question a carried rollout makes codex stop and
ask — whether to resume in the directory the rollout records or the one it was
started in — and the answer is the Worktree the work is now in.
**And Claude's log has to be under this Worktree's entry.** claude resumes a session
id from whichever entry of `projects/` it is under, but inside the sandbox
`projects/` holds two entries and nothing else — the Repo's and this Worktree's — so a
log under a third is in the account and out of the session's sight, and `--resume`
says *No conversation found*. Which is where one lands whenever the Worktree here is
named differently from the one the session ran in: a branch renamed after its
Worktree was cut arrives as a checkout named for the new name, while its log was
written back under the entry for the old one. So a log found under another entry is
moved, with the directory claude keeps beside it, under this Worktree's own — never
copied, a log in two places being a conversation appended to in one of them.
**And the way back is the entry the account's own store holds.** A **Memory sync**
names the Worktree's part off a stem — the name this Conversation's Worktree
directory carries on the device about to run the session — and each end joins that
stem onto its own worktrees directory. Which is the same answer twice wherever
nothing was renamed, and two different ones where a branch was renamed after one of
the two checkouts was cut: a checkout keeps the name it was cut under for good, so
the device holding the account has the logs under its own name for it and is asked
for an entry that holds nothing. So that device answers off its **store** instead of
off the stem — whichever entry of `projects/` keeps this Conversation's newest
session's log is the one it hands over, where the device about to run the session
still names the entry claude will look under there. The one thing about a part the
two ends name differently on purpose, and what closes the way home: what the
session wrote goes back on top of the one copy that device holds rather than beside
it under a second name.
**So a store holds one log of a session or none.** Two is what an account written
before that rule holds — the copy a device wrote before the work moved, and the one
that came home under another name — and which of them is the conversation is read
off their bytes: where one holds the other, that one is filed under this Worktree's
entry and the rest are taken off the account, each being its opening and nothing
more. Two that have gone different ways are two branches of one conversation,
neither of them where it was left, and that is Verkstead's own **Resume** with the
reason said — the sixth below.
**And Grok's store has to be put right before it is anything to resume against.**
Grok files a session's directory under its own encoding of the working directory the
session ran in, and the sync carries that directory verbatim — so the log arrives
still filed under the *sending* device's name for the *sending* device's Worktree,
which is a directory grok will never look in when it is started in this one. So the
arriving directory is moved under the name this device's own store already uses for
this Worktree, found by asking the store's directories which path each stands for
rather than by working out what grok would have called one. Which leaves a device
that has never run grok in this Worktree with nowhere to put it: that is
Verkstead's own Resume, and the session it starts leaves the directory there for
the visit after it.
**And OpenCode is both of those at once: named by nothing Verkstead picked, and
keyed by the directory.** Its id is the store's own, as Codex's is — opencode
keeps a row per session in one database rather than a log apiece — and it
arrives two ways. **The session says it**, in the state it reports on its own
terminal, which carries the id from the moment there is a row to carry; and
where no report ever comes, **the reader finds it**, the row recording this
Worktree that appeared after this session was launched being the one. Either
way the id goes on the record beside the session the moment it is known, and the
session's own word is preferred for being both earlier and surer than a match on
a directory and a moment. Its resume is the session flag with that id, the
prompt under its own flag as it already is, and the model and the approvals
unchanged.
**What it needs put right is one column.** The sync carries the whole database,
because narrowing further means writing rows of a schema that is opencode's own and
moves between releases — so what travels with it is the working directory recorded
against every session in it, this Conversation's included, and opencode resumes a
session in the directory its row names rather than in the one it was started in. So
that row is brought onto this device's Worktree path as the database lands, and
nothing else in the file is ever written. A database whose shape this build does not
recognise, and one holding no row of that id, each leave the store exactly as it
arrived: that is Verkstead's own Resume again.
**What it carries on from is the last session of this Conversation**, which is the
newest name on the record: that is the conversation the agent was having when the
work moved. The arrival writes it down once the record has landed, and the first
launch after that takes it up and spends it — so the session that lands in the
moment after an arrival is the one that carries a conversation on, and the session
after that is an ordinary session of the work. **And a Steer spends it too**: a
Conversation that arrives stopped by a decision waits for a press, the press may be
a steer rather than a Resume, and a steer is the human saying what is to happen
instead — so what it launches is primed with their words rather than with a note
about a move.
**And the Capture is written down under that same id**, rather than under a fresh
one. What the name is *for* is finding the log the harness keeps, and a resumed
claude goes on writing the log it resumed — so a row naming anything else would be
a **Transcript** read out of the wrong file.
**Six things leave it Verkstead's Resume, and each of them is said on the
Timeline.** The human presses one thing and can see two outcomes from it: a
resumed agent picks up mid-sentence and a re-primed one starts the state again
from the record, and from the outside both are a session appearing. So the
arrival that *did* carry a conversation on says so in a **Notice** of its own —
which harness was told to resume which session — and the one that did not says
that instead, with the reason. None of the reasons is a failure and none of them
is anything to answer: whatever the arrival takes the work up with is already
settled by the time the Notice is written, and Verkstead's Resume is a complete way
to take up work that has landed. **The first of them is written once there is a
process** rather than where the decision is made: a whole launch stands between
the two, and a sandbox that cannot be built, a terminal that will not open and a
spawn that fails each refuse a session there — so a Notice in front of them would
say a conversation had been picked up where nothing ever ran.
**The Profile's memory switch off** is the first: nothing of the harness's store
travelled, because a session under a Profile that shares no memory gets a store of
its own and empty, from a copy exactly as where the Profile is bound. **No session on the record**
is the second — a Conversation that moved before it had ever run one, and one whose
sessions were on a backend that names none and whose own id was never written down —
and it is the one an arrival knows before anything is launched. **Or the launch
itself does**, where what it is reading is a cut-off: a session that really ran
and that Verkstead cannot name is the same absence found at the other end. **A Pairing on a
harness other than the one that session ran on** is the third, a Conversation whose
Profile was changed under it having a log no other backend can read. **A log that is
not where the harness will look for it** is the fourth, and it is proved rather than
assumed: Claude's store crosses as a labelled
part each machine names its own path for, so it lands under this device's own
encoding of this device's Worktree path — the device holding the account answering
off the entry its store keeps this Conversation's logs under, which is what makes
that so however differently the two machines name their checkouts. A log that
landed anywhere else in the store is moved under this Worktree's own entry, the one
the sandbox joins, and what is left of the reason is a log that is nowhere in the
store and a move the filesystem refused. Grok's is the same word with the relocation above in
front of it: a store with no directory of this Worktree's, a session directory that
did not cross, and a move the filesystem refused are each a log that is not there.
Codex's is a rollout nothing in the store answers to — one that never crossed, and
one whose opening line said nothing about which session it was, which is a session
that was never named on the record at all. OpenCode's is the same said of a row: a
store that did not come across, a store holding no row of that id, one whose
shape this build cannot write into, and a session that neither reported an id nor
left a row the reader could find.
**The record there more than once is the fifth**, and it is Claude's alone: an
account written before a store held one log of a session or none keeps a second,
and where none of the copies holds every other nothing says which of them is the
conversation — ones that have gone different ways, and ones a copy of which could
not be read. Picking one would be a conversation carried on from where it was not
left, so none is, and all of them are left in the account for somebody to look
at. The Notice says that much and no more — the record is there more than once
and which copy is the conversation is not known — rather than that the record is
missing, which it is not: the two are one outcome and two reasons, and the human
reading the Timeline is owed the one that happened.
**And the sixth is the harness refusing**, which is the one reason nothing can know
before the launch: the log was proved to be there and the line was written, and the
harness said no anyway. What says so is the shape of the ending rather than anything
the harness printed — the session ended badly having never added a line to the record
it was launched to carry on — and what follows is what follows any session that has
died: the **Question Sets** held open for a reader who is not coming back are locked
as a relaunch would have locked them, and the next session started for the
Conversation is Verkstead's own Resume, the row saying a conversation was to be
carried on having been spent by the launch that failed.
**The Note is the whole of what a carried conversation is primed with.** The
session has its own context and is mid-turn in its own thinking, so being told the
Brief again is worse than being told nothing: what it is sent is what it cannot
know — the device the work now runs on, the **Worktree**'s new path, where the
files attached to it are read now, and the **Question Sets** it was idling on. Not
the ordinary re-prime with the note over it. The attachments are named only where
there are any, and for the Worktree's reason: their directory is made of the Data
Directory and the Conversation's id, and a landing gives it an id of this device's
inside a Data Directory of this device's — so a session that is never going to get
the ordinary listing again is carrying the sending machine's path for them.
**Those Sets are the one place the note bends from statement to instruction**,
because a wait that has gone is something to do again rather than something to
know. A blocking ask is a wait held open by a command running in the session's
sandbox, and that command died with the process on the other machine — so the agent
comes back to a question it asked with nothing in front of it, and under an id that
is not the one it asked under, every id of an arriving record being renumbered as
it lands. The landing writes the map from old id to new down against the
Conversation as it walks, because everything pointing at a Set has to be renumbered
against it anyway, and the record lands a leg before the arrival: so the note reads
that map back and names each Set both ways round, with the `verkstead answers` line
that fetches the Answers.
**And those Sets are left open rather than locked**, which is the reversal a
carried conversation makes: a relaunch locks what it orphans because the reader has
gone, and here the reader is coming back. So a Set the human was part way through
answering when the work moved is still there on the **Timeline**, answerable, and
their answer reaches the session that asked it — rather than being struck through
and asked again from the new machine. **Conditional on the resume happening**: a
fallback to Verkstead's own Resume locks them exactly as it does today, because
there the reader really has gone. Only the ones the session was *idling on* are
any of this: a Set the human answered before the move is one the agent has already
read, and a **Deferred Ask** never had anybody waiting on it.
**And the Transcript opens where the carried log ends.** Each **Event** holds its
own session's words, and the resumed session appends to the same file — so the
following of it starts at the end of what crossed, rather than drawing the whole of
the conversation on the sending device onto the new Event.
**And an answer that widens the sandbox is the second occasion** (ADR-0028). Where
the human's answer to a Question Set adds a **Companion Repo** or an MCP server and
the session that asked is idling on that very Set, the session is ended before the
Response is stored and carried on the same way on the device it never left: the row
names the Set, the note says the sandbox changed and gives the `verkstead answers`
line, and the Notice names the Set rather than a move. The memory switch is no
reason here — the Conversation's own home holds the log either way — and the other
four still are. What the answer added is an **Addition**; see there for which of
them restart the agent.
**And *Keep it here* is the third** (ADR-0029). An agent's `verkstead transfer`
to a device that is not permitted or not awake ends its session at the turn's
end and puts a **Question Set** of Verkstead's own. Answered *Keep it here*, the
session is carried on where it is, the same way as the second occasion. The row
names the Set, and the note says the human kept the work on this device and
nothing moved.
**And a session cut off part way through is the fourth** (ADR-0030). A session
that stopped before its step was done — however it stopped — is carried on by
whatever starts the run again: the human's **Resume**, a login's own carry-on
after a sign-out, a restart's startup pass, and an arrival alike. What the agent
had in its head is the whole of what the session after it is for, and a re-prime
from the record throws that away and may set the next session a different job
besides.
**Read at the launch rather than written at the stop**, which is the one thing
that parts this occasion from the other three. An arrival, an answer that
widened a sandbox and a *Keep it here* are each somebody's act, with something
running to write the row as it goes; a stop is nobody's answer, and two of the
ways a session is cut off leave nothing running to write anything — a crash, and
a server killed or shut down, there being no graceful path out of the process.
So the question is asked in the recompute, where every way back in passes, and
the row is written there for the launch after it to spend — except for the two
directions whose answer is the launch's own to read, where it is asked a moment
later, in front of the session it is for.
**Mid-turn is what makes it a cut-off, and each state reads that for itself.** A
**grilling**'s is unconditional: a grilling is over when it has picked a
direction and picking one moves the Conversation out of Grilling, so one still
grilling with a session behind it was cut off whatever stopped it. A **run**'s is
the state of the task it was building, read off `.tasks/` and the branch by the
same reading the launch makes of the two — every step of a run ends in a commit,
so a session that left its work standing was part way through its step and one
that got its commit in stopped between two. **A Stage's planning is the one step
of a run that reading cannot see**, being the step that writes `.tasks/`: before
it lands there is nothing there to read. So a Stage whose branch has written no
backlog was part way through its planning, whatever stopped the session running
it. Its landing is the plan commit and nothing else, and the session it carries
on is often the one that put its breakdown to the human and idled on the Answers.
**And a Memory Kill is the one ending that reading reads wrong** (ADR-0032):
what takes a session over its ceiling is a build or a test suite run to find
something out, so the kill lands before a line of the step is written and leaves
nothing standing for the reading to find. So a kill named on the newest session's
ending row reads *part way through* wherever there is a backlog to have been in
the middle of, whatever the Worktree holds. Read as between steps it started the
step over in a session never told about the ceiling, which ran the same thing and
went the same way: the loop ADR-0032's own sentence is there to answer.
A **follow-up**'s is how its session
ended, a round being a conversation with nothing of it on the branch to read: a
session taken away while it was running and one that fell over where it stood
were each mid-sentence, and one that exited cleanly had the turn it was having.
An **inline implementation** and a **roadmap**'s own writing have no backlog to
have been part way through, so each of them is read where its session is
launched: what an inline run's one step ends on is a pull request, which the
driver that takes the run up asks GitHub about, and what a roadmap's writing ends
on is the document it commits. Both of those drivers may come out as a wrap-up or
a stop with no session in it at all, so the row goes in in front of the launch
that carries the step on rather than in the recompute — a row nothing spends
would be taken up by the next session of the work, which would be told to resume
a conversation that had nothing to do with it. And a **Steer** reaching either of
them writes nothing: the human saying what is to happen instead replaces the
session that stopped rather than picking it up. A roadmap Conversation passes
straight from Grilling to Wrapping, so the writing itself is a grilling and a
session cut off doing it is carried on by the grilling's own reading; what the
launch reading answers for there is the staging session a steer into Implementing
leaves behind.
**So every way a session is cut off is carried on**, each by that reading rather
than by a rule of its own: a sign-out stop, a sign-out on a login replaced
since, a **Force stop**, an **Agent Profile** out of usage window, a stall found
over a session that fell over, a harness that exited or crashed mid-turn, and a
restart, a kill or a shutdown over a session that was running. And the plain
**Stop** needs no rule of its own either: it lets the step it found reach its
own end, so the session it stops is one whose turn was over and the reading
says *between steps* about it by itself. And what stays Verkstead's own **Resume**
stays it silently — a run stopped between two tasks, a session that finished its
step, a stall over a Conversation no session ever ran for, and a Conversation
that has never run one — there being no conversation anybody is losing and so
nothing to tell anybody about. **Wrapping**'s press starts the five watchers
rather than a session, so the one cut-off it reads is its **Review**'s: the other
four are pollers with no conversation behind them. That one is read where the
review is launched, the inline run's and the roadmap's writing's way and for
their reason — the watchers may launch nothing at all — and the review's own
mid-turn is the proposal standing on an unsettled wrap, the settle being the one
turn boundary a review has. So a review whose session is gone comes back to its
own ask with the branch it read behind it, the **Question Set** it was idling on
left open across the stop, and the fresh reading of the branch is the fallback
where there is nothing to carry on.
**Investigating** reads one the follow-up's way, a round of either being a
conversation with nothing of it on the branch — and it is the one occasion where
the job cannot change under the carry-on whatever is read, an investigation
having the one job it was opened with whoever launches it. What a re-prime there
threw away was the thinking alone, and that was enough.
**And the job must not change under it.** A launch with a conversation standing
to be carried on *is* the session that was cut off, resumed, so what it works is
its own turn's to decide: the drivers that re-derive a job before launching ask
whether one is standing before they re-derive it, and leave that reading alone
where one is. A follow-up cut off between the human's answer and the agent
reading it is picked up as that follow-up, rather than a `submitting` session
being sent to open a pull request over the top of it; a backlog this branch
wrote and worked to empty is carried on as the finish rather than decided again,
and a stage that has written none is carried on as the planning that never
landed, the two steps being watched for the opposite landing. Which is the
incident this rule was written for.
**What it is primed with is one sentence**, and nothing about why it stopped: the
stop said that in a **Notice** of its own at the time, and a second telling is
the human reading the same bad news twice. The **Question Sets** the session was
idling on are named under the ids they already have, nothing having moved and so
nothing having been renumbered, with the `verkstead answers` line that fetches
the Answers — and they stay open rather than locked, as the second and third
occasions leave theirs, the reader being the one coming back.
**A stop waiting for a press keeps its cut-off until the press.** A restart
leaves a stop somebody decided on exactly where it stands, reading nothing and
writing nothing down, so the force stop answered the next morning finds the
session that stopped as it stood. And a **Steer** never reaches the reading at
all: the human saying what is to happen instead replaces that session, which is
the rule as it was.
**Four of the five reasons still part the two outcomes**, and the Timeline says
which of the two it was in the cut-off's own clause, naming the session that was
resumed or the reason it was not. No session on the record is one of them here,
read by the launch itself rather than known at an arrival: a session that really
ran under a backend that names none, and one whose own id was never written
down. A Pairing on another harness, a record that is not where the harness will
look for it, and the harness refusing are the other three. The memory switch is
no reason at all here, as it is none for the second and the third occasion:
nothing moved, so the Conversation's own home holds the log either way. And a
Conversation no session ever ran for says nothing, there having been nothing to
cut off.
**And the line the run stopped on is behind where the resumed session is read.**
A harness that resumes a conversation draws it again, so the sign-out line or
the exhausted-window line the run stopped on the first time lands back on the
terminal, the frame and the **Capture** of a session whose account is perfectly
good. Every reader of those opens where this session does: what it has printed
is empty, the frame is the one it draws, and the log is followed from the length
the launch measured before it started. Which is what the log needs and the other
two do not, being the one record of the three that outlives a session.
**Except where the line is drawn afresh into the opening**, which the offset
cannot answer for: a line on an empty terminal is in front of every reading,
however that reading opened. Claude's `/login` line is read in its log alone and
is answered by the offset; its usage-window banner is not, being written as a
record of claude's own kind rather than as the failed turn's answer, so nothing
of it reaches the **Transcript** to be read there at all. That one is answered by
the **latch** the repaints of a wait are already held off by: a carried-on
session of a backend watched drawing what it resumes is watched with the latch
raised, the redraw reads as the wait already stopped on, and the first look that
finds no banner in any record with the session still printing hands the reading
back. What it costs is the window between the resume and the session moving past
its own past, where a window really run out of lands as the ordinary stall it
would have been anyway — and the alternative was reading the banner in a record
that never holds it, which is a run never stopped for a window at all.
**And a session killed for passing its Memory Ceiling is the fifth**
(ADR-0032). A **Memory Kill** is carried on by the server itself rather than by
a press, the kill being nobody's decision and the Conversation having nowhere
else to go — and it is the one carry-on whose note says why the session before
it ended, naming the ceiling it passed. That is one of ADR-0032's two amendments
to the rule above: a session mid-turn in the thing that killed it is the one
reader for whom being told nothing is worse than being told. **The other is to
what a run's cut-off is read off**, written up where that reading is above: a
kill leaves nothing standing in the **Worktree**, so without it there is no
carry-on for this note to be sent beside. See
**Memory Kill** for what a third kill in a row does instead.
_Avoid_: resumed session (that is ambiguous with Verkstead's **Resume**),
rehydrate, replay, continuation

**Worktree**:
The checkout a Conversation's work is done in, made when the work starts along
with the branch it holds — whichever **Process** it starts on, every one of them
cutting as a grill start does — and removed when the Conversation is closed;
the branch outlives it, because a branch is cheap and may hold work worth
reading.
A Conversation may have more than one: its own, and one per Companion Repo,
made when its own is made and given back when its own is. A steered
Conversation keeps the one it has; where the directory has gone, one is checked
out again on the branch that was worked, which is one of the three times a
Worktree is made without a branch being made with it — a read-only companion's,
checked out detached, is the second, and the one a **Transfer** cuts on arrival
is the third, its branch having come over in the bundle. Where that device has
held the work before, nothing is cut at all: the checkout it made the first time
is the one the branch goes back into, with everything the machine built for
itself still in it.
A removal git refuses — a directory it no longer reads as a Worktree — does not
hold the close up: it is logged with its path and closed around, closing being
what the human asked for and a directory nobody can be rid of being what they
were trying to escape. **Nothing under the Data Directory outlives the record
that named it, though.** Every close ends by sweeping the whole worktrees
directory, and a server sweeps it again as it comes up: a directory there that
no live Conversation names is deleted, git's own removal where git still knows
it and outright where git does not. Which is what reclaims the ones a close was
refused over, and the ones a crash left behind. A Conversation that is Done
keeps its checkouts like any other — Done is not Closed, and a Follow-up steer
works in them.
**A task list the checkout inherited is cleared at the cut.** Every cut for new
work — a Develop start, a Tinker's, an Investigate's, Continue a roadmap, and a
stage started by the one before it settling — removes a `.tasks/` that came with
the base and commits the removal on the fresh branch, as the configured git
author, before any session runs. What says a branch has planned is its tree
rather than its history, so an inherited list reads as this branch's own plan
and would end the planning session before it had asked anything. Every cut for
new work therefore needs an author configured, and is refused by name — or
halted with a notice, where nobody pressed anything — without one. A cut for
work that already exists clears nothing: a steer's re-checkout and a taken-up
pull request hold work somebody has already done.
Named for the Repo and what the checkout holds — the branch, or the base a
detached one stands at — and it lives in the Data Directory rather than beside
the Repo it was made from: Verkstead made it, so it goes among Verkstead's own
things.
**A session may rename the branch in its Worktree, and Verkstead follows it.**
A recorded branch that is gone from the Repo while the checkout sits on another
branch is a rename: the record moves to the new name, and every mirroring
Companion Repo's branch is renamed to match in the same act. A recorded branch
still standing while the checkout is elsewhere, or a checkout on a detached
HEAD, is a Worktree that has come adrift and rebuilds as it always did. The
directory keeps the name it was made with either way — it is cosmetic, and
moving a live Worktree is another way to fail.
_Avoid_: checkout, working copy, sandbox (that's what runs *in* it), clone

**Data Directory**:
The one directory Verkstead keeps what it makes in — the database, at
`verkstead.db` inside it, the Worktrees, the installed Skills, the handoff
directories, the **Device** this install is, the settings files it is told the
human's credentials and identity in, and whatever later stages need to put
somewhere. Said once, as `--data-dir`, and the platform's own place for it when
nothing says otherwise —
`~/.local/share/verkstead` on Linux, `~/Library/Application Support/Verkstead`
on macOS, `%APPDATA%\Verkstead` on Windows, whichever binary was started, so
that a Verkstead launched from an icon finds what one launched from a shell
left. A run out of a checkout asks for the old behaviour by name, with
`--data-dir .`. Everything in it is named by Verkstead rather than by whoever
started it. Not a directory the human points Verkstead at and not the same kind
of thing: a Repo and an Agent Profile's account are somebody else's directories,
and this is Verkstead's own. The **Build Cache** and the **Log Directory** are
Verkstead's own too, and neither of them is in here.
_Avoid_: state directory, work dir, scratch space, cache

**Sandbox**:
What a session runs inside: its Conversation's Worktree, the Repo's git
directory and the Conversation's handoff directory writable, the Agent
Profile's account as a **Built Root** — never the account whole, and for Claude
a copy of its `~/.claude.json` beside it — the system (and on Linux, wherever
a handful of named entries under `/etc` — the resolver, the certificate store,
`passwd` and `group`, the hosts file, the name-service switch and the time
zone — lead through any link off the system paths), the Skills,
the Conversation's **Attachments** and the Verkstead executable read-only in a
directory of Verkstead's own, and nothing else of the machine at all — not
even the checkout the Worktree was made from. The directories a session's own
`PATH` names under the home of whoever runs the server are read-only inside
with them, and so is the directory each program a session runs by name links
into, where that too is under the home — which is how the harness a human
installed for themselves is one a session can run, a native install being a
link on the `PATH` into a versions directory no `PATH` names. A link leading
anywhere else, or leading nowhere, is a name a session is not given at all,
and nothing else of that home is. **One program on that list is inside
somewhere else as well as where it is**: the `gh-stack` a stack is synced
with, read-only at `~/.local/share/gh/extensions/gh-stack/gh-stack` under the
empty HOME, because `gh` looks for an extension inside the home it is run
under and has no variable that names one elsewhere. The one file, rather than
the data directory it is in: everything else under `~/.local/share` is a
session's own to write. Linux for now. A Claude session is told not to update the
install it runs, which is read-only inside and the human's own besides, so
nothing a session does moves it. The account's own skills are not there to be
found: a Built Root holds none, so there is nothing to hide and nothing to
refuse. Nor are the account's global instructions, and what a session reads in
their place is the settings page's **Instructions** text, written into the root
as the file that harness reads: `.claude/CLAUDE.md`, `.codex/AGENTS.md`,
`.grok/AGENTS.md`, or the config directory's `AGENTS.md` for OpenCode — and no
such file at all where nobody has typed a text. Each Companion Repo the
Conversation was configured with is inside as well: its Worktree and the git
directory behind it, both at that companion's own mode, so a read-only one is
read-only through both. **The directories the loaded descriptors name are
inside as well, writable** — the **Build Cache**, which is where both of Rust's
stores are, and the one beside the Worktrees where a **Descriptor** asks for
that instead — with the `sccache` a session compiles through read-only beside
the executable: that one is a client, and what it reaches is the **Compile
Server** in a Sandbox of Verkstead's own. A directory no loaded descriptor
names is not in there at all.
The filesystem is the boundary and the network is not, because what
stops a session doing harm is that there is nothing within reach to harm:
inside, it is the host's own, whole and unfiltered, and that is true of all
three. It was not true of the third for a while — an identity granted the
internet and nothing else is refused its own machine's loopback along with
everything else on the network it sits on, which was never a boundary drawn on
purpose — and what took the exception away is that a session there runs as an
ordinary local account, reaching the network the way everything else on that
machine does. The `verkstead` a session asks with
is the running server's own image, first on the `PATH` inside and the one file
on that entry, so the CLI a session asks with and the server it asks are one
build and cannot disagree about a schema. What
it asks *through* is the loopback, scoped to the Conversation it is asking
from — except on Windows, where it is a **named pipe** the server opens beside
its socket and names in the session's environment, in the same
Conversation-scoped shape. The pipe was the one way in when the boundary that
platform ran behind was refused the loopback interface and could be granted a
pipe instead; it stays now that a session could dial the loopback, because it
is landed and because it is the one transport no firewall on the human's
machine has to agree with. It is named after the **Data Directory**, so two
Verksteads on one machine are two pipes.
**One description, rendered three times**: bubblewrap's flags on Linux, where
the rest of the machine is not in the session's namespace at all; a seatbelt
policy on a Mac, where the machine is in plain sight and refused; and on
Windows a **local account of Verkstead's own**, where every path the
description names is a real path and reach is an access-control entry on it
granting that account. One account for the whole installation rather than one
per Conversation, because creating a local account is an elevated step and one
per Conversation would want elevation per Conversation — made once by a verb of
Verkstead's own from an administrator's terminal, and only ever read after
that. So what a session may reach that is not its own is every live
Conversation's Worktree, and what it may not reach is the human's machine,
which is the boundary this exists for. The third is the Mac's kind of boundary
rather than Linux's, with one thing neither other platform has: the entries are
written on the human's own directories, so they are per Conversation, they come
off with the Worktree when it closes, and a server that stopped between the two
sweeps them at its next startup off a record it wrote under the Data Directory.
A session's profile and the Built Root inside it are really made on all three,
under `homes/<id>` in the Data Directory. On Linux the root and the
`.claude.json` copy are bound into the empty HOME bubblewrap makes; on a Mac
and on Windows the profile is the session's HOME itself. What is joined into
the root is joined by each platform's own means: a bind on Linux, a symbolic
link on a Mac, and on Windows a junction for a directory and a hard link for a
file. On Windows the entries are written on the root and on each thing joined
into it, and never on the account directory as a whole.
**And a Windows session is told the machine's own names whole**, which are
`SystemRoot`, `SystemDrive`, `ComSpec` and `PATHEXT`, where the programs are —
`ProgramFiles` and the rest of that family, `ProgramData` and `ALLUSERSPROFILE`
— `windir`, and what the processor is: nineteen of them, read off the server's
own environment, left unsaid rather than invented where the machine has not got
one, and refused to a **Descriptor** the way every name a sandbox sets is. Facts
about the machine rather than choices a sandbox makes, which is the rule that
says which: `PUBLIC` and `DriverData` name directories the whole machine shares
and are not among them, a session's directories being its own.
**What a Windows machine's Smart App Control takes away is running what a
session built**, and Verkstead reads that setting and never writes it. Enforcing
means an executable a session compiled in its own worktree will not start — *An
Application Control policy has blocked this file* — whatever directory it is in,
and no allow rule or locally trusted certificate changes it; building, testing
and packaging are untouched. Evaluation blocks nothing today and is Windows
deciding for itself whether to harden into enforcing, so a machine in it can
cross into the broken state with nobody told. One read of the machine's
code-integrity policy, said in three places: the onboarding wizard's machine
step; that machine's tab of the **Devices** section, read there from any device
of the cluster, which is where a box that hardened after onboarding is met; and
— enforcing only — what primes a Windows session, so an agent is told rather
than discovering the block by eye.
Turning it off is the human's one-way decision in Windows Security.
**And on Linux what a session may take is bounded as well as what it may
reach**, which is the **Memory Ceiling**: the filesystem is the boundary of
this, and memory is the one thing a session exhausts without reaching anything
at all, so that bound stands beside this one rather than inside it.
_Avoid_: container, jail, isolation, environment

**Sandbox Configuration**:
The extra writable binds a Sandbox gets beyond that surface — a package
registry's, a cache Verkstead does not provide — as one set every Sandbox gets.
Configured in two places, the installation *and* the workbench:
`--sandbox-bind DIR`, and the same grammar in the **Sandbox binds** part of that
device's tab of the **Devices** section. **Every device's to reach**
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)): the
binds of any device are configured from any device, the tab's read and its save
going to that machine's own settings endpoint over the **Relay**, so a path
added on a phone lands in that machine's `config.yaml` at once — the storage
unchanged, these being the same `config.yaml` keys they always were. A member
the last dial could not reach is asked nothing at all: its tab says the device
cannot be reached and offers no binds to edit.
A bind could once name a Repo — `--sandbox-bind NAME=DIR`, given only to
sessions working in the Repo registered under that name — and that grammar is
gone: the flag refuses one, and an entry still in it in `config.yaml` reaches no
session and draws no row. The two sets union, and each keeps its
own answer to a bind that is not there — the installation's refuses startup, the
settings' is skipped for that session with a line in the log, because a phone is
no place to be told a typo cost every session its start. Every one of them is a
directory of somebody else's and a hole in the boundary. On a nix install the
unit's own namespace is still the module's to widen: an entry outside it saves,
is reported on that device's tab as one the server cannot see, and does nothing
until the installer widens the unit. The **Build Cache** is not one of these and
is not configured here.
_Avoid_: sandbox settings, mounts, extra paths

**Memory Ceiling**:
How much memory one session may take before the kernel ends it, and the Linux
**Sandbox**'s second bound beside the filesystem
([ADR-0032](docs/adr/0032-a-session-has-a-memory-ceiling.md)). Each Linux
session is launched into a cgroup of its own, under the subtree systemd
delegates to the unit, with the ceiling written on it, swap denied outright, and
the kernel told to kill every process in that cgroup together rather than
picking whichever of them was fattest — so a session that passes the ceiling
dies whole, and the server, every other session and the machine carry on. The
session's `/tmp` is sized at the ceiling for the same reason, a tmpfs being the
machine's memory under another name. The cgroup is torn down when the session
ends, however it ends. And `OOMPolicy=continue` on the unit is the line behind
it: a kill the ceiling never covered is still no reason to end every other
session, which is what systemd's own default would do.
**The device's own figure, read at every session spawn.** A key in
`config.yaml`, 8 GB where nobody has said otherwise, which the packaged module
passes as the default and a **Keeper**'s generated flake may set for its
**Annex** to suit that box's RAM. Not a work setting mirrored across the
cluster: what a session may take is a fact about the machine it is taken from,
and one number would be wrong on every other device. Changed from a phone, it
applies to the next session and leaves whatever is running alone.
**Set on that device's tab** of the **Devices** section
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)), under
the build caches and the **Sandbox Configuration** binds — those two say what a
session may reach and this says what it may take — and drawn there only on a
device that has one. From any device of the cluster, a member's figure read and
written over the **Relay** against that machine's own `config.yaml`, and still
the device's own figure rather than one the cluster shares. An unreachable
member's tab offers no field: a ceiling is of no use to anybody until the
machine it bounds is back.
An absent key, an empty one and a figure nothing can read
as a size are each the default rather than a refusal; the installation's own
figure is the one half of the pair that refuses one it cannot read, a flag being
said once by whoever set the machine up.
**And a Terminal is bounded by it too**, a Terminal and a Profile's login being
launches of the same **Sandbox**: each runs in a cgroup of its own under the same
figure. A Terminal whose shell the kernel killed says so on its own screen — what
happened to it and the figure it passed — because it is the one of the three a
human is watching when it happens. Neither is a **Memory Kill**: nothing of a
Conversation's run ended, so there is no **Notice**, no carry-on and nothing
counted against the brake.
**Linux alone.** A Mac's seatbelt and a Windows local account bound what a
session reaches and not what it takes, so a session on either has no ceiling and
is never a **Memory Kill** — and a tab of either draws no field for one.
_Avoid_: quota, cap, OOM, out of memory, throttle; *limit* (that is the
scheduler's word for how many run at once); and *memory* on its own, which is an
**Agent Profile**'s switch and a **Memory sync**'s subject rather than this

**Memory Kill**:
A session the kernel ended for passing its **Memory Ceiling**. Told from every
other way a session dies by `oom_kill` in its cgroup's `memory.events`, read
where the session is reaped and before the cgroup goes — a process killed for
memory exits by signal with no code, which is every other signal kill as well.
The reading is best effort: a read that fails, or a cgroup already gone, says
*no* rather than holding the reap up, it being one fact about an ending rather
than the ending itself.
**It carries the Conversation on by itself rather than waiting for a press**
(ADR-0032). A **Notice** says a session ran out of memory and was carried on,
the harness's own resume takes that session up the way a **Carried
Conversation** is taken up anywhere else, and nothing reaches a phone, there
being nothing anybody is being asked. **And this carried session is told why**,
which is one of the two places ADR-0032 amends
[ADR-0030](docs/adr/0030-a-cut-off-session-is-carried-on.md): one sentence
naming the ceiling it passed, beside the sentence a carry-on already sends.
**The other is that a kill reads as part way through wherever there is a
backlog**, a kill leaving nothing standing in the **Worktree** for the ordinary
reading to find — see **Carried Conversation**, which is where both are set out.
Every other carry-on is told nothing about why it stopped, and this one is told
because what it is mid-turn in is the thing that killed it — told, it narrows
the work or says it cannot be done here; not told, it runs the same thing again,
which is what the loop this answers was made of.
**A batch session's comments go back to being unread as it is killed**, being
written down as addressed from the moment it was dispatched: the killed session
is resumed over the same ones, and a fresh batch answers them where something
more has been said since.
**And three in a row stop the Conversation for the human instead.** Consecutive
kills are counted against the Conversation: the first two carry on, and the
third is **Stopped** with **Verkstead** as who stopped it, so it carries the
full marks, reaches a phone, and is left standing by the next server up. A
session that ends without one resets the count, a Conversation that hits the
ceiling now and then being one that is working rather than one that is looping.
_Avoid_: OOM kill, out-of-memory error, crash (**Stopped**'s list has that word
for this reason), killed session

**Instructions**:
One text, set on the settings page, that every session is given whatever
harness runs it — what a human would otherwise keep in their own global
`CLAUDE.md`, said once here instead. A **Built Root** holds none of the
account's own files, so the account's global instructions are not in one, and
this is what stands where they would have been.
**One text for the whole cluster** rather than one per **Agent Profile** or
per device: a **Replicated record** in the database, one record under a uuid
that is the same on every device, the newest write winning
([ADR-0028](docs/adr/0028-records-are-the-clusters.md)). A save on any device
is the text every device's next session is given. **Cleared is an empty
text**, written like any other and never a deletion stamp, so a text typed
afterwards stands. Only the Instructions' own form speaks for the text: every
other section of the settings page saves it as *keep*, so a page drawn before
another device's text arrived never writes the old one back, and its own save
writes the record only where the text changed. Nothing in it
can be refused, there being no grammar in a paragraph of prose to get wrong.
**Out of `config.yaml`**: the `instructions:` key a device from before held is
taken up once at its start and dropped from the file, and a key written back
by hand is ignored, the log saying so. An empty text is never taken up, so a
device that never had one wipes nobody's; a taken-up text is stamped older than
any edit, the Device Id deciding between two. An **Annex** takes nothing up.
**Written into each root as the file that harness reads**, verbatim and alone:
no heading over it and no line saying where it came from. Claude's
`.claude/CLAUDE.md`, Codex's `.codex/AGENTS.md`, Grok Build's `.grok/AGENTS.md`,
and the config directory's `AGENTS.md` for OpenCode. Verkstead's own file like
the configuration file beside it: written rather than joined, never the
account's, and nothing of it written back as a session ends.
**Read at the moment a root is built**: a text saved on the settings page,
here or on any member, reaches the next session, and a running one keeps
what it started with. A text nobody typed is no file at all, so a root then
holds exactly what it held before there was such a setting.
**The Repo's own instructions are untouched.** A `CLAUDE.md` or an `AGENTS.md`
in the Worktree is the repository's and is read as it always was, with this one
above it the way the human's global file used to be.
_Avoid_: global CLAUDE.md, system prompt, preamble, rules

**MCP server**:
A tool server an agent may call, **declared** once for the cluster on the
settings page and **attached** to a Conversation from the Attach button where
its Brief is written, or from an Answer as an **Addition** once the work has
started (ADR-0028). The one deliberate way an MCP server reaches a session at
all: a **Built Root** has the account's own taken out for every harness, so a
session has none until a Conversation asks for one — see
[ADR-0021](docs/adr/0021-declared-mcp-servers.md), which amends ADR-0011 for
this and records what the grilling turned down.
**A declaration is a name, a URL and headers, spoken to over HTTP.** There is no
command, no arguments and no transport to choose: a stdio server is a child
process the agent starts inside its own sandbox, which is a hole in the sandbox
rather than a setting. The headers are static values typed once — no OAuth,
there being no browser at three in the morning — and they are **secrets**:
written where a secret is written, never read back to the page, and readable by
Verkstead because a session has to be handed them.
**A replicated record in the database**, the cluster's like the **Author**s and
the **Instructions** ([ADR-0028](docs/adr/0028-records-are-the-clusters.md),
amending ADR-0021's *kept in `config.yaml`*): one per declaration, under a
**uuid**, its fields the name, the URL, the header names and a digest of each
header's value. Every device serves and pulls it, so a server declared on one
is on every other's Attach menu. `config.yaml`'s old `mcp_servers:` key is
taken up once, each declaration under a uuid derived from its name so that one
declared by hand on two devices is one record, and dropped. Read at the moment
a session is launched, so a corrected URL fixes every Conversation that
attached that server.
**The name is still the identity the agent and the chips see**, so it is
lowercase letters, digits and hyphens, and it is what the agent sees in front
of the server's tool names. A name that is neither is refused as it is typed,
naming the field at fault. **A server is never renamed**: everything that
refers to one refers to it by that name, so the settings page offers a name on
a new declaration alone and changing one is removing it and declaring another.
The URL and the headers are edited.
**Unique among the live declarations across the cluster**, refused at the press
against every live record this device holds, whoever wrote it. **Removing one
is a deletion stamp, and declaring a removed name again is a new record** under
a new uuid, so a removal is final here as it is for every record.
**A name two live declarations share launches neither.** Only replication
brings that about — two devices that each declared `docs` while apart — and
neither is the one meant, so a session attached to `docs` is handed neither,
its chip says the two **clash until one is removed**, and attaching the name
is refused. The settings section draws both rows, each with its own Remove,
and removing either on any device clears the clash everywhere once the removal
replicates. Newest-declaration-wins was considered and turned down: it would
hand a session a server the human on the other device never meant it to have.
**Except the header values, which are in `secrets.yaml`** under the
declaration's uuid, where the GitHub token is: the names are part of the
declaration and are written with it, and what goes in each of them is a secret.
So a header is edited as an *action* rather than as a value, one apiece — keep
it, set it, or clear it — and a value box left blank keeps what is there, the
way the token's does. A header the declaration names with nothing kept for it
is one nothing is sent in.
**The values are copied to every device's `secrets.yaml`**, as an **Author**'s
token is: the record carries a digest of each, never the value, so setting,
rotating or clearing one is a write to it, and after every pull a device whose
copy is not the one the record names asks its members for it, the writer
first, and keeps what matches. There is no home; they travel from whoever
holds them, and a member not answering leaves the copy as it stands. A removed
declaration's copy goes everywhere with its deletion stamp, and being under
the uuid, the old removal never takes a redeclared name's new values,
whichever order a device pulls the two in.
The section saves as an action rather than a value, the way the **Ignore rule**s
do and for the same reason: it is one of the two things on that page a save can
be *refused* over, so a section that is not about the declarations says nothing
about them and cannot be turned down by one — and says nothing about their
secrets either, `secrets.yaml` being written whole and the token in it nobody
else's to take away.
**What a Conversation holds is the name**, drawn as a chip beside the attached
files. A reference rather than a copy, read afresh at each launch, and it
freezes when the Brief does — attached and removed while the round drafts, fixed
once the work starts, and a read-only row afterwards, exactly as an
**Attachment** is. What holds them is the Conversation rather than the round, so
a later drafting round draws the ones it already had — attached, and still the
human's to take off.
**A chip whose name has no live declaration says the server is gone** rather
than disappearing — the reference was made on purpose, and taking it off is the
human's — while attaching a name nothing live declares is refused, the menu it
was picked from having been drawn a moment earlier. A name two declarations
clash over is left off the menu, and its chip says they clash.
**The servers are a section of the Attach menu of their own**, headed **MCP
Servers** under *Attach file*, with **Add a server…** at its foot: a card asking
what a new declaration on the settings page asks, saved as that page saves one,
and attached to the work once the save lands — a request on a draft, a held
chip on the compose page. A server the save could not reach is still declared,
so the card stays up saying so, with *Attach anyway* and *Try again*.
**With nothing declared the control is still a menu**: *Attach file*, and *Add a
server…*. A control that fell back to a plain button would be one the human had
to learn twice. The menu is at both
places a Brief is written — the draft's composer and the compose page — and,
since ADR-0028, on every **Answer** field of a waiting Question Set and its
set-level comment box, where a server picked is an **Addition** to the
Conversation rather than a chip on a draft: attached at Submit, past the freeze
this entry describes.
**On the compose page a pick is held rather than attached**, there being no
Conversation to attach it to: the chip is drawn at once and its × takes it off,
nothing is recorded on the server, and **Start work** or **Save as draft** puts
the held servers on the Conversation it makes, in the same replay that sends the
held files. So a page left without a press attaches nothing to anything — **but
the picks are kept on the device with the brief**, so leaving the page and
coming back, or reloading it, finds the chips where they were. A name is text,
as a picked file is not. Kept that long it can outlive its declaration, and its
chip then says the server is gone, as a Conversation's does. Not offered while
a roadmap is loaded, the box being locked to a card, and what was picked before
one was loaded is held with the files until it is cleared.
**Every session of the Conversation** is launched with it, whichever of the four
harnesses runs it and whichever role the session is in, and **all of a server's
tools are allowed** — the decision to trust one was made when it was attached,
and a per-tool list is one that goes stale the first time the server adds a
tool.
**One declaration, written into a Built Root in the form each harness reads.**
Claude's goes under `mcpServers` in the `.claude.json` copy, `{"type": "http",
"url": …}`; Codex's and Grok Build's are a `[mcp_servers.<name>]` apiece in the
`config.toml` Verkstead writes, differing only in what the headers are called —
`http_headers` for Codex and `headers` for Grok; OpenCode's is an entry under
`mcp` in its `opencode.json`, a remote server with its OAuth auto-detection
turned off, there being no browser in a sandbox to finish a login in. Each read
off the harness itself and each proved on the wire, against a server that
recorded what it was asked. None of them needs anything said about approvals:
the bypass every session is launched with already covers an attached server's
tools.
**And the prompt says so**: a neutral `# MCP servers` listing beside the
attached files' own, naming each attached server and what that harness puts in
front of its tool names — `mcp__<server>__<tool>` on Claude and on Codex,
`<server>__<tool>` on Grok Build, `<server>_<tool>` on OpenCode. Which is the
one thing about a server a session cannot work out for itself; what it is *for*
is the Brief's to say, as a file's is. No section at all where a Conversation
has attached none, and none for a name with no live declaration or with two
that clash, either being nothing the session was launched with.
**An unreachable server never holds a launch**: the session starts, and what the
harness makes of a server that will not answer is said inside it. A declaration
is tried once on save, while the human is looking at the page, and that is a
report rather than a refusal.
**What the try is**: one MCP `initialize` over streamable HTTP, made by the
Verkstead server itself with the declaration's own headers, after the save has
been written and under a short deadline of its own — so a server that never
answers cannot hold the press. The section says one of two things beside the
server: **reached**, with the name the server gives for itself where it gives
one, or **refused**, with which of the three ways it went wrong — it did not
answer, it answered with a status that means the headers were not accepted, or
what answered was not an MCP server. **It saves either way**; refusing the save
was considered and turned down, a server unreachable from here being one that
may be reachable tomorrow or only from inside a session's network. Nothing the
server sent back is quoted, the header values being secrets and an error message
being somewhere one could be echoed. And nothing is tried when a server is
attached or when a session launches: this is a check at save and nowhere else.
_Avoid_: tool server, integration, plugin, extension, connector

**Descriptor**:
What a language *is* to Verkstead: **data**, in one grammar, saying a label for
the settings page, the manifests that detect it in a Repo, the variables a
session is given, and the **capabilities** it names. Seven ship — Rust and
C/C++, which compile, the four **package stores**, Go, Node, Python and
.NET, and the JVM, whose one entry is Maven and Gradle — and there is nothing special about any of them: the built-ins are the `language` entries of six
built-in **Plugins**, written the way an installer writes one, so they are the
grammar's own worked examples rather than a second shape nobody ever sees. **One entry per
ecosystem rather than per tool**, which is what makes Node six tools, Python
four and the JVM two: what one plugin's tick turns off is every tool that installs
from one registry.
**Data rather than behaviour.** A descriptor cannot say a command to run: a
settings file that started programs would be one whose sandbox somebody then
had to describe in YAML too. Behaviour is a **capability** built
into the server and switched on by name — `sccache`, which is the **Compile
Server**, and Rust's and C/C++'s descriptors both name it. The JVM's names
none: turning Gradle's daemon off and Maven's cross-process locking on both
turned out to be variables, and a Gradle daemon of Verkstead's own, which would
have been one, was measured and found unsound. A capability's variables are set only
where this server can offer it, so a language keeps its own on a machine that
cannot and loses only the capability's; and a name this server has never heard
of is a capability it cannot offer rather than a file it refuses, so a
descriptor written for a newer Verkstead is a language that still gets its
variables.
**What an installer writes merges over them, key by key.** The `languages:` map
in `config.yaml` is that same grammar again, and each entry goes into the
built-in of its name one key at a time — so changing one variable still gets
every later fix to the rest, and a variable set to `null` is taken **out**. An
entry naming a language Verkstead has never heard of is a descriptor in its own
right: on by default, with its variables in the next session and a row of its
own on the Plugins page, and no release needed to put it there. **The file
only**, there being no descriptor editor: `enabled` and `size` are keys of the
same entry, read once into a Language plugin's record, and the settings page
writes no key of any entry, so a save of it never takes an installer's own
keys away. Absent
`enabled` is on and absent `size` is 10G — 30G for Rust, whose sccache has
always been started at that — so a language nobody has said anything about is
one that works and one whose stores are held to something. `rust_build_cache`, where Rust's two used to
be said, is still read as Rust's, and the map wins where both say something.
**Placeholders are what only the server knows**, and there are four. `{cache}`
is the **Build Cache**, where a store goes that nothing has to share a
filesystem with — Rust's two are both there, and so are Go's, npm's, both
yarns', pip's, poetry's, pipenv's, all three of NuGet's, Maven's local
repository and Gradle's whole home. `{stores}` is a
directory beside the **Worktrees**, for a store that does: pnpm, deno, bun and
uv hardlink packages out of theirs into the project rather than copying them
and fall back to copying the lot where the two are on different filesystems,
and the Build Cache is free to be a disk of its own — `--build-cache-dir` may
name one outright, and the packaged unit's `CacheDirectory` and
`StateDirectory` are two things a sysadmin mounts separately as a matter of
course. **On Linux they fall back anyway**, a Worktree and that directory being
two bind mounts and a hardlink crossing neither: the store still saves the
download and not the disk space, which is the sandbox's to close rather than a
descriptor's. `{size}` is this entry's own size, and `{sccache}` is where a
session reaches the sccache this server found, which is the `sccache`
capability's alone. A placeholder's directory is made, and granted writable to
a session, only where a loaded descriptor names it — and four of the shipped
variables name the one beside the Worktrees, so a session with Node or Python
switched on is opened onto it and an install with both off is opened onto
none.
**A descriptor names its stores as well as its variables**, under `stores:` —
the directories its tools fill, each under `{cache}` or `{stores}` and nowhere
else, because what is done to a store is delete what is in it — and says of
each how it is kept under the size: by its tool (sccache, and only sccache), by
**unit** for the **Sweep** to take out whole, or not at all. A store has to be
named rather than read back out of `env` because a variable is not always a
path: Maven's repository is a flag inside `MAVEN_OPTS`.
**An entry that will not load falls back to the built-in of that name.** Two
ways one fails — naming a variable the Sandbox sets itself, which is refused by
name, and being something nothing can parse, a key the grammar does not have
included — and one answer to both: what is
left is the descriptor Verkstead ships, which is the cache the installer
already had. A language with no built-in behind it goes **off** rather than on
at nothing, every other language loads, and the server comes up; losing a
working build cache to one mistyped variable is the worse experience for not
having checked. What was written stays written, exactly as it was typed,
because a save from the settings page writes the whole file and an entry
nothing could read is still text somebody is about to fix — and while it is
there that language's plugin's row carries the reason as its trouble, naming
the variable where a variable is what was refused and saying to take that name
out of the entry — the list the sandbox sets itself grows, so a name written by
hand to get a value the sandbox now says is the ordinary way an entry stops
loading — and saying which of the two became of it.
**A descriptor is a Language Plugin's**: the `language` entry of its
`provides:` list, in the grammar above (`docs/plugins.md`'s *Language*), the
seven shipping as six built-in Plugins with Rust and C/C++ sharing one for
their Compile Server, and an installer's `languages:` entry merging over the
language of its name. A plugin's entry is refused by field where an
installer's falls back, and cannot hold `enabled` or `size`, which are the
installation's. A Language plugin's tick on the Plugins page is its
languages' switch, cluster-wide, in place of a Build caches box, and its
declared `size` setting, drawn in its pane, their size — an installer's own
language's included, drawn as a plugin of its own from `config.yaml`, under a
uuid derived from its name, on every device whose file has the entry. See
ADR-0030.
_Avoid_: language definition, toolchain, language config

**Build Cache**:
One directory of Verkstead's own that every Sandbox gets writable, so what a
build downloads and compiles is fetched once for the machine rather than once
per Conversation. What `{cache}` in a **Descriptor** stands for, and the place
for a store nothing has to share a filesystem with: Rust's descriptor puts
`CARGO_HOME` and the compiled objects in it, the four **package stores** put
everything of theirs that nothing hardlinks out of there too, the JVM puts
Maven's repository and Gradle's home there — with Gradle's daemon off in a
session, a daemon registered in one shared home being one another Sandbox's
build could run inside, and no daemon of Verkstead's own in its place, since
any session that missed it would register one of its own there anyway — and a
language
added after them reaches the same directory by writing the same placeholder.
**Writable is the point and the cost of it**: a store two Conversations share
is one either of them can plant a package in for the other to install, which is
accepted rather than mitigated — it was already true of Rust's registry, and
the machine is one person's. The server's own
feature rather than Sandbox Configuration: it makes the directory, it resolves
the `sccache` it compiles through off its own environment, and it is **on with
nothing configured** — a human should never have a worse experience for not
having checked the settings. Where it is is the installer's
(`--build-cache-dir`, else the platform's own place for one: the XDG cache
directory on both Unixes — `~/.cache/verkstead` where nothing says otherwise —
and `%LOCALAPPDATA%\Verkstead\Cache` on Windows, the local rather than the
roaming application data because a compiled crate follows nobody between
machines. The packaged unit says `/var/cache/verkstead`); which languages a
Sandbox gets at all, and how big each one's stores may grow, is the human's, in
the workbench settings — each language's Language plugin, cluster-wide: its
tick on the Plugins page, and in its pane the size and, for every language
with a store of its own, what the store holds against it, its directories and
a Clear (C/C++'s saying instead that its objects are Rust's sccache's). It is kept under those sizes
by sccache for the compiled half and by the **Sweep** for the rest. The one control
there that only ever *closes* a hole — the **Sandbox
Configuration** beside it opens them, and does so only for what somebody typed.
Without an sccache it is still a cache — the crate downloads are shared — and
the composer says so on a repository that builds Rust or C/C++. **Both halves on all
three platforms**, which was not always so: for a while Windows had only ever
the downloads, a session there running behind a boundary refused the loopback
an sccache client reaches the **Compile Server** over, so that nothing
installed on that machine could be reached and none was looked for. A session
there runs as a local account now and reaches the loopback like anything else,
so there is one answer for every platform and the settings page has one fewer
reason to give.
_Avoid_: sccache, cargo cache, artifact cache, shared target dir

**Compile Server**:
The one `sccache` server the machine compiles through, run by Verkstead in a
**Sandbox of its own**, for Rust and for C/C++ alike — one server, one store
and one size, C/C++ being a second descriptor naming the same capability rather
than a second server. An sccache server is what actually executes `rustc` and
the C and C++ compilers, and
every Sandbox shares the host's network — so sessions left to start their own
all reach for one port, and whichever lost the race has its compiles run inside
another session's Sandbox, where its Worktree is not bound and the build fails.
**The one capability a Descriptor can name**, which is what says when it comes
up: wherever a language naming `sccache` is switched on and there is an sccache
to run, on all three platforms — the third only since a session there stopped
running behind a boundary that could reach no such thing. Sized by that
descriptor's own `size`, and by the first of them where two ever name it, there
being one store and one server for the machine. **On the switch rather than on
a manifest at a Repo's root**, which is where it used to turn: the wrapper
variable is every session's whatever its checkout holds, because a manifest is
often not at the top of one, and a Repo handed `RUSTC_WRAPPER` with no server
of Verkstead's up is a client that starts one inside its own Sandbox — which is
the hazard this exists to remove. **What a descriptor's manifests are still for
is the setup card's warning**, and nothing else: a composer saying this
repository's compiles are not being cached is worth drawing where the
repository builds that language, and is nothing to withhold a variable over.
Its Sandbox holds the Worktrees
directory — all of it, so a Conversation grilled later is one it can already
compile for — and the Build Cache, and nothing else Verkstead keeps: `rustc`
runs proc macros while it compiles, so the database and the settings files stay
outside its reach. **So a build's output has to be somewhere it can write**: a
compile names where its object goes and the server writes it there, which is
why a build directory outside the Worktree — the session's own `/tmp`, say — is
a compile that **fails** rather than one that misses, for a CMake build
directory and Rust's `target/` alike; and a compiler a session reaches only
through its Conversation's own binds is one the server cannot run.
**Told every Worktree as a base directory** (`SCCACHE_BASEDIRS`), because a
C/C++ compile is hashed with its absolute paths and every Conversation's
Worktree is a path of its own: that is what makes one Conversation's object a
hit in the next. It reads the list once, as it starts, so a Worktree made since
is taken in only when it can be restarted without pulling the rug from under a
running session — a busy machine misses until it is quiet. sccache honours the
variable from 0.14.0; an older one ignores it, and a second Conversation's
C/C++ build misses without anything failing.
**C/C++ reaches it through CMake's two compiler-launcher variables and nothing
else** — not `CC` and `CXX`, which reach builds that are not C++ projects at
all and can wrap one compile twice beside a launcher (ADR-0021). What that
covers, and what it does not, is the installer's documentation's.
_Avoid_: daemon, sccache daemon, build server, compiler service

**Sweep**:
What keeps a language's stores under its size where the tool filling them does
not do it for itself — every store but sccache's. It takes out **units**,
whole and oldest first, until the units of the language's swept stores together are under
its size — **the units, not the stores**: an index or what no unit names is
nothing the sweep can take, so it is not counted against the size, and the
settings page shows it beside the size instead. **A unit is one package, never a file of one**, because a Go module or
a Maven artifact with a file missing is a broken store rather than a smaller
one. The **Descriptor** names it, as data: every entry at a depth, or the first
entry down named like a pattern, or the first directory down holding one. It
is a single file only where the file is the whole package, or where the store
is content-addressed and its tool checks every blob it reads, so that a blob
gone is a blob fetched again. A store naming no unit is never swept, and the
settings page says so. Rust's cargo half is swept, held to Rust's size apart
from sccache's own eviction, so a Rust machine holds up to twice it.
**As the server starts and hourly after, and only while nothing runs** — no
session and no Conversation Terminal, both of which reach the stores — at the
first moment nothing does, where one comes due while something is running.
**A machine that is never idle is never swept**, which was decided rather than
overlooked; the settings page says when each language was last swept.
**Never half a unit**: each is renamed aside into `.verkstead-swept`, at the top
of the Build Cache or of the directory beside the Worktrees, so the rename
stays on one filesystem, and only then deleted. A launch waits for the one
rename in hand, and the sweep stops between units once anything has started.
*Oldest* is the newest time anywhere in the unit: access times where the
store's filesystem keeps them — measured with a probe, not read off the mount
options — and modification times where it does not, which on a Mac and on most
Windows machines makes *least recently used* into *least recently written*.
**Clear** is the same machinery pressed by a human: every store of one
language emptied, sccache's included with the Compile Server stopped first,
and **refused while anything runs** rather than waited for, because whoever
pressed it is there to be told why nothing happened.
_Avoid_: prune, garbage collection, cleanup (the Cleanup is what trims archived Conversations), eviction policy

**Log Directory**:
The other directory of Verkstead's own outside the Data Directory: where the
desktop app writes the log file, because the stdout of an app launched from an
icon goes nowhere and a file has to have somewhere to be.
Where it is is the platform's and nothing says otherwise —
`~/.local/state/verkstead` on Linux (`$XDG_STATE_HOME` where that is set to an
absolute path), `~/Library/Logs/Verkstead` on macOS, `%LOCALAPPDATA%\Verkstead`
on Windows, the local rather than the roaming application data because a log
file follows nobody between machines. The three platforms disagree about what
such a directory even *is*, which is why it is named here for what it is **for**
rather than for what any one of them calls it. **The desktop app makes it**,
as the Build Cache makes its own where it uses it, and what it holds is the log
and the log before it: `verkstead.log`, rolled over to `verkstead.log.1` at a
few megabytes and kept no further back than that, so a machine that has been
running Verkstead for months is not handed a log nobody can open. **View Logs**
opens it, on the tray menu and on the **Desktop** section of the settings both,
one act reached two ways rather than two that agree — so a desktop that gives
Verkstead no icon loses the icon and nothing else. **A file started here opens
with a byte-order mark** — a fresh one and each roll both, and a run appending
to one that already has content adds none: Verkstead's own messages have
em-dashes in them, and the viewers Windows opens a `.log` in read a file with
no mark in the machine's code page, which is mojibake to the very person being
asked to report what it says. **The server keeps logging to stdout and the app
reads it**: nothing about a `verkstead serve`'s own logging changes, and what
goes in the file is those lines with the app's own beside them, interleaved as
they happened — the app saying it started a sidecar, the server saying it is
listening, the app saying the window is opening on it. `RUST_LOG` filters the
file exactly as it filters that stdout.
**A machine that names nowhere to put one is not refused**: it gets no file, the
app says so and logs to standard error instead, and the menu item says the same
rather than opening nothing — a Verkstead with nowhere for a log file has only
lost the log, where one with nowhere for a Data Directory has nothing to serve.
Not the Data Directory and not settable beside it: what `--data-dir` says has
nothing to do with where this is.
_Avoid_: state directory, logs dir, log file (that's what goes *in* it), cache

**Startup Registration**:
What says Verkstead comes up when the machine's desktop session does, and what
**Launch on Startup** on the **Desktop** section of the settings ticks and
unticks — the tray menu is **Open**, **View Logs** and **Quit**, and startup is
not among them. The platform's own, and the platform's alone: an XDG autostart
entry named for the app id on Linux
(`~/.config/autostart/net.tobico.Verkstead.desktop`), and the login item the
platform keeps on the other two — the Run key on Windows, and on macOS what the
tray app's hand-written launch agent is taken over into. **It is the state rather than a copy of it** — the box
is drawn from reading it, checking writes it and unchecking removes it, and
neither settings file has an entry for this or ever will: a human who turns it
off with their desktop's own settings has unchecked the box, and Verkstead
agrees with them rather than argues. **Every launch rewrites it while it is
there**, with the path of the app that is running and no verb in front of it —
the app is the one way into itself, where the tray app's binary had several and
the registration had to say which. **What that path is on Linux is `$APPIMAGE`**
where the runtime set one, and the running executable otherwise: an AppImage runs
out of a filesystem mounted for that run alone, so the executable inside it is a
path under `/tmp` that is nothing at all by the next login, and the variable is
the runtime saying where the file the human actually has is. So an app that was
moved — downloaded again elsewhere, an AppImage put somewhere else — heals its
own registration the next time it is started by hand; a machine that never asked
for one is left alone.
**And what a login start comes to is a Verkstead with no window on the screen**
while there is an icon in the tray to reach it by, and one with a window where
there is not: a window arriving over whatever the human is doing at every login
is what gets the box unticked, and an app with neither an icon nor a window is a
Verkstead nobody can reach. Which is a reading of the login rather than a
**Launch on Startup** that needs the tray. **Each platform says a login start
its own way**: Linux's entry and the Run key on Windows are command lines and
carry a flag, while a Mac's login item carries no arguments and is asked whether
it started the run.
**The tray app's launch agent is taken over once**, on a Mac that had it: that
app wrote `~/Library/LaunchAgents/net.tobico.Verkstead.plist` by hand and the
login item API knows nothing about it, so left alone it is a login starting a
binary that is gone while the box reads off. The first launch of a packed
Verkstead reads it — its presence, and the two keys `launchd` turns an agent off
by — registers through the API where it said on, registers nothing where it said
off, and removes it either way. Read at a launch rather than offered as a
control: it is a registration this app made another way, not a second setting.
**And so is the tray app's Run value, on a Windows machine that had it**: a value
under `HKCU\...\CurrentVersion\Run` named for the app id and holding that app's
binary with a verb after it. The same take-over, shorter by the keys a plist can
be turned off with — a registry value has none, so the value being there is the
whole of what it says, and the first packed launch registers through the API and
deletes it whatever it named.
**Which is why the value Verkstead registers is not named for the app id.**
Electron names the value it writes after the application's Windows identity,
which is that id — the very name the take-over reads — so it is told a name of
its own instead, and the two staying different is what keeps the take-over to a
single shot rather than a box that unregisters itself every other launch.
**And Windows is read in two halves, because neither can see what the other
does.** Whether Verkstead's value is under the Run key at all is read from the
registry, the login-item API accounting only for the values that name the
executable which is running — so an app that had moved would read as
unregistered and never heal. Whether Explorer has switched that value off is the
API's to say, being kept in a key of its own that the value knows nothing about:
a human who turns Verkstead off in Task Manager's **Startup apps** has unticked
the box, exactly as one who turns off a Linux entry with their desktop's own
settings has, and the rewrite at a launch leaves it alone rather than putting
back what they took away. **What the two halves cannot both answer is an app
that has moved *and* was switched off**: the list the second half reads is of
the values naming the executable that is running, so a value naming where the
app used to be carries no answer about its switch at all, and the box reads on.
The rewrite then heals the path and clears the switch with it. Left that way
knowingly — Explorer keeps on or off in the bytes of a value the registry read
here only says the presence of — because the choice is between a moved app that
never heals and one that heals too much, and a registration pointing at a
binary that is gone starts nothing at all.
**And a Mac can hold a registration that is there off.** The login item is
`SMAppService` from macOS 13, which reports a `status` beside it: a
`requires-approval` registration is in place, is not starting Verkstead, and is
not made to start it by registering again — so the box is greyed there, the third
of the three reasons it is greyed at all beside a run from a checkout and a
machine with nowhere to keep an entry. **Not a switch somebody flipped**: on
macOS 15 the registration is an *Application* row under *Open at Login* in System
Settings with no switch beside it, and the control on that row is the minus
button, so what the greyed box names is where to remove the row rather than
somewhere to turn it back on.
_Avoid_: autostart setting, startup preference, run at login option

**Desktop Settings**:
What the desktop app keeps about the machine it is running on, and the
**Desktop** section at the top of the settings page that draws them: **When the
window is closed** — keep running in the tray, ask before quitting, or quit,
keeping running being the default — **Show tray icon**, and **notifications**,
on by default so that a fresh install is told about a Set with nothing pressed;
and a fourth key the page draws no control for, `installOffer`, which the
**Install Offer**'s **Don't ask again** turns off. A JSON file of
Electron's own under its user data, beside the one the window's place is
remembered in, rather than anything the server was ever told (ADR-0020):
whether this machine's Verkstead keeps running when its window is closed is a
fact about the desk in front of the human, and the same account read from a
laptop and from a desktop wants two different answers. **So none of it is on
the wire and none of it is in `config.yaml`** — the split the viewer's own
per-device push switch already made, and the reason there is no server setting
standing behind any of it.
**The page reaches the app over a preload bridge and over nothing else**:
`window.verkstead`, which the app puts on its own window, exposing the platform,
the settings read and written, the log file opened, and the **Startup
Registration** read and written — and carrying, in the other direction and from
every page rather than from this section, what the page says its heads are drawn
in (**Window Decorations**). **A page with no bridge is a page with no
Desktop section**: the same document served to a browser on this machine, or to
a phone over the tailnet, carries no preload, and that absence reads as *this is
not the app* rather than as something that failed — which is the whole mechanism
by which a phone never sees the section, and why nothing had to be added to the
wire to keep it away from one.
**A set is enacted in the run it is made in** rather than kept for the next
launch: turning the tray off takes the icon away that moment, greys the
keep-running position with a note saying why, and the choice falls to Quit while
there is no icon to come back from — an app with no icon that has hidden its
only window is a Verkstead nobody can reach. **And the app is what validates
one**: a value that is not one of the three positions, or not a boolean, changes
nothing and answers with the settings as they stand, so the control it came from
goes back where it was.
**The third is not drawn in the section at all: it is the switch on the
Settings head**, which inside the app means the app's own `notifications`
(ADR-0020, *Amended: notifications are the app's own*). Electron has no push
service, so the app shows each notice its sidecar streams to it as the
platform's own notification, and the head's switch is read and written over the
bridge with no browser permission and no push subscription anywhere in it —
off withholds the next notice that moment, on shows the one after, and the
stream is held either way. The line under it speaks only where this desktop
cannot show a notification at all; a refusal in the OS's own settings is the
OS's to lift. The same switch in a browser on this machine, or on a phone, is
the Web Push switch it always was.
**Two things stand on that section without being settings of it.** **Launch on
Startup** is the **Startup Registration** itself, read from the platform through
the bridge and written to it, never copied into the file; and **View Logs** is
the tray item's own act reached the other way, drawn whatever the tray setting
says and on every platform: a switch somebody can turn off cannot be the only
way to a log file, and the desktop most likely to have it turned off is the one
the tray misbehaved on, which is the machine whose log is worth reading.
**A Mac draws no close radio**, closing a window there leaving the application
running in the Dock, and **Show tray icon** reads as the menu bar, that being
where the icon goes.
**And a Mac's menu bar is where the settings are reached from by key**: the
strip at the top of the screen carries Verkstead's own menus there — **Settings…**
on ⌘, in the application menu, opening the settings page itself; **File**, with
**New Conversation** and **Close Window**; **Go**, with Back, Forward,
Conversations and the open Conversation's panes on ⌘1–⌘5, greyed where the page
names nothing for them; and **Help** — in Title Case, the platform's own, and
each item that goes somewhere routing the page in place (ADR-0020, *Amended: the
Mac menu bar*). Windows and Linux keep their bar hidden, its keys kept.
_Avoid_: preferences, app config, device settings, desktop configuration, the
settings page (that is the whole page, and this is one section of it)

**Install Offer**:
The dialog a packed desktop app puts up when it is run from outside an
Applications folder — Electron's own reading on a Mac, `$APPIMAGE` not under
`~/Applications` on Linux — before its sidecar is started: *Install Verkstead?*,
**Install** and **Skip**, and **Don't ask again**, which is a fourth key of the
**Desktop Settings** (ADR-0020, *Amended: a download offers to install
itself*). Install moves the app — into `/Applications` through Electron's own
call on a Mac; to `~/Applications/Verkstead-x86_64.AppImage` on Linux, with a
desktop entry and the icon set written beside the autostart entry's neighbours —
and relaunches it from there, so the **Startup Registration** and the Update
both point at a file that stays. A newer Verkstead already installed is offered
to open instead; an older one is replaced. Never on a checkout run, never on a
hidden start, and never on Windows, whose download is the installer. The
**Desktop** section of the settings carries the same Install as a row while the
app runs from outside Applications, which is the way back once the box is
ticked; and `--install` on the app's command line is that Install with nobody
asked, which is how the release legs install the way a downloader does.
_Avoid_: first-run wizard, setup, move to Applications (the dialog says install)

**Window Decorations**:
The window the desktop app draws has no title bar, and what stands where one
would have been is the platform's own controls: the traffic lights in a band of
their own above the sidebar's logo on a Mac — the list's head dropping one band
below them, a **Collapsed** sidebar being too narrow to pad its logo past them —
and the controls overlay at the top-right corner on Windows and Linux
(ADR-0020). Controls drawn by the page were rejected — the
platform's keep Windows' snap layouts and a Mac's traffic lights as that
platform draws them, and neither is worth redrawing by hand. `titleBarStyle:
"hidden"` is the whole of what asks for it, and there is no platform branch
behind it: a Mac reads that option as the two platforms with an overlay do, and
what it does with the two colours beside it is nothing — where its lights go it is
told instead, over the same bridge and out of the same push.
**What the overlay holds is Chromium's answer rather than the desktop's.** On a
Wayland desktop it is one button wide — a close and nothing else — where the same
app over Xwayland draws the usual three: measured on a COSMIC session whose
toplevel advertised all four window capabilities, and moved by neither the
compositor's own toolkit settings nor a decoration layout written into the app's
config. So the pair that is missing follows the platform Chromium picked rather
than a desktop refusing anything, and what answers it is the app's own chrome
rather than a control the page draws — which stays rejected. **Windows draws
all three, and offers its snap layouts off the middle one**: hit-testing the
band a point at a time there answers `MAXBUTTON` under the maximise button,
which is what that platform asks a window before it offers them — measured on
a real one rather than taken on trust from having kept the platform's
controls. A double-click on any
pane head maximises the window and a second one restores it; and **Minimize** is
on the hidden menu bar under **Window**, on the platform's own
`CommandOrControl+M`, because that desktop binds no minimise of its own out of the
box and putting the window away is the one gesture the overlay leaves wanting.
**The strip is the app's to paint and the page's to say what in**: the paper a
head is drawn on, the ink its marks are in, how tall the head's band stands and
how far down the window the middle of its first row sits, pushed over the preload
bridge on load and again at every flip of the machine's colour scheme, and the
overlay recoloured in the run it is pushed in rather than at the next launch.
**And on a Mac that push moves the traffic lights** rather than painting anything:
there is no overlay to recolour there, so the app centres the buttons on the row
the page said it drew — the platform's own inset from the left edge kept, the row
being the only part of it a head can have an opinion about. Which is why the row
travels beside the band: the band is the whole strip the controls are drawn over,
while the row is the line inside it that a head's title and its buttons stand in,
and lights centred on the band would be centred on nothing the page draws. **Two fixed colours in the app were rejected** — there is a
light scheme and a dark one, a head is drawn on the paper of whichever the
machine is in, and an overlay that did not follow would be a strip of the wrong
colour welded to the corner of the window. The height travels for a neighbouring
reason: a band is written in rem, what a rem is is the browser's own answer, and
a human who has told theirs to draw text larger has a taller head than any
constant compiled into the app could know about.
**Every pane header is the region the window is dragged by**, everything
pressable inside it excepted — said once over the header's descendants rather
than marked control by control, so the next control put in a head is not the one
nobody marked. They are one component, so the sidebar's wordmark, the timeline's
name, the details pane, the settings, the composer and the Set sheet all move
the window without any of them having been told about it. Inside the app the
text in a header gives up taking a selection, which is the price rather than an
oversight: a bar the pointer sweeps a selection across cannot also be the bar
the window moves by. Inside the app **and nowhere else** — the region itself is
a property no browser acts on, while giving up the selection is an ordinary one
every browser honours, so that half is worn where the bridge is.
**And keeping clear of the controls is the frame's rather than any pane's**,
which header stands at an edge of the *window* being a fact about the layout:
the page reads what the controls left it — `getTitlebarAreaRect()`, which
answers with the strip across the top that is still the page's, so what they
took is the slivers either side of it — hands both insets to the frame, and the
header at each edge is padded by that much. One sum and no platform in it, a
Mac's traffic lights coming out as a left inset and the other two platforms'
controls as a right one. **Read again on both of the events that move it**,
the overlay's own and the window's resize: the sum is the window's width less
the strip the page was left, and Windows delivers those two a moment apart —
so a reading taken on either event alone pairs a rectangle that has moved with
a window that has not, and pads the head by the difference or by nothing at
all. The pane beside a **Collapsed** sidebar's strip is padded by whatever of a
left inset reaches past the strip, a Mac's third light ending just beyond it.
**A page with no header gets a bare drag bar** of the same band: the onboarding
wizard, the no-such-page, and the moment before the verdict about this machine
lands. A window that cannot be moved for the length of any of them is the same
hole three times over, which is why it is one bar in three places rather than
three bars.
**And none of it reaches a browser.** A drag region is Chromium's own property
and only a window with no title bar reads one; every inset is nought where there
is no overlay to ask, so nothing is padded and nothing is moved; the bare bar
and the header's giving up of the selection are drawn on the bridge being there,
the way the **Desktop** section of the settings is; and the colours cross that
same bridge, which a browser on this machine and a phone on the tailnet do not
have. The same document, drawn the same way, telling nobody — and a standalone
share, which is the one of these a stranger is handed, reads exactly as it did.
_Avoid_: title bar, window chrome, custom controls, header bar, frameless

**Workbench Key**:
The one long-lived secret that says a request is the human's browser rather
than something a session started. A session's network is the host's own, so the
loopback address an agent asks on is the address the workbench answers on and
the socket cannot tell the two apart; what can is a secret kept in the **Data
Directory**, which is not bound into a Sandbox. `workbench.key` beside the
settings files rather than inside one — a file of its own, at mode `0600`, made
at the first start and read back at every one after it — because clearing the
GitHub token writes `secrets.yaml` empty and would take a key kept there with
it.
**What it gates is every page of the workbench and the viewer's own `/api/ui/`
namespace**: without a cookie carrying the current key, a 401. **And it never
leaves the device it was issued on** — a **Relay** is admitted at the far end
by this device's certificate rather than by anybody's key, the `Cookie` header
is not passed on, and the prefixes this device keeps to itself, the one that
would hand it over among them, are refused at the **Member Gate**. **The link is
the address with `?key=…` on it**, and opening one is the whole of logging in:
the server sets the cookie and redirects to the same path without the
parameter, so the secret is out of the URL bar, the history entry and any
referrer before the page is drawn. A wrong key is worth exactly what none is.
**What stays open is what is nobody's work to read**: `/api/v1/health`, the
Conversation-scoped session API a session is already scoped to, and the service
worker, web manifest and icons a phone installs the viewer from — a manifest is
fetched without credentials and a service worker behind a gate is a push
notification that never arrives, and there is nothing about anybody's work in
an icon. The **Share Viewer** needs no exemption, being a file at GitHub that
reads nothing of this server.
**Where it is handed out is the install's own first-visit path**: the daemon's
startup line carries `workbench=`, and the desktop app opens its own window on
the link, built afresh at each opening so a window that forgot the cookie is let
in again.
**And the line carries the key only on the install that hands it over that
way, which is the flag's word.** `verkstead serve --desktop` is the server the
desktop app starts beside itself (ADR-0020), and the flag is the whole of what
it knows about who started it: the app reads the key out of the **Data
Directory** before there is a server to ask one of and opens its own window on
the link, so the line names the address alone and the log file the app's own
**View Logs** opens carries no login — a key written there is a login for
anybody reading over their shoulder. The daemon's line hands it over instead: a
machine started from a unit file has nobody at it to have opened a window, and
what somebody reading the journal pastes is the whole link. Two installs,
therefore, and two answers. Nothing about the key itself changes under the flag —
`workbench.key` in the Data Directory at the mode it always had, which is the one
place the app reads it from and where a human who started that sidecar by hand
reads it too. A `serve` with no flag on it is the daemon's line whatever else is
true of the machine: the flag is said rather than guessed, because a display is
not who started this.
**And the sidecar with no display says the link after all**: the app that flag
speaks for could not have started — nothing draws a window where there is
nowhere to put one — so a `--desktop` run over SSH or in a container is a caller
that handed the link to nobody, and the address alone would leave it serving a
workbench whose only way in is a file nobody has been told to read. The daemon's line exactly where the
sidecar has become the daemon, and the case it fires in is the one case where
the app is not there to have a log file for the secret to sit in.
A session cannot read the file whatever is in it, the log living in the human's
own local application data and a session running as a local account of
Verkstead's own.
**Reset key**, at the foot of **Remote Access**, re-issues it: everything
holding the old one meets a 401 on its next request, and the browser that
pressed stays in — a reset made from the phone is a reset made from the only
device that could reach the server at all. **The desktop app's own window lets
itself back in**: a 401 on its frame's own navigation is the file read again and
the link loaded again, once per navigation, so a reset made from the phone costs
that window a reload rather than a restart. One secret with a press behind it,
rather than a key per device or a key that expires.
_Avoid_: password, login, token, API key, session

**Remote Access**:
The settings section that puts this workbench in front of a phone: what this
machine's Tailscale is doing, the checkbox that puts the tailnet name in front
of the port Verkstead is listening on, and the **Workbench Key** handed over as
something a camera can read. A card and a pane like every other section, and
the answer to what used to be a `tailscale serve --bg 8422` somebody ran in a
terminal. **The pane is the controls and nothing around them**: the box with the
one line that is its own, the code, the link with its copy beside it, and
**Reset key** with the one line that is its own. Which of the four states the
machine is in is the card's line, and nothing else is; the pane says what the
machine said only where somebody has something to do about it.
**Everything on it is read off the machine rather than configured**: two
commands at the moment the pane opens, so a tailnet joined in a terminal and a
serve set up by hand read here exactly as ones set up from this page would, and
nothing of this section is in either settings file. Four answers, because each
wants something different done about it — no `tailscale` at all is an install
and the pane points at one; a binary with no daemon answering is a `tailscale
up`, said in the words the command printed; up is the node's name and whether
the workbench is served; and a shape this build cannot read says so rather than
being read as the nearest state with room for it, because *cannot tell* under a
box offering to turn *off* on is the one thing this section must never say —
that state draws what Tailscale said and no box at all.
**The serve checkbox is that reading rather than a wish**: a press answers with
the machine read again, and the box settles wherever the machine ended up.
**And it will not lock the page out.** A browser reading this pane over the
served address is here because the serve is on, so unticking it from there would
take away the connection carrying the press. The client settles which page it is
by comparing its own hostname with the served address's — the server sees the
tailnet and the loopback arrive on one port and could not tell them apart — and
where they match the box is disabled with a tooltip saying why. From the machine
itself, or from the desktop app, it unticks as ever.
**The operator grant is its third answer.** Tailscale refuses a serve from a
process that is neither root nor the tailnet's operator and the server has no
privilege to raise, so a refused press hands back `sudo tailscale set
--operator=<user>` for this machine's own user and the next press is the
re-try. The desktop app has somebody at the machine to ask and a daemon has
not, so where the app started the server that press goes through the platform's
own password dialog first — on the word of the `--desktop` the sidecar is
started with, which is the only thing the server is told about who is at the
machine. **And only where there is
somewhere to draw one**: a run over SSH or in a container is the app with no
display, and a dialog nobody can see is a press waiting on a dismissal that
cannot arrive, so there the line is shown as a daemon's is. A `serve` with no
flag on it never asks, whatever the machine has on it — the flag is said rather
than guessed, a display being no answer to who started this. The NixOS module
makes the grant itself, so nobody on a host is shown a command they are also the
one to run.
**And the address by itself lets nobody in**, which is why the pane draws the
login link rather than the address: a QR code, drawn in the browser from an
encoder the viewer ships because a workbench standing behind a secret has no
business handing it to a third party to render, with the link to copy beside it.
**And the key those links carry stands under them**, on every state of the pane
rather than under the code: the key gates a machine that has never heard of a
tailnet exactly as it gates one serving on it, so **Reset key** is not a press
the serve checkbox can take away — turning remote access off is one of the
moments somebody wants a link back.
**The banner is how somebody finds it**: one line above the Timeline while the
first grilling is writing its first Question Set — the first moment there is
nothing to do at the desk — pointing here and dismissed with *Got it*. The
dismissal is the server's, read back on every load, because a banner drawn at a
desk and pointing at a phone would otherwise meet the human again on the very
device it sent them to.
_Avoid_: remote settings, tailnet settings, VPN, tunnel, exposing the workbench
(it is served to a tailnet, never to the internet)

**Device**:
One Verkstead install, as another one sees it. What it *is* is a **Device Id**
and a self-signed certificate, both invented at its first start and kept in the
**Data Directory** beside `workbench.key` — `device.id` and `device.pem`, files
of their own at mode `0600`, read back at every start after, and an empty one
counting as one that is not there. **One that is there and cannot be read stops
the start instead**, as one that will not parse does: writing a fresh identity
over the one a cluster has pinned is the single act here that cannot be taken
back, and a file left out of this account's reach by one start under `sudo` is
not a file that is missing. Nothing is configured and nothing is typed.
**The certificate is what a link is made of** rather than a detail of how a
connection is encrypted: a link between two devices is the two fingerprints
each side holds, with no bearer token and nothing stored beside the
certificates. It is good for **ninety days**, said in Verkstead's own code
rather than inherited from a crate's default, because an expired certificate is
refused at the handshake and a validity nobody chose is the day every link goes
down together.
**And it is made again before it runs out**, at the first start with fewer than
**thirty** of those days left — which is what a **Changeover** is the middle
of. Nothing is on a timer: a start is when these files are read at all, which
leaves two months of ordinary starts to make the certificate again in and a
month of them after in which to notice that one did. A process left running
past its own ninety days is the trade that buys, and a restart is its whole
remedy.
**Its fingerprint is spelled to be compared by eye**: the SHA-256 of the
certificate's own bytes as upper-case hex in colon-separated pairs, which is
what every other tool prints of the same certificate. That is what it is for —
two people, one reading off a phone and one off a screen, checking that the
device being linked is the device being offered.
**What it is shown under is its hostname**, with an icon for its OS and the
addresses it can be reached on beside it — the **Device Reading**, which is read
off the machine as it is answered rather than kept anywhere.
**The startup line names it**: `device=` and `fingerprint=` beside the listen
address and the **Data Directory**, which is where an operator reads either of
them off a machine.
_Avoid_: node, host, machine (a device is an install, and two of them can be on
one machine), peer (which is what a device is to another device)

**Device Id**:
What every record and URL names a **Device** by: sixteen random bytes as
lower-case hex, invented at the first start and never changing. Short enough to
sit in a URL segment, and spelled in an alphabet no URL and no host name has to
escape — the certificate is made out to it, in the subject's common name and as
its one subject alternative name.
**The tailnet node name and the hostname were both rejected as ids.** The first
is gone the moment the machine leaves the tailnet; the second collides, a
Windows machine and its WSL answering to one. Which is why the id is invented
rather than read off the machine: what a device is *called* can change and can
be shared, and what a device is *named by* can do neither.
_Avoid_: name (which is the hostname a device is shown under), uuid, serial

**Device Reading**:
What a **Device** says about the machine it is on, as against what it *is*:
its **name**, its **OS** and its **addresses**. None of the three is
configured, none is typed, and none is written down — they are read at the
moment the identity endpoint answers, because a laptop moves between the LAN
and the tailnet and DHCP moves everybody.
**The name is the hostname**, the same reading the install run's status line
names a machine by, and a machine that will not say what it is called reads
*this machine*.
**The OS is the platform's own word** — *Linux*, *macOS*, *Windows* — except
under WSL, which reads ***Linux (WSL)*** and is detected from the kernel
release. That case is the reason the reading exists at all: a Windows machine
and the WSL on it share a hostname, so the OS is the only thing that tells the
two rows apart. **And it is the only word with a mark of its own**: the mark
beside a device's name is the platform's elsewhere, and a WSL's is Tux with a
small Windows glyph in the corner, so the two rows differ to the eye as well as
to a reader. Which mark a word is drawn with is a separate question from which
platform it *is* — an **Annex** is a Linux to place work on and neither mark to
look at.
**The addresses are every one a peer could try, in the order to try them**: the
tailnet name and its addresses first where Tailscale is up, then the LAN
addresses, with the loopback and the link-local left out and the tailnet
address not named twice for being on an interface as well. **The tailnet half
stands for five seconds** — reading it is a command run on this machine and the
endpoint that wants it is the one nobody has to be anybody to read, so without
that a stranger's request is a process, as fast as they care to ask; the LAN
half is read every time, being a syscall. A machine with no
Tailscale, or one whose daemon is not up — or whose daemon does not answer
within five seconds — answers with its LAN addresses rather
than failing — and a device on neither a tailnet nor a network still answers,
having an id and a fingerprint, which is what somebody typing an address by
hand is looking at. The address typed at link time is only the first one ever
known: this list is what keeps a device that moved reachable.
**And the release it runs**, *0.2.2* — the one part read off the binary
answering rather than off the machine, and the version the Update Notice
compares against ([ADR-0027](docs/adr/0027-cluster-updates.md), *Seeing
versions*). A member's row takes whatever its last answer said, none included:
a Verkstead from before the release was said answers none, and its row draws no
version, which is itself the sign that it wants updating.
_Avoid_: device info, device metadata, machine details, the device's profile

**Devices**:
Every **Device** this workbench is one of, as a settings section of its own: a
card in the middle pane and a pane whose body is a strip of tabs, one apiece.
This device's tab first, then the devices linked to it by name, each labelled
with the hostname and the mark for its OS — the mark being what tells a Windows
machine from the WSL on it — and under the strip the whole reading of the one
showing: that mark again, the name, the release it runs — in a colour of its
own where that differs from this device's, and tagged *update available* where
a newer one exists — and the addresses under them, with *this device* beside the
name on this machine's own tab, where every member's carries an **Unlink**; and
**Update** on any tab whose install can update itself
([ADR-0027](docs/adr/0027-cluster-updates.md)).
**What this device was installed as is read off its own executable at
startup** — the AppImage's mount, a Mac bundle, the Windows install directory,
the nix store, a checkout's `target/`, or anything else — and the desktop app's
three artifacts are the kinds that update themselves. On this device's own tab
the other three draw a line saying how to update it by hand instead, with nothing
to press: nothing is ever attempted on them.
**A settings section of its own**
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)): a
`devices` word in the settings' openings, a card third in the middle pane, and
a route that deep-links a tab the way a Profile's does. The list grew inside
the **Remote Access** pane, linking being how this machine is reached as much
as the serve and the key are; what unmade that is the list itself — it took on
the **Discovered** rows, the pending joins and a per-device Update, and each
device's whole configuration is coming to the tabs — which is more than a
section of somebody else's pane carries.
**One shape always.** The strip is drawn where nothing is linked at all — one
tab and the ghost **+** — because linking is reached from here on a device that
has never linked, and a flat list that grew tabs at the second device would be
two shapes for one thing. An **Annex** draws a tab like any member, wearing the
mark saying whose it is and offering no Unlink
([ADR-0024](docs/adr/0024-the-annex.md)), and a member the last dial could not
reach keeps its tab, dimmed and reading
*unreachable*: a machine with its lid shut is still one of this cluster, and the
Unlink is most of what the press is for.
**A pending join is a tab of its own** holding the waiting card, with this
device's own fingerprint on it to compare by eye with the modal on the other
machine. That comparison is made while walking over there, so a row the **+**
card took away with it would have gone at exactly the moment it was wanted.
Nothing has been agreed while such a tab stands, so it is no member and counts
for nothing on the card.
**And linking is behind the ghost + at the end of the strip**, which is not a
device and so is not a tab somebody can be on. A press opens the app's one
**Modal**, holding both halves of it — the **Discovered** list with an **Add**
on each row, and the box for an address a browse cannot reach — and nothing
draws either of them anywhere else. The browse goes up and down with the card:
nothing is asked of the server while nobody is looking.
**The reading itself is read off the machine rather than out of the settings**,
as the **Remote Access** readings do and for their reason: nothing of a device's
identity is configured, so what it draws is the **Device Reading** answered
fresh — the same answer a stranger reads off the **Peer Listener**, told to the
browser instead, that listener presenting a certificate no browser has a reason
to trust.
**It is drawn whatever Tailscale is doing.** A machine that has never heard of
a tailnet has an identity all the same, and a section that vanished on one would
be a cluster feature that appeared to need Tailscale.
**And the card says how many devices are linked** — *other* devices, this one
being the tab the strip already holds, and nought said as a sentence rather than
as a silence — with *update available* after it where any device of the cluster
is behind the latest stable release, that being the one thing here somebody
would want told without opening the pane, and *this device's* own warnings after
that — *Smart App Control enforcing*, *No sccache*, *1 bind unseen* — which the
Sandbox card said while there was one, a warning only an open tab shows being a
warning nobody opens a tab to find. This device's alone: a member's are on that
member's tab, a card that said them being a middle pane that asked every device
of the cluster each time it was drawn. **Counted off the members the reading
holds** rather than answered beside them: there is one membership, and a number
that could disagree with the strip would be two answers about it.
**And a tab holds that device's whole configuration under the reading**
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)):
whether its Smart App Control is enforcing and whether its server can see an
sccache, its **Sandbox Configuration** binds, its **Memory Ceiling** and its
at-once numbers, each drawn only where that device has one — a Linux box no
app-control line, a Mac and a Windows box no ceiling. Everything in it is a fact
about one machine, which is why there is no section anywhere else saying any of
it. **Read and written from any device of the cluster**: a member's tab asks
that member's own settings endpoint over the **Relay**, so a path added or a
figure typed on a phone lands in that machine's `config.yaml` at once. A member
the last dial could not reach is asked nothing — its tab draws the identity the
membership last held and the line saying the device cannot be reached, and
offers nothing to edit — and a member that refused the hop says so where the
refusal arrived rather than being asked again.
_Avoid_: linked devices pane, cluster list, machines, the device list (it is
**Devices**, as **Repos** is)

**Changeover**:
What a **Device** is in the middle of between making its certificate again and
every member holding the new one. Two certificates side by side in the **Data
Directory**: `device.pem`, which is what the **Peer Listener** presents, and
`device.next.pem`, which is what is coming.
**The outgoing one goes on being presented** until every member has
acknowledged the new fingerprint, so a changeover never costs a call — what a
member holds is what it is answered with.
**Every member is told over the link this device already holds**, presenting the
outgoing certificate, because that is the only one any of them holds and so the
only one that gets through a **Member Gate**. A member records the new
fingerprint against the same **Device Id** and answers, and that answer is the
acknowledgement — one member fewer to wait on. Nobody over there confirms
anything: the call arrives down a link that device verified, and the id it
arrives under is one its human allowed once already.
**And a member holds both certificates while one is in flight.** The incoming
fingerprint is what its row is keyed on from then, and the outgoing one is kept
beside it and goes on being accepted — a member that let go the moment it
acknowledged would be refusing the device it had just acknowledged, for as long
as the last machine in the cluster stayed switched off. It lets go of the old one
when it meets the new, that being the only unambiguous sign the far end has
stopped presenting it.
**The last acknowledgement completes it**: the new certificate is written over
the old and the file it was waiting in goes — by the same path a re-issue with
nobody to tell takes at the start that began it. What a running process presents
does not change then; the next start reads the file, and every member has both by
then.
**A member that was unreachable is owed the telling**, on the one record a join
and an unlink are owed on, and is told by the next call that gets through to it —
which is also when the changeover it was holding up finishes. One that never
answers leaves it in flight rather than failing anything, and is a member the
human unlinks; that press is what lets the changeover finish.
**And a device that arrives in the middle of one is told at once**, however it
arrived — an Allow pressed here, a **Member** naming a newcomer, or a whole
roster handed over by an **Exchange**. A row written while a changeover is in
flight has acknowledged nothing and is one more holdout by the fact of being
written, and nothing at the other end of the call that wrote it knows there is a
changeover to hear about. Untold, it is not a link that breaks but a changeover
that cannot end: the device holding it up is answering perfectly well, and the
certificate still going out is the one with at most the renewal window left on
it.
**Both fingerprints are printable while one is in flight**, on a startup line
of its own, because that is the only way anybody tells which of the two a peer
met.
**With no member there is nobody to announce to**, and then it completes at the
start that began it, and the line says it had nobody to tell. Which is every
re-issue on a Verkstead that has never been linked to anything.
**A device keeps its id through one.** It is the certificate that is renewed —
the **Device Id** was invented once and lasts as long as the **Data Directory**
does.
_Avoid_: rotation, rollover, key rotation, cert refresh

**Peer Listener**:
The second listener, and the one another **Device** dials: TLS on every
interface, port 8423 by default — `--peer-listen`, `VERKSTEAD_PEER_LISTEN` —
presenting this device's own certificate and naming its address on the startup
line beside the workbench's. What a device is reached *on*, where the **Device
Id** and the certificate are what it is.
**A listener of its own rather than a share of the workbench's.** The workbench
stays as it was — loopback, `tailscale serve` in front of it, plain HTTP to the
browser, the **Workbench Key** over it — and two things ruled out putting this
on it: the served address carries Tailscale's certificate rather than this
device's, so a link pinned on a fingerprint could never go through it, and the
workbench port speaks plain HTTP to the browser and to the serve alike. A
listener that sniffed the first byte of every connection for a TLS handshake was
considered and rejected as a trick where a port would do. The
Conversation-scoped session API is on neither: it answers the loopback and the
named pipe, which is all a session ever dials.
**A client certificate is asked for and not insisted on.** The request goes out
once per connection, before any path is known, so the handshake cannot be what
decides which endpoints a caller reaches: whatever arrives is taken — or
nothing — and the routes are what act on it. A verifier that refused every
non-member outright was the first shape of this and is the shape a join could
never have got through, the device posting one being a stranger by definition.
What the handshake does insist on is that the certificate is a certificate — the
caller holds the key that signed it, and it is inside its own validity. That
second check is what the renewal rests on: nothing in a cluster checks a chain
and a membership is a set of fingerprints that would go on matching one for
ever, so the handshake is the only place an expiry is a fact rather than a date
in a file. What the certificate *means* is a per-route question.
**The identity endpoint is the one route nobody has to be anybody to read**, at
`/api/peer/v1/identity`: the **Device Id** and the fingerprint of the
certificate the handshake just presented, so that a caller can check the device
naming itself is the device that presented and a human can compare the
fingerprint by eye — and the **Device Reading** beside them, which is what says
which machine that is and where else it could have been dialled. It asks for no certificate at all, which is what makes
linking possible — the human types an address, and what comes back is the device
they are about to link to, before anything has been agreed between the two
machines.
**And behind the gate is the viewer's whole namespace**, which is how a
**Member** reaches this device's workbench: the same `/api/ui/` router the
browser asks, mounted a second time over the one state, with the **Member
Gate** in front of it instead of the **Workbench Key**'s — see **Relay**, which
is the other end of it, and where the four prefixes this device keeps to itself
are. Nothing else of the workbench is here: the health check is nobody's
Conversation, and a page of the workbench is something a browser asks the
device it opened.
**Two Verksteads on one machine want a port each**, as they want a `--listen`
each: an address somebody else is already on refuses the start rather than
letting a server come up answering half of what it promised.
**On NixOS it is an option and a firewall rule**: `peerListen` beside `listen`
in the module, and `openFirewall` on by default, which opens the port that
option named and nothing else. A NixOS host firewalls by default, so a module
that left it shut would ship a listener nothing could reach — which is a linking
that cannot happen, with nothing on either machine saying why. A host that says
its open ports somewhere of its own turns the option off.
_Avoid_: peer port (which is only the number), mutual TLS listener, cluster
port, the second socket

**Advertising**:
What a **Device** says about itself on the LAN, so that a Verkstead on the next
desk finds it without anybody typing an address: the service
`_verkstead._tcp.local`, with a TXT record of the **Device Id**, the name and
the OS word out of the **Device Reading**, and the port the **Peer Listener**
answers on.
**In the server's own process**, advertised and browsed with `mdns-sd`: there is
no avahi to install on Linux and no Bonjour to find on Windows, which is one
behaviour on three platforms rather than three ways of shelling out to somebody
else's daemon.
**The instance is named by the Device Id** rather than by the hostname, because
two Verksteads on one machine are two devices and a hostname cannot tell them
apart — which is the same reason the id was invented rather than read off the
machine. It is what the address records are hung off as well, that being the one
string on a machine that is certainly a legal label and certainly not somebody
else's.
**Against the port the listener landed on** rather than the one the
configuration asked for: a `:0` is a port the operating system chose, and an
advertisement naming any other number is one nothing can be dialled at.
**And it can be turned off** — `--no-advertising`, `VERKSTEAD_NO_ADVERTISING`,
and `advertising` beside `peerListen` in the NixOS module. What goes out is a
hostname, an operating system and a **Device Id**, on a LAN that may not be the
human's alone, and anything saying that much about a machine to whoever is on
the wire has to be able to be told not to. On by default for the reason
`openFirewall` is: a discovery nothing can hear is a feature that silently does
not work, with nothing on either machine saying why — and the rule that opens
the peer port opens UDP 5353 beside it, whether or not this host advertises,
because the answers to its own browsing arrive there too.
**And it is withdrawn on the way out**, which is the one ordered stop this
server has: a signal it is asked to stop on sends the goodbye that takes the row
off every other machine's list at once, and then the process ends as it always
did — nothing else is drained and nothing else waits. A *killed* server
withdraws nothing and its row runs out on its own TTL instead, the same thing
that covers a machine whose lid shut, so the withdrawal is what makes a restart
tidy rather than what makes a stale row impossible.
_Avoid_: broadcasting, publishing, mDNS registration (it is **Advertising**),
Bonjour, zeroconf

**Discovered**:
The list of every **Device** this one has found and is not in a cluster with,
under the rows of the **Devices** section. One row each: the OS icon, the name it
gave, the addresses it was found at, where it was found — *LAN*, *Tailscale*, or
both words — and an **Add** that runs a **Join** with nothing typed.
**Two halves, merged by Device Id.** The LAN half is the reading half of
**Advertising**, browsing the same `_verkstead._tcp.local` in the same process;
the tailnet half is the **Peer Probe**. Keyed by the **Device Id** because two
Verksteads on one machine answer to one hostname at one address, and the id is
the only thing about either that is nobody else's — so a machine on one network
and one tailnet is one row saying both, its LAN address first, that being the
shorter road.
**A reading of its own rather than a field of the Devices one**, and that is what
it is for: a browse hears something every few seconds and a probe costs a handful
of dials, and a list arriving on the same answer as the membership would be the
rows the pane had already drawn replaced each time the LAN said anything. What
moves it is a **Nudge** of its own kind, so the membership is not re-read for a
device turning up.
**Three kinds of device are left out**: a **Member**, which is in the cluster
already and would be a press with nothing behind it; this device, which hears its
own advertisement; and one this device holds a **Join** for, whose **pending
row** is already the answer to the press somebody made — a row that was refused
or ran out included, until it is dismissed. All three are left out of the merged
list, so a device found both ways is left out once.
**The browse is held while somebody is looking.** It starts when this list is
first read and is dropped once nothing has read it for five minutes: a phone that
closes a tab says nothing, so the reading being read is the whole of what governs
it — and an open pane reads it again every minute, which is the one thing in this
viewer on an interval and is there to say *somebody is still looking* rather than
to fetch anything. Without it a browse that heard nothing new would announce
nothing, prompt no read, and be dropped under a pane somebody was sitting in
front of. Which is why the first read of it is empty or short — a browse is cold
when it starts — and why the LAN rows arrive over the seconds after a pane is
drawn, each announced. The tailnet rows are in the first answer instead, a probe
being made as the list is read.
**A device that stopped advertising leaves it**, at once on the goodbye an ordered
stop sends and at the end of its TTL where there was none, which is a machine
whose lid shut; both arrive as one event. One that stopped answering a probe
leaves it on the next read.
**And the Add on a row is a Join with nothing typed.** The press names the device
by its **Device Id** rather than by an address, a discovery having found a list of
them: the server dials every address the row holds, in the order it found them —
the LAN's first, that being the shorter road — and posts the join at the first
that answers, exactly as a dial to a **Member** works down that member's
addresses. What it leaves is what the typed box leaves, and the row goes with the
press: a device a Join is pending for is one this list leaves out, so a press
moves a row from this list to the rows above rather than leaving two rows about
one device.
**A row can be stale by the time it is pressed**, the device having gone off the
LAN or left the tailnet since it was drawn. That press is refused in the words a
dial that reached nobody uses, naming the device rather than failing bare — and
the row is forgotten, so the list the refusal is drawn beside is one without it.
**Only a press that reached nobody forgets one.** A far end that answered and
said no — one already holding as many join requests as it will, say — is a
machine exactly where the row said it was, so its row stands: forgetting it is not
cheaply undone, a browse announcing a resolution only when a record *changes*, so
a row taken away comes back when that device says something new or when the browse
itself is dropped at the end of its spell and a later read starts a fresh one.
_Avoid_: found devices, nearby devices, the browse (which is how half of it is
read), available devices

**Peer Probe**:
The tailnet half of **Discovered**: the nodes of this machine's tailnet asked,
one by one, what they are. A tailnet carries no multicast for an **Advertising**
to go out over, so there is nothing to hear on one — what finds a device there is
the peer list out of `tailscale status --json`, every node it says is online
asked over the **Peer Listener**'s own un-gated identity endpoint, and whatever
certificate that node presents taken for the one call the way a **Join** takes
one.
**Made as the list is read rather than on a schedule**, which is why the tailnet
rows are in the first answer where the LAN rows arrive after it.
**Bounded, because how many nodes a tailnet has is not this machine's to
choose**: at most sixty-four peers asked, at most sixteen in flight, and three
seconds apiece. A tailnet with more machines than that in it is one where the
typed address is the answer.
**A node that is not a Verkstead is no row.** It refuses, it answers something
that is not a **Device Reading**, or it answers nothing, and all three come to
the same absent row — which is most of a tailnet.
**And the peer port is assumed**, a peer list naming none: a device told to
listen somewhere else is found on the LAN and not on the tailnet, which is a
known limit of the same kind as a Windows machine and the WSL on it.
**Having no Tailscale is an answer rather than a failure.** No `tailscale`, a
daemon that is down and one that does not answer each leave the LAN half of the
list standing, which is the stance every other reading of this daemon takes.
_Avoid_: tailnet browsing, tailnet discovery (there is no browse on a tailnet),
scanning

**Join**:
One **Device** asking another to let it into its cluster, and the whole of what
follows the press on **Add**. The asking device dials the address somebody
typed — or, from a **Discovered** row, each address that row holds until one
answers, an address that answered *anything* ending the walk — takes whatever
certificate that address presents for the one call, and posts what it is — its
**Device Id**, that certificate's fingerprint, and its **Device Reading**. The
pending row names the address that answered, which for a typed press is the one
typed and for a discovered one is wherever that walk landed: it is what a Cancel
dials. The device asked writes the question down, pinning the
certificate the handshake took from the caller, and asks its human: a modal in
every open workbench, and a push to every phone. The asking device is left a
**pending row** reading *waiting for confirmation on* that device, with **its
own** fingerprint under it — the same string the modal over there draws, so
that two people at two screens compare one certificate by eye — and a Cancel.
**Held for ten minutes, written down as the moment it runs out at** rather than
as a length, so a restart inside them is a question still being held rather than
ten fresh minutes. Both sides keep a row, and the two are not one record: one
knows the address that was typed and the certificate it met, the other the whole
of what a stranger said about itself.
**The certificate pinned into the request is what everything after it is matched
against**, which is why the post may stand outside the **Member Gate** without
being un-authenticated: the cancel has to come under it, and so does the
**Exchange** that answers it.
**A join asks for a membership rather than taking one.** Nothing is agreed while
the row is drawn — it is not a **Member** and does not count as one — and a
device turned away is free to ask again, a cluster being a membership rather
than a list of verdicts.
**And it is the one thing a stranger writes into this machine, so how much of it
a join is worth is this machine's to say.** A post is refused for saying more
about itself than is kept — an id, a name, an OS word or an address longer than
any real one, or more addresses than a device is reachable at — and refused
again once this device is already holding as many questions as it will, the ones
that have run out being let go of first. Not stinginess but arithmetic: a held
question is a row, a push to a human's phone, a Nudge to every open workbench and
a dial down every address it named ten minutes later, and without a ceiling how
often all of that is spent is decided by whoever can reach the port.
_Avoid_: pairing, invitation, handshake (which is the TLS one), link request

**Exchange**:
How a **Join** ends: the device that was asked dials the device that asked it,
at the addresses that device advertised and pinned on the certificate the
request is holding, and says what came of the question.
**On Allow it hands over the roster** — itself and every **Member** it holds, in
the one call — and the asking device checks the certificate it is dialled under
is the one it met when it posted, then records the lot. A member arriving that
way needs no press of its own: it came over a link that has just been proved
against a certificate this device pinned itself, which is the same vouching that
lets the introducer announce the newcomer to each of them. The roster is one
shape whatever the cluster's size — empty beside the introducer in a cluster of
two — so that a newcomer is never half linked while some second call is made.
**On Deny it says so**, and the pending row reads *refused* until it is
dismissed. The ADR spelled the dial back out on an Allow and left this one; the
human settled that a refusal comes back the same way, without it the asking
device reading *waiting* until somebody over there gets bored. **An expiry is
told the same way and records nothing**: the moment it is about is already
written on the asking device's own row, so what that call is worth is the row
redrawing as it happens — and one that never arrives costs nothing, the clock
reaching the same answer alone.
**It is the third route outside the Member Gate and the last of them.** It
arrives before the asking device has recorded anybody, so it cannot be a
member's call; what stands in the gate's place is the request — its certificate
and its ten minutes — and a call failing either is refused with nothing written.
**A dial back that reaches nobody does not undo the press.** The human pressed
Allow and the device is a member for it; what is left over there is a row that
runs out and an **Add** to press again.
_Avoid_: the callback, the confirmation call, the handshake, the reply

**Member**:
A **Device** this one is linked to, as a row this one keeps: its **Device Id**,
the name and the OS and the addresses it last advertised, the fingerprint of the
certificate it presents, and when it was last heard from. Keyed by the id,
because that is what outlives both the others — a certificate is renewed and an
address moves, and the id lasts as long as the far end's **Data Directory**.
**A cluster is a membership rather than a set of pairs**: every member holds the
same list, so what is kept here is what a device is to all of them rather than
what two machines agreed between themselves.
**The addresses are a list and the order is load-bearing** — the tailnet name
and its addresses first, then the LAN — because a peer dials them in the order
the far end advertised them, and the address typed at link time is only the
first one ever known.
**And a Changeover puts two more things on the row, one for each direction it
runs in.** What that member is changing over *from* is a second fingerprint this
device goes on accepting, because a device in the middle of one presents the
certificate it was presenting until the last of *its* members has acknowledged —
so both get through the **Member Gate** and both satisfy a dial. And what it has
*acknowledged* is the fingerprint of this device's own certificate it last said it
holds, which is what this device's changeover counts: a positive record rather
than the absence of a debt, because a device that joined in the middle of one has
no debt and has heard nothing.
**Three things read it**: the **Member Gate**, which asks whether a caller's
certificate is a member's; the **Changeover**, which asks which of them have yet
to acknowledge a new fingerprint; and **Devices**, which draws a row apiece.
Each asks at the moment it asks — a membership read once and held would be a
device that went on being admitted after the human unlinked it.
_Avoid_: peer (which is what a device is to another device), linked device,
node, cluster member (it is a **Member**)

**Member Gate**:
What stands over every route on the **Peer Listener** but the un-gated three:
the certificate the handshake took is matched against this device's **Members**
by fingerprint, and a caller that is not one of them is refused. The handshake
asks for a certificate and does not insist on one, so this is the first place a
path and a caller are known together and the only place either is judged.
**The rows are read at every call**, so a member taken off the list is refused
on the next one — and a membership that cannot be read at all admits nobody,
refusing a member being a call that is retried where admitting a stranger is the
whole of what the gate is for.
**The un-gated surface is a list of three and nothing grows it.** The identity
endpoint, which asks for no certificate at all; the join post, which comes from
a non-member by definition and whose certificate is pinned into the pending
request it creates; and the dial-back answering a join, matched against the
certificate that pending request is holding rather than against the member
list. Everything else on that listener is a member's or is refused — including
a path no route answers, which is refused rather than missed, a stranger having
no business being told which of this device's endpoints exist.
**And four prefixes are refused inside it**, which is the one thing a member
does not reach: `/api/ui/remote/`, `/api/ui/devices/`, `/api/ui/push/` and
`/api/ui/forwards` — see **Relay**, which is what they are kept back from and
why. Inside the gate
rather than outside, so that a stranger is refused for not being a member and
learns nothing about which of this device's namespaces are relayed.
**The refusal says it is a membership rather than a missing path.** A device
posting a join has two ways of not getting through — a Verkstead that will not
have it, and a Verkstead too old to have the route at all — and those want
different things of it: a human to press Allow, or an upgrade on the other
machine. So the refusal is `Forbidden` and names what it is, and it carries no
challenge, the credential being a certificate already asked for and already
given or withheld.
_Avoid_: peer auth, mutual TLS gate, the cluster gate, peer middleware

**Annex**:
A **Device** that another device on the same machine makes, runs and keeps
under virtualization — a NixOS inside WSL beside a Windows Verkstead first,
and the same word for a Docker or Lima box beside a Mac or a Windows VM beside
a Linux desktop when those come (ADR-0024). It is a Verkstead like any other:
its own **Device Id** and certificate, its own **Data Directory**, its own
Repos and Worktrees and sessions. What is different is who it belongs to.
**It is a Member of the whole cluster, and its membership is its Keeper's.**
It joins by the **Keeper's Join** rather than by a press, its row on every
**Devices** list wears the mark saying whose it is and offers no Unlink, and it
never unlinks its Keeper. What removes an Annex is removing the box, which
its Keeper notices at its next start and tells the roster, and what unlinks a
Keeper takes its Annex out of the cluster with it.
**It runs only while its Keeper runs**: booted in the background at the
Keeper's start, terminated at its stop, never waited on — a workbench opens
on the Keeper while the Annex is still coming up, and its rows read
*unreachable* until it answers. It is reached through the **Annex Forward**,
and what is copied in from its Keeper at every boot is the at-once numbers
and nothing else (ADR-0033): a Keeper and its Annex are two installs on one
machine's hardware, so how much of it Verkstead helps itself to is one answer
rather than two.
**Its Authors, the Instructions, the MCP servers and the work settings are not
copied**, nor anything of its `secrets.yaml`: it holds none of its own, and the
Keeper's reach it as records, the way they reach any member — Cleanup, the
ignored comments, the conflict resolution, sharing on Done and the side-by-side
switch among them, each the cluster's rather than either machine's — the tokens
and the header values fetched as any member fetches them, so with one Author, a
Repo there is that one's.
**And it never enters Onboarding Mode**: a kept Annex is told so in its
config and skips the verdict, its objective being met by its Keeper's
Profiles, which arrive as records it runs from a copy of.
**On Windows it is a NixOS-WSL distro named `Verkstead`**, disk under
`%LOCALAPPDATA%\Verkstead\wsl`, built from a flake its Keeper writes and
pinned to the Keeper's own release; the wizard row that makes it reads
*Linux development (WSL)*, and **Components** is where it is kept.
**Its shell logs in as `verkstead`**, the service's own user, with a real
home and wheel, the home bound into the box's `paths` beside `/srv/repos` —
so a repository cloned by hand in that shell is one the service can open and
work in, one user owning everything and git never seeing an owner it is not
(ADR-0024, *Open repo asks where the repository is*).
_Avoid_: guest, VM, WSL box, Linux box, managed device, sidecar device,
container

**Keeper**:
The **Device** an **Annex** belongs to: the one that made it, boots and
terminates it, links it by the **Keeper's Join**, forwards for it, copies its
own at-once numbers in, and re-pins it to its own release at every start. A
device with no Annex is nobody's Keeper, and an Annex has exactly one. The
relation travels with the roster — on the exchange and on every announcement —
so every device draws it, and it is read off the record rather than off which
machine the two share.
_Avoid_: host (a word CONTEXT.md avoids for a device, two installs sharing one
machine being the whole point here), parent, owner

**Keeper's Join**:
How an **Annex** is linked, distinct from a **Join** on purpose: the Keeper
writes its own Device Id and fingerprint into the Annex's `config.yaml` as
`kept_by` before the Annex first starts; a join presenting that fingerprint is
accepted with no request held, no modal and no push, and recorded as the
Keeper's; the Keeper, for its part, reads the Annex's `device.pem` out of the
data directory it owns and pins it before it dials — the one join that never
accepts whatever certificate is there. The trust is the human's comparison by
eye, done by the one party that can read both files. Any other join an Annex
receives is held and asked about as every join is. Idempotent, so a Keeper
runs it at every boot.
_Avoid_: auto-join, trusted join, pre-shared key

**Annex Forward**:
A listener of the Keeper's own, **8424** by default, that forwards raw TCP to
its **Annex**'s **Peer Listener**. TLS stays end to end on the Annex's own
certificate; the Keeper never terminates it and never reads a byte. It exists
because an Annex inside WSL has an address only its Keeper can dial, the
loopback is never advertised and a bare address is always dialled at 8423 —
so **the Annex advertises its Keeper's addresses at the forward port** rather
than its own interfaces, asked from the Keeper at each **Device Reading**, and
a third device records it at an address it can reach. An Annex is never
advertised over mDNS and never discovered: its address is its Keeper's.
**The Annex listens on ports of its own** — peer 8425, workbench 8426 — so
that WSL's mirrored networking, where it shares the Keeper's loopback, cannot
collide them with the Keeper's; the forward points at the loopback there, at
the loopback WSL forwards to the Keeper under NAT, and at the Annex's NAT
address only where that forwarding is turned off.
**The Keeper and its Annex dial each other directly**, never at what they
advertise of each other: the Keeper at the address the forward points at, the
Annex at the address its `kept_by` names — so a laptop changing networks or
going offline loses neither of them the other. Nobody else is told either.
_Avoid_: proxy, tunnel, port forward (as a noun for this), relay (which is the
**Relay**, and is HTTP)

**Relay**:
The device the browser opened putting a call to one of its **Members** and
handing the answer back untouched, which is how a **Member**'s whole workbench
is reachable through any other (ADR-0020, *The opened device relays*). A
Conversation of a member's is opened at `/devices/{device}/conversations/{id}`
with every leaf under it, and everything that page asks for goes to
`/api/ui/members/{device}/…` on the device it is served from. The prefix takes
the place of `/api/ui`, so the far end sees the path the browser would have
written locally — `/api/ui/members/0011…ee/conversations/4` is that device's own
`/api/ui/conversations/4` and nothing else — and it is a prefix of its own
rather than a segment under `/api/ui/devices/`, that being the **Devices**
section's namespace already.
**The browser stays same-origin and holds one cookie.** Teaching the client N
origins was the other shape and was rejected: CORS and cross-origin cookies on
every device, every device served to the phone, a query cache keyed by server.
So the client learns one thing and one thing only — *which device* — and a
local URL keeps the shape it always had, because this device is where most of
the work is and a device segment on every URL would say nothing.
**Verbatim in both directions**: the method, the path, the query, the body and
the headers that matter go over, and the status, the headers and the body come
back. The body is streamed rather than held, both ways, so an attachment is an
ordinary post through the hop and what refuses an oversized one is the far
end's own `413` rather than a judgement made after buffering the file. The
three attach endpoints are carried too — a Conversation terminal, a session's
**Screen** and the **Code** pane's watcher — as a socket rather than a call:
the same upgrade is put to the member, its own `101` handed back untouched and
the two connections joined byte for byte, with either end going taking the
other with it. The same join carries a **Forward**'s connections, one
upgrade each — the hub's own dial rather than a browser's, and not a Relay of
anything.
**What admits it at the far end is this device's certificate**, at the **Member
Gate**, and the `Cookie` header does not travel. Which is what makes *a
device's **Workbench Key** never leaves it* a fact about the mechanism: the
four prefixes the gate refuses inside itself are the other half of it, and
`/api/ui/remote/` is there because the **Remote Access** reading carries the
login link with that key on it. `/api/ui/devices/` is one human at one machine
deciding who this device is linked to, `/api/ui/push/` is the browsers *this*
device pushes to, and `/api/ui/forwards` is the ports *this* device holds on
its own `localhost` — see **Forward**. Refused **by name** rather than quietly missing, so
that a caller can tell *this is not relayed* from *this Verkstead is too old to
have it*.
**Three Device Ids are refused rather than dialled**, each by name: one that is
no member's, this device's own — local URLs keep their shape, so nothing should
ask — and a member that answered at none of the addresses it advertised, which
is the row **Devices** is already drawing dimmed. That last is a verdict rather
than a bad moment, so the page says it at once rather than walking the dead
list again.
**And the news comes back the same way**, which is what keeps a remote page
from drawing once and going stale: this device holds one **Nudge** stream to
each of its members — that member's own `/api/ui/nudges`, read over the **Peer
Listener** — and announces everything down it locally under the **Device Id**
it came from. Held by the server rather than by the browser, so one connection
per member serves every page this device has open, the phone on the tailnet
included. A stream that ends is taken up again, and what a stream that has just
come back says is *everything* of that device, there being no knowing what it
missed. A member that is not answering is announced about not at all: the page
keeps what it last read and goes stale, exactly as it does when its own stream
is down. What goes over the **Peer Listener** is this device's own news alone —
in a cluster everybody holds a stream to everybody, so a device passing on what
a third one told it would be saying that news was its own.
**And news worth a phone goes the other way, as the news happens.** A device that
has just told its own browsers something — a run stopped, a session gone idle, an
account out of window, work on a pull request, a roadmap moved on or run out, a
Conversation done — tells every **Member** the same sentence over the **Peer
Listener**, behind the **Member Gate** with the announcement and the renewal, and
each of them pushes it to its own phones — and tells its own notice stream, the
third carrier beside the push and the **Nudge**, which the desktop app holds to
show the same notice on the machine itself. Which is what makes one phone enough for
a cluster: a phone is installed from one device and subscribes to *that* device's
browsers, and the subscriptions a device pushes to are one of the four prefixes
never served over the link, so a hub cannot subscribe to a member's push instead. A
**Nudge** is the wrong carrier for it by construction — it says what kind of thing
moved and never what it was, and a notification is a sentence.
**The device leads the title** — *the-laptop — pwa-and-push is done* — so that a
lock screen says which machine the work was on, while a device's own news carries
nothing in front of it. The receiving device writes that title rather than passing
a sentence through untouched, and bounds both the name and the sentence the way a
title already bounds the one thing in a notification that another machine wrote.
**What travels is prose**, so a news kind a newer member has and this one has not
still reads; and no device is on it, the certificate the call was made under being
what says whose news it is. **And the tap is routed onto the sending device's own
segment**, `/devices/{device}/conversations/{id}`: a path taken verbatim would open
the receiver's Conversation of the same number, ids being each device's own.
It goes out behind the local push, which is behind the record, and **a member that
is off costs the notification and nothing else** — nothing is queued and nothing is
retried, which is what a push service that cannot be reached already costs, and the
**Timeline** says it in full either way. Nothing is passed on: a device tells its
own phones what a member told it and no third machine, for the reason the streams
above carry each device's own news alone.
_Avoid_: proxy, forwarding (a **Forward** is something else), tunnel, the bridge
(which is the socket half of it alone), remote mode

**Replicated record**:
A record that is the cluster's rather than any one device's, held whole by every
device of it ([ADR-0028](docs/adr/0028-records-are-the-clusters.md)): a
**uuid**, the same everywhere; an `updated_at`, the stamp of its last write; a
**deletion stamp**, set where it has been removed; and the Device Id that wrote
it last — with the kind's own fields beside them. One facility with kinds on
it, rather than a copy of the pattern per table: **Authors** first, then the
**Agent Profiles** and their bindings, the **Instructions** text, the declared
MCP servers, and the work settings — how a conflict is resolved, whether
Done shares the record to the pull request, the comments a review never
addresses, what becomes of an archived Conversation and whether a roadmap's
Stages run side by side, one kind with a record apiece under a fixed uuid
(ADR-0033). Kept in the database, never in `config.yaml`, which holds what
Verkstead is told rather than what it finds.
**Two rules, each one function.** *The merge*: per record the newest
`updated_at` wins, the writer's Device Id breaking a tie, and a removal is final
— a record carrying a deletion stamp is never overwritten by an edit, and a
deletion stamp arriving beats any edit. *The stamping*: a write is stamped with
the later of this device's now and one past the stamp it holds for the record,
so a device whose clock runs behind never has its own edit reverted by the next
pull. Removed records are kept, never pruned: the deletion stamp is what tells a
device that was off when the removal happened that its edit stays removed.
**The installed Plugins are the one exception**
([ADR-0030](docs/adr/0030-plugins.md)): a plugin's uuid is its author's, so
installing a removed one again makes its record again, and the merge for that
kind keeps the newest write, a removal included.
_Avoid_: mirror (the home-device model this replaces), synced row, tombstone
(which is a Conversation that moved away; this is a deletion stamp)

**Forward**:
A server started in a **Terminal** on another **Member**, reachable on this
device's own `localhost` at the same port from the moment this device's browser
first opens the terminal's tab until the server stops or the terminal ends
(ADR-0019, *Forwards*, as amended). The member **offers** a terminal to every
device that has attached it, from the first attach until the terminal ends,
and reads what it is listening on — a listening TCP socket on any address, held
by any process in the terminal's tree — every two seconds while a tab is
attached and every ten otherwise; and this device holds a listener on its
loopback, IPv4 and IPv6, at the same number. Each connection made to it is one
upgrade over the **Peer Listener**, which the member answers by dialling that
port on its own loopback, joined byte for byte by the **Relay**'s bridge. A
printed `localhost` URL hurries the read and forwards nothing by itself.
**Held by a device that has attached the terminal and no other**: not every
device in the cluster, and nothing for a terminal this device's own browser
attached, the port being on this machine already. A number already bound here
is **skipped** and said — *port busy here* — rather than remapped or taken, and
taken when it frees. The member connects only a port it is reporting, and only
for a device it offers that terminal to.
**Sticky**: the tab closing, the page closing, the hub sleeping, the link
dropping and the hub's own server restarting all keep it. A member that stops
answering leaves it standing as *device unreachable*, dimmed; it is taken up
again when the member answers. The hub reads **everything a member offers it**
whenever its stream to that member is taken up — its own start included — and
whenever a member that was not answering answers, so a restart on either side
of the link finds whatever is still offered and ends whatever is not.
**It ends on its own**: two seconds after it leaves the reading — the port
closed, the terminal ended, the member answering with nothing — the watcher's
grace, so a server restarting on a file change keeps it; and at once where the
member is unlinked. Ending closes the listener and every connection crossing
it. **And by hand**: the × on its row ends it on this device and remembers
that, so the member's next reading does not bring it back — until the port
leaves the reading, or this device opens the terminal's tab again, or this
server restarts, the dismissal being memory like the Forward itself.
**Said at the sidebar's foot**, *Forwarding 3 ports* beside *Show archived*,
whose popup lists each as a link with its device and Conversation, and the ×
beside it. That reading and its `forwards` Nudge are this device's own and
never served over the link.
**Not the Relay**, which carries the workbench's own calls and sockets to a
member; a Forward carries whatever a server in a terminal speaks, and none of
the workbench. **Not the agent's session**, whose ports are never read. **Not
exposure**: nothing is listened for beyond this device's loopback.
_Avoid_: tunnel, proxy, port forward (as a verb — a Forward is held, not
done), exposing, forwarding for the **Relay**

**Merged List**:
The conversations sidebar of a device that is in a cluster: every **Member**'s
Conversations and its own, in one list ordered by **Rank** (ADR-0020, *The
opened device relays*). So the sidebar is not one machine's work any more — it
reads the same from every device in the cluster, and the workbench is entered
from whichever one is to hand.
**Served from the device the browser opened, out of memory.** That device holds
the list each of its members last answered — that member's own
`/api/ui/conversations`, read over the **Relay** — and merges it with its own at
the moment the sidebar is asked for. Fanning out per load was rejected: it is a
round trip per device per read, the sidebar is re-read constantly, and a member
that is switched off would stall the whole list behind a dial down its
addresses. Nothing of it is stored: every row in it is a Conversation of
somebody else's, and what a restart costs is the lists being read again.
**Refreshed on that member's own Nudges**, which is what keeps it fresh without
a poll: the list is read when the **Nudge** stream to that member is taken up,
and again whenever a Nudge announced under it is one an open sidebar would
re-read on — `conversations`, `conversation`, `set` and `everything`. A member
printing a line of transcript is not one of them.
**Ordered by Rank alone, and that is the whole of the merge.** Every rank
carries the **Device Id** of the device that issued it, so the keys are distinct
cluster-wide and the merged order is total with no tiebreaker — which is why the
rank rides out on the row rather than staying in the `ORDER BY`: a list that had
been ordered and then had its keys taken off could not be merged with another.
**A row says whose it is only where that is another device**, and only what
differs from the device the browser opened: what is the same as the machine you
are looking from is not worth saying. A member's row carries the Device Id with
the name of that machine beside it, and its OS word only where that word's mark
is not the hub's own — so the viewer draws a row without joining it against the
**Devices** section. This device's own rows carry nothing, cluster or no
cluster. Whether a row says anything at all is the server's call: the hub
decides, off the membership and its own OS word.
**And it is said in the three places a Conversation is named**: under the
branch on the sidebar row, beside the branch on the header of the pane that row
opens, and in the sentence the row is read aloud by. A member's row's second
line is its name and then the Repo, with the mark for its OS before the name
where that mark differs from this device's; this device's own rows read the
Repo alone. The mark is the one the OS word wears on the Devices section, and a
WSL's is its own rather than the Linux one — so a WSL member seen from a Linux
is a name *and* a mark, where one macOS seen from another is a name alone. The
header looks its device up rather than being
handed one — the URL says which machine and the **Devices** reading says its
name — and applies the same rule, and the spoken row names the device only
where the row draws one, because the mark is nothing to a screen reader.
**A member that stops answering keeps its rows**, from the last list held and
drawn dimmed, the row's own flag saying the device is not there — while a member
never reached holds nothing and contributes nothing. The dimming is the one a
finished Conversation wears, so what tells the two apart is the label read
aloud, which says *unreachable* beside the device it names.
**And a piece of work is drawn once however many machines hold a copy of it**,
which is what the **Birth Key** on every row is for: a **Conversation** that has
been transferred has a row in the database it came from and a row in the one it
went to, and both are on this list. The copy that has been handed on says so, and
it comes off; the key is what says the two are one piece of work rather than two,
for the moment between a copy landing and the mark on its source arriving. So the
merge is *one row per birth key, and no tombstones*, which is here rather than in
the query each device answers for itself — a member answers its own rows and
knows nothing of the copy on the machine that asked.
**And a row is addressed by its device everywhere in the sidebar**, ids being
each device's own and colliding by construction: which row is selected, which
one a press was on, what a drag is holding and what the DOM carries are each a
Conversation *and* a device. Opening one goes to that device's own
`/devices/{device}/conversations/{id}`, and a card's right-click menu acts on the
Conversation on the machine that holds it — a menu that closed this device's
Conversation 4 because a member's row said 4 is what the addressing is against.
**And what a member is answered over the Peer Listener is this device's own rows
alone**, with no device on them. The viewer's namespace is one router mounted
twice, so a member reading it would otherwise get a merge of merges and two
devices would each claim the other's rows as their own. Which is the same rule
the switch below is answered by, and there for a second reason: a member folding
its own members' archives in would be folding the hub that asked it.
**The hub's *Show archived* switch governs the whole of it**, each member being
read with the position that switch stands at and a device with nothing archived
of its own drawing the switch while a member has something behind it — see
**Archived**.
_Avoid_: the cluster list, the global sidebar, syncing

**Onboarding Mode**:
The state a Verkstead that cannot do anything yet is in, and while it is on the
wizard at `/setup` is the only page there is: every other URL redirects there.
What it is about is the **objective** — a sandbox, `git` and at least one of the
four harnesses present; at least one **Agent Profile**, one bound on a
member alone counting, its account being fetched from a device it is bound on
before every launch; an **Author**. Present
means a session would find it, so every probe resolves on the `PATH` inside the
**Sandbox** rather than the server's own: a harness on the server's `PATH` and
nowhere a session looks is a row that ticks and a session that cannot start. The
GitHub token is not part of it — GitHub may not be in use at all, where git is
not optional and its author is what git asks for.

**A row says where, and not only whether.** One that is there carries the path
the name resolved to and the file that path lands on, where it is a link: a
distribution's `claude` too old to connect and the human's own under
`~/.local/bin` are the same tick and two different programs. One that is not
there says where the name was seen, where it was seen at all — on an entry of
the server's own `PATH` that a session's is not composed with, at the end of a
link a session could not follow, standing as the Claude Code **desktop app**
rather than the CLI, or answering as an opencode on the 1.x line — because the
first two are a `PATH` to fix rather than a program to install, the third is
Claude Code already on the machine with no CLI on the end of that name, and the
fourth is an install to replace rather than one to start. The desktop app is
recognised by shape and nothing
is run to find out: a `claude` under `%LOCALAPPDATA%\AnthropicClaude`, or beside
Squirrel's `Update.exe`. Two shapes and both of them seen — a shape guessed at
would refuse a session on a machine it was wrong about, with nothing on the
Profile to overrule it. Its row says
which of the two programs the file is and leaves the install to the row's own
instruction beneath it, and a session whose Profile resolves to one is refused
rather than started, with the same line in the log and in its Capture — that
line naming an install, having no row under it to read one off. **And the
OpenCode row is the one that asks a version**: the port to opencode 2 took the
1.x backend with it, so a 1.x install is a program that is there, runs, and is
refused at the first press — and a row that ticked on it would call this machine
ready for work that press refuses. What it answered is read off
`opencode --version`, which is the same reading the press makes, so the row and
the refusal cannot disagree; a harness that would not answer, or that answered
with no version in it, is left exactly as the walk found it. **The step after
reads that row less strictly**, a card there asking whether the harness is
installed at all: an account under a 1.x opencode is one to take on as a
Profile, and what that Profile says until the install is lifted is its own row's
to say. A name on no list at
all is absent with nothing said. And where a session looks is the composed list
itself, drawn
above the rows on every platform, a session's `PATH` being the server's own
rather than anything the wizard could write down.

**The verdict is reached once, at startup**, and the mode stays on until the
wizard's last press, *Finish setup*, takes it off. There is no skip and no
re-entry: nothing inside a run puts it back on, so deleting the last Profile
mid-run is the settings page's own empty state to say rather than a first-run
page thrown over work somebody has, and finishing the wizard is the one thing
that ends it. What the wizard *shows* is a different thing from the verdict and
is probed at every read — a `PATH` walked, one trivial `bwrap` run, one
`opencode --version` where there is an opencode to ask, the server's home
looked in — so an install that lands in another window ticks its row within ten
seconds without anybody touching the page, and a workbench nobody has open asks
the machine nothing at all.

**Three steps, in the order a machine is set up in**, and the order is not the
human's to pick: an account is an account under a harness, and the harness has
to be installed before there is one to log into; there is nothing to commit as
until there is something to commit. The first names every dependency with this
distro's own install command and where the binary has to land — Claude Code's
row leading with the vendor's own installer, a distribution's package being
the one that can be too old to connect — and says once above the rows that the
`PATH` was read at startup, so a directory an install has just made wants
Verkstead started again from a shell that names it; the second offers
the agent accounts already in the server's home as Profiles and holds its
press until there is one, because a step that walked past a Profile would
clear the mode onto the empty state a skip was rejected for; the third asks for
the first **Author** over fields prefilled with whatever the machine could say for
itself, each labelled with where it was found. Which step is open is a fact
about the browser in front of you and is kept on the device, never on the wire.
*Finish setup* clears the mode and lands on the compose page. The page is a
rail of the three steps beside the open one, folding into a header with a
**Steps** sheet on a phone, and the rail's foot names the machine being read,
so a phone walking the wizard knows which box it is reading.

**The first step installs what it names** (2026-09-11). An absent row carries a
checkbox where its tick would be, the gating rows ticked by default, and the
press, *Install N*, installs what is ticked: one elevated package-manager run
through the same platform dialog the operator grant goes through, which an app
install has and a daemon has not — a server with no way to ask sends every
ticked row to the hint screen without asking — then the vendor installers as
the user. A directory Verkstead installs into is written to `session_path` in
`config.yaml` and composed ahead of the server's own `PATH`, the one thing
added that the `PATH` did not name. Three screens: the checkboxes, an install
screen with a progress bar and a status line that moves on by itself, and a
**hint screen** with the instructions for what is still absent — the ticked
rows a run left absent, or every missing row where *Install by hand instead*
opened it from the checkboxes — its Next released on the objective rather than
on every row it lists, and reading **Skip** after a run that left a ticked row
missing (2026-10-25). On Windows the sandbox row is the session account, probed
and gating, made by the elevated verb when ticked.

**Not the compose page's setup card**, which is a draft's own row of pickers —
the Repo, the branch and base, the companions, the three Pairings — and was here
first. That one settles a piece of work and is answered again for every one;
this settles the machine, once, before there is any work to settle.
_Avoid_: first-run wizard as the name of the state (the mode is the state, the
wizard is the page), setup mode, install wizard, onboarding flow, skip

**Components**:
A settings card, and the pane behind it, for what Verkstead installs onto
this machine after the wizard has done its one pass, and today the one row
that is there: the **Annex**, reading *Linux development (WSL)* on a Windows
machine (ADR-0024). The row
carries its status — running or stopped, the release it runs, the disk it
takes — **Install** where there is none, which is the wizard's own install run
started from here, and **Update**, which moves both nixpkgs inputs — NixOS-WSL
moves with Verkstead's own release, through the re-pin at the Keeper's start —
and is **refused while a session runs in the Annex**,
naming the Conversation: a rebuild restarts the Annex's server and every
session with it. There is no Stop, no Start and no Remove. A distro removed
by hand is forgotten at the Keeper's next start, and the row reads not
installed. The Annex's row on the **Devices** list opens this pane.
_Avoid_: add-ons, extras, plugins, modules, integrations

**Companion Repo**:
Another registered Repo a Conversation is given to work alongside its own,
**read-only** or **read-write**, checked out beside the Conversation's own
Worktree and bound into every one of its sessions' Sandboxes at whichever of
the two it is set to. Registered is the whole of the trust boundary: what a
Conversation may compose is what the human has already put in the registry. The
Conversation's own Repo is refused — it is the work's repository already, and a
second checkout of it in one sandbox is not a companion — and so is a Repo
added twice.

**Configured beside the branch while the Brief drafts**, on the composer and
by the setup's own rules: freely added, edited and taken away, and frozen at
grill start along with the branch and the base. What is configured is the mode,
the branch the checkout comes off — that repository's default branch where none
is picked, the rule the Conversation's own base follows — and, for a read-write
one, what its branch is to be called. Empty is not a branch called nothing but
*mirroring*: the Conversation's own branch name, followed as it is renamed,
until a name is typed and stands on its own.

**Frozen only means it stops narrowing.** A **Steer** may put another
registered Repo in and open a read-only one up to read-write — and so may an
answer to a Question Set, as an **Addition** (ADR-0028) — on every target
the work goes on in, because what that settles is the sandbox the sessions to
come run in rather than a property of one state. Never the other way: nothing
removes a companion and nothing puts one back to read-only, so what a session
was once given is never taken back mid-Conversation. What is added at a steer
answers the composer's questions again, and what is opened up is cut its
branch off the base its row already names, re-resolved at that moment — the
repository is joining the work now, so it starts from now rather than from the
commit its detached checkout was left at.

**A Stage inherits its predecessor's whole set**, through the one act that
gives it the Pairings and the stage brief: a stage has no draft moment of its
own, so there is nowhere else the set could come from, and a roadmap grilled
against a repository would otherwise build without it. Read-only ones come
across as they are; read-write ones cut a branch of their own per stage, named
after the stage's own branch rather than carrying a name somebody typed while
drafting the roadmap, because two stages sharing one companion branch would be
two review units on one branch. Where the stage's own branch is cut from
another branch, its companion branches are cut from that branch's companions —
the base rather than whatever the Stage ends up stacked on, that being settled
at its finish.

**Always a Worktree of Verkstead's own, never the human's checkout.** Whenever
one is made — a grill start, an adopted stage, a steer, a stage a settling
predecessor starts — each companion is fetched and then resolved, the
Conversation's repository's order for the Conversation's repository's reasons.
A read-only one is checked out **detached** at the commit its base resolved to,
having nothing to commit and no business taking a name in somebody else's
repository; a read-write one is cut a branch from its base, exactly as the
Conversation's repository is. Every question is asked before anything is made,
so an answer git will not give — the fetch that failed, the base that resolves
to nothing, the branch already taken — refuses the whole press naming the
repository and leaves neither a directory nor a branch behind; where nobody is
at a button, it halts the stage and says so on the Timeline instead. Closed the
way the Conversation's own is: the directory goes and the branch stays.

**A session gets the checkout, and is told it is there.** The worktree and the
git directory behind it are both bound at the companion's mode — read-only
reaches the git directory too, or the history would be writable around the back
— and what a session builds in it with is the Sandbox Configuration every
session gets, there being no per-Repo set any more. Its flake is not entered for
the session: the dev shell is the Conversation's own worktree's alone, and an
agent that needs a companion's enters it itself, `nix` being on the sandbox
`PATH`. The prompt carries one neutral `# Companion repositories` listing —
each one named with its directory, what it holds and whether it may be written
to — and no instructions with it, because what a companion is for is the
Brief's to say. What a Conversation was configured with is read on the Brief's
details pane ever after, the setup rows having gone when the card froze.

**A read-write one's branch is swept like the Conversation's own.** Every commit
that lands on it reaches the same Timeline, labelled with the Repo's registered
name — where a commit in the Conversation's own repository draws unlabelled,
because an unlabelled card means the work's own repo and the label earns its
place when repos mix. Opening one shows its diff read out of the companion's
repository. A read-only companion is swept by nothing: its checkout is detached
and bound read-only, so there is nothing there for a commit to land on.
_Avoid_: submodule, dependency, linked repo, sibling checkout, secondary repo

**Skill**:
One of the workflows Verkstead runs its sessions by — grilling, implementing,
breaking down, working a Step and following up now, the rest as the stages that
need them arrive. Verkstead's own: shipped inside the binary, installed under
the Data Directory at startup and read-only inside at a path no backend owns,
beside the Verkstead executable's — so a session's behaviour is the product's
rather than whatever the machine or the account happens to keep. That path is
`/verkstead/skills` where the sandbox can mount one there and the directory
they were installed in where it cannot, which is the whole of the difference: a
session is put inside a Skill by the prompt it is started on, which names it
above the Brief, and what a prompt names is where the file really is. What the
account keeps under its own skills is not reachable at all. **Grouped in Skill
Packs**, and named `<pack>/<skill>` everywhere one is named: Verkstead's own are
the pack `verkstead`, so a session is sent to
`/verkstead/skills/verkstead/grilling/SKILL.md` — see **Skill Pack**, and
ADR-0030.
_Avoid_: prompt, instructions, plugin, workflow file

**Plugin**:
One directory with a `plugin.yaml` at its root, which is how Verkstead is
extended and, from the plugins roadmap on, how it is made: a harness, a
Process, a Forge, a Language, an Activity and a pack of Skills are each one,
the ones Verkstead ships are Plugins of the same shape bundled inside the
binary, and a human installs their own from a git URL or a local directory.
Declarative first — the manifest says who it is, by a **uuid** that is its
identity, a display name, an author and a semantic version, the **dependencies**
it needs by uuid and version specifier, what it **provides**, a list each of one
**Category**, the **capabilities** it asks for and the settings fields it
wants drawn — and a **wasm component** where a piece is code, run by
wasmtime over a WIT interface whose version the manifest names. Always *wasm
component*, never a bare *component*: **Components** is the settings card for
what Verkstead installs onto a machine, a different thing on the same page. Installed into
`plugins/` under the Data Directory, tracked as a Replicated record so the
cluster has it, enabled or disabled by its checkbox on the **Plugins** page,
and listed there with its trouble where it failed to load or a dependency is
missing, disabled or outdated, which stops nothing else. Its code runs on the host beside the server, with what the human
granted at **Install** and nothing more, and never inside a Sandbox. See
ADR-0030.
_Avoid_: extension, module, add-on, integration, package, mod

**Category**:
Which of the six kinds of thing a Plugin provides an entry is: **Agent**, a
harness; **Process**; **Forge**; **Language**, a Descriptor; **Activity**;
**Skills**, a Skill Pack. One Plugin may provide several, across several
Categories, and is listed once. The viewer draws every Category from the data
its manifest declares and a Plugin ships no viewer code.
_Avoid_: kind, type, plugin type, slot

**Activity**:
What a Process's state runs: a wasm component the server drives, started with
the Conversation's facts and its Timeline, handed events, lent sessions — one
launched under a named Skill and role, waited on for its Done signal — the
Forge, Question Sets of Verkstead's own, Timeline notices, the Worktree's git
facts and the Repo's committed files, a task placed by platform, a roadmap's
chain to join, and the capabilities its manifest asked for — starting a
**Conversation** among them — and ending in one of the **Outcomes** its
manifest declares. Stateless across a restart: started again with the same
facts, it works out where it was from them and from the files in the Repo,
which stay the truth. Six are Verkstead's — the interview, one session,
follow-up rounds, the wrap-up with its declared watchers, the backlog runner
and the stage runner, each a component of the built-in Activities plugin — and
a Plugin may bring one of its own.
_Avoid_: step, stage, phase, task, runner, driver, handler

**Outcome**:
How an Activity ends, by one of the names its manifest declares; what a
Process's transitions map to a state, every one of them, or the Process is
refused by `verkstead plugin check` and by the loader alike.
_Avoid_: result, exit code, event, transition, status

**Forge**:
Where a Repo's pull requests live, as a Plugin says it: the hosts it covers
and the ones the human adds for a self-hosted instance, the **noun** it uses —
pull request, merge request — which the viewer says wherever a Repo on it is
drawn, the credential helper's username for git inside the Sandbox, the CLI
tool and token variable to lend a session, and the **capabilities** it has —
checks, review, publish, stacks, create — a wrap-up watcher over an absent one
being settled at once. A Repo is on the Forge whose hosts its remote names,
and on none where none match, which is a Repo with no wrap-up. An Author holds
one token per Forge. GitHub is the one Verkstead ships, a wasm component over
HTTP since `gh` left the server; GitLab is the demonstration written against it.
_Avoid_: git host, provider, remote, backend, SCM, platform

**Pull request**:
What a Forge holds a branch's work in for review and merging: the documents'
word for it, whatever the Forge calls it. **The screen says what the Forge
says** — the noun the Repo's Forge declares, *merge request* on one that calls
it that, with its article and plural — on the pinned card, the pane, the
Target field's placeholder, the Share row, Steer's notes and the push
notification; a Repo on GitHub reads *pull request*, and a Repo on no Forge
has none and says *No forge*.
**A session opens one with `verkstead pull-request open`**, which asks the
Repo's Forge as the Repo's Author for a draft, records it on the Conversation
and prints where it is: no Skill names a Forge's own tool to open one, so a
Skill reads the same on every Forge. Refused where the branch is not pushed,
where the Author holds no token for that Forge, or where the Repo is on none.
_Avoid_: PR, merge request (in the documents)

**Skill Pack**:
A directory of Skills a Plugin provides, named `<pack>/<skill>` and mounted
read-only at `/verkstead/skills/<pack>/<skill>/` in every session that has it;
Verkstead's thirteen are one pack named `verkstead`. A Process or an Activity
names the Skill it runs by that path, and a pack is **attachable** to a
Conversation from the Attach menu the way an MCP server is, its Skills
mounted and listed in the prompt beside the servers — said, as ADR-0021 has a
server said, rather than found; what an account keeps under its own skills is
still not reachable at all.
_Avoid_: skill set, skill library, skills folder, plugin skills

**Brief**:
The editable markdown document a round of a Conversation starts from, and the
first Timeline Event. Freezes when its round's work starts, which for a Develop
Conversation is its grilling; a steer into
Grilling opens a round with a new Brief rather than editing the frozen one, so a
Conversation has one Brief per round and the newest is the one being written.
What is *not* the human's again on a later round is the branch and the base
commit: the branch has been worked, and the second round carries on from what is
on it.

Written on the **composer**, which is the details pane its Timeline card opens
while its round is drafting: the Brief there *is* the field — raw markdown,
always open, keeping itself whenever the typing stops for a moment and whenever
the field is left, and saying nothing about it either way. There is no Edit, no
Save and no word about saving, because there is no other thing the Brief could
be doing while it is a draft. The card itself is the server's rendering clamped
to three lines the whole time, drafting or frozen, ending in the ellipsis that
says it goes on, and once the round is past drafting the pane is that rendering
and what the round was configured with.

**The composer is drawn as the composer of a chat app**, because the act is the
same one: one box at the app's own measure, centred in the pane, holding the
Brief — and the whole of the Conversation's setup along the inside of that box's
bottom edge, as a row of borderless dropdowns that read as part of it. Each is a
dimmed label over its value. **Repo** comes first and is one flat panel holding
everything that is a fact about the repository — which repository the work is
in, the branch, the base commit, what the work runs alongside and how far into
each of those it may reach — and the three role Pairings follow it, the role as
the label and the Pairing as the value. The press that starts the work is the
one thing outside the box, under it and against its right edge, and it carries
the readiness verdict.

**Which Repo a draft is on is one of those, and moving it is one press.** The
picker at the top of that panel lists the registered Repos, and three things
follow from a switch: the base commit goes back to the new repository's
default-branch rule, a companion that has just become the Conversation's own
Repo is dropped — a Conversation is never a companion of itself — and the branch
name and the Pairings are left exactly where the human left them.
Refused where the work is adopting a roadmap, and the picker reads disabled: the
roadmap is a file in the repository it was found in and only its **name** is
kept, so a Conversation moved off would go looking for that name elsewhere and
find nothing to adopt — or a different roadmap called the same thing. Which
repository an adoption is in was settled by the row that started it; what is
still the human's is putting the roadmap down and composing work of their own.

**And the same composer with nothing behind it is the compose page**, reached
from *New conversation* at the head of the sidebar — which is the whole of what
that pane offers beyond the list: the same box, the same row along its edge and
the same press, over what this device is holding rather than over a record. It is
kept per device the way a half-filled answer sheet is, so a reload loses nothing,
and nothing exists on the server until a press — **Start** creates the
Conversation, puts every field the human touched on it through the endpoints the
composer uses and kicks the work off, and **Save as draft** stops after the
fields. So they wait on different things: creating needs a Repo and nothing else,
while starting carries a grilling with it and needs what one needs — a Brief and
the three roles answered — drawing inert short of that and saying what is missing
when it is pressed, the way the press on a draft's own composer does. Either way
the page lands in the Conversation it made and this device stops holding
anything. A field the server refuses leaves the rest of the work on that draft,
and the refusal is said on the draft's own composer.

**And that page has one control the composer of a record does not: a device
select**, at the head of the row and left of the **Repo**, drawn only where
another device is linked — with nothing linked the row is the row it has always
been. It lists this device first and then each **Member** of the cluster, every
row wearing the mark for its operating system, and a member that did not answer
the last dial is listed like any other: the list is the membership rather than a
reachability probe, and a call that cannot be made is refused by the **Relay** in
its own words. Everything under the select is the named device's — the Repos the
dropdown offers, the branches the base picker lists, the registry the companion
rows are drawn from, the Profiles behind the three Pairing pickers, and the
Repo's own Pairing memory the pickers stand on until they are touched. **The two
rows at the foot of that dropdown are that device's too**: Open repo's field
browses the named machine's directories and registers on its registry, and Create
repo makes the directory and the repository there — each refused in the far end's
own words rather than as a failed call, and the parent a create opens in
remembered one answer per device, where somebody keeps their code being a fact
about the machine it is on. So a pick
takes with it everything that named the machine it came off, a Repo id and a
Profile id each being one Verkstead's own: the Repo, the base commit, the
companions and the three Pairings go, and the Brief, the branch name and the
files being held stay where they are. **The pick is remembered in the browser**
the way the pane widths are — this device until something is picked, which is
what the laptop that drives the desktop needs — and a device the cluster has lost
reads as this device again, taking a draft's Repo id with it. It reads disabled
while a roadmap or a pull request is loaded, both of those lists being this
device's own, and loading either puts the work back here — **the page and not the
memory**, that row being drawn at the start of every piece of work: a stage looked
at and cleared again is not somebody saying they have finished with the desktop.

**And the press goes to the named device too.** The Conversation is started
against its Repo *there* and every request of the replay after it is addressed the
same way — each field, each held file, and the kickoff, which is the grilling, the
adoption or the take-up as ever — all of it through the **Relay** unchanged, so
there is no batched create and no second set of rules, and every refusal is the
far end's own in the words the composer says them in. What the replay could not do
is left against the Conversation *and* its device, the way a row of the merged
sidebar is named: ids collide by construction, so refusals keyed by the number
alone would be drawn on the composer of an unrelated draft. The page then lands on
that device's URL for what it made — `/devices/{device}/conversations/{id}`, where
a member's Conversation already stands — and the row appears in the merged sidebar
under the machine that is doing the work.

**And a saved draft's composer carries the same select, where a pick moves the
draft.** A draft started on the wrong machine is worth moving rather than worth
making again, so a pick asks which of that device's **Repos** the work is in —
the same dropdown with the same two rows behind it, so a target with no such
repository yet is not a dead end — and the press replays the draft onto it: the
Conversation started there, the **Brief**, the branch name and the base written
onto it, and every attached file read back off the device the draft is on and put
on it through the route a paperclip uses. That read is the one read of an
attachment there is. The base goes because it is not one of the ids: an override
is a branch *name* picked out of that repository's own list, so it means what it
means wherever the repository is cloned, and a target that has not got that branch
refuses it by name like any other field. The attached **MCP server**s go by name
for the same reason, a name meaning that device's declaration of it, and one the
target declares nothing by is refused by name. What cannot travel says so by
being asked again: the companions are ids in the old device's registry and are left behind,
and the **Pairings** are Profile ids on the old machine, so the new draft arrives
showing the target's own prefill — which is exactly what a draft created there
would have arrived showing. **The old draft is
then closed, with a Timeline saying where its work went** — the machine and the
Conversation it became there — because the human who comes back to a closed draft
weeks later is the one who needs to read it. Nothing is undone by a refusal: the
new Conversation is real from its first request, a field the target would not take
leaves the rest of the work on it and is said on its composer, and a move that
left anything behind closes nothing, so both ends are there to be looked at. A
start the target would not make leaves both drafts exactly where they were. The
select reads settled wherever the **Repo** picker beside it does, that being the
same question one level up — *which machine* is what *which repository* is a fact
about: a branch that has been cut settles it for good, a later round being a
checkout and a record of the work in it, and so do the two kinds of draft that
adopt, their lists being this device's own.

**And where there is nothing to list, that page is the whole of Verkstead.** The
sidebar's list *as filtered* being empty — no unarchived Conversation, and the
archived ones either absent or hidden — is the **zero state**: `/` goes to the
compose page, and the page is drawn with no conversations pane beside it. The
wordmark stands where the pane title and the way back to the list would, the gear
after it, and the switch that shows the archived is pinned to the page's
bottom-left — drawn only where something is archived, a switch that could bring
nothing back being a control with no state to be in. The settings page keeps its
sidebar through all of it, being a list of its own that nobody should have to
type their way out of. It is a fact about the list rather than about a first run,
so it is left the moment there is anything in that list: a Conversation created,
or *Show archived* switched on with archived ones present, which brings the
sidebar back with them in it.

**Adopting is that page too**, from an **Other actions** dropdown under the
box, at the near edge of the row the two presses are at the far edge of — drawn
whenever nothing is written in the box and nothing is loaded, since what it
loads stands in place of what would have been written there. One nested level
per action, in the one card the menu always is: **Continue a roadmap** alone
since 2026-09-25, greyed rather than hidden while there is nothing under it,
because a menu that came and went with its list would say nothing about what it
offers. *Wrap up a pull request* was the second level until then, and taking a
pull request up is the **Review** Process now — named in the Brief or the
**Target** field of a draft like any other, so nothing is loaded into the box
and no list of open pull requests is read when the page opens. Picking a roadmap
creates nothing: the roadmap is loaded into what the device is holding, the box
locks to a card naming it and **every Stage the press would start** — the lowest
of them and, beside it, the rest — the Repo and the base commit are the
roadmap's own, and what is still the human's is the Process, the Pairings and
the repos the work runs alongside. A clear control puts it down and gives the
box back what was in it. **Start** then creates the adopting
Conversation and adopts the Stages; **Save as draft** creates it and leaves the
adopting to the press on its own page.

Every one of those freezes at the same moment the Brief does, so once the work
starts none of it is drawn; on a later round the branch and the base commit are
frozen already, and so is the Repo — a checkout is of one repository, and the
one thing that can no longer be done is the one thing still drawn, the picker
saying it for itself by reading disabled. What the row offers under the new
Brief is otherwise the Pairings alone. What a control cannot do it does not
draw.
_Avoid_: description, prompt, spec, issue body

**Attachment**:
A file the human put on a Conversation for its sessions to read: dropped onto
the composer's box or picked through the Attach control beside its presses —
which is a menu whose first entry is *Attach file* and whose others are the
declared **MCP server**s — drawn as a pill under the Brief text with a remove
press on it, and copied into a directory of the Conversation's own under the
Data Directory — `attachments/<id>/`, beside the handoff directories. Every
session of the Conversation gets that directory **read-only** at
`/verkstead/attachments` (the Conversation's own subdirectory, where
`/verkstead` is the Data Directory itself), and its prompt ends with a neutral
`# Attached files` listing of each file's path and size, in the tone of the
companions listing: what is there and where, and nothing about what to do with
it, because the Brief says what a file is for. **The listing is grouped under
what each file was attached to** — the Brief's under one line, and an Answer's
under the title of the Set it was put on and the label of the Question it
answers — in the order they were attached, which puts the Brief's group first.
The copy is the record, and an agent that wants to work on one copies it into
the Worktree.
**The directory is there at every launch, made empty where nothing has been
attached**, because a session blocked on an ask goes on running while the human
answers it: a file put on an Answer an hour in lands in a directory that
session already reads, and the Response names it there. Nothing is said about
an empty one — the listing is of the files there are, so a Conversation with
none is told nothing at all.

**What a file is attached to is its origin, and there are three of them.** The
Brief, an Answer to a Question Set, and the Set as a whole — further values on
the same record rather than further kinds of thing, the upload being the
Conversation's and not the Brief's. **An Answer's file is keyed by the Set it was put on and the
label of the Question it answers**, which is what its pills are drawn under
and what a later session finds it named by; the Brief's are keyed by neither.
**A set-level file is keyed by the Set alone** (ADR-0028) — a **Set-level
Attachment**: put at the comment box, it is **not an Answer to anything** — a Set with one and no Answers is as
unanswered as it was — so the Response carries it in a set-level
`attachments` list beside the Answers, the prompt lists it under the Set's
title with no Question, the digest names it after the comment, and the
settled Set draws it under the comment.
The two share the one directory, so a file named like one already there is
renamed whichever origin either of them has.

**An Answer's file reaches a session three ways, and every one of them names
the same path.** The agent waiting on the Set is handed it on the Response, in
that Answer's `attachments` list. Every session started afterwards has it in
the prompt's `# Attached files` listing, under the Set's title and the
Question. And a session primed with an exchange it was not there for — the
digest a Deferred Ask is folded into a prompt as, and the summary a relaunched
grilling or a picked-up follow-up is started on — has it named under the
decision it came with, because a file handed over with an Answer is part of the
answer.

**One is put on an Answer from the answer sheet**, where every Question and
Sub-question's free-text field carries an Attach menu of its own — *Attach file*
first, and below it the **Addition**s the work can be given — and the whole of
the question takes a drop; a Heading has neither, asking nothing, and the
set-level comment box has both, its file being the Set's rather than an
Answer's. A chosen file goes up the moment it
is chosen rather than waiting for Submit — so its pill comes back from the
record and survives a reload, a × takes it off again, and a Set the agent locks
unanswered keeps what was attached as record.

**Each freezes when what it is a file of does.** The Brief's are attached and
removed while the round drafts and fixed once the work starts, and the frozen
Brief pane draws them as a read-only row under the text. An Answer's are
attached and removed while the Set waits, and fixed the moment it settles —
answered or locked unanswered — or its Conversation is Closed; a Set the agent
locked unanswered keeps what was put on it as record. **A settled Set draws
them the way the frozen Brief does**: the record under each Answer, name and
size and nothing to press, with no paperclip anywhere on the page — the sheet
read back, the Set page reached from the Timeline and a Share all being one
drawing of one record. A file may only be put
under a label the Set actually asks, which is every Question that is not a
Heading and every Sub-question. A Share carries the names and sizes and never
the bytes. A same-named file is not replaced: the newcomer is renamed
`name-2.ext`, and both stay. One flat directory per Conversation, 32 MB a
file, any kind of file, folders skipped.

**On the compose page they are held in the page until the press**, because
nothing exists on the server until Start or Save as draft: the files ride with
the composition, are uploaded once the Conversation is made as one more field
of the replay, and a reload before the press keeps the text and loses the
files. A refused upload is a refusal said on the draft's composer like any
other. Not offered while a roadmap is loaded, the box being locked to a card.
The **MCP server**s picked at that same control go up in the same replay,
attached by name once there is a Conversation to attach them to — but they are
kept on the device with the brief rather than in the page with the files, so a
reload keeps them.

**Kept through Close and Trim, and gone at Deleted.** A Steer can bring a Closed
Conversation back, and a file cannot be made again the way a Worktree can; a
Trimmed record has to read whole, and the files are the human's input rather
than a session's bulk. The Cleanup's delete removes the directory with the rows,
and a startup sweep removes any directory under the attachments root that no
Conversation in the record names — every candidate read out of that one
directory, and nothing else ever a candidate.
_Avoid_: upload, asset, resource, file (the thing attached is a file; the
attaching is what this names). **An attached MCP server is not an Attachment**:
it shares the control and it is drawn as a chip beside these pills, but what it
is, is a reference by name to something declared in the settings rather than
bytes copied into the Conversation's directory — see **MCP server**.

**Collapsed** and **Expanded**:
The conversations sidebar's two states under 100rem, where it is **Collapsed**
until something expands it; from 100rem it is the full sidebar at the share this
device dragged it to, and neither word applies. Collapsed, it is a 3rem strip
down the window's left edge: the logo alone at the head, the New conversation
link as its pen-to-square icon, each card's first three characters with its mark
under them, and the foot — *Show archived* and the forwarding reading — as blank
paper. Every part stands exactly as tall as it does expanded; only the width
shrinks. **Expanded** is the same pane at the width it would stand at full,
drawn *over* the panes beside it with a shadow, nothing beside it moving. A
mouse that has slowed or stopped on it, a keyboard focus inside it or a tap
expands it — a pointer only crossing it does not; a mouse leaving it, a moment
after it has gone, or a finger's tap on a card, the link or anywhere outside it,
collapses it again. With nothing open — the root address — it stands expanded until a card is
picked. Width alone decides which the sidebar is: there is no pin and no
collapse button. See the design document's UI section.
_Avoid_: rail, drawer, mini sidebar, hamburger, minimised, docked

**Timeline**:
A Conversation's ordered record of what has happened to it, and the middle pane
of the workbench. Everything Verkstead and its agents do lands here as an
Event; nothing happens off it. It records the work rather than the watching:
looking at a session's Screen leaves no Event, and neither does typing into one
— the record keeps what was built rather than who was there.

**A record of one Event is not drawn at all**, which is every draft nothing has
happened to yet: there is nothing to read on it, so the pane goes — the whole of
it, header and pins included — and the composer beside it takes the column as
well as its own. A narrow window opens straight onto the composer, and Back
out of it is out of the Conversation, to the list standing **Expanded** over
nothing open. A second Event of any kind puts the pane back,
at the width this device left it.

**And one item on it that is not an Event at all, at the very end: the steer
being written.** A **Steer** pressed and not yet decided is a **pending steer**
beside the Conversation, and this pane is where it is read — drawn after
everything on the record, whatever lands under the press, because it is the one
thing here that has not happened yet. It is selected by a word rather than by an
Event id, having none, and the press that selects it scrolls it into view. It
goes when the submit freezes it into the Steer Event or the cancel takes it
away, and it boards no **Share**.
_Avoid_: feed, log, history, activity stream

**Landing**:
Where the selection goes on a Timeline nobody has picked a card on: the pane
the workbench opens when a Conversation is opened, and the pane it moves on to
with each Event that lands while the human has picked nothing since. **The
pending steer first**, where one stands, being the one item drawn after the
record. **Else the oldest Question Set still waiting** — blocking, disconnected
or deferred alike — so a Memo or a commit landing after a Set does not carry
the selection past a Set the human has not answered; a Set answered or locked
unanswered is passed over. **Else the end of the record**: the last Event with
a pane behind it. A Timeline that landed is **advancing** — the landing re-run
on every Nudge — until the human picks a card, and sending an answer from the
Set's pane puts it back into advancing, so a phone that tapped the Set to
answer it is carried on to the next thing. A **Share** has nobody to answer
from it and lands on the end of its record alone.
_Avoid_: autofollow, auto-select, follow mode, jump to latest

**Event**:
One entry in a Timeline — a Brief, agent output, a Question Set, a Handoff, a
commit, a task list, a stage list, a PR, a Notice. Each shows a summary in the
Timeline and its full self in the details pane. The session running now, task
lists, stage lists and PRs are **pinned**: a fixed set, with no manual pin or
unpin. Where more than one is pinned they are drawn in one order — the running
session, then the pull request, then the task list, then the roadmap — the
session leading because it is what the Conversation is *doing*, and the pull
request behind it as the only one of the rest with anything on it to answer.
**The session is the one that comes and goes**: it is pinned while something is
writing into it and nowhere at all otherwise, so a Conversation Verkstead has
finished with carries no card claiming a run that stopped.
**A commit is an Event when the base branch does not already hold it.** Every
commit that lands on a watched branch reaches the Timeline, minus everything the
branch the work was cut off is carrying: a resolution session that merges the
base branch in to settle a pull request's conflicts drags every commit the base
has gained since the work started along with it, and none of that is this
Conversation's work. The merge commit itself stays, being the hunks the agent
resolved rather than anybody else's work. Which branch that is, is the name
recorded beside the base commit when the work started **and** the Repo's default
branch — the two being one branch wherever nobody picked, and the pull request
opening against the default whatever the work was cut off. Each counts with its
`origin/` copy, an agent told to merge the base in landing on either. A
Conversation from before the name was kept, or one whose branch has since gone,
reads by the default branch alone; a repository where nothing resolves sweeps by
the base commit alone.
**And that merge's card says it is one.** What it holds is the resolution and
nothing else — a file or two, a handful of lines — so it reads as an ordinary
small commit unless something says otherwise: the word sits beside the hash, in
the register a companion Repo's name is drawn in. Every other commit is
unlabelled, and so is every commit recorded before the record could say.
**And it is an Event for as long as the branch carries it.** A Repo whose
conflicts are resolved by rebasing has every commit of the branch rewritten
under a new sha when one is settled, and an amend does the same to one commit on
any Repo: the sweep records the rewritten commit and forgets what the branch has
stopped carrying, so the work is on the Timeline once rather than twice. What
decides that is git's own ancestry rather than the rule above — a Conversation
whose pull request has been merged is wholly reachable from its base branch, and
it keeps its whole Timeline. A sha the repository no longer holds at all keeps
its Event too: a commit nothing can be said about is better drawn than silently
taken off the record.
**A pending steer is not one**, and it is the only thing a Timeline draws that
is not: the form a **Steer** press opens is a decision being made rather than
one that has been, so it is kept beside the Conversation rather than on the
record, and drawn last because everything on the record has happened and it has
not. *Item* is the word for it, which is why that word is not one for an Event.
_Avoid_: item, record, message, step

**Share**:
A read-only copy of one Conversation as a single HTML file, for showing
somebody what was asked, answered and built without giving them the workbench.
It is the viewer built to one document with every byte it needs inside it, and
the record written into it on the way out, so it opens off a disk with no
network and nothing to install. Taken from **Download** on the **Share Pane**,
and named for the branch and the day.
**A curated record rather than the whole one**: the Brief, the Question Sets,
the commits, the Steers and the lifecycle lines board; a session's output, the
Notices, the Handoff and the pinned cards do not, and nothing marks where they
would have been.
**And nothing about the machine it was taken on.** Where the Worktrees sit on
the disk and which Agent Profile and model each kind of session ran under are
facts about this Verkstead rather than about the work, so they come off the
record on the way out and the Brief's own pane draws neither — a Repo goes by
its name and not by its path. What a share cannot give away is what it does not
carry.
**A snapshot as of the moment it was taken**, never a window onto a Conversation
that goes on moving — sharing again makes another file. And privacy is
possession: whoever holds the file can read it.
_Avoid_: export, snapshot (the file is the Share; a snapshot is what it is *of*),
report

**Published Share**:
A Share put where a link reaches it, rather than handed over as a file: a
**secret gist**, made by Verkstead itself through the GitHub token on the
settings page. Taken from **Publish** on the **Share Pane**, and drawn back on
that same pane: the link to send somebody, the day it was taken, and the gist
behind both. What the token needs for it is the **`gist` scope**, and a token
without it is named on the settings page when it is saved rather than found by a
press weeks later.
**Verkstead deletes none of them.** A gist is deleted at GitHub, which is why
the gist's own URL is drawn beside the link: the way to be rid of a Published
Share is the only way there is.
**The API makes it and git fills it**: the Gists API's cap on what a gist may be
created with is undocumented and reported at a megabyte, and a Share is several
— so the gist is created holding a placeholder and the file arrives over a push,
which has no such cap. A publish that falls over after the gist exists takes it
back.
**Publishing again is a fresh snapshot**, in a gist of its own: the record holds
where to send somebody now, and whatever was already sent goes on standing where
it was.
This is Verkstead's own write to GitHub rather than a session's, so it happens as
the configured token and never as a login the machine happens to hold — a
Verkstead with no token configured refuses instead of falling back.
_Avoid_: upload, hosting, sharing (the Share is the file; publishing is what is
done with it), gist link (the gist is where it went, not what it is)

**Share Viewer**:
The small static page that turns a Published Share into a read. A gist link
alone shows source — GitHub renders a gist as code, and its raw URL is served as
plain text a browser refuses to draw — so the page closes the gap: the gist's id
rides in the **URL fragment**, the Share is fetched from GitHub by the reader's
own browser, and it is drawn in a **sandboxed frame** with scripts allowed and
same-origin withheld.
**Verkstead hosts it, and there is nothing to configure.** The copy is published
to this project's GitHub Pages from the page in the repository, and it is what
every link is composed through — so every Verkstead hands out links that draw,
with nobody having been to a settings page. Hosting a copy of your own would buy
nothing, because the page learns nothing to keep away from Verkstead's site.
**The link is composed as it is drawn**, off the gist URL the record keeps: a
Published Share taken before there was a viewer to compose through is linked
through one now, and the viewer moving retargets every link there is without
republishing.
It learns nothing about what passes through it: a fragment is never sent to a
server, so the host sees only that somebody opened the page, and the frame keeps
the Share's own scripts off that host's origin.
_Avoid_: proxy, server, renderer, gateway (nothing passes through it — the
reader's browser fetches from GitHub itself)

**Share Pane**:
Where everything about handing a Conversation to somebody is done: the Published
Share where there is one — the link with a button that copies it, when it was
taken, and the gist behind it — and under that the three ways of handing the
record over: **Download**, **Publish** (or *Publish again*), and **Share to Pull
Request** where the record holds one.
A details pane like any other, at a path of its own, opened by the **share icon
on the Timeline's header** rather than by anything on the record: sharing belongs
to the Conversation rather than to a moment in it. It was four rows of the
Conversation's actions, and none of them did anything to the Conversation, which
is what that menu is for.
_Avoid_: share dialog, export panel, share menu

**Share to Pull Request**:
The one press that hands the record to whoever is reviewing the work: it takes a
Share, publishes it, and leaves **one comment on every pull request the
Conversation holds** — its own Repo's and every Companion Repo's alike. Offered
only where the record holds a pull request, because a Conversation on none has
nowhere for it to go.
The comment carries **the link** — through the Share Viewer Verkstead hosts —
and the **itemized summary** of what is in the file: the Brief's first line, the
Question Sets by title, and the commits by subject with how much each moved.
Itemized off the Share rather than off the Conversation, so what is listed is
what a reader will find in it.
**Comments only, and nothing is ever rewritten**: a pull request's description is
not touched, and sharing again is a fresh snapshot, a fresh publish and a fresh
comment on each — what was said before goes on standing where it was said.
A pull request the comment could not land on — one that has gone, one the token
may not write on — is **named against the ones that worked** rather than
swallowed: the Share is published either way, so the human can paste the link
there themselves.
**And the wrap-up does it by itself where the human has asked for that**, which
is the `share_on_done` switch on the settings page — off until somebody turns it
on. A Conversation the pipeline settles to **Done** is shared this same way, in
the same breath as the push and the unseen mark; it is that settle rather than
the state, so a **Steer** into Done shares nothing.
It happens once, gated on one recorded fact: **a share-to-PR comment has been
left on this Conversation**. The fact is written wherever a comment lands, the
press's own and the wrap-up's alike, and never unwritten — so work the human has
already handed over stays quiet, a second settle after a share that worked stays
quiet, and a share that *failed* left no fact and gets another go at the next
settle. Failure is a **Notice** naming what could not be done; success says
nothing at all, the fresh Published Share reading on the Share Pane.
**And nothing is ever dispatched about it.** The comment ends with an invisible
marker — an HTML comment, so a reader sees nothing where it sits — and Wrapping
drops any comment carrying it at the start of a line, wherever it reads comments.
It is left as the configured token, which is usually the human's own account, so
nothing about who said it could tell it from what they write themselves. A human
quote-replying to it is still somebody to answer: GitHub puts a `>` in front of
every quoted line, so the marker no longer begins one.
_Avoid_: announce, notify, post, broadcast (a comment is left, once, by a press
or by the settle the human turned on)

**Ignore rule**:
One class of comment nobody wants addressed, written in the Git settings pane, a
row apiece: a regex over who said it, a regex over what it says, or both. Each
regex matches anywhere in the text and is case-sensitive unless it opens with
`(?i)`, and a box left empty constrains nothing. A rule matches where every field it gives does, and the list
combines with OR — so a comment any one rule matches is skipped wherever
Wrapping reads comments, in the fresh ones a session would be dispatched about
and the standing ones folded into the review alike, on a Companion Repo's pull
request as much as on the Conversation's own.
What they are for is a bot nobody can turn off: a review service set up with no
billing information on it, filing the same word about billing on every pull
request, where the alternative is a session spun up to address it each time.
**A skipped comment is written down as addressed**, which is what makes deleting
a rule change what happens next rather than what happened — months of a bot's
nagging would otherwise all come back as sessions on the poll after the rule
went. **The whole list is one Replicated record for the cluster**
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)), the
newest write winning whole: a rule written on one device is a rule every
device's Wrapping skips by, and the `ignored_comments:` key a file from before
held was taken up once and dropped. Read afresh every poll, so one written on a
phone takes effect on the next one.
**About agent work and nothing else.** A skipped comment still appears wherever
the workbench lists what is on a pull request: a comment nobody is being sent to
answer is still one the human wrote a rule about, and hiding it would leave them
no way to see what the rule is doing.
The marker Share to Pull Request leaves is not one of these. That one is
Verkstead's own comment, dropped by inspection for ever and never configurable.
_Avoid_: filter, mute, block, spam rule, exclusion (a rule says what nobody is
sent to address, not what is hidden)

**Commit Summary**:
The agent-written account a code commit carries as its message body — prose
first, a delta Diagram after it — kept by the sweep of whichever repository it
landed in with its trailers stripped,
rendered as the **Message** above the diff in the commit's details pane —
headed and boxed there the way a Set's Preface is. Nothing of it is on the
Timeline card, which is the subject and the size of the change: the account of a
change is read at the depth it was written for. Written for commits that deliver
work; pure bookkeeping commits carry none.
_Avoid_: commit message (the summary is its body, not the whole), description,
gate summary (the gate is gone), changelog entry

**Notice**:
The Event Verkstead writes on its own account to say what it did: which Stages it
started and where each of their branches went — and, for a Stage declaring a
platform, the device it is moving to, or that it waits on the human to say where
it runs, or why it runs here — that a ready Stage waited for a
place, that a roadmap has no Stage left to run, that the roadmap on the record
is not on the branch to read, that a branch wrote no single roadmap so no Stage
was started, that the roadmap declares badly so nothing of it was started, that
a Stage predates the record of which roadmap it belongs to and is the human's to
continue, that a wrap-up is down to its checks, that a session that ran from a
copy could not write its Profile's login back to the device the account was fetched from — see
**Account mirror** — that a Conversation moved onto this device was taken up
with the harness's own resume of the conversation it arrived part way through,
or with Verkstead's own Resume and which reason it was — see **Carried
Conversation** — that a task, an inline run or a Stage wanting a platform is
running where it is, and why no device of it could take the work — see
**Transfer** —
or — as a **stop Notice** — what stopped driving, why, and what
the evidence was. No agent wrote it and nobody pressed anything for it. It is
what running unattended owes the human: a decision made while nobody was
watching is one they have to be able to read afterwards.

One Stage settling writes as many as the settle had things to say: a sentence
naming each Stage that started, and a sentence for each ready Stage that did
not — one that waited for a place, one whose brief was not there to prime it
from, one git would not cut a branch or a companion checkout for. **A Stage's
own trouble is no longer the roadmap's**, so what stopped one is said beside
what started the others rather than instead of them.

The four about a roadmap that was not carried on all report the same outcome:
**nothing was started**, with the reason it was not. None of them is a thing to
answer — the way a roadmap is picked up again is *Continue a roadmap*, which is
the human's act, and Verkstead never picks one on their behalf. A roadmap that
declares badly is the one of them a press cannot get past either: it is refused
at the press, in the same words.

Nothing to do about one, however much it says. A Notice is written after the
fact and stays on the record for ever; what a stopped run is waiting on is that
it is **Stopped**, and what answers that is **Resume**.
**It is not Verkstead's only voice.** Where there *is* something to decide, it
asks instead, with a **Question Set** of its own (ADR-0029, *Verkstead asks with
a Question Set of its own*). It asks where declared work wants a device that is
asleep or not yet permitted, and where an agent calls `verkstead transfer` on
one. For declared work a Notice still says the rest: no device of the platform
linked at all, or only ones awake and lacking the Repo, a companion or the
harness. There the work runs here, and the Notice says why.
_Avoid_: log line, info event, message, alert

**Transcript**:
The session's own record of its conversation — the agent's prose, its tool
use, its reasoning, and what was put to it — kept word for word as the agent's
backend wrote it, and rendered readable in the details pane. What summaries and a
stop Notice's evidence draw from, falling back to the Capture when a session
left none — and, where the session itself printed nothing, to **how the session
ended**: the code it exited with and how long it lived, which is all there is to
say about one. Whether it printed anything is the relay's own reading rather
than an empty Capture, a Capture being a record Verkstead also writes a line of
its own into: on the platform whose boundary is written, a session that never
said a word still leaves one that is not empty. Kept for a session that stopped
without being asked to and for no other, a session Verkstead ended itself being
one whose exit says nothing about anything.

**Which record it is read from is the backend's to say.** A backend that takes
a session id at launch — Claude Code and Grok Build both do — is told the name
Verkstead chose, so its log is looked up under it rather than searched for; grok
keeps a directory per session under one per working directory, and the outer
name being grok's own encoding of that path is why the store is walked for the
session's name rather than the path worked out. A backend that takes none —
Codex is the first — writes a log of its own choosing, so the session's is
*found* rather than named: the one that appeared in the account's own session
store after this session was launched and whose opening line names this
Conversation's Worktree. **And finding it is what gives that session its name**:
the same opening line says which session the rollout is of, and that id goes on
the record beside the session as the log is found — the only name a Codex session
ever has, and the one a **Carried Conversation** on another device is resumed by.

**And a backend may keep no file of lines at all.** opencode writes its
sessions into one database under its account — a row per session and a row per
message within it — so the session is found by the same rule as a rollout asked
of a store instead of a directory: the row recording this Conversation's
Worktree that was created after this session was launched, the newest where
more than one matches. What is followed is the sequence number of the last
message taken rather than a byte offset into a file, and each one still
reaches the Transcript verbatim, with the kind opencode filed it under and its
place in that sequence around it.

**And a session carrying a conversation on is followed from where the session
before it left off.** A resumed harness appends to the log it resumed — see
**Carried Conversation** — so nothing is looked for: the log is the one the launch
proved was there, and the following of it opens at the end of what crossed. Each
Event holds its own session's words, so a following that began at the top would
draw the same conversation twice across the two machines.

**And a row may be written over and over.** opencode writes one step of a turn
as a row and rewrites that row as the step goes on — the words so far, the tool
called, the tool answered — so what reaches the Transcript is the row it has
finished writing and no earlier state of it, and the reading stops at a row
still being written rather than stepping over it. A turn is drawn once it is
over rather than held open, which is what keeps one sentence one turn wherever
the record is drawn, counted or quoted. Where that judgement is made differs:
on a log it is the renderer's, because every emission is a line of its own and
folding the unfinished ones is all it takes; on a rewritten row it is the
reader's, a row read twice being indistinguishable from a row written twice.

A session whose record never appears has the Capture as its whole record, which
is what a session with no log has always had — and so does a session whose store
is of a shape this Verkstead cannot read, which is what a backend free to move
its own layout between releases costs.
_Avoid_: messages, chat log, session log (the backend's file, not Verkstead's
record), transcript-as-bytes (that is the Capture)

**Capture**:
The terminal bytes of a session, kept byte for byte, escapes and all — how it
looked rather than what it said. What says a printing session has gone **Idle**,
what the Screen replays, and the record of last resort for a session that left no
Transcript.
**And it may hold a line of Verkstead's own about the session**, which is the
one thing in it no terminal printed. A Capture is opened before the sandbox is
built, so that what a launch does before there is anything to print into it has
somewhere to be said: on Windows the boundary being written, over how many
access-control entries and how long it took — a first one took 112 s with
nothing anywhere saying so — and, wherever a launch fails, why, which used to
reach the log and nowhere else. The one record the human already opens is where
both belong.
_Avoid_: transcript (that is the readable record), raw output, tape

**Screen**:
The live terminal view of a running session, held by Verkstead and shown in
the workbench — one screen however many devices watch it, sized by whoever
resized last. A session that has ended shows its Screen as it last stood,
read-only.

Watching one commits nobody to anything, and neither does typing into one:
keystrokes reach the session and nothing else follows them — no register, no
badge, no Event, and nothing held off. Somebody who means to take the work on by
hand presses **Stop** first, and the Conversation being **Stopped** is what
holds the run off while they do; a session typed into while a run is still
driving it is ended and advanced by the ordinary rules.

**Never the other sense of the word**, which is somewhere for a window to
appear: that is a **display** throughout — `$DISPLAY` or `$WAYLAND_DISPLAY` on
Linux, the window server on a Mac, a visible window station on Windows — and it
is what says whether a tray icon, a dialog or the platform's own password box
has anywhere to be drawn. This word is the terminal grid and nothing else, so a
Verkstead running where nobody is looking has no display rather than no screen.
See `verkstead_server::display`.
_Avoid_: terminal (that is the human's own shell — see **Terminal**), console,
attach view, pane, screen (for a display — see above)

**Terminal**:
A shell of the human's own wherever a session's agent runs, with the Worktree as
its working directory, under the implementation Profile's account and with
everything a session gets. Which shell is the machine's answer rather than the
word's: on a Unix the server user's login shell, `/bin/sh` where there is no
usable one, inside the worktree's dev shell and inside the Conversation's
Sandbox; on Windows, Windows PowerShell — no passwd database to read a login
shell out of and no dev shell to enter, as the session account and behind the
Conversation's own entries the same way, and not `pwsh` even where somebody has
installed PowerShell 7, that on most machines being a Store execution alias
under the human's own profile and refused to any other account. **A tab of the
Code pane** — see **Code** — beside the files open there: the pane opens with
the shells that are live as tabs and opens none of its own accord, **New
terminal** opens another, a tab goes when its shell ends, and a shell that
ended within moments of starting or could not start at all leaves its tab
saying why. Closed by the × on its tab, which ends the shell, and asks first
where the shell is **busy** — its foreground process something other than the
shell itself, which the server can tell where it holds a pty and takes as
always so where it does not.
A tab is called whatever its shell sets the terminal's title to, and *Terminal N*
by the server's number where it has set none — a fresh attach reads the number
again, a repaint carrying the grid and not the title.
**Opened for a Preview** — see **Preview** — it is the same shell with the
Preview's command typed into it once the shell is at the foreground, at once
on Windows where there is none to read, and every foreground group that
follows until the shell holds the front again is the **run** — each step of a
chain included — read on a turn while the terminal lives and a Code pane is
attached, a change being a `terminals` Nudge. While the run
stands the tab is called by the Preview's title, held by the server so a
reattach keeps it and not replaced by the shell's own; when it ends the tab is
called as any tab is. A press on the Preview while its terminal is live is the
server's decision: the run in front refocuses the tab, the shell in front
refocuses and types the command again, anything else in front opens a new
Terminal — and where the foreground cannot be read, which is Windows, it
refocuses and never types again. **A retype starts from the worktree root**:
the last run may have left the shell elsewhere — `cd web && pnpm dev` leaves
it in `web/` — so the server reads the shell's working directory off the
foreground it already reads the name of, and where it is not the root, or
cannot be read, types `cd '<root>'` as a line of its own before the command;
a shell still at the root gets the command alone, and a first press never
gets the line, the shell starting at the root. Retiring the Preview leaves
the terminal.
The same server-held pseudo-terminal, virtual terminal and xterm window as a
Screen, save that a tab keeps what scrolled past it where a Screen keeps
nothing — the server holds the grid alone either way, so those lines are the
window's own and go with the tab. And the same rule about the human: typing into
one holds nothing off and records nothing. **Not a record**: memory only, no Capture, no Event, nothing in
a Share, and gone with the server. Lives until its shell exits, it is closed, the
Conversation closes or the server stops, and comes back as a tab whenever the
pane is reopened in between. See ADR-0013, and ADR-0019 for the tab rules as
they now stand.
_Avoid_: shell (what runs in it), console, Screen (a session's), tty, Terminal
pane (it is a tab of Code now)

**Code**:
The Conversation's editor: a details pane at `/code`, opened by the code icon
beside Share on the Timeline's header, for trying the agent's work and
finishing it by hand without leaving the workbench — and that icon takes the
accent while any **Preview** stands on the Conversation, so the Timeline says
there is something to try. The sidebar's card draws the same icon before its
title, in the soft ink and never for a Preview, while something is **active** in
the pane: a Terminal whose foreground is not its shell, or a file open with
text nobody has saved. The Terminal half is the server's, read on a turn every
two seconds while any Terminal is live, lit only once two turns running read it
busy and out on the first that does not, a flip being a `conversation` Nudge;
on Windows, which reads no foreground, every live Terminal lights it. The
unsaved half is the device's, and counts only where the Conversation is neither
a Draft nor Closed. A press on the icon opens that Conversation's Code pane, on
whichever device it lives on, and does not open the card. See ADR-0025. Down one side, a **Previews**
box above the tree where any stand and no box where none do: a row per
Preview, the title with a play icon at its right that becomes the terminal
icon while its run stands, the whole row the press, lit as a row of the tree
is. **Each row has a card**, in the Menu's chrome beside it, holding the
Preview's description rendered where it has one and its command as a code
block under that — what a press would type, readable before it is pressed.
A mouse resting on the row opens it, read off the pointer's type rather than
left to `:hover`, and leaving closes it; keyboard focus opens it and Enter
presses the row; Escape closes it. **On touch a row is two taps**, on every
row alike: the first opens its card and runs nothing, a second on the same
row is the press, and a tap away closes the card. One card at a time. Under it a **tree**
with a root per Worktree — the Conversation's own first, then each Companion,
a read-only one opening read-only — hiding what git ignores and `.git`, marked
where git says a file is modified or untracked, with new file, new folder,
rename and delete on a row's menu and quick open over every name. Beside it
**groups** of tabs, each tab a file in Monaco, an image, or a Terminal, in a
tab bar styled after VS Code's: a kind icon and a × on every tab, a dot where a
file is dirty. A group splits beside or below itself from a tab's menu, from
the icon at the end of its bar, or by a tab dragged to its edge, any depth,
with draggable dividers; a group whose last tab leaves is gone, which is the
whole of unsplitting; the same file in two groups is one buffer seen twice.
Saving is explicit: Ctrl+S, and a write over a file that has moved on disk
since it was read is refused until the human chooses — a clean editor takes
the disk's text on its own when the Worktree moves, a dirty one keeps theirs
and offers **Reload** or **Keep mine**. Four keystrokes hang beside it, being
the ones a browser leaves to a page: Ctrl+PageDown and Ctrl+PageUp between the
active group's tabs, Ctrl+\ to split it beside itself, Ctrl+` for a Terminal
in it — Ctrl+W and Ctrl+Tab are the window's and are not taken, and neither
is any key a terminal grid already had. The Worktree moving reaches the pane
as a `files` Nudge from a watcher the server runs while a Code pane is
attached. What is open — the groups, the tabs, the unsaved text — is the
device's, kept per Conversation in the browser — keyed by the device it lives
on as well as its number, a member's Conversation 7 being another piece of work
than this device's — and back after a reload; so is
the **maximise** toggle in the header, which hides the sidebar — collapsed or
full, so it is drawn at every width — and the Timeline wherever it is drawn.
**Reads and writes are the server's own, outside the Sandbox**, bounded by the
roots: nothing under `.git`, nothing outside a Worktree, nothing written to a
read-only Companion. Desktop-first — nothing is promised on a phone. **Not a
record** and **not a hold on the run**, as a Terminal is not. See ADR-0019.
_Avoid_: IDE, editor pane, Terminal pane, workspace, explorer (the tree)

**Idle**:
A running session that has stopped — not gone, but sitting there with its turn
over and nothing to do. One judgement, read by everything that acts on one: the
mark on the sidebar card and the Timeline row, the moment a session that has
given its **Done signal** is ended, and the **Rescue** — both the silence it
waits on and the proof that a line it typed arrived.

**A session with a Declared wait standing is not Idle**, whatever it prints and
whatever its screen says: it has said it is waiting on work of its own, and it
reads as at work to everything above until the wait is over. See **Declared
wait**.

**How it is judged is the backend's.** Claude Code draws inline and repaints
while it works, so three seconds with nothing printed is a session that has
stopped. A backend that draws a full-screen interface is never reliably silent —
it repaints while it works and may go on repainting its prompt after it has
stopped — so what says one has stopped is a line on its **Screen**, read one of
two ways: an at-the-prompt line *standing* there, or an at-work line *gone* from
it. Which way is a fact about the backend, and every one measured so far —
Codex, Grok Build and the Antigravity CLI — is the second: the frame each leaves
when its turn is over and the frame it draws mid-turn are the same screen but
for the line saying it is working. One signature per backend, kept in one place
and accepted to drift the way the usage-limit phrase does. The at-work reading
asks for the ordinary silence beside it, because the line is equally missing from
a session that has drawn nothing yet; the at-the-prompt one does not, and a
silence mid-turn is not idle either way — a TUI that stops to think would
otherwise be reaped out from under its own work.

**And OpenCode is read off neither, because it says what it is doing.** opencode
2 writes a state on its terminal whenever what it is doing changes — an escape
sequence a terminal that understands one draws a spinner on its tab off — and
that word is the agent's own about its own turn, where a line on a frame is a
guess at one made from the furniture around it. `working` holds the session at
work and everything else starts the road to rest, which keeps a state nobody
here has seen on the right side of the question. The three-second silence stays
in front of it, for the at-work line's reason: the report says the agent
believes its turn is over, and the silence says the screen it was drawing has
settled. And until the first report arrives the session is read by its silence
alone, which is what keeps a build that says nothing readable at all.

**With a long silence behind it as the long-stop.** A signature that has drifted
reads as a session that never stops, and nothing else here would catch one: the
Rescue waits on idle, a signalled session is ended on idle, and no session
carries a cap on its life. So a session judged on its screen that has printed
nothing at all for five minutes is idle whatever its screen says, and what the
human gets is the ordinary Rescue — one slow round rather than never.
_Avoid_: quiet (one backend's answer, not the question), silent, asleep, stalled
(that is a Conversation nothing is driving)

**Done signal**:
A session saying its work is finished, by running `verkstead done` — the one
thing that ends a session on purpose, for every kind of session on every
backend. Nothing on the branch ends one and neither does quiet: a session that
commits and then waits on its tests, or lands an artifact and then asks a
question, is one still at work.

A bare verb, because Verkstead knows which session is running in the Worktree
and what it was sent for. **The repository is read at that moment and only
then**, and what it is read for is the kind's own — a **Step**'s box ticked and
committed, the picked **Direction**'s artifact, a new commit for an inline run
or an instruction, the human's Nothing-else mark for a follow-up or an
Investigate session. A fix session alone is asked for nothing, GitHub's check being what judges a fix; and an
inline run sent again onto a branch that already holds its work has no commit to
make, so its pull request is what it is asked for instead.

**A signal the evidence does not bear out is refused**: the command exits
non-zero saying what is missing, the session stays alive, and the agent puts it
right in the same turn. Refused too over uncommitted changes, in the Worktree or
in any companion repo the Conversation may write in, naming the files — except
for an Investigate session, whose scratch is the point and is Verkstead's to take
back out where the ending hands the checkout back to work; see
**Investigating** — and, for
a session meant to end on a pull request, while the branch has none open, or any
companion repo the work committed in has none, GitHub out of reach reading as
accepted. The companions are asked about here rather than only by the wrap-up
afterwards, so the session that could open the missing one is still there to.
And a **roadmap**'s own session is refused while the roadmap it wrote declares
badly, the same way it is refused while the roadmap is not committed — see
**Stage**, which has the four faults.

A Blocking Ask of the session's own still open does not refuse it: the Set is
locked unanswered, nothing being left to read the Answer. An accepted signal
ends the session once it is next **Idle**, so its closing words reach the
Transcript. A session that exits by itself without signalling is read off the
repository once, as it always was. See ADR-0018.
_Avoid_: exit, finish (that is a backlog's last Step), completion, proceed signal

**Declared wait**:
A session saying it is about to end its turn with work of its own still running
in the background — a build, a test run — by running `verkstead waiting 45m`.
The agent names the length: at most an hour, fifteen minutes where it names
none, and a longer one is refused naming the maximum. It can always be declared
again, so the maximum bounds only how long a wait whose background task died
sits before the **Rescue** asks.

**A waiting session is active, not Idle** — see **Idle**, which is the one
judgement this changes — so it shows the spinner and is never spoken to. Over
when its time runs out, when the session is next seen working after it went
idle, or on the **Done signal**. A statement rather than a command: it returns
at once, where `verkstead ask` blocks.
_Avoid_: wait (reads as a command that blocks), pause, hold, busy, sleep

**Memo**:
Working knowledge a building session leaves for the sessions after it, by
running `verkstead memo <title>` with markdown on stdin: a flaky test, a build
trap, a decision taken mid-task and why, a thing the next task will walk into.
Short, specific, written when learned — not a running account of the work,
which the commits are, and not the design, which the **Brief** and the
**Handoff** are. **Titled by the session that leaves it**, the title being the
command's one argument the way a **Preview**'s is: trimmed, refused empty or
with a newline in it, and uncapped, the card cutting it to one line. A memo
left before titles has none, and its card shows the body's first line instead.
The one thing that carries an agent's own words from one session of a
Conversation to the next: the **Handoff** is the grilling's and written once,
a **Deferred Ask**'s Answers are the human's and folded once, and the harness's
memory is the account's and the Repo's rather than the Conversation's.

**Left by the sessions that build** — a task, the finish, an inline run, a
steered instruction, a stage's planning — and refused from every other kind by
name, saying which may. A grilling has the Handoff and a wrap-up has the pull
request. The server reads what the running session was sent for off the same
register the **Done signal** is checked against.

**Read by every later session of the Conversation**, under *What earlier
sessions left for you* in its prompt, oldest first, each named by its title and
stamped with the session that left it — *the session that worked task 03* —
and, for a session that may retire it, carrying the line that does, which is
the one place the prompt says its id. Grilling relaunches and
steered sessions included, and a memo is not spent by being read: shown in
every prompt until retired, and outliving the round, a steer into Grilling
leaving them standing. A **Stage** is a Conversation of its own and reads its
own. A **Carried Conversation**'s note says nothing of them, that session
having been launched after they were left.

**An Event**, one per memo, numbered by its Event id the way a Question Set is
by its Set id, the number being the session's handle for retiring and drawn
nowhere on screen. **The card is the kind and the title**: headed *Memo*, the
title as its subtitle, and nothing else. **The pane says the rest**: the title
over the whole memo, and under it an understated line — who left it and when,
the session's name a link opening that session's own output, and who retired
it and why beneath where retired — with Retire, or Restore, beside that line.
No place on a **Share**, being one agent talking to the next. **Retired** by a
later session with `verkstead memo --retire <id>` and an optional reason, or by
the human's press in the pane — undone by Restore, so it asks nothing first. A
retired memo leaves the prompt and stays on the Timeline, its card's subtitle
struck through, who and why in the pane. The human cannot leave one from the
Timeline; a **Steer** carries their words. Refused empty, and over 8 KiB. **A
memo after a waiting Set does not walk the selection past the Set** — see
**Landing**. See ADR-0023.
_Avoid_: note (that is the carried Conversation's), notes, comment, annotation,
hint, reminder

**Preview**:
A title and a one-line command a building session suggests for trying its
work by hand — *Build and test* over the command that runs it — by running
`verkstead preview <title>` with the command on stdin, the moment there is
anything that could be tried and whether or not a manual test looks called
for, so it is already there when the human decides one is. Accepted, it prints
`title:` as YAML. **Stored with the Conversation and not an Event**: a side
table, no card, no place on a **Share**, carried on a **Transfer** and gone
with the Conversation. **Keyed on its title**: the same title suggested again
replaces the command in place, and `verkstead preview --retire <title>` takes
it back — the agent alone, the human having no Remove. **Building sessions
only**, the **Memo**'s rule, refused by name from every other kind. One line
of at most 4 KiB, refused empty or with a newline in it, written for the
**Terminal**'s own shell, which the prompt names — and asked to leave that
shell where it found it, a `--dir` or a `-C` over a `cd` joined by `&&`,
since the up arrow replays the line as written. **And a description**: the
markdown after a blank line under the command on stdin, the way a commit has
a subject and a body, saying what the Preview is for in more words than the
title holds. Optional, at most 2 KiB, and a second line that is not blank is
refused as a newline in the command is, so a command wrapped by accident
never becomes a description. The same title suggested again replaces the
row whole, description included, so a suggestion without one clears what
stood. Stands until retired, through a **Steer** and a **Follow-up** alike,
being true of the branch rather than of the round.
**Drawn in Code** as a row of the Previews box above the tree, its card
holding the description rendered over the command, and **run in a
Terminal** opened for it, the command typed as the human would have typed it —
both entries have the rules. Every building session's prompt lists the
standing Previews, title, command and description, under a heading of its
own, shown over a hint when none stand; every other kind's prompt carries no
such heading. See ADR-0024.
_Avoid_: script (what the command is in, not what it is for), launcher, run
configuration, task (that is a backlog's), command (what a Preview holds),
tooltip and hint (the card holds markdown, not a line), caption

**Agent Profile**:
A coding-agent account Verkstead can run a session under: an agent type, the
account itself, the models that account can run, and a name where there is
anything for one to tell apart. **The agent type is a harness's id** — a
built-in's word, `claude`, or a plugin's uuid — and **the account is the
labelled paths that harness declares**, rather than one shape every Profile is
assumed to have: Claude Code's is two declared paths, the directory and config
file pair at `~/.claude` / `~/.claude.json`, and every built-in after it keeps
its whole account under one declared home — Codex's at `~/.codex`, Grok Build's
at `~/.grok`, the Antigravity CLI's at `~/.gemini`, found where it holds
`antigravity-cli/`, and OpenCode's at neither, opencode keeping no
dot-directory of its own: its home is the directory its XDG config and data
directories sit inside. A plugin harness declares its own (ADR-0030, *Agent*).
Whichever it is, a session is given a **Built Root** made out of that one
account and no other, never the account whole, which is what keeps accounts
separate. A harness is offered to the human only once this Verkstead can launch
it: the form offers the harnesses the server lists, and picking one asks for the
paths it declares, a field apiece, labelled as it labels them. A Profile naming
a harness this Verkstead has not got — a plugin installed on the device that
saved it — is read like any other, drawn **broken**, and offered on no picker.
**A Claude account nobody has run yet is made by its save** — the directory,
and the config file as an empty object, each where the directory it goes in is
already there — because the login that would make them is made under a Profile,
and a save that refused paths with nothing at them was a refusal of the one way
to start a new account. A path a level further from anything that exists is
refused as it always was. The
models are a list and the list is the Profile's own, because different Profiles
reach different accounts and each can launch different things; none of them is a
default, so which one a session runs is always picked — as a Pairing, alongside
the Profile itself.
**What the form offers to tick is the harness's own list where it has one.**
OpenCode's does: `opencode models --standalone`, run on the host against the
account's own XDG directories, lists every model that account reaches — its
own provider's free ones, the providers it holds a key for, and the local
servers it found running — so the form offers those, and the wizard saves a
found OpenCode account with them. It is the server's own process rather than a
session, there being no agent in it, so no sandbox is built for it; the
account's plugins load in it as the account's owner's code. Every other
harness, and an OpenCode that cannot answer, is offered the models this build
knows, and any id at all can be added by hand.
**Every Profile has a memory switch**, whatever its type: whether the account's
memory store is shared into a session's Built Root, or the session starts with
an empty store of its own. It is a fact about the Profile, stored beside its
account, and **on by default** — on for every Profile saved before the switch
existed too, because sharing is what the human had been getting, and the switch
is a way to stop rather than a way to start. **On**, memory a session writes and
the transcript it leaves are the account's, and the next session reads them.
**Off**, the store is the root's own and empty as each session starts: fresh
memory, none of the human's transcripts in reach, and the session's own
transcript written into the root, where Verkstead reads it from. The login and
the written configuration are the same either way. **And the switch holds on a
device the Profile is not bound on**: a session there, running from a copy, is
given what the account remembers of this Repo on a device it is bound on, and what it writes goes back
— see **Memory sync**. On the Profile form it is one
checkbox, drawn for every agent type; the cards and the pickers do not show it.
**A Profile need not be named.** The harness's mark and the model already say
the whole of what most accounts are — the one Claude Code login on this machine,
running Fable 5 — and a box that had to be filled in before a save would be a
word invented to get past it. So the name is optional, and what a name is *for*
is telling two accounts of one harness apart: **at most one unnamed Profile per
harness**, and **no two of one harness named alike** — a Claude and a Codex
Profile may share a name, the harness's mark telling them apart. Both are
checked **at the press, against every live Profile** whichever device wrote
it, and which of the two refused a save is read off what was being saved — a
Profile with a name can only have hit the second, and one without a name only
the first. A pair that arrives alike by replication was pressed on two devices
apart, and is kept and drawn two alike.
**An unnamed one reads as nothing wherever the harness and the model say
enough**, which is most of the places a Profile is read: the pairing rows of a
harness with one account, the second line of the Agent run card, the Brief's
three pairing facts, and the settings card, which reads as the harness's mark
and the harness's name with no dash after it. Where a name has to be shown it
reads **Default** — a picker holding two accounts of one harness, where the name
is the difference between the rows. It is a word for a blank rather than a
Profile anything falls back to: there is no default Profile, exactly as there is
no default model. And a session run under one writes no name into its record, so
a finished run draws as the harness and the model alone — which is how a record
from before Verkstead wrote the name down already drew.
**A Profile is a Replicated record** ([ADR-0028](docs/adr/0028-records-are-the-clusters.md)): its name, its harness, its models and its memory switch, under the uuid every reference to it names, with an `updated_at` and a deletion stamp — so **a removal is a deletion stamp**, kept, and nulls every Pairing that named the uuid on its way. **The account's paths are a binding**, a record of their own per Profile per device, keyed `<uuid>/<device>` and written only by the device it names: this device's binding is what a session here is run as, and a record this device holds no binding of is run from a copy of the account fetched from a device it is bound on. At the switch every device's own Profiles became records under the uuids they already carried, and each device's paths its binding. **Nothing merges two Profiles**, so in a cluster a device names its own unnamed Profiles after itself — the name the Devices section draws it under — **once**: at the switch where it already has members, and otherwise in the write that records its first member, whichever side of the link it is on. Its own is a record it holds a binding of; every unnamed one takes the one name whatever its harness, and a name already taken is no bar, the rules being the press's. A device in no cluster leaves its unnamed Profiles unnamed, and a name the human clears afterwards stays cleared. **Becoming the cluster's**: a device with no binding running from a copy built from the replicated login. The `cluster-owned-records` roadmap lands it.
**A cluster's Profiles are one list on every device of it.** The records and
the bindings **replicate** like every Replicated record: each device serves its
whole table of both on the records route behind the **Member Gate**, and pulls
each member's at the start, whenever a member says its Profiles moved, and
whenever the membership moves — so a Profile made on one device is in every
device's Profiles section and pickers, bound there or not. **Every Profile is
named by its uuid** (ADR-0028): a Pairing, a Repo's memory of what it was last
grilled with, a steer, a Transfer, the peer routes and every Conversation name
one by it, and it is the same uuid on every device. A member that is not
answering keeps every record this device holds of it, and a device unlinked
takes nothing with it, a record being the cluster's. A member too old to serve
the route is a line on its Devices row naming both releases, and its Profiles
are absent here until it updates.
**The mirrors retired into records.** A member's Profile that a device held as
a **mirror** — a row of its own `profiles` table marked with the device it was
at home on — was written down at the switch as that Profile's record and its
home's binding, stamped older than anything, so the home's own record wins the
first pull. A mirror held from before the uuids carries a provisional uuid of
this device's minting, with the device and the id it had at home beside it, and
this device's own Profiles numbered before the uuids keep where they were minted
and the id they had, which is the same pair said from the home's side. **The
pair is the bridge**: until the home's record arrives carrying it, the
provisional mirror is in no list and its Pairings hold; once it arrives, the
provisional uuid is rewritten to the record's in everything that named it, the
account copy under the Data Directory included — so every Pairing survives the
switch, whichever device updates first.
**No device is drawn on a Profile's row**, on the settings card's own line or on
any pairing picker: a Profile has no home to mark, and two alike that arrived by
replication are drawn two alike.
**The card carries a line per device instead**, in a cluster: this device first,
then every member as the Devices section lists them, each saying how that
device runs the Profile — **bound**, at the paths its binding holds in the
harness's own shape, or ***runs from a copy*** where it holds none. Every device
draws every device's line off the bindings it holds, so a member not answering
keeps its line, dimmed, from its last binding, and a member unlinked loses its
line whatever binding it left behind. These lines are the only place a device
is named on a Profile, and none of them is edited from another device: a
binding is written by the device it names, and this device's own is what the
form in the pane the card opens rewrites. A Verkstead in no cluster draws no line
at all.
**And a session runs under a Profile not bound here wherever it is drawn**, the
account being fetched before each launch from the first device it is bound on
whose binding holds a login and that answers — see **Account mirror**. Nothing
about that machine's paths is judged here: they belong to that filesystem, and
what a session is given is the copy. The memory store is synced with that same
device, and the login written back to it as the session ends.
**Which does not make such a Profile unbreakable; it makes it break over other
things.** Brokenness is answered **per device**, per read, for every Profile —
one bound here against its own paths — and for one bound elsewhere the question
is the two that would stop a launch here, asked **in the order a launch would
meet them**. **No device it is bound on with a login is reachable**, which is
this device's own reading of its membership — the reading a machine is drawn
unreachable off in the sidebar — and **names no device**: what is missing is a
source, any of them. A binding whose account holds no login is no source,
which is what a Claude login in the macOS Keychain comes to, and a sign-out
there with it; the fix is a login on that machine. **Except where the harness
needs no login**, which is OpenCode alone: its free models answer with no
credentials, and a provider key it holds is in its store — so an OpenCode
account without one has not logged in rather than lapsed, and every binding of
it is a source. **What a copy runs is not always what the bound device runs**,
though, and the one place the two part is a local model server: opencode looks
for LM Studio and Ollama on a loopback written into its own binary, which inside
an **Annex** is the box's rather than its **Keeper**'s, so a copy is pointed at
its own Keeper instead and an origin the bound device named does not cross the
link (ADR-0011). A session whose model is somebody else's also does without
opencode's own provider for as long as it runs, so the free models above are not
what such a copy falls back on; where its model cannot be reached the session is
refused by name rather than run on something else. Claude, Codex,
Grok and the Antigravity CLI have no credentials but that file, so theirs keep
the rule. And a Claude login kept only
in a Mac's Keychain runs no session even there: every Mac session is refused
the Keychain (ADR-0011), so it reads as signed out, and the card's login, which
writes `.credentials.json` into the account, is the fix there too. **Or the harness is not on
this machine**, which is the onboarding probe's own question answered in the
onboarding probe's own words, rather than a second vocabulary for one fact.
**Or it is there and is an older release than Verkstead runs**, which today is
an opencode 1.x: the 2.x port took the model off the launch line, moved the
store's tables and stopped the login being a file, so a session started on one
would come up and fail somewhere strange minutes later rather than at the
launch. Read off the harness's own `opencode --version` when a press is about
to start a session, remembered from that press the way a sign-out is, and
pointing at setup, which is where an install is updated; the next press asks
again, so an install updated in between is a press that goes through. It is
asked per harness rather than per Profile — a release is a fact about the
install, and a session under a Profile bound anywhere runs on this machine's
own binary — and a harness that answers with no version in it is no finding at
all.
**Whether an account holds a login is its binding's to say**, and the
device bound on it is the one that looks — at every read of its Profiles, at its
start, and as a login written back lands — writing it on its binding where it
moved, which replicates. The binding says what is there and only what is there;
which harness needs one is every device's own reading of the record. **Where it
looks is the harness's own place for a login**: the file for four of them, and
for OpenCode a `credential` row in its store, asked by one read-only query —
opencode 2 writes no `auth.json` at all. On the device it
is bound on an account with none, of a harness that needs one, says *it cannot
be used from another device*, which is a note rather than a trouble: it is
perfectly runnable there, the Mac Keychain's Claude login above aside. An
OpenCode account with none says nothing of the kind.
**Refused rather than hidden.** Neither takes the row out of a picker or out of
the Profiles section, and a Conversation paired with one reads as paired with a
**broken** Profile rather than as one nothing was picked for: a row saying why
it cannot be run is something to go and put right, where a row quietly missing
is a human looking for a Profile they know they saved. What they do refuse is
the **Start**, **by name and before anything starts** — the refusal carries what
the row carries, so the sentence at the press is the sentence already on the
row.
**An edit or a removal is a local write on whichever device it is pressed**,
which replicates — there is no home to relay it to, and a device that is not
answering stops nobody saving. Both uniqueness rules are checked at the press
against the whole table, so a name taken on another device is refused here in
the words any clash is. **A save over a Profile not bound here writes the
record alone**: its paths are other devices', so the pane says the paths under
the form are another device's and the save leaves them alone, and binding this
device is a press of its own. A removal is a deletion stamp, and every device
that pulls it nulls the Pairings on it that named the uuid — a Profile removed
on one device leaves a Conversation on another reading as one nothing has been
picked for.
**Removing one is always allowed**, and it is a delete rather than an
unregistering: a Profile is a way in to an account, so one the human is finished
with is one Verkstead should stop holding. Every Conversation that had chosen it
is nulled out of — both halves of the Pairing, and the memory its Repo kept of
what it was last grilled with — so the picker that named it reads as one nothing
has been picked for. A session already running is untouched, having in hand the
account it launched under; the next session that Conversation would start finds
no account and starts nothing, and a **Steer** is how the human picks another and
carries on. What has already run goes on saying so, a session's record holding
the Profile's name rather than a pointer to its row.
_Avoid_: account, identity, persona, agent config, default profile (**Default**
is what an unnamed one is *called*, not one anything falls back to)

**Built Root**:
What a session is given of its **Agent Profile**'s account, whatever the
harness: the `~/.claude` a Claude session runs in, the `~/.codex` a Codex one
does, the `~/.grok` a Grok Build one does, the `~/.gemini` an Antigravity CLI one
does, and the config and data directories under `~/.config/opencode` and
`~/.local/share/opencode` an OpenCode one does.
Each is a directory of Verkstead's own at `homes/<id>` under the Data
Directory, emptied and made again as each of the Conversation's sessions starts
— except while something of the Conversation is still running in what would be
emptied, which the next session or terminal is given as it stands instead. That
is the root on Linux, where emptying it would unmount what is joined into the
running session, and on a Mac and on Windows the `homes/<id>` directory too,
which holds every root of the Conversation and is what a launch there would
delete. A Codex terminal beside a Claude session has a root of its own, and
builds it.
**One rule for every harness, in four parts**, each harness's own files filling
them:
**The login, linked**, so a login or a token refresh from inside lands in the
account: Claude's `.credentials.json`, `auth.json` for Codex and Grok Build,
and for the Antigravity CLI the file agy falls to where its keyring
is unreachable — which inside a sandbox it is made to be, on every platform.
An account with no login gets none.
**OpenCode's is not a file, so it is lent rather than linked.** opencode 2
keeps its credentials as `credential` rows inside the store in its data
directory and writes no `auth.json` at all. With the memory switch on the
session has that store itself, credentials and all, and there is nothing to
lend; with it off the store is the root's own and starts empty, so the login
goes in through the harness's own `opencode auth export` and `auth import` —
export from the account, import into the root — and comes back out the same way
as the session ends, which is what carries a login the human made *inside* a
session to the session after it. Both halves run with `--standalone`, so
neither reaches the background service opencode talks to by default; what
`export` prints is secrets and reaches no log, record or refusal. A lend that
fails starts the session anyway: OpenCode needs no login, and a session with
none says so on its own screen.
**The memory store, joined read-write only where the Profile's memory switch
is on**, and made in the account first where missing. Claude's is two entries
under `projects/` — the Repo's main checkout's, which holds Claude's memory of
the Repo, and the Worktree's, where the session's transcript is written — and
no other repository's. Codex's is `sessions/`, where its rollouts go, and
`memories/`. Grok Build's is `sessions/` and `memory/`. The Antigravity CLI's is
`conversations/`, `brain/` and `conversation_summaries.db` under
`antigravity-cli/`, joined as one. OpenCode's is its
whole data directory, because the database in it runs in write-ahead-log mode
and a session given the one file would be writing a log the account never sees;
its login is in that database too.
With the switch off each of those is the root's own and empty — and for
OpenCode empty is where it starts, the login being lent into the store it makes
there rather than linked in beside it.
**A configuration file Verkstead writes**, carrying only what the account's
own says about reaching a model. Claude's `settings.json` holds the key that
skips the bypass-permissions consent, and the account's `apiKeyHelper` and
`env`. Codex's `config.toml` holds `model_provider` and `model_providers`.
Grok Build's `config.toml` holds `model`, `model_providers`, `auth_provider`,
`auth`, `grok_com_config`, and where models are listed and reached out of
`endpoints`. OpenCode's `opencode.json`, the only file in its config
directory, holds `provider`, read from `opencode.json` or `opencode.jsonc`.
**And OpenCode's holds one thing no other harness's file does: the model the
session runs**, under `model`, because opencode 2 takes none on its launch
line — so the Pairing's model is a key of this file or it is nowhere. The
account's own `model` is not carried, as none of the rest of its configuration
is: what a session finds there is the Pairing's.
The Antigravity CLI's `settings.json` holds `modelProvider`, `customModelsConfig`
and `gcp`; what a session needs of agy's settings goes on its line as a
session-only `--settings`, never into the account.
Nothing else of the account's configuration goes in: no hooks, plugins,
permissions, rules or MCP servers. It is not written back. **An MCP server the
Conversation attached does go in**, and is the one thing a root holds that is
neither the account's nor found: it is declared in `config.yaml` and written the
way the configuration file is — see **MCP server**. A Conversation that attached
none leaves the root with no MCP server at all, which is every root there was
before there was such a declaration.
**The settings page's Instructions text, written as the file that harness
reads** for its global instructions: `CLAUDE.md` in a Claude root,
`AGENTS.md` in a Codex or a Grok Build one, `AGENTS.md` in OpenCode's
config directory, and `GEMINI.md` in an Antigravity CLI one, beside its
`config/` rather than inside it. Verbatim and alone, with no heading over it and no line
saying where it came from, and written rather than joined the way the
configuration file beside it is — Verkstead's own, never the account's, and
nothing of it written back. The account's own such file is left out with the
rest of how the human works, and this stands in its place; a text nobody has
typed is no file at all. See **Instructions**.
Beside a Claude root, in the profile, `.claude.json` is a **copy** of the
account's. The copy has the account's MCP servers taken out — a declared one the
Conversation attached is Verkstead's to write and goes in beside it rather than
into it — and the Repo and the Worktree seeded as trusted. Codex's trust is said
on its launch line instead. Everything else of an account is absent: plugins,
commands, agents, skills, rules, the account's own global instructions file,
history, databases outside the store, and whatever a harness adds next.
**What a session changed is carried back as it ends**, on all three platforms.
A login the session replaced, rather than wrote through, is written back over
the account's own; one still the same file as the account's is left alone; and
a login made where the account had none is handed to it. A Grok Build login on
Linux is the one copied rather than linked, because grok saves it only by
renaming a file over it and a bind refuses that; it is merged back by login
scope, the way the `.claude.json` copy is. The `.claude.json` copy is merged rather than
written back whole: only the keys and `projects` entries the session changed
reach the account's file as it is by then, the account's MCP servers are never
touched, and a session that changed nothing leaves the file exactly as it was.
**A session's transcript is read where it really is on the host**: in the
account's store when memory is shared, and in the root under `homes/<id>` when
it is not. On Linux the root's joined store is a bind inside the session's
namespace, so on the host the account's directory is the only place that log is.
What a Profile stores, and how the setup wizard finds an account, do not change:
a Built Root is what a session is *given*.
_Avoid_: account home, joined account, claude home, mounted account

**Account mirror**:
What a device holds of the account of a Profile **not bound** on it, so that a
session can run here under that Profile — one that *runs from a copy*: the files a
**Built Root** is made of, and nothing else of it (ADR-0020). The record replicates
and the account does not — so the login, and whatever the written configuration is
composed from, are fetched from a device the Profile is bound on into a directory of
this device's own and the root is built out of that, exactly as it is built out of
an account on this machine.
Nothing downstream of the launch knows the difference: the four parts, the trust
seeded into the copied `.claude.json`, the launch line and the model are what they
already were.
**Becoming the copy under a cluster-owned Profile** ([ADR-0028](docs/adr/0028-records-are-the-clusters.md)): the login is replicated, newest write wins, published by every device the Profile is bound on at launch, at ending and on the refresh schedule, so a quiet device blocks no start and nothing is fetched from another device. The `cluster-owned-records` roadmap lands it; what follows is the mirror as it stands.
**Per Profile, under the Data Directory**, named by the Profile's uuid —
which is what makes the Windows rule hold by construction: a session's profile is
under that same directory, so the hard link that joins the login in never crosses
a volume, and the refusal for an account on another volume cannot fire for a
mirror.
**Fetched before each launch**, never kept: a login refreshed on the device it is
bound on since the last session is the one this session has to be given, and a
mirror gone stale would sign a session out for no reason anybody could see. What
that device sends is written over what is there — beside and renamed, so a session
already running keeps the file it started with — and every file of the allowlist
it did *not* send is taken away, a sign-out there being a mirror with no login in it.
**And it goes when the record is removed**, which is the last thing on this
device that says whose login it holds: a Profile the human removed anywhere
takes the directory with it rather than leaving a member's login here with
nothing pointing at it.
**Only the allowlist travels.** The login as the harness wrote it, and the
configuration composed the way a root's is: Claude's `settings.json` filtered to
what reaches a model, its `.claude.json` without the MCP servers *or* the
`projects` entries — those being every repository the human has run claude in,
their paths and their history — and each other harness's `config.toml` or
`opencode.json` filtered the same way. No plugins, hooks, rules, skills, global
instructions file, or any other repository's transcripts. The memory store is not
on the list: it is joined rather than composed, and is carried entry by entry on
its own terms — see **Memory sync**.
**An OpenCode mirror carries its `opencode.json` and no login at all**, and
that is what its login being rows in a store comes to: a store is not a file an
allowlist can carry — it is the memory channel's, whole and with its
write-ahead-log siblings. So nothing of an OpenCode login crosses on *this*
channel in either direction: a session that logs in gives its login back to the
mirror it ran from, where the session after it under that Profile finds it, and
the device the account is bound on is told nothing. Which is the same door a
local account's login goes through — see **Built Root** — asked of the mirror
instead.
**The memory channel is another matter, and it is the credentials' own file it
carries.** A Profile sharing its memory syncs that store whole, rows and all, so
a login does cross a link — see **Memory sync**. Within one Account: its own
store moving between its own sessions and its own devices, under a switch the
human turned on, and never one account's credentials reaching another's. Nothing
blocks it and nothing relies on it: memory is optional, capped and
newest-whole, and the session that has no login from it is the session the
`export`/`import` pair is for.
**A member's own call rather than the viewer's**: a bound device answers it at
`/api/peer/v1/profiles/<uuid>/account` on the **Peer Listener** behind the
**Member Gate**, by the uuid the Profile has on every device, and only for a
Profile bound there — one it runs from a copy of is an account on a third
machine.
**A bound device that is not answering starts no session**, and says which
machine: a session launched under an account nothing fetched is one that comes
up logged out with nothing on the Timeline saying why, so the refusal goes in
the session's Capture naming the machine — the first one asked, where none of
the devices bound on it with a login answered. Which is the backstop rather than
the reading: a Profile with no such device reachable is **broken** on the row
long before anybody presses anything, and the press is refused there — see
**Agent Profile**. This is what catches a machine that went away between the
two. **A device that has left the cluster is not asked at all**: only the device
a binding names ever writes it, so one an unlinked device wrote stays in every
database for good, and dialling it would be a refusal naming a machine nobody
can reach, said in front of the gap that is really there. It is passed over, and
a Profile bound on nothing but departed devices reads as bound on none.
**A login whose refresh token has run out is no login.** Claude writes the day
its refresh token stops beside the token, and a login past it is a file and
nothing more, so a device bound on it reads its account as holding none: its card
offers Log in, and its binding tells the members there is nothing to fetch.
**And a sign-out found here is told there.** The device the login is made on is
the one device that cannot see it — its file is still there and its harness may
call it fine — so a session here that signs out tells it, at
`/api/peer/v1/profiles/<uuid>/account/signed-out`, naming the login that came down
by its hash; that device marks the Profile signed out, and its card offers Log in,
only where its own login is still that one. A login made there since is the fix
having already arrived.
**And a Profile can be set up on this device instead** — *Set up on this
device* on the pane of one not bound here, a press of its own rather than a side
effect of a save, which writes this device's binding at paths typed for this
machine. From then on it is this device's own account, its login made here; the
other devices' bindings are theirs and stay. It is the way back for a Profile
whose only devices are off for good.
**And the login is written back as the session ends**, at
`/api/peer/v1/profiles/<uuid>/account/login` on the same listener behind the same
gate. It is the one file of a root a session genuinely changes — the harness
refreshes its OAuth pair as it works — so an account lent out and never written
back would be one signing itself out a session at a time. What the session left is
read off the mirror once the ending has written everything back into it, and the
device it was fetched from writes it **in place over the account's own file**, which is how a
local session's ending writes one: whatever else is a name for that file — a
session running there has it linked into its root — is a name for what arrived.
Nothing else of a root goes back, the rest being Verkstead's own or the human's
and no session's to change. A **Terminal**'s ending goes the same way, a human who
logged in at that shell having logged in to somebody else's account.
**Only what changed travels**: a login the session replaced, or made where the
account had none, goes back whole; one still exactly what the account holds is not
sent at all. Which is the three cases a local ending already tells apart. *What
the account holds* is what this device last knew of it — fetched, or written back
by an ending since — rather than what this one session's fetch brought: two
sessions share the one mirror, and the first to end writes what they both
refreshed.
**And only over the login it replaces.** The login travels naming that one, and
the device the account is on writes it only where its own login is still it,
keeping a login made or refreshed there since and answering that it did. A
refresh token is spent as it is used, so of two machines refreshing one login only
the first holds a live one: a session that signed out on a token rotated away
under it has nothing worth sending, and writing it anyway put a dead login where
every launch after it would fetch one. Two machines refreshing one login at once
may still sign one of them out; that is accepted rather than locked against —
nothing is merged and nothing is held — and reads as the Profile being broken
there, the fix a login on a device it is bound on. Lending a Profile out
exclusively was rejected as a lock nobody asked for.
**And a device that has gone away by then is said rather than swallowed**: the
mirror is left exactly where it is, nothing retries, and the Conversation's
Timeline carries a **Notice** saying the account was not written and naming the
machine. The next session on that device may find itself signed out, which is worth a
line rather than a silent loss.
_Avoid_: account copy, cached account, synced login, borrowed account

**Memory sync**:
What carries an **Agent Profile**'s memory store to the device a session is
running on and back again, where that Profile is not bound on it and runs from a
copy (ADR-0020). The **Account mirror** carries what a **Built Root** is *made*
from; this carries what it *joins*, and the two together are what makes a
session run from a copy the session it would have been where the Profile is bound.
Before launch, what the account remembers of this Repo and of this Conversation on
the device it was fetched from is written into the mirror; as the session ends,
what the session wrote goes back to that same device.
That is what makes a session run on B readable on A afterwards, and what a
harness's own resume stands on after a **Transfer**.
**Becoming union in and fan out** ([ADR-0028](docs/adr/0028-records-are-the-clusters.md)): this Repo's and this Worktree's entries pulled from every reachable device before launch, the newer file winning, and what the session wrote pushed to every reachable device after, nothing deleted anywhere, OpenCode's one database taken newest whole. The `cluster-owned-records` roadmap lands it; what follows is the sync as it stands.
**The memory switch holds on a copy.** Switched off, nothing syncs in either
direction and the session starts on an empty store, exactly as it does where the
Profile is bound.
**A label apiece, and each machine names its own path.** A memory store is keyed
by the path a session ran in wherever it is keyed by anything, and every one of
those paths is a different string on every machine. So nothing crosses the link
but the part of the store — the Repo's entry, the Worktree's, the sessions, the
memory files, the data store — and the files under it, and each device joins
that word onto a directory of its own. Which is the whole of the path rewrite,
done twice rather than sent: the name is computed by the harness's own encoding
on both ends, and a name computed any other way is a second entry rather than
the same memory.
**The unit is the smallest one each harness's store has.** Claude's is the two
entries a Built Root already names, one for the Repo and one for the Worktree.
Codex's is its memory files whole, and out of the one flat directory of
rollouts it keeps for every directory it has ever run in, the ones whose session
was working in a Worktree of this name — the Worktree being called the same
thing on every machine of a cluster and at a different path on each. Grok
Build's is the same, its session directories picked out by the ids Verkstead
named them with, and not its index of the whole store. OpenCode's is the one
database Verkstead pins every session it runs onto, with the two siblings SQLite
keeps beside it — the store runs in write-ahead-log mode, and one carried
mid-session a file at a time lands at whatever state was last folded into it,
older and silent about it. **What an account at rest looks like is the
platform's answer and not opencode's**: on a Linux opencode folds the log back
in as it exits and takes the siblings with it, so an account at rest is the one
file; on a Mac it folds it in and leaves them, so the log is there and empty;
and on a Windows it does not fold it in at all, so the log is most of the
conversation sitting there beside the database. Which is why all three are
asked for, an empty one costs nothing, and a missing one is nothing to carry
rather than a failure. Not the data directory around it, which also holds
whatever other channel of opencode the host installed and three things of the
sending machine's own, each left off deliberately: its logs, which record every
run's command line and so the Brief with it; its snapshots, a git repository per
directory keyed by the absolute path and borrowing that directory's own object
store, so a copy on another device points at nothing; and its shell history,
keyed the same way. **And the login is inside what does cross**, the credentials
being rows of that database — see **Account mirror**, which carries none, for
what that is and is not.
**And OpenCode is the one harness whose unit is not this Repo's.** It keeps a
row per session in that one database rather than a directory per working
directory, so what crosses carries the sessions of every repository the human
has run it in, and the file is the smallest thing there is to carry. Going
narrower means reading and writing rows of a schema that is opencode's own and
moves between releases, which is the dependency the records reader deliberately
does not take — it is allowed to stop reading where this would have to go on
writing. So the bound on a store is what stands in front of a big one.
**One column of one row is the exception**, and it is an arrival's rather than a
sync's: the session a **Carried Conversation** is resumed as has the directory
its row records brought onto this device's Worktree before the harness starts,
because opencode resumes a session where that row says. It is written the way
everything else here fails — a store whose shape this build does not recognise is
left alone and the resume falls through — and nothing else in the database is
ever written.
**Which path each part is named off is two different answers.** The Repo's goes
through the match across devices — see **Repo**, where origin then name is the
rule — and **no match is an answer**: there is nothing of that Repo to pull, the
session starts without it, and the Timeline says so rather than the launch being
refused. The Worktree's is named off the Data Directory instead, a Worktree
living under one rather than under the Repo: the bound device joins **its own**
worktrees directory onto the same stem this Worktree carries, which is the path
it would have used for this work and is what leaves the transcript findable when
the work comes home.
**Except where its own store says otherwise**, which only Claude's is keyed finely
enough to say: a checkout keeps the name it was cut under for good, so a branch
renamed after one of the two was cut leaves the stem naming an entry on the bound
device that holds nothing of this Conversation. So that device names the Worktree's
part off whichever entry of its store keeps this Conversation's newest session's
log, falling back to the stem where none does — the asking device going on naming
the entry the session it is about to launch will write under. The one thing about a
part the two ends name differently on purpose, and what makes a carried Claude
conversation cross in both directions whatever each machine calls its checkout.
See **Carried Conversation**.
**A member's own call rather than the viewer's**, beside the account's: the bound
device answers at `/api/peer/v1/profiles/<uuid>/memory` on the **Peer Listener**
behind the **Member Gate**, and takes what the session left at
`/api/peer/v1/profiles/<uuid>/memory/left`. A press rather than a path each way,
the question being three facts about the asking device's side and one of them a
list.
**Only what changed travels back**, which is the account mirror's rule for the
login: what came down is remembered by a fingerprint apiece, and a file still
exactly as it arrived is not sent. **Nothing on the bound device is deleted** — a file the
session took away is not a file it asked the account to lose, and the rest of
that store is the human's own work in other repositories.
**Best effort rather than a gate.** A bound device that will not answer is a session
that starts on an empty store with a **Notice** saying so, where one that
will not answer for the *account* starts no session at all: a session with no
memory comes up new, and a session with no login comes up logged out with
nothing saying why. The same at the end — what could not be written back is a
line on the Timeline rather than a retry.
_Avoid_: memory mirror, transcript sync, store copy

**Pairing**:
An Agent Profile and one of the models it lists, chosen together, and what a
session is actually launched under. Neither half runs anything alone: the
Profile says which account, its list says what that account can launch, and a
session runs one model. Offered as one flat list wherever it is picked — a row
per Profile-and-model combination — because the counts are small and a
two-stage pick would cost a tap every time. There is no default model
anywhere, so an unpaired Profile is half a choice and reads as none.

**How one reads is one reading, everywhere the workbench says who runs a
session**: the harness's brand mark, the harness's own name, the model's own
name, and the Profile's name after an em dash — "Claude Code Fable 5 — Work".
The name is said only where it is what tells two of them apart, which is a
harness with more than one Profile saved; a harness with one says "Grok 4.6" and
stops. The harness's name is dropped where the model's own has already said it,
so an OpenCode account on minimax reads "OpenCode Minimax M2.1" and a Grok Build
one does not read "Grok Build Grok 4.6". It is **composed** out of the
recorded facts rather than written down per Pairing — the harness, the model id,
the Profile's name — so a Profile saved a year ago reads the way one saved today
does, and an id this build has not learned the name of reads as the id, which is
legible where a blank would not be. **And a finished session's reading names
the harness's release where its record holds one**, on the harness's own word —
"OpenCode 2.3.0 Minimax M2.1" — a release being the harness's version and
nothing else's, so the harness's name is never dropped where there is one to
hang on it. Which release ran a session is written down as that session's
Event opens, beside the harness, the model and the Profile's name, because an
install is upgraded under Verkstead's feet and what ran is knowable then and
not afterwards: it is what makes a behaviour measured off a transcript — an
escape shape, a store schema — attributable to a release later. OpenCode is
the one harness whose release Verkstead reads, so every other session's record
names none and its reading says none. Every site shares it: the four pairing
pickers, the second line of the Agent run card on the Timeline and the details
pane it opens, and the Brief's three pairing facts. The pickers are drawn by
hand rather than as a `<select>` for one reason — an `<option>` holds text and
no mark.
_Avoid_: profile choice, model selection, profile+model, combination

**Grilling Pairing** / **Implementation Pairing** / **Review Pairing**:
The three roles a Pairing is used in — the grilling session, the implementation
work, the wrap-up's review — of which a Conversation fixes the ones its
**Process** uses before the work starts: all three for Develop, the second and
third for Review and Tinker, the second alone for Investigate and Fix Merge
Issues. They are roles rather than kinds of Pairing: the same Profile, even the
same model, may fill all three.

**Which roles there are is the Process's** (2026-11-22): each declares them in
its manifest by name and label, marks the one that **builds**, and says which
of them offer the row that runs no session — see
[ADR-0030](docs/adr/0030-plugins.md), *Process*. These three are what the five
Verkstead ships declare, and nothing but a plugin's Process names anything else;
a role is a word from the store up, so a name nobody has used before is a role
with a Pairing memory of its own the first time something is picked for it.

The first line between the three roles is planning against building: the
grilling session's tail — writing the handoff, the backlog or the roadmap — is
the Grilling Pairing's, and the Implementation Pairing drives what builds.
Distinct accounts are why an inline implementation is a fresh session rather
than the grilling session carrying on.

The second line is reviewing against fixing. The Review Pairing reaches exactly
one kind of session — the wrap-up's review, including the fresh one that runs
after a split-out backlog is built — because reviewing is a fresh set of eyes on
what was built. Every other session a wrap-up dispatches is the work itself
carrying on and runs under the Implementation Pairing: the check fixes, the
comment responses, the follow-ups, and the session sent for a missing pull
request.

**A review with no Pairing of its own runs under the Implementation Pairing**,
which is the one place a role reaches past itself for an account. Not a default
— the picker is answered before the work starts, and a Conversation started
since has one — but the two ways of arriving at a wrap-up with the role never
picked: a Conversation from before the role existed, whose pickers froze when
its work started, and a Draft steered into a state that settles only what
builds. Both were reviewed by whatever built them before there was a Review
Pairing, and a wrap-up that would not review them at all is one waiting for ever
on a review nothing can start. **No review** is not this and never falls back:
it settles the review rather than leaving it unpicked, which is the whole
difference between the row and an empty picker.

One picker offers a row that is not an account: **No review**, on Develop and
Tinker. Picking it is a choice like picking a Pairing — it satisfies readiness,
freezes when the work starts, is remembered per Repo and inherited by a stage —
and what it settles is that the role runs no session at all. An empty picker is
not that: the two leave the same thing unchosen and only one of them lets the
work start. The Review Process offers no such row, a Review without a review
being Fix Merge Issues.

**No grilling is retired** (2026-09-25). It took the Brief straight to an inline
session primed on the Brief alone, and what it was for — work the human wants
without an interview — is the **Tinker** Process now. A skip a Repo remembers
for the grilling role is silently not applied, exactly as a remembered Pairing
whose Profile has broken is not. The button reads **Start work** whichever
Process the Conversation starts on.

**No review** settles the wrap-up's review the moment it looks, with no
session and nothing on the Timeline, and everything else runs exactly as it
always does: the checks fixed until two fix sessions in a row push nothing, what
is said on the pull request answered in batches, Done once the suites are green.
With no review there is nothing to split findings out of, so the one path back
down the ladder never opens from a wrap-up like this.

Every one the Process uses is **fixed when the work starts**, alongside the
branch, the base commit and the Brief — grilling for a Develop Conversation, and
whatever its own Process starts for any other. What runs the work is settled
before the work begins rather than swapped underneath it — and the
implementation and review ones are used long after that, which is exactly why
they are not left changeable until then.

Each Repo **remembers the last set it was grilled with**, so a new
Conversation on it arrives with every picker already filled. Written at grill
start, from what the Conversation is actually running under; remembered
server-side rather than in a browser, because the workbench is answered from a
phone as readily as from a desk. A prefill and not a lock: it is the human's to
change before pressing, and what they changed it to is what gets remembered
next. A remembered Pairing whose Profile has broken, or which no longer lists
the model, is silently not applied — an unchosen picker, exactly as a Repo with
no memory would have given.

**A Repo that has never been grilled is prefilled too** (2026-09-12) — one with
nothing remembered for any of the three roles, a remembered skip counting as
memory; a Repo remembering even one role gets its memory and nothing else. Its
pickers take, role by role, the Pairings of the **last Conversation to start
work** anywhere in the workbench — started rather than drafted, so a draft's
half-filled pickers never count — and, where that role was left empty, picked
away or no longer usable, the **platform default**. A skip is not carried to
another Repo: a brand-new one silently skipping its interview on the strength
of somebody else's work would be a surprise. The platform default is the one
place Verkstead names a model on nobody's behalf: the first harness with a
Profile saved, in the order Claude Code, Codex, Grok Build, OpenCode, Antigravity
CLI; that
harness's unnamed Profile, or else the earliest saved; and the harness's
frontier model for the grilling and its value model for implementation and
review — Fable 5 and Opus 5 on Claude Code — or the first model the Profile
lists where it does not list that one. Every candidate is judged as a
remembered Pairing is and falls one step when it fails, down to the empty
picker; nothing hunts further back through the history or across other
Profiles. Read, never written: nothing lands in the Repo's memory until a
Conversation on it actually starts, so the memory still says only what the
Repo was grilled with. Opening or creating a repo, and every Repo registered
before this, arrives the same way.

**The compose page reads the same memory off the Repo**, so the picker it draws
for each role the Process uses stands on what a created draft would have
arrived showing, before anything is created — read again whenever the repo is
switched, another repo being another answer. Shown rather than held: a picker
still on the prefill sends nothing when the Conversation is made, and what
fills it is the server's own prefill doing what it always does. One the human
touched is theirs, and a switch leaves it alone.
_Avoid_: primary/secondary profile, planner/worker, grilling agent, grilling
profile (the Profile is half of it)

**Agent**:
The one control on the composer that settles who runs the work — the last of the
three the setup row reads, **Repo**, **Process**, Agent, on the compose page and
a saved Draft's composer both. **Its shape is the Process's.** Where the Process
uses several roles it is a trigger dropping a panel, the Repo option's own
pattern — one flat card of controls rather than a modal, two shapes in one row
being two things to learn — holding a picker per role stacked under its name:
Grilling, Implementation, Review for Develop. Where the Process uses one role it
is the flat Pairing dropdown itself, labelled *Agent* and wired to the
Implementation role, and no panel is drawn at all. Which roles a Process uses and
which shape it takes is one table the web reads, ADR-0020's own, so a Process
arriving later is a row added rather than a branch. With only Develop landed the
panel is the shape every draft gets.

**The trigger reads the Implementation Pairing**, in the short form a closed
pairing control has always read — the harness's mark beside the words, which is
why the words leave the harness's name to it — and then ` +1` for each other role
the Process uses that is picked onto a different Pairing, which is the Repo
trigger's own convention for the companions it counts. A role picked away and a
role on the same Pairing add nothing, there being nothing to say about either.
**Not chosen** stands while any role the Process uses is empty, so the trigger
says what the start press will refuse on.

*Agent* is the trigger's own label and nothing inside is renamed: the pickers
keep the role names, which the tests, the Brief's setup facts and the Steer form
all speak. Nothing about the choices themselves moved either — each picker saves
itself the moment it is touched, says its own refusals where it stands, and
stands on the per-Repo memory and the platform default exactly as it did in the
row, both of those being keyed by role.
_Avoid_: agent picker, profile pickers, who-runs-it dropdown

**Direction**:
How a Conversation's work gets built — **inline**, **task list** or **roadmap**
— picked by the human on a Proposal's own Set, never anywhere else. One of the
three and never a mixture: the choice is which pipeline runs the work, and a
Conversation that had picked two would be two pieces of work.

The pick informs the agent; the agent's signal moves the machine. A pick is
delivered to the grilling session with the rest of the Response, and what
proceeds from it is that session producing the picked Direction's artifact — the
handoff for inline, the committed backlog for a task list, the committed roadmap
for a staged one — and then giving its **Done signal**, which is checked against
that artifact. Verkstead moves on the signal, never on the answer itself and
never on the artifact alone, so between pick and signal the session may come
back with another Set instead, whether or not the artifact is written, and a
later Proposal's pick supersedes: the latest pick is the one the signal is
checked against. The answered Set is the record of the choice — no Event of its
own, and no state to sit in. See ADR-0008, and ADR-0018, which revises its
second half.
_Avoid_: mode, strategy, plan, execution path

**Proposal**:
The grilling agent's closing move: a recommended Direction and the reasoning
for it, carried as a block on a Question Set. What can end a grilling rather
than continue it — no button anywhere ends one. Ordinary grilling Sets carry
none, and at most one Proposal is ever in flight.

A Set carrying a Proposal is drawn with the Direction chooser on it: the
Directions its interview offers — all three unless the Process declares fewer
(Set 1765, Q27), stamped on the Proposal as `offers` by the server as the Set
arrives — the recommendation marked and never preselected, the rationale beside
them, and the chooser itself saying what picking does. One Direction offered is
no chooser at all: a tick that accepts the Proposal with it. A recommendation,
a pick or a Done signal over a Direction not offered is refused, naming the
ones that are.
Picking a Direction accepts the Proposal. **Every other way of answering sends
it back**: an answer in the human's own words, questions left open, anything
without a pick. That is how the human disagrees, and it is the whole way back.

Accepting is soft either way: the whole Response returns to the session that
proposed, which judges for itself whether everything is clear — proceeding is
producing the picked Direction's artifact, and coming back is another Set,
with a fresh Proposal if it wants the Direction reconsidered. The Direction is
still never the agent's to change: it proceeds on the pick or argues by
proposing again.

A Proposal may carry `wants`: the platforms the work wants, `linux`, `macos` or
`windows`, each with the reason it wants it, written only where some of the
work can be verified on that operating system and nowhere else (ADR-0029).
The chooser then draws the **Permitted Device** ticks under the Directions —
devices of a wanted platform first, the reason beside them, and a line saying
the work will run where it is when the cluster has none — and, on a Verkstead
in no cluster, the wants as a line of prose. A Proposal wanting nothing is
drawn without either.
_Avoid_: wrap-up request, handover, recommendation (that is the part, not the
whole), final question

**Handoff**:
The document a grilling session writes after an inline pick, and only then:
everything it settled with the human, written down for the fresh session that
builds the work. Inline's alone, because inline is the one Direction whose
builder crosses a context boundary — the two run under different Profiles, and
a session cannot change the account it is running as, so what the grilling
knows is written down or it is gone. A task list or roadmap needs none: the
committed backlog or roadmap is the plan, written by the context that settled
it. Written after the choice rather than before it, so a refused Proposal
costs no rewrite and the human's words beside the pick shape what is written.
The handoff is the inline tail's artifact: what the grilling session's **Done
signal** is checked against after an inline pick.

Verkstead's document rather than the project's, so it is written outside the
Worktree — in a directory of the Conversation's own under the Data Directory,
bound into every one of its Sandboxes. A handoff in the checkout would be a file
the next `git add -A` swept into the human's repository, and instructing an
agent not to commit something is worth less than the file not being there.

Taken onto the Timeline as an Event when the grilling session ends — the one
moment it is certainly finished — and taken rather than copied: the Timeline
holds the only one from then on.
_Avoid_: handover document, context dump, summary, notes

**Step**:
One piece of unattended work a session is launched for and ended after: a task
of a Conversation's backlog, the finish that follows the last task, an inline
implementation, which is the whole of the work in one Step, or the staging a
**Resume** launches — the breakdown, and the staging that ran the ordinary way,
are the grilling session's own tail rather than a Step. What is next is read
from the Repo and nowhere else — the lowest-numbered entry of `.tasks/TODO.md`
whose box is not ticked, or the finish once every box is — so the Steps are the
backlog's, and Verkstead keeps no list of its own to disagree with it. An
unticked entry naming a task file nobody wrote is neither: the run stops there
rather than putting a session at nothing to work from.

A Step is **done** when what it turns on has changed in the Worktree *and* the
commit saying so has landed — a task's entry ticked off in `TODO.md`, the finish
step's `.tasks/` taken away. A session reports through the repository, being an
ordinary interactive one, and a commit is the one report it cannot half make — a
box ticked but not committed is a session still mid-Step.

Its session is ended once it gives its **Done signal**, and never on done alone:
work does not always stop at the commit — a push, a test run waited on in the
background — and only the session knows when it has. Done is what the signal is
checked against, so one given over a Step that is not done is refused and says
what is missing. One Step per session and one session per Step — a fresh
context each time, which is what the backlog was broken into slices for.

**A Step can be done and still be short**, because what a run's last Step is for
happens after its commit: the finish takes the list away and commits it, and the
push and the pull request come next — as they do for an inline implementation and
for a roadmap's own session, every kind of work here ending on a pull request.
One that stopped in between leaves the work built, committed and unreviewable, so
the missing thing is asked for — a session of its own, sent to push and open the
pull request and told the work is already built. Not a Step itself: nothing in
the Repo says it is due and nothing there says it is done, GitHub being the one
that knows. Once per go, and then the ordinary stop where the answer has not
changed, because two agents that both stopped short of the same push is something
for the human to look at.

**Resume takes that same go**, so a run stopped at its push is one a press can
finish. What it must not do is guess: an empty `.tasks/` is a backlog worked
through or one that never landed, which are opposite situations, so the branch is
read for which it is — a branch that has written a backlog since it came off its
base has been worked and finished with, and one that has written none has nothing
built to carry anywhere and stops.
_Avoid_: job, iteration, unit of work, stage (that is a roadmap's)

**Stage**:
One numbered entry of a roadmap, and a Conversation of its own: one branch, one
review unit, one pull request. Started **the moment every Stage it stands on has
settled** rather than by anybody pressing anything — against the same Repo,
under the same Pairings, primed with the stage brief as its Brief, and
Implementing from the first moment, because the grilling that would have settled
the work wrote the brief. Its branch is **cut from the highest settled Stage of
its roadmap's chain** — the roadmap's own branch where no Stage of it has
settled yet, and the default branch where that already holds everything the
roadmap has finished, there being nothing unmerged left to stand on. What the
branch ends up **stacked on** is a second fact and a later one, settled at the
Stage's finish when it joins the chain; where the target repository records no
way to stack a Stage for review the base is the same, and the pull request
carries the branch below it until that one merges. **A Stage that stands on no
other Stage stands on the roadmap's own Conversation**: it is not started
unasked until that Conversation's wrap-up has settled, so nothing of a roadmap
starts by itself before the roadmap itself has been reviewed. *Continue a
roadmap* is the human asking, and may start one sooner.

**Its line in `ROADMAP.md` declares what it stands on**, after the link to the
brief: `after 01, 03` names other stages of the same roadmap by their labels as
the roadmap writes them, and `no dependencies` is a root. The line may name a
**platform** as well, `on windows`. Verkstead reads all of it, and the roadmap's
details pane says what each stage stands on, names its platform where it has
one, and names the device it is on wherever that is not home — *on windows ·
running on nuc-win* — read off home's tombstone of it, so a Stage moved by hand names its
device too. **The roadmap is scheduled by what it declares, and placed by its
platforms**: a Stage that declares one is made at home as every Stage is, and
moved by the ordinary **Transfer** to the first permitted device of that
platform able to take it before its first session starts. Where the devices of
it are asleep or not permitted, Verkstead asks with a **Question Set** of its
own, the Stage taking a place while it waits on the human; where none is linked,
or none awake can take it, the Stage runs at home and a **Notice** says why. It
is **placed once, where it starts** — see **Transfer**. Every line of a declaring
roadmap carries a declaration, a bare line there being a root and a forgotten
declaration at once — and **a roadmap declaring nothing at all is one run
strictly in order**, which is every roadmap written before this and is read
exactly as it was: each of its Stages standing on the one before it is what *in
order* means to the scheduler, so there is one scheduler rather than two.

**Every Stage whose dependencies have settled starts**, whenever a Stage of the
roadmap settles or the human presses *Continue a roadmap*, and **up to two
limits, both of them Settings'**: as many Stages of one roadmap at a time as it
says — three where nobody has said otherwise — and as many Conversations across
the whole server, whatever roadmap or Process those belong to, four where nobody
has said otherwise. Both are in force and a Stage that starts spends one of
each, so a roadmap under its own limit and over the server's starts nothing at
all. Where more are ready than there are places, the lowest-numbered start and
the rest wait for one, said on the Timeline as they wait and told which of the
two they are waiting on — the roadmap's is waited out by a Stage of that roadmap
settling and the server's by any Conversation anywhere on it coming free, so the
two are not one sentence. The roadmap's order is still the roadmap's own. **A
Stage waiting on the human or waiting to join takes a place** under both,
whatever it is doing, which is the human's choice rather than a reading of what
is running — see **Place on the server** for what takes one there, and for the
press that goes ahead over that limit rather than waiting for one. And the
declarations are **read afresh at every start, off the top of the chain**, so a
hand edit committed to a running roadmap decides what starts next.

**But only where Settings says its Stages may run side by side at all**, which
is a tick on the Scheduling pane and is **off where nobody has said** (ADR-0031,
*Stages run side by side only where asked*). Unticked, every roadmap is driven
**one Stage at a time**: the ready set is the same one — a Stage is ready when
every Stage it stands on has settled — and the lowest-numbered ready Stage starts
alone, so the roadmap's branches form one chain, every Stage is cut from the top
of it, and every join rebase moves nothing. **One tick for the whole cluster**,
a **Replicated record** like the Git pane's three
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)):
whether the work fans out at all is a decision about how the work is done rather
than about any one machine's capacity, so it is ticked on whichever device is
open and every device's next start reads the same answer. The limit — on each
device's tab, rather than beside the tick, being that machine's own — keeps its
value and its meaning for when the tick goes back on, drawn there disabled and
consulted by nothing while it is off: one is the way the roadmap is run rather
than a limit somebody set. *Continue a
roadmap* is clamped the same way, the press starting the one
lowest-numbered ready Stage. **What declares is untouched by it** — the roadmap
file keeps the true dependency record, so ticking the box fans the same roadmap
out again from its next start, a roadmap already in flight included, the tick
being read afresh at every start like the two limits themselves. A Stage held
back
because another Stage of its roadmap is under way is told that on its Timeline,
in those words rather than in a limit's: it is not waiting on a number anybody
could raise.

**Waiting for a place is a third way a Stage is neither started nor halted**,
beside waiting on a dependency that has not settled and **waiting to join** the
chain. Nothing has gone wrong in any of the three and none of them is anybody's
to fix, and what this one says for itself is a sentence on the Timeline naming
the limit that holds it, and its own word on the roadmap's card and in the pane:
a roadmap gone quiet with work left in it would otherwise read as a roadmap the
scheduler forgot.

**A Stage that halts before it has joined holds up only the Stages that stand on
it.** A usage limit, a failed start, a question nobody answers: its siblings
carry on, and it keeps its place under its own roadmap's limit until somebody
Resumes it or closes it — and holds none on the server, nothing being left
running or driving it. A Stage halted *after* it has joined holds up every later
join instead — the joins are the one thing a roadmap does in single file, see
**Chain** — while the waiting Stages' own work, checks and reviews wait on
nobody. See ADR-0021, *What starts, and how many*.

**And a roadmap that declares badly is refused**, in words a human can act on:
a declaration on some lines and not others, an `after` naming no stage of the
roadmap, a platform that is not one of `linux`, `macos` and `windows`, or a
cycle. Judged over the whole file at once, because all-or-nothing is a fact
about the file rather than about a line. **Refused in all three places it could
be read**: the roadmap session's own **Done signal**, beside the two already
there — that the branch wrote no roadmap, and that the roadmap is not committed;
a roadmap already running, which starts nothing and says why on the Timeline as
a **Notice**; and *Continue a roadmap*, which refuses at the press naming the
same fault, the way it names a branch already taken. The press is the one path
with somebody waiting on the answer, and a roadmap written by hand or by the old
tools — which is what adopting is for — is the likeliest to declare badly.
Nothing repairs a roadmap and nothing falls back to running it in order, which
would run one in a way nobody wrote down. See ADR-0021.

**Its branch is named for where the stage lives**: `roadmaps/`, then the
roadmap's own directory name, then the stage brief's filename —
`docs/roadmaps/mvp/04-wrap-up.md` is worked on `roadmaps/mvp/04-wrap-up`. Under
the roadmap rather than at the bare slug, because a repository is full of
branches somebody named for whatever they were doing and one of them reading
like a stage brief says nothing about that stage — and a name already taken is
one Verkstead will not start on, in a run nobody is watching. Qualified this way
the only thing it can collide with is another attempt at the same Stage of the
same roadmap, which is the collision the refusal is for.

**And under `roadmaps/` rather than straight under the roadmap**, because git
keeps a branch as a file under `refs/heads/` and will not have a file and a
directory at one name. A roadmap's own Conversation is usually called after the
roadmap, `mvp`, and closing it keeps the branch — so `refs/heads/mvp` being a
file was every Stage of that roadmap blocked, for good, with git's refusal in
the server log and nothing for the human but *nothing was started*. A fixed
component in front is a path no roadmap's name can reach. What is left of the
collision is a branch called `roadmaps`, or one named `roadmaps/<roadmap>`, and
the start refuses by name where it finds one. A Stage is read as taken under the
former `mvp/04-wrap-up` shape too, permanently: one already worked is on a
branch of that shape until somebody deletes it, and its tick may never have
reached the default branch.

**Done when Verkstead's record says it settled**, and where the record says
nothing about that Stage, when its box in `ROADMAP.md` is ticked. A Stage ticks
its own box in its own finish commit, on its own branch, so with Stages worked
side by side the boxes stop being one fact: the branch being read may never have
seen the tick of a Stage that finished beside it. The record is what carries the
answer across them, and the boxes are the score people read — and all there is
to go on for a Stage worked by hand or by the old tools. Settled rather than
merged: a Stage whose pull request is open and whose wrap-up reached **Done** is
done, and a ticked box on its own says *its tasks are done* rather than *it
settled*, the tick landing before that pull request has even opened. See
ADR-0021.

**And where it is, is a word the viewer is told.** The pinned stage card's row
and the roadmap's details pane both say where each Stage of the roadmap has got
to — *done*, *in progress*, *waiting to join*, *halted*, *waiting on* a named
Stage, *waiting for a place* or *to do* — in place of the *done* and *to do*
the card used to work out from the box. The words come off Verkstead's own
reading, the same one above: *done* is a Stage that settled, or one the record
holds nothing about whose box is ticked; *in progress* is one the record has
in flight; *waiting to join* is one of those the server is **holding** before
its finish, read off that register at the moment the page is drawn rather than
off anything stored — the same register the sidebar's own label comes off,
so a Stage cannot read one thing on its row there and another on the roadmap's
card here, and a server that has just come back is holding nothing and says *in
progress* again until its resume finds the Stage held a second time; *halted*
is one whose Conversation has stopped or that was closed before it ever wrapped
up, one word for the two because what a reader does about either is go and look
at that Conversation — and it wins over the hold, a stopped Conversation
being held by nothing; *waiting on* is a Stage of a declaring roadmap that
nothing has started yet, naming the Stages its own line stands on that have
not settled — only those, so what it says moves as the roadmap runs where
what it *stands on* does not; *waiting for a place* is one that is **ready**
— every Stage it stands on has settled — with nowhere to run, which is told
apart from the one above it because a Stage waiting on a dependency waits on
work and this one waits on the machine, and a roadmap gone quiet with ready
work in it would otherwise read as a roadmap the scheduler forgot; and *to do*
is everything else. The viewer works none of them out — a card that decided
for itself whether a Stage was under way, or which of its neighbours it was
behind, would be a second opinion about something the record already knows —
and a roadmap the record holds nothing about reads *done* or *to do* throughout,
off its boxes, exactly as it always has. **An undeclared roadmap's unstarted
Stages read *to do*** whatever the record says: such a roadmap is scheduled as
each Stage standing on the one before it, but the silence is the scheduler's
reading rather than something the roadmap says, and *waiting on 03* about a line
that declares nothing would be Verkstead putting a declaration in the human's
mouth — an undeclared roadmap's ready Stage does read *waiting for a place*,
that being the machine's fact rather than the roadmap's. **One word for both
limits**, a roadmap's own and the server's: which of the two is holding a Stage
is on the Timeline of the Conversation that held it, a row having no room for
it, and where more Stages are ready than there are places the lowest-numbered
take them, which is the scheduler's own order. Nothing about that waiting is
stored — what is ready is worked out afresh from the declarations, the record,
the boxes and the two limits as Settings has them every time it is asked,
so raising one moves a Stage out of the state and a second record saying *this
Stage is waiting* could only come to disagree. The pane says the state twice, on
the Stage's section heading and on the line the table of contents reaches it by,
beside what the Stage's line declares it stands on.

**And every Stage in flight is a row on that card.** It draws five entries of a
longer roadmap, and which five was the ones around the first Stage not ticked
while that was *where the work has got to*; with Stages worked side by side
it is every Stage the record has a Conversation on — *in progress*, *waiting
to join* or *halted* — and none of them gives way to hold the card at five,
three Stages running being what a reader came to it for. Neither of the two
waits nothing has started is in flight, and for the one reason: what each of
them waits for is somewhere else. A Stage *waiting on* another waits on the work
the card is already showing; a Stage *waiting for a place* waits on the machine,
and a wide roadmap on a busy server has as many of those as it has roots —
a card keeping a row for each would grow with the queue and push the record
it is pinned above off the screen, which is the one thing the window is there
to stop. Both are drawn where the window reaches them, as the neighbours they
are, and both say their own word when it does. What is left of the five goes on
closing the gaps between them and then on their neighbours, so a roadmap running
in one place reads as it always did, and Stages too far apart to join up are
drawn as stretches of the roadmap with an ellipsis row saying what is out of
sight between them as well as at the ends. The count beside the heading still
counts the whole roadmap, and the details pane still holds every Stage.

**And a Stage's row leads to the Conversation working it.** Which Conversation a
Stage is, is Verkstead's own record — the same rows that say how far each Stage
of a roadmap got — and it rides on the row beside the state that came off the
same row of it, so a row cannot lead to one Conversation while saying where
another had got to: where a Stage was attempted twice, the link follows the
standing that is believed. Every standing keeps its link, a settled Stage's
Conversation being where its pull request and its review still are, and a halted
one's being what the reader has to go and look at. A Stage the record holds no
row for is **not a press** — one nothing has started, and one worked by hand or
by the old tools — and the card under it opens the roadmap from that row exactly
as it does from its head and from everywhere else on it. Which is the one place
a card in the workbench has a second target on it: everywhere else the whole
surface is the one press, and what earns it here is that this card is a list of
work rather than one thing.

**And it joins its roadmap's chain at its finish, not before.** A roadmap is one
chain of branches in the order its Stages finish, and a Stage joins it when its
finish pushes its branch and opens its pull request — so the pull request
recorded against a Stage is what says it has joined, and the Timeline Event that
row hangs off is what says when. A Stage whose every box is ticked and that has
a Stage in the chain which has not *settled* is **held before its finish**: no
session is launched, the Timeline says which Stage it is waiting on, the
Conversation wears the label for it and its row on the roadmap's card reads
*waiting to join*, and it is released the moment that one settles. Nothing
rebases onto a branch that is still moving, which is what buys the rest of it —
a Stage is rebased once, before it has a pull request anybody has started
reading. Two Stages finishing
close together are let in **one at a time, in the order their tasks finished**,
each waiting on the one in front of it joining *and* settling. In a roadmap run
in order the Stage below has always settled first, so nothing is ever held. See
ADR-0021, *The chain*, and **Waiting to join**.

**And what it joins is carried in the finish session's prompt.** The chain is
Verkstead's to say — it recorded which Stages joined and in what order, and no
agent could read that off a branch — and the rebase is the session's to run,
`gh stack` being a session's and never the server's. So the moment the hold lets
a Stage in, the branches it goes on top of are read off the record, bottom to
top, and said in a section of the finish prompt that no task session carries:
the branch the Stage was cut from at the foot, every Stage that has joined above
it, and the one instruction the list is for — **rebase onto the top before
anything is pushed**, and open the pull request against it. How that is done is
the target repository's own `docs/agents/git-workflow.md`; where it records no
stacking mechanism the rebase happens all the same, and the pull request opens
the way the unrecorded case opens one. A branch the default branch already holds
is out of the chain, which is the reading a Stage's base is chosen by — so a
roadmap whose Stages have all merged is a finish told no chain at all, and a
Stage cut from what is still the top is told a chain ending exactly there, where
the rebase moves no commit.

**And a conflict on the way in is the joining session's to resolve.** A rebase
that stops in one is two changes to reconcile rather than a reason to stop: the
session resolves it, runs the repository's own checks over a tree neither branch
ever had, pushes only once they are green, and asks the human — one Question
Set — only where the two changes are two intentions and it cannot tell which is
meant. Nothing below the branch is touched while it does: the resolution is in
the joining branch, and the chain under it is where it stood. And it says on its
way out that the join met a conflict either way, because a join that took a
session an hour and a rebase that moved nothing should not read alike. Always
stopping to ask was weighed and turned down — see ADR-0021, *The chain*, and the
finish skill, which is where the words are.

**Which roadmap it belongs to is written down** when the Stage starts, and it is
the only roadmap its wrap-up ever reads. A Worktree may hold any number of
roadmaps and a branch touches a second one for ordinary reasons — a deferral
retired, a decision corrected in passing — so the effort a Stage belongs to is
Verkstead's own record rather than something worked out from the branch. A
roadmap that runs out is the roadmap complete, whatever else is in the Worktree
with work left in it; taking up another one is **Adopt**. See ADR-0017.
_Avoid_: phase, milestone, epic, step (that is a backlog's)

**Chain**:
The one line of branches a roadmap's Stages are reviewed on, in the order they
finished — one chain per roadmap, and Verkstead's own record of which Stage
joined when rather than anything read back off git. Its bottom is the roadmap's
own branch while that is unmerged, the Conversation that wrote the roadmap
being what stage 01 is cut from because the default branch does not hold the
roadmap the Stage is started from; and it is the default branch once nothing
unmerged is left to stand on. Everything above that is a Stage that has joined,
each on top of the one before it. A branch the default branch already holds is
out of the chain, so a roadmap whose Stages have all merged is a chain of
nothing.

**A Stage joins at its finish**, one at a time, and not until every Stage
already in it has settled — see **Waiting to join** for what a Stage does while
it is not yet its turn. Joining is the rebase onto the top and the pull request
opened against it, which is why the pull request recorded against a Stage is
what says it has joined. So a Stage is rebased once, before it has a pull
request anybody has started reading, and **a Stage that has joined is never
rebased by a later one**: what moves it afterwards is the sync any stacked
branch gets when the default branch moves or a pull request below it merges.

**The joins are the one thing a roadmap does in single file**, and that is what
the rest of it costs: a Stage whose wrap-up cannot finish holds up every later
Stage's join, dependent on it or not. Only the join — the waiting Stages' own
work, their checks and their reviews wait on nobody. A roadmap run in order
builds the chain it always built, each Stage cut from what turns out to be the
top and its rebase moving no commit. See ADR-0021, *The chain*.

**One chain per roadmap per repository, and only the Conversation's own so
far.** A **Companion** repository a Stage commits in has a chain of its own
shape — a branch per Stage, each cut from the companion of whatever the Stage's
own branch was cut from — and nothing joins it: the finish is told the chain in
the Conversation's own repository, and a companion branch is left where
`continuing` cut it. Which held while roadmaps ran their Stages one at a time,
because there the base and the top of the chain are the same branch and the
companion is already where the join would have put it. Two Stages side by side
are where they part company, and a roadmap that declares now runs them that way:
the Stage's own branch rebases onto the top of the chain at its join and its
companion branch stays where it was cut, so a roadmap whose Stages commit in a
Companion leaves that repository a chain the Conversation's own no longer
mirrors. **Known and not yet done** — nothing in the `parallel-stages` roadmap
closes it, and it costs nothing until a roadmap both declares and has a
Companion its Stages commit in.
_Avoid_: stack (that is `gh stack`'s word for how a target repository reviews
one, and the chain is the record the rebase is read off), dependency order
(the order is the order Stages finished, and what a Stage stands on is declared
separately), queue (that is the waiting, not the chain)

**Place on the server**:
Room for one of the Conversations Verkstead runs at once, whatever roadmap or
Process it belongs to: the second limit in front of a start, beside the
roadmap's own, and **four of them where nobody has said otherwise**. How many is
asked on that device's tab of the **Devices** section, beside its **Memory
Ceiling** and with the roadmap's limit — *how much of this machine does
Verkstead help itself to* being the one question the two numbers answer — and
the tab says how many of that machine's places were taken as it was drawn.
There for the machine rather
than for the human — a Stage may be a heavy build and a test run, and the
hardware is shared by everything the server runs — and four beside the roadmap's
three so that one roadmap cannot take the whole server by default.

**Taken by a Conversation with a session running or a driver registered**, and
by nothing else. Every kind is counted the same: a grilling, a Review, a Tinker,
a Stage of another roadmap, an inline implementation. So a **Stage waiting on an
answer** and a **Stage waiting to join** hold one apiece — the first has a
session sitting in a blocking ask, the second is driven across the whole of its
hold — which is the human's choice rather than a reading of what is running, and
it means a server whose places are all held by Stages waiting on answers starts
nothing more until one of them is answered. Both registers rather than either
alone: a Conversation between two Steps has no session for a moment, and a
grilling nobody has picked on yet has no driver.

**Held by nothing that is Done, Draft or stopped**, a stopped Conversation's
driver having let go as it stopped — **the halted Stage included**, which is
where the two limits read one Stage differently. It keeps its place under its
own roadmap's limit until somebody Resumes it or closes it, that limit being
counted off the record of which Stages are in flight, and it holds none here,
nothing being left running or driving it. Which is each limit doing what it is
for: the roadmap's keeps the roadmap's own order, and this one is about the
hardware, and a halted Stage is using none of that.

**And only what Verkstead starts by itself is ever held back for one.** A Stage
started by a settle waits; a press — Start, *Continue a roadmap*, Resume — goes
ahead over the limit, and what it made is counted from then on. The limit is for
work nobody asked for, and a human at the workbench has asked. Which is also why
the reading can stand above the limit rather than only at it.

**A place comes free when a Conversation of any kind finishes or stops**, and
none of those is a settle — so what waited for one would never be started by the
settles alone. Verkstead looks over the roadmaps it is driving **as a place comes
free** instead and starts what the free places hold, oldest roadmap first and
within a roadmap lowest-numbered first, with nobody pressing anything. A slow
look behind that one catches the ways a place can come free that nothing
announces — a limit the human raised while the machine was full — and a server
where nothing is happening makes no look at all, a look costing a reading of
every roadmap it has ever driven. **Nothing about the waiting is stored**: what
is ready is read afresh at every look, so a restart loses nothing that was
waiting. And the look is silent unless it starts something, beside the one thing
it says about a Stage it did not start: that a Stage of this roadmap is waiting
for a place another roadmap has just taken, said on each waiting roadmap's own
Timeline, because a roadmap passed over in silence reads as a roadmap forgotten
— and said only where the places really are all taken once the look has finished
starting, a Stage that went up to start and was refused having spent a place on
paper and taken none. **A look reads each roadmap from the highest Stage of it
that settled**, or from the roadmap's own Conversation where none has, and a
closed one gives it nothing to read from. So the close that takes away the last
thing carrying a roadmap on — its foot, or the last Stage of it in flight, there
being no settle left to read it off — says on its Timeline which Stages won't
start by themselves now and that *Continue a roadmap* starts them: the waiting it
said a moment ago is no longer true. See ADR-0021, *What
starts, and how many*.
**Each device's own figure, asked of that device over the Relay**
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)): the
number on a member's tab is read out of that member's `config.yaml` and written
back to it, so how many a laptop runs at once is set from a phone and is nothing
to do with how many this machine runs. An **Annex**'s tab draws both numbers as
its **Keeper**'s and lets nobody edit them there, with a line saying so: the
pair are two devices on one machine's hardware, and the two numbers are the
whole of what a Keeper writes into its Annex's `config.yaml` at every boot, so
an edit made on that tab would be written over at the next one
([ADR-0024](docs/adr/0024-the-annex.md), as ADR-0033 amends it).
_Avoid_: slot, seat, quota, capacity, concurrency limit, the roadmap's place
(that is the other limit, counted off the record rather than off what runs)

**Adopt**:
Take work the Repo already holds — written by the old tools, by hand, by
anything that was not this Verkstead — into the pipeline. One kind of work is
adopted now: a roadmap, which the human reads as **Continue a roadmap**, the one
level of the **Other actions** dropdown on the compose page. A pull request was
the other, under **Wrap up a pull request**, until 2026-09-25; that is the
**Review** Process now, and the paragraph below is kept for what it settled
about taking one up.

**A roadmap is adopted** by starting every Stage of it that is ready as a
Conversation. The human's press stands in for whatever would otherwise have
started them, so there is no grilling and no Brief to write: what they settle is
the Pairings, the base commit and the repos the work runs alongside, and each
stage brief becomes that Stage's Brief. The roadmap loads into the composer, and
the press under it creates the Conversation and adopts the Stages together — the
same two presses every other piece of work is composed with, the quieter of
which stops at a draft, for the adopting to be pressed on its own pane.

**The press starts every ready Stage**, up to the roadmap's limit and that one
alone — of the two limits a Stage started by a settle is weighed against, the
roadmap's is the only one a press waits on. A press is never held back for a
**Place on the server**: it starts what it was going to start over that limit,
and what it made is counted against it from then on. Which keeps the roadmap's
own order the one thing standing between the human and the work they have just
asked for. And what the press is offered as names them all: the notice under the
new-conversation box, the roadmap's row on the compose page and the adopting
Conversation's own pane are drawn off one reading, so what the human is offered
is what pressing does. The lowest-numbered of them becomes the Conversation they
composed and the rest start beside it as Conversations of their own, each under
the same Pairings, the same companions and the same base commit, because the
press is the one act that settles all of that and a Stage started beside the
first has no draft moment of its own either. From there the roadmap carries
itself on: each Stage settling starts whatever stood on it, the ordinary
unattended way, and an adopted roadmap is a staged one from there on. **A
roadmap that declares badly is refused at the press**, naming the fault the way
a branch already taken is named — while the notice and the compose page offer
nothing off such a roadmap at all, there being no Stage of it to start, which is
what keeps the press off it. See **Stage** for what declaring badly is. Never
stacks: there is no predecessor Conversation to stack on, and building on an
unmerged branch is the human's move, made by picking that branch as the base.

**A pull request is taken up** by a **Review** or **Fix Merge Issues**
Conversation at Start, named in the Target field rather than picked off a list —
the list of every open pull request read off GitHub when the compose page opened
is gone with the menu level. **One open Conversation per pull request**, open
being neither Done nor Closed: one another Conversation is still at work on is
refused by name and leads to that Conversation instead, the branch being that
Conversation's, and one whose Conversation has *finished* with it closes that
Conversation — by the ordinary Close, so its worktree goes with it, which is what
frees the branch — and takes the pull request up over the top of it, saying on the
new Conversation's Timeline whose it was. A holder already Closed or Archived has
nothing to give up and is passed over. **The one thing that close is asked about
is what it would discard**: where a Conversation about to be closed has
uncommitted changes — modified, staged, or untracked and not ignored, in its own
worktree or a companion checkout it may write in, which is the reading
`verkstead done` takes of one — the press stops, naming every such Conversation by
its branch and linking to it, nothing being closed and nothing made; the press
under it then reads *Start anyway*, and that one closes and takes up. The
checkouts are read again on that second press rather than trusted from the first,
so a Conversation the confirmation does not name and that is holding something
stops it all over again with the list as it stands. A clean holder is closed with
no question and asking on every start was rejected as a question with one answer
nearly every time — but a checkout that has *gone* and one git merely will not
answer about are two different things, and the difference is the directory: the
first holds nothing, and the second is work nobody can read sitting in a
directory the close takes by force, so it is named and asked about like any
other. Which is the way round `verkstead done` reads it too, and the safe way
round of it: reading a checkout as holding something costs one more press, and
reading it as clean costs the work.
*Holds* means the pull request that
Conversation was pointed at or its finish step opened, rather than one it records
beside that to watch, which is what a stack's neighbours are; asked which
Conversation is on a pull request several have recorded, the answer is the open
one, and the newest where none is. One from a fork is refused too, its
head branch being nowhere origin can be pushed to. Every refusal that costs
nothing comes first, so nothing is closed for a start that was going to be
refused anyway — and a close is never undone: a take-up refused after one says so
on the server log, and a **Steer** is the way back into what was closed. **The
rule runs both ways**, so that Steer reads it in the other direction: a
Conversation steered back into work on its pull request closes the one that took
it over and has finished with it, and is refused where that one is still at work —
see **Steer**. Taking
it up puts the
Conversation on the pull request's head branch, named for it and never
invented — made off origin's, or a local one moved on to origin's tip where it is
not standing there — with the head at take-up as its base commit and GitHub's base
branch beside it,
so the Timeline draws only what Verkstead adds from here and a conflict merge of
the base drags nothing. One ahead of origin or not on origin at all is refused by
name, on the composer where the press was: those commits are somebody's with
nothing newer replacing them, and the way on is a push. **One that has gone its
own way is theirs to give up, and they are asked once**: origin is the authority
over everything a take-up settles and this repository's copy of the branch is a
copy, so the press stops naming the branch, the commit it stands at and how many
commits of its own would go, with nothing switched, closed or made, and the press
under it reads *Start anyway*. That one moves the local branch on to origin's tip
as a compare-and-set and takes up, so a branch that moved between the two presses
refuses the write and stops the press again naming where it stands now — the same
*what may be lost rather than what will be* the discard is read under. Discarding
unasked was rejected: a diverged branch can hold commits written here and never
pushed, and nothing can tell those from a stale copy of a rebase. So was asking
only where the local commits are not patch-equivalent to origin's, which is
machinery around a fallible guess where the confirm costs one press and is never
wrong. **The two reads that only *look* diverged get the same stop and say so** —
a git that would not say how the two stand, and a branch `for-each-ref` lists and
`rev-parse` will not resolve, that one deleted and cut off origin's rather than
moved, there being no commit to move. The Timeline names the commit the branch
stood at and how many went, or says plainly what could not be told, and
`git reflog <branch>` in the repo finds what went, the move being a ref write —
and a take-up **refused after the move** puts the branch back where it stood, the
say-so having been for a take-up rather than for a refusal, which leaves a branch
merely caught up as the one move nothing undoes. Asked after the switch below,
the stops being one per thing — so a start that needs a close, a switch and this
is three presses. **Asked only where the press could go through**: git holds one
checkout per branch, so one standing where neither a switch nor a close frees it
is refused by name without being asked about, that refusal being where the press
was going to end whatever they said. A branch found diverged *after* the closes,
which no confirmation covers, is refused by name as it always was: the stop is
the answer, and the refusal is what catches a race between the two presses. **One the human is standing on is theirs to give up, and they
are asked once**: the head branch checked out somewhere that is no Conversation's —
their own checkout of the Repo, or a worktree they made by hand — stops the press
naming the checkout and the branch it is on, with nothing switched, closed or
made, and the press under it reads *Start anyway*. That one runs a plain
`git switch` onto the Repo's default branch in the checkout, or detaches it at the
default branch's tip where the default branch is checked out already, and takes
up. Read again on that press, as the discard is: a checkout that has moved off the
branch since is left alone, and one the stop did not name stops it again. **Git
decides about the human's uncommitted files** — carried across where they are the
same on both branches, and refused where they are not, as a checkout mid-merge or
mid-rebase is — and a switch git refuses refuses the start in git's own words,
with nothing closed; never a stash, never a discard. Switched before anything is
closed, and switched back where the start is refused further on. The Timeline
says which checkouts were moved and that `git switch <branch>` there returns
them, and nothing moves them back at the close. A checkout on the default branch
itself, which no switch could free, is still refused by name.
Recording the pull request is the move, from Draft straight into **Wrapping**,
and the wrap-up is the Process's from there: the ordinary one with its review for
Review, and one narrowed to Mergeable and the checks for Fix Merge Issues. No
grilling and no handoff: the human's Brief is the Brief, and nothing about the
pull request itself — its draft flag, its description — is touched.

**And a Fix Merge Issues walks the chain around it**, where the other Processes
take the one pull request they were pointed at. The Repo's open pull requests
are read off the Forge once and the **stack** assembled out of that answer, both
ways from what was named — a base that is another open pull request's head, a
head that is another's base — as far as the chain goes; a fork is no link, its
head being in another repository, and neither is a branch two pull requests sit
on, that being a tree rather than a chain. Every link is recorded beside the
Conversation's own, so the narrowed wrap-up waits on **Mergeable** and the
checks for all of them, and the Timeline says what the stack is from the bottom
and which of it belongs to a Conversation of its own — which it usually does,
that being what a stacked stage leaves behind. Recorded without being claimed:
the pull request the Conversation was pointed at is the one it is on, the
neighbours are watched, and a press pointed straight at one of them meets the
Conversation that took *it* up — refused where it is still at work, and closed
where it has finished, exactly as a lone pull request's holder is. A lone pull
request finds a chain of itself, and nothing is said about a stack there is
none of — but a Forge that would not answer the question is said, that and a
lone pull request leaving the same record otherwise and nothing walking a
second time.

**And the neighbours make way, by the rule the named pull request's own holder
follows.** A conflict low in a stack is fixed by one `gh stack sync`, which
rebases and force-pushes every branch of the chain, and git will not move a
branch that is checked out anywhere else — so whoever is *standing* on a link
gives it up before the start goes through: the Conversation the pull request is
on, and any Conversation whose worktree has that branch checked out. Each Done
one is closed, a Closed or Archived one has nothing to give up, and one still at
work refuses the whole start naming it, **before anything is closed** — all or
nothing, a sync that cannot move one branch being a sync that moves none. A
checkout that is no Conversation's is asked about the way the head branch's is,
in the **one** stop that names the head's: every such checkout of the chain is
named together and switched by the one *Start anyway*, and one switch git refuses
refuses the whole start. Neighbours holding uncommitted changes join the
one list the named pull request's holder is in, so a stack of five is asked about
once, and the Timeline names what was closed where it already says what the stack
is and whose each link was. A start that would both close a dirty holder and
switch a checkout of the human's is asked about in two presses, the discard
first. Which is why the chain is read before anything is
recorded or closed: the press needs to know the links to know who is standing on
them. **Over a bare branch the walk waits**, there being nothing to walk from
until the `submitting` session has opened one: it runs where that pull request is
recorded, with a Notice of its own — and with nobody left to ask, a neighbour
holding uncommitted changes stops the run with a Notice exactly as one still at
work does, rather than dispatching a sync that cannot move the branch — and so
does a link checked out by hand, switching the human's checkout unasked having
been rejected.

**A branch is taken up the same way, with nothing at the end of it.** A Target
that is neither a URL nor a `#number` is a branch: nothing is asked of GitHub,
the same fetch and the same refusals settle it against origin, and what is
recorded is the head at take-up with *the base picker's branch* beside it, GitHub
having no base to give. Nothing about a pull request is written, so the move into
**Wrapping** is the take-up's own — the branch, the base pair, the worktree and
the state in one transaction — and the one thing owed is asked for next: one
`submitting` session, in the worktree, **told which branch to open the pull
request against**, because the skill's own fallback opens against the
repository's default branch. What it opens is recorded beside the wrap-up the way
a companion's is, with no second move, and the wrap-up's watchers start on it.
One that opens none stops the run over what it last said, and Resume is another
go at the same one thing — a wrapping Conversation with no pull request of its own
being the one reading that says a branch is still owed one.
_Avoid_: import, attach, resume, take over, migrate, improve

**Abandoned**:
What a roadmap in a registered Repo is when it has a Stage startable right now
and nothing driving it — the one state Adopt is offered for. Four things
together: a Stage that is not done, a readable brief for the lowest of those,
nobody on it, and the Stage's own branch not taken. A roadmap that is finished,
one already in flight and one whose next brief is missing are each not abandoned
and each draw nothing, because what the human can do something about is the only
thing worth saying.

**Done** and **nobody on it** are Verkstead's own record where it has a row for
that Stage, and the repository's where it has none — the same rule the Stage that
starts when one settles is chosen by, so what a roadmap has left is one answer
whichever of the two readings asks. A Stage that settled is done however its box
reads on the branch being read, which is what puts the roadmap whose first Stage
finished on an unmerged branch back in the notice; a Stage the record says is in
flight is refused as in flight, by the record rather than by an annotation that
rides on the Stage's own branch; and a Stage the record knows nothing about — one
worked by hand or by the old tools — is its box, its annotation and its branches,
exactly as it always was.

The repository's half is read from the repositories every time it is drawn and
never stored, like the pinned stage lists — and drawn where work is composed
rather than anywhere waiting on the human, since taking one up is something to do
rather than something to answer. With nothing to dismiss one by, a roadmap's
score being the repository's to keep: an unwanted row is silenced in the
repository, by ticking the box or annotating the stage.
_Avoid_: stale, orphaned, dormant, unmanaged, needs attention

**Stopped**:
What a Conversation is when nothing is driving it and nothing will start again
until somebody presses. The state, where **Stop** is a button and only one of
the ways a Conversation reaches it. Durable on the Conversation rather than
something that happened — what happened is the **stop Notice** beside it, which
says what stopped, why, and what the evidence was. At most one per
Conversation, however the run stopped: a Conversation that is stopped is stopped
once, and a second stop raised against one already stopped is the same stop
noticed twice.

Nothing advances past one. Every launch asks first, so a Conversation waiting
on **Resume** never quietly gets another agent spent on it. Nothing about being
stopped reverts, resets or stashes anything: the repository is left exactly as
the session left it, which is what makes taking the Worktree on by hand possible
at all.

**And a session stopped part way through its step is carried on rather than
replaced** (ADR-0030). Nothing about the stop itself changes. What changes is
what the press after it starts: where the session it stopped had not finished
its step, that session is resumed with the harness's own resume rather than a
fresh one being primed from this Timeline. See **Carried Conversation**.

**And a session killed for passing its Memory Ceiling does not stop the
Conversation at all**, until the third in a row does (ADR-0032). A **Memory
Kill** is a Notice and a carry-on the server drives itself, so there is nothing
there to wait for a press; three consecutive kills are a stop like any other,
pulled by **Verkstead** below, because a Conversation that keeps running out of
memory is one only the human can decide anything about. See **Memory Kill**.

Who stopped it is recorded, and two things follow from it. **Verkstead** is the
brake it pulled — a session that fell over, checks that would not go green, work
whose pull request never arrived even after a session was sent for it, an Agent
Profile out of usage window. **Human** is their press on **Stop** or **Force
stop**. **Circumstance** is a driver a restart or a crash took away, nobody
having decided anything. **Deliberate** is the fourth word and the only one
nothing writes any more: a stop recorded before the first two were told apart,
read as the human's, because their own presses are what nearly all of those rows
are.

*Is it waiting for a press?* Everything but circumstance is: the next server up
carries a circumstance stop on unasked, and leaves every other one exactly where
it stands. *Is the human being told?* Verkstead's brake and a stop nobody chose
carry the full marks — the sidebar's disc, and the status button saying
*Waiting on you* in the accent — and a stop the human made themselves carries
neither, the button reading a quiet **Stopped** instead. They were there when
they pressed it, and a mark that appears where nothing happened without them is
the mark that teaches them to stop reading the marks. Either way the stop
Notice is on the record and marked where it stands, which is how a long
Timeline still says where the run got to.
Push follows the same rule for the same reason: Verkstead's brake reaches a
phone, a stop nobody chose does not — a restart being free to pick it up — and
neither does the human's own Stop.

**No stop resumes itself**, the usage-window one included. A run whose Agent
Profile has exhausted its window stops the way everything else does, and all
that tells it apart is what it carries: the Profile that ran out, and — where
the sentence the session printed carried a time this build could read — when the
window comes back, as words on the Resume row of the actions menu, which is the
press the fact is about. Information rather than a timer: nothing counts down
to it, and nothing starts when it passes. Recognition is one phrase per backend,
kept in one place because the wording is the backend's and will move — the same
bargain the idle signature makes — and it is read off all three records a session
leaves: what it printed, the **Screen** that printing drew, and its
**Transcript**. The frame is read because a full-screen backend never says it in
what it printed: a cursor move per row and no newlines makes a whole frame one
line of bytes with the sentence somewhere in the middle of it, and grok says it
by drawing a card. A session is read against its own backend's sentence and
against no other, so a wording one of them stops on is one another may print in
the middle of its work. **And a session carrying a conversation on is watched
with the latch raised**, on the one backend watched drawing the conversation it
resumes: claude writes its banner into its log as a line of that conversation
and draws every message of one it resumes, so the banner the run stopped on
lands back on the terminal and the frame of a session whose window has come
back. The latch the repaints of one wait are held off by holds that off too —
the redraw being the wait already stopped on — and the first look that finds no
banner in any record with the session still printing hands the reading back, so
a window really run out of after that is a new wait with a stop of its own.
Reading the phrase in the **Transcript** alone, which is how the sign-out line
answers the same redraw, is no answer here: claude writes this one as a record
of its own kind rather than as the failed turn's answer, and a record of that
kind is the backend's own bookkeeping, so the Transcript never carries it.
**Or against none**: a backend nobody has watched run out
has no phrase, and is skipped rather than matched against nothing — the empty
string would open every line there is and would stop such a session at its first
flush, where skipping leaves its limit landing as the ordinary stall it would
have been anyway. OpenCode is the first of those, and may be one for a long time:
it retries a provider's limit internally before anything reaches the screen. A
phrase covering only some accounts of a backend comes to the same thing for the
rest: Grok Build ships the heading of the card a free account gets, a paid plan's
card is headed differently, and its stop stalls until somebody has watched one
drawn. The session is ended along with the stop, the agent's own wait for the
same reset
being no reason to have work going on inside a Conversation that reads as
stopped. And **no auto-switching between Profiles**: an exhausted account is a
wait, never a reason to spend a different one.
_Avoid_: halt and pause (the two names this had before there was one of it),
hold (gone, and nothing replaced it), interruption, error, failure, crash,
incident, alert, block, rate limit, throttle

**Resume**:
The one way a stopped Conversation gets going again, standing as the first row
of the conversation actions menu wherever there is driving to start — above the
stops, being the one *go* among them, and reached from the status button that
says the work has stopped as much as from the sidebar's right-click, which
drops the same rows. It recomputes what *ought* to be running now — from
the lifecycle the Conversation is in and what its branch has written — and
starts that, rather than running again whatever it was that stopped. A stop may
be answered the next morning, and the Conversation moves on in the meantime;
where the stop carries words about a usage window coming back, this row leads
with them — *when* being the half the human does not already know — and nothing
is waiting on them.

**And what it starts for a session that was cut off is that session carried on**
(ADR-0030). The recompute still says which state is being driven and the press is
still the one standing way in; what it does not do is decide the job again over a
conversation somebody is mid-sentence in. A run whose step was done is the
ordinary case and is primed from the record as it always was. See **Carried
Conversation**.

It carries nothing. Steering the work is what **Steer** is for, so there is no
note to write and one row rather than one per way of stopping. It is never
silent either: either something starts, which the Timeline says by itself, or
the press is refused by name and the page says which — the backlog that has
gone, the Pairing that has, the Worktree that is nowhere. A Worktree the record
names and git does not is made again from the branch rather than refused on. And
a **Stage** whose planning session died before it committed is started rather
than refused: the plan session is launched as the Stage is made and by nothing
else, so a Stage with no `.tasks/` is a run that never began rather than one
that is worked out — read off what its branch has written since it was made,
which the backlog of the Stage it stacks on is no part of.

**And it is the opposite decision to a steer half written.** A press that starts
something discards the Conversation's **pending steer** before it goes, while a
press refused by name leaves it standing, nothing having changed.

**A press always has somewhere to go**, which is the whole point of recomputing
rather than repeating: every state the pipeline can stop in has a next move, and
work that stopped at its push has the plainest of them — the pull request is
sent for again. What the branch has written since it came off its base is what
says which situation an empty `.tasks/` is, the same reading a Stage's planning
turns on, and the one press that is still refused by name is the branch with
nothing built on it at all.

Offered on a Conversation that is merely undriven as much as on one that is
**Stopped**, a run with nothing behind it being the same condition however it
got there. **And a restart presses it for itself**, on every Conversation it was
left driving — except the stops somebody decided on, which are the ones waiting
for a person.

Beside it in the Conversation's own menu, the two presses that stop: **Stop**,
which lets whatever is running now reach its own end and stops before the next
launch, and **Force stop**, which ends the session where it stands.
_Avoid_: retry, remedy, restart (that is the server's), continue, unblock

**Steer**:
The human saying where the work goes, from wherever it has got to: a row in the
Conversation's own menu beside **Stop**, and a form over one question — where
does this go? **The targets are the states the Conversation's Process marks as
taking one** (2026-11-23), each with the kind of brief it takes, and beside them
**Done**, which is Verkstead's own and a word no Process declares, and **Close**,
which is on every form at all. The five Verkstead ships mark the states the work
is done in — **Grilling**, **Implementing**, **Wrapping**, **Follow-up** and
**Investigating**, the last of them among the targets because a question about
the work can arise in any state and it takes a brief the way Follow-up does —
and each marks only the states it has, so an Investigate's form is its
Investigating alone and a Review's offers no Grilling. Draft and Closed are
never targets, each having a way in of its own. **What state it was steered
from is written down beside the Steer**, because a **detour** reads it back: a
state marked as one ends in the state it left rather than at Done — see
**Investigating**, which is the detour all five of them mark. So is **what each
checkout was already holding uncommitted**, for every detour and the same
ending: what its session wrote comes out on the way back to work, and what the
human had left half done stays.
Sources are every state there
is — a Draft nothing has run in, a run in flight, work Verkstead has finished
with — because a steer is the human stepping outside the pipeline's path rather
than another move along it. So every refusal is about the target instead of the
source: wrapping up and following up are offered only where the work is on a
pull request, there being no wrap-up to steer into and nothing to follow up
otherwise. Follow-up is the one target the source narrows as well, and by what
the form offers rather than by a refusal on arrival — from Done, from Wrapping
and from Closed alone, because work still being built has the ordinary ways of
saying what to do next, and work closed over its pull request has that pull
request still to follow up.

**The press writes a pending steer, and the form is where it is read.** A steer
is often a great deal of text, and somewhere that blocks the workbench while it
is written is the wrong place to write it: the human wants to read the
**Timeline**, look at another Conversation, and finish the form when they are
ready. So the press makes a **pending steer** beside the Conversation — one per
Conversation, a slot for every field the form has, and no part of the record at
all — the Timeline draws it as its last item, and the form is that item's
details pane, opened at an address of its own beside the **Share Pane**'s and
the **Terminal**'s. A second press makes no second one and stops nothing a
second time: it selects the one there is. Landing on a Conversation that has one
lands on it, and a reload draws it again, the pending steer being the server's
rather than the device's.

**And the form saves itself as it is typed**, every field onto that row, the
draft **Brief**'s shape down to the pause it keeps: the human leaves the item,
the Conversation or the device and finds the form as they left it, and a second
device sees it on its next read. A save with nothing left to save into — a
submit or a cancel of this same form from another device — is refused by name
and said under the form. And the form is drawn against the live Conversation
rather than one frozen at the press: the item may sit open for an afternoon, so
what it reads is what is true now, the **Interrupt current task** tick included.

**And the press stops the drive**, which is the first thing it does. The
ordinary Stop, so nothing new launches while the human composes and whatever is
running is left exactly where it is: the world the form is written against is
the world the submit lands in. **Cancel leaves the Conversation stopped**, with
**Resume** on offer: the press froze the world, and unfreezing is a press of its
own rather than something a dismissed form does behind the human's back. What
Cancel posts is the pending steer's deletion and nothing else — a steer that
decided nothing is no Event, and the stop's own Notice already says the human
pressed.

**A pending steer waits on the human.** It joins the one rule the sidebar disc
and the status button's *Waiting on you* are both read from, beside an open
Question Set and a stop nobody chose, so a Conversation carrying one reads
*Waiting on you* rather than *Stopped*. It raises no notification, the press
being the human's own.

**Resume and Close discard it; the two stops leave it.** **Resume** is the
opposite decision, so a press that starts something takes the pending steer with
it, while a Resume refused by name leaves it, nothing having changed. **Close**
takes it in the transaction that closes the Conversation, the way that shuts
every open Question Set. **Stop** and **Force stop** are about the run rather
than about the move, and leave it where it is.

**What ends the session running is the submit rather than the press.** One
Worktree holds one agent, so the session a steer starts takes the Worktree from
whatever is still in it — at once, or once a session that cannot be displaced
has finished, which is a review waiting on an Ask. Into **Done** nothing is
started, so nothing takes it and the session runs to its own end. **Interrupt
current task** ends it where it stands instead, leaving the step however far it
had got: the wait saved in the first case, and the only ending there is in the
second.

**What is missing is made again**, and the further from a running state the
source is the more of it there is to make. A Worktree whose directory has gone
is checked out afresh from the branch, exactly as a pressed Resume makes one; a
Draft has no branch either, so it is cut where a grill start would have cut it —
off the base the human fixed, resolved at that moment. Every **Companion Repo**
the record holds with nothing on disk is checked out again beside it, which is
what a steered Draft and a Conversation steered back out of Closed both need:
without it either would reach a running state with companions the sandbox skips
in silence. And a Conversation steered out of Closed that had been
**Archived** is unarchived by the steer, so it is back on the sidebar and the
Cleanup's clocks stop with the archiving.

**And somebody else may be standing on the branch, so a steer asks who.** There
is one *open* Conversation per pull request, so a Conversation closed to make way
for a **Review** or a **Fix Merge Issues** — or closed by hand long before — is
steered back onto a pull request that has been taken over since, and git holds
one checkout per branch. A steer into a state something runs in asks who else is
on that pull request before it plans a checkout: a Conversation that has finished
with it is closed by the ordinary Close and the steer carries on, one already
Closed or Archived has nothing to give up, and one still at work refuses the
steer, naming it and leading there. **The close is asked about where it would
discard something**, exactly as at the take-up: the submit stops naming the
Conversation that would lose it, the pending steer stands, and the submit under
it reads *Steer anyway*. What was closed is named on this Conversation's own
Timeline, because the human submitted a form about one Conversation and a
different one moved. Into **Done** nothing runs and nothing is asked — and
stacks are not walked here, a steer being about the Conversation's own pull
request and the neighbours being a Fix Merge Issues start's to clear.

**What a target takes is what it has to be about.** Grilling takes a new Brief,
optional, empty being the round starting on the one already there; and a choice
about priming the session with the digest of everything already answered, off
unless asked for, because a steer is usually a change of direction rather than a
return to the argument just left. Implementing takes a hand-written
instruction — required where the branch holds nothing to carry on, and optional
where it does, empty there meaning carry it on. Follow-up takes the brief its
session is opened on, and takes it *always*: an empty instruction carries the
branch on and an empty brief grills the one already written, and there is
nothing on the branch a follow-up could fall back on — it is something the human
wanted rather than a step of the run. Wrapping takes nothing: its watchers
recompute over whatever the branch now holds, the fix attempts forgotten and the
review put back to being something the wrap-up waits on, so the branch is read
afresh from whatever state it was steered — the settle that carried a
Conversation to Done is one look at the branch, and a steer is the human asking
for another. **Resolve conflicts** is the one move into Wrapping that leaves it
standing, which is why that is a press of its own. Done takes nothing at all,
there being nothing to run in it.

**And every target work goes on in takes the sandbox.** A companion section
under all three of them — Grilling, Implementing and Wrapping — because what it
settles is the world the sessions to come run in rather than a payload of one
state: the **Companion Repos** already there to read, a tick that opens a
read-only one up to read-write, and a row per registered Repo not on the
Conversation yet, asking what a setup row asks. Not under Done, where nothing
runs and there is nothing a companion could be for. One direction only: no row
offers removal and no switch offers read-only, so a downgrade cannot be spelled
at all. Everything it takes in is checked out as the steer lands, and a
companion it cannot deliver refuses the whole press by name — a press that did
not happen, with no directory, no branch, no row, nothing ended and no stop
cleared.

**The record is the move with the human's own line above it.** The Steer is an
Event of its own — somebody decided this — carrying the instruction, or the
brief a follow-up is opened on, as its body, and the machine's plain Moved line
stands under it. A steer into Grilling lands that round's Brief under the move
as well, frozen where it lands and beside the earlier round's rather than over
it. **And the Event is the whole form frozen**: the digest and interrupt ticks,
the Pairing as it was picked and the companion rows asked for, all recorded
beside the target and the body in the steer's own transaction, and drawn in the
details pane as the form the human filled, read-only. So every Steer opens a
pane, whether or not it carried a document, and the item the form was written in
stays as the record of what was chosen — one recorded before all of it was kept
draws the fields it has. The Pairing the form settled is recorded as the
**Conversation's** rather than one session's, because steering re-settles what
runs the work — which is also why the pick is part of the form: a steered Draft
has none fixed yet. It settles the role the target runs its sessions under,
which is one apiece except for a wrap-up: that both builds and reviews, so the
one pick reaches the Review Pairing as well — but only to **fill** one nothing
was picked for, never to replace one that was. The picker is labelled for the
state's own work and prefilled with what builds, so a human who changes nothing
on it has said nothing about the review, and an account they chose on the
composer to be a fresh set of eyes stays that.

**And the submit resumes in the same press.** The pending steer is taken away in
the transaction that writes the record, the stop the press left is cleared, and
what that state ought to be running starts — a fresh grilling, the instruction
session or the next step off the branch, the wrap-up's watchers, the follow-up's
own session. Into Done it is the move alone.
_Avoid_: redirect, retarget, override, transition, take over, reopen and manual
task (both retired: a steer into Grilling is what reopening a Done Conversation
was, and a steer into Implementing with a hand-written instruction is what a
manual task was)

**Follow-up**:
Where a Conversation goes when the human wants something taken up about work
that is already on a pull request: a session of their own, answering what they
ask and doing what they want done about it, for as many rounds as they want.
Not a rung of the ladder — it hangs off the wrap-up rather than following it —
with two ways in: a **Steer**, offered from Done, from Wrapping and from Closed
and only where the record holds a pull request, and a **Tinker** Conversation, which
starts here from its Draft on a fresh branch with nothing on a pull request yet.

**The brief is what it is about**, written into the steer and required there:
nothing on the branch could stand in for it, a follow-up being something the
human wanted rather than a step of the run. It lands as the Steer Event's own
body, which is where a session started again reads it back from — along with
the rounds already answered under it, this follow-up's own rather than the
Conversation's, both read from the newest steer into Follow-up down. **A
Tinker's is its own Brief**, no steer having opened it: a session started again
is read the Brief at the foot of the Timeline, with the rounds answered since
the move into Follow-up its Start wrote.

**The rounds are ordinary Question Sets.** The session answers what was asked,
does what was asked for, commits it, and pushes where the branch is on a pull
request, so the checks run while the human reads — a Tinker's is on none until
its ending opens one, and there the commit is the whole of the round: nothing
pushed to a branch nothing is tracking, and no pull request opened either way —
and puts the round to them as one Set. Nothing about the state makes its Sets
special: the agent writes an ordinary Preface, ordinary Questions and an
ordinary Postscript, and it never asks whether there is anything else.

**What ends it is the human's mark and the session's Done signal together**: the
newest round they answered carries **Nothing else**, and the session says it is
done. The mark itself never reaches the agent — the Response it is handed
carries no trace of it — so what a session goes on is a round that left it
nothing to do and nothing to ask. The mark alone would end a follow-up in the
middle of
the work the last round asked for, and a signal without the mark is refused —
whether there is anything else is the human's to say. Then the session is ended
and the Conversation is Wrapping again over the pull request it was opened
about, with the checks put back to waiting where the follow-up pushed anything —
*back to Done* being that wrap-up's own settling rule rather than anything a
follow-up decides. A Tinker that ends holding no pull request goes by what its
branch holds: commits mean Wrapping, the `submitting` step opening the pull
request first; none mean Done.
_Avoid_: follow-up task, comment round, reopen, chat, Q&A

**Investigating**:
Where a Conversation goes when the human wants a question about the code
answered rather than anything changed: one session, under the Implementation
Pairing, reading the code and writing and running whatever probes it takes to
find out, in rounds of Question Sets for as long as the human wants. The one
working state of the **Investigate** Process, and Follow-up's sibling rather
than a rung of the ladder — with the same two ways in, a **Steer** and a
Conversation starting there from its Draft, and the same brief-shaped
requirement on the steer.

**It commits nothing.** The Worktree is writable because investigation writes
probes and runs them, and the session is told to leave every one of them
uncommitted: the scratch is the point, the Diff on every Set shows it, and the
Worktree goes when the Conversation is closed. Which is why this is the one
place the **Done signal** is accepted over uncommitted changes, and the one
working state that never ends on a pull request. The branch is still named — a
Conversation's title is worth a cheap rename — and it outlives the checkout with
nothing on it.

**And the scratch is taken back out where the Conversation goes back to work.**
One that ends **Done** keeps it: nothing is going to work in that checkout
before the close takes it away. One that lands in a state something runs in
hands the same checkout to sessions that commit and push — each of which stages
everything it finds — so what the investigation wrote comes out on the way,
leaving the checkout as the **Steer** found it. Which is why the steer writes
down what each checkout was *already* holding uncommitted: a path that was half
done before the question was asked stays half done, and only what the
investigation added goes. A path on both lists stays, the record holding paths
rather than contents — a probe left in a file somebody was working on costs a
line in a diff, and reverting it would cost them the work.

**What ends it is the human's mark and the session's Done signal together**,
exactly as a follow-up: the newest answered round carries **Nothing else**, and
a signal without the mark is refused. **Where it ends is where it came from.**
An Investigate Conversation came from its own Draft and ends **Done**, with no
wrap-up, no watchers and nothing dispatched. One steered into Investigating
returns to the state it was steered from, nothing else about it changed — so a
question asked in the middle of a wrap-up leaves the wrap-up where it was rather
than ending it, which is what a follow-up does too. Draft, Closed and
Investigating are the three states nothing returns to, so an Investigating
steered out of any of them ends Done as well: the first two have a way in of
their own, and an investigation sent back to Investigating is one the mark could
never end — the move that lands it there opens a fresh window, and the tick that
ended the last round falls outside it. Which state to go back to is written down
beside the **Steer** that made it, being a fact of the steer rather than
something to read back off the Timeline.
_Avoid_: research, spike, exploration, read-only mode, question state

**Nothing else**:
The control that ends a follow-up or an investigation: a checkbox in the closing
section of its Question Set, under the set-level comment box it shares that
section with, saying there is nothing more the human wants from this round of
rounds. Drawn on a **Follow-up**'s Sets and an **Investigating**'s, and on no
others — the two states whose end is the human's to say rather than the
session's.

Not a Question and not an Option. It answers nothing anybody asked, so it rides
the Response as a field of its own the way a picked Direction does; and it is a
checkbox rather than an Option because there is nothing here to choose between,
a second click taking it off again.

**The agent never sees it.** The mark comes off the Response on the way into
the store and is kept beside it, so what a waiting session is handed is byte
for byte what it would have been handed without one. The agent writes an
ordinary Postscript and reads an ordinary Response; how a follow-up ends is
Verkstead's business rather than the session's.

**Never sticky, and the newest answer is the one that decides.** Everything
written beside it still goes back and the agent finishes the round, so a round
that ticks it and asks for one more thing in the comment goes round again — and
an answer without the mark puts the follow-up back to running.
_Avoid_: anything-else question (the agent asks none), done, close, opt-out,
finish flag

**Waiting on checks**:
What a wrap-up has narrowed to when the review is answered, nothing said on the
pull request is left unaddressed, every pull request merges, the checks alone
are outstanding and nothing is running in the Worktree. A **Notice** says so on
the Timeline, once per narrowing; the status button reads the words where its
status word goes, and the sidebar row reads them in place of the state word,
Wrapping being what has narrowed.

A pull request that is not **mergeable** is not this, and says nothing: what
that one is waiting on is somebody resolving a conflict rather than GitHub
finishing something.

A condition of Wrapping rather than a state, exactly as *blocked on you* is a
condition of an active state: the state word is untouched, and the only thing
stored is the mark saying the line has been written. What it is drawn from is
the wrap-up's own settle facts and the sessions register, read together every
time they are asked.

Nothing to do about one, which is why it is drawn quietly and pushed to no
device: the checks are GitHub's to finish. Leaving the condition takes the mark
with it, so a fix session dispatched or a comment landing and the wrap-up
quietening again is a fresh Notice rather than a duplicate of the first or a
silence.
_Avoid_: blocked on you (that is about the human, this is about GitHub), CI
(the word here is checks), pending, green, state

**Waiting to join**:
What a **Stage** whose every task is done is doing while it is not yet its turn
to join its roadmap's chain. No finish session is launched: a **Notice** says so
on the Timeline and names the Stage or Stages it is waiting on and why, the
status button reads the words where its status word goes, the sidebar row reads
them in place of the state word — Implementing being what has come down to this —
and the Stage's row on its roadmap's card reads them where a Stage's state goes,
off the same register at the same moment.

Two things are waited on, and the second is what makes a queue of Stages read as
a queue rather than as two stalls. A Stage **already in the chain that has not
settled** is a branch still moving, and nothing rebases onto one. A Stage **whose
tasks finished before this one's and which has not joined yet** has the next
turn — and this one goes on waiting through its join, by the rule above, until it
settles. So two Stages finishing close together are let in one at a time, in the
order their tasks finished, and the first one *joining* releases nobody.

A condition of Implementing rather than a state, drawn exactly as *Waiting on
checks* is drawn one state later: the state word is untouched, nothing is pushed
to any device, and the run holds its registration across the whole wait, so a
held Stage is one being driven rather than one standing still. The hold itself is
stored nowhere — it is a task of the running server, so a restart is holding
nothing and the resume that takes the Stage up finds it held again. The **place
in the queue** is stored, and written once, which is the one thing here that has
to outlive the process: the wait may be long, and a restart that made the order
afresh could let two Stages in the other way round.

Only a Stage: an ordinary feature's backlog belongs to no roadmap and joins no
chain. And only the join — a waiting Stage's own work, its checks and its review
wait on nobody. **The joins are the one thing a roadmap does in single file**,
so a Stage whose wrap-up cannot finish holds up every later Stage's join,
dependent on it or not. That is the price of never rebasing a branch anybody is
reading. See ADR-0021, *The chain*.
_Avoid_: blocked, stalled (nothing has gone wrong and nothing is waiting on the
human), queued (the order is the server's own bookkeeping; what the human is
shown is which Stage is being waited on and why), stacking or rebasing (that is
how the branch gets in, and it is the repository's business), state

**Check rollup**:
How a pull request's checks are getting on, taken all together and said in one
word: anything red reads as *failed*, else anything unfinished reads as
*running*, else *passed*. The **pull request** card draws it as the icon GitHub
draws beside a pull request — a tick, a cross, a dot — on the right of its head.

Written down on every poll of the checks watcher and per pull request, as
**Mergeable** beside it is: a suite is a fact about one branch, so a Conversation
ending on a read-write companion's pull request as well as its own draws each
card's own icon, and so does every branch of a stack. It outlives both the poll
and the server: a Conversation carried to Done keeps the icon the last poll
earned it. Which also means it can be stale, the watching stopping when the
wrap-up is over — and what freshens a stale one is opening the pull request's
details pane, which asks GitHub the same question on its way to listing every
check by name, with its own mark and a link to its run.

Never guessed at. A pull request nothing has asked GitHub about has no rollup,
and neither has one in a repository with no CI — *not known* is a third thing
beside green and red, exactly as it is for the watcher meeting a Forge that
will not answer, and what a card with no rollup draws is no icon.
_Avoid_: status, CI (the word here is checks), green as a state name, one check
(the rollup is the whole suite)

**Mergeable**:
Whether GitHub can merge a pull request into its base as it stands, asked of the
same call the **check rollup** comes back in and written down per pull
request. A branch its base has moved under conflicts without anybody having
touched it, and nothing lands after that — so being mergeable is one of the
things a wrap-up waits on before it reaches Done, one settlement per pull
request beside the checks and the comments.

Three answers and each is its own thing: *mergeable* settles it, *conflicting*
puts it back to waiting, and *unknown* — which is what GitHub says while it is
still working the answer out — changes nothing at all and is written down
nowhere, exactly as a Forge that will not answer about the checks is. So what
stands about a pull request is the last thing GitHub actually said about it.

**A conflicting pull request has a session sent at it**, the way a failed check
does and through the same dispatch: one under the Conversation's implementation
Pairing, inside the bundled addressing skill, told which pull request will not
merge and which worktree to work in, and told to put the base branch's work on
the branch by the configured **resolution strategy**, resolve the conflicts, run
the repository's tests, commit and push. Two goes per pull request, counted as
each session is dispatched and kept across a restart; one out of goes waits for
every other pull request's before the run stops, and the stop's Notice names the
pull request that would not merge clean. Resume, a steer into Wrapping and the
press below all forget the count, exactly as they forget the checks'.

**A stack is one session and one count**, and the exception to the paragraph
above: a **Fix Merge Issues** Conversation may hold a whole stack of pull
requests in one repository, and a conflict anywhere in it sends one session told
the ordered list from the bottom — a fix low in a stack changing everything
above it — with the goes counted per stack rather than per pull request, and `gh
stack sync` doing the work whatever the resolution strategy says. What that
session is told is the chain, the one worktree every branch of it is reached
through, a `git fetch` and a local branch at origin's commit for each of them
before the chain is adopted where the worktree holds no registry of its own —
an adoption creating a branch it cannot find, and the sync force-pushing what
it adopted over the real one — then `gh stack sync`, and `gh stack rebase` for
whatever the sync backs out on, the repository's tests, and every branch
pushed. Which command adopts the chain is the session's: `gh stack init` is
documented for one branch onto its predecessor, and Verkstead does not spell
out an argument list the extension may not take. Every other Conversation holds
one pull request per repository and is the paragraph above.

**And the extension is asked for before anything is sent at a stack.** `gh
stack` is a separate install and a session's `gh` runs under a home of
Verkstead's own, so the host having it says nothing about what a session would
find: it is asked by **looking for the directory it would be in** under that
home — an extension of a command-line tool being a directory inside the tool's
own data directory, and the server running no `gh` of its own to ask with — and
a Sandbox without it stops the run with a Notice naming the extension and the
one command that installs it, before a go is spent rather than after two
sessions have failed at their first command. Nothing else about the wrap-up stops with
it: the checks and the merge are read and written down on that same poll, so
what the human comes back to says where the stack had got to.

**And it goes on being asked after Done.** A wrap-up's watchers stop when the
Conversation reaches Done, and the pull request goes on sitting there waiting to
be merged while its base moves under it — so a sweep of its own asks, every
fifteen minutes, about every Done Conversation's pull requests. What it writes
down is the same reading and one beside it: where the pull request has got to,
which is *open*, *merged* or *closed*. A pull request recorded merged or closed
is never asked about again, that being a question with a final answer; a Closed
Conversation is never asked about at all, and an **Archived** one with it, a
human who has closed the work being finished with it. Nothing is dispatched from
there and nothing moves: after Done a conflict is the human's to decide about,
and the sweep's part is that the fact is there when they look.

**And the human has one press for it.** A Done pull request's details pane
offers **Resolve conflicts** while the recorded fact says the branch conflicts,
and pressing it sends the Conversation back into Wrapping to have another go:
the conflict is something the wrap-up waits on again, both counts of spent goes
are forgotten the way Resume forgets them, and the watchers dispatch the
resolution session by the rules above. The review's settle is deliberately left
standing — the work was reviewed and carried to Done on the strength of it, and
a base that has moved underneath it since is not a reason to read the branch
again — so no review session runs anywhere in it, and the ordinary settling rule
carries the work back to Done once the resolution pushes and the checks on it go
green. A press rather than a **Steer**, which would read the branch afresh. The
Timeline says it in a steer's shape — the human's own line above the machine's
move, because a long record should say who decided this — and in words of its
own, because a steer into Wrapping needs no instruction either and the two would
otherwise be the same line. They are not the same act, and which of them happened
is the thing a record months old has to be readable back for.

Opening a pull request's details pane asks GitHub the same two things on its way
to listing the checks, so it freshens both wherever the Conversation has got to —
the way it already freshens a stale **check rollup**.

**And the conflict is drawn.** The **pull request** card carries a mark beside
its check rollup wherever the last look said *conflicting*, in whatever state the
Conversation is in, and the details pane says the same in words. One recorded
fact drawn one way everywhere, and never guessed at for the rollup's reason: a
pull request nothing has asked about draws nothing, *mergeable* and *unknown*
draw nothing, and the mark goes the moment a fresh reading says the conflict is
gone. What tells an open page to look again is the Nudge the Conversation
already carries, sent where the word changed rather than on every poll.

*Can be merged* rather than *has been merged*: Verkstead never waits for the
merge itself, which is the human's act and the one this pipeline is built
around. The sweep above asks whether it has happened, which is not the same
thing — it is watching for the moment there is nothing left to watch, rather
than holding anything up until it comes.
_Avoid_: merged, landed, mergeability, clean (the words here are mergeable and
conflicting)

**Resolution strategy**:
How a resolution session is told to put the base branch's work on a branch that
conflicts with it: **merge**, which merges the base in and pushes, or **rebase**,
which rebases the branch onto the base and force-pushes it with a lease. The two
are different acts on a branch rather than two spellings of one, so the session
is told which rather than left to pick.

Merge is what a Verkstead nobody has configured does, and that is the whole
shape of the setting: a rebase rewrites what reviewers have already read and
breaks anything stacked on the branch, and nobody should meet that for never
having found a settings page. What it costs is said here rather than beside the
choice — the page is a select of two words, and a paragraph under a control the
human has already understood is one nobody reads twice.

Said once for every Repo of the whole cluster, as a **Replicated record** under
ADR-0028's rules
([ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md)) — an
absent record meaning merge, as the absent key before it did — and that is the
whole of the answer about any of them. A save on any device is what every
device's next resolution obeys, so the **Git** section of the settings is where
this is picked whichever device is open at it. A Repo could once be given one of
its own, from its own settings pane; an override no settings page draws would be
a Repo rebasing with nowhere to read why, so the record is where this is asked
and the only place.
**Out of `config.yaml`**, the way the **Instructions** text came out of it: the
`conflict_resolution:` key a device from before held is taken up once and
dropped from the file, stamped older than any edit so no device's old file beats
a human's save, and a key written back in by hand afterwards is ignored, the log
saying so.
_Avoid_: merge strategy, conflict policy, force push setting

**Rescue**:
The canned line Verkstead types into a session that has gone **Idle** without
asking anything, saying it is done or declaring a wait. A session reaches the
human in exactly one way — the Question Set it sends — and ends in exactly one
way, the **Done signal**, so one sitting there with its turn over and neither
made leaves a Conversation nobody can move. So it is spoken to, through the
terminal a watcher's keystrokes go through, and offered the three moves that
would end the silence: carry on with its next step, run `verkstead done` if the
work is finished, or put where it has got to to the human as a Set — and told to
declare a wait where work of its own is still running in the background.

**Three things at once**, and none of them is enough alone: **Idle** for the
grace, nothing open on the Conversation, and no **Declared wait** standing. A
session still at work is at work — which is its backend's judgement rather than
one rule for all of them — one sitting on a Blocking Ask is waiting on the human,
for as long as they take, and one that has declared a wait is not Idle at all.
An answer arriving, or a line typed in, starts the grace again, and the session
being seen at work after it is what says the line landed. What the session has
landed is no part of it: work landed and not signalled is exactly a session to
speak to, the signal being the one thing that ends it.

**Every session Verkstead launches**, one loop and one condition, whatever the
session was sent for.

**It escalates, and never stops a session.** A Rescue the session answers puts
the count back to nothing. After three in a row with no answer Verkstead tells
the human instead — a Notice on the Timeline and a push to their devices, which
is what a stop sends, without the stop. The session stays alive, the card reads
*blocked on you*, and the Rescue holds off until the session is seen working
again; what happens next is the human's, typing into the Screen, steering or
pressing **Stop**. Nothing goes on the Timeline for a rescue itself: it is
Verkstead prodding an agent rather than anything the work has got to, and the
line is in the session's own Capture. See ADR-0018.

**What the human sees of it is a condition** rather than an Event — *idle 4 min,
spoken to once* — drawn beside the lifecycle word on the card and in the row's
label, the way *Waiting on checks* is. Its two halves are the rescue's own
reading of the session, read as the page is drawn and stored nowhere: how long
it has been **Idle**, against the same grace the rescue arms on, and how many
times it has been spoken to. So it goes the moment the session says anything, an
answer is put in front of the human, or the run ends — and a session sitting on
a Set never wears it, that being a human with something in front of them rather
than a Conversation nobody can move. Without it a parked agent and one hard at
work read alike, which is ten minutes somebody spent watching a session that was
never going to say a word.

**It comes up when the Rescue has spoken rather than when the clock passes.**
The idle clock counts from the session's last byte and nothing resets it when a
Set is answered, so a condition drawn on the span alone would open with *idle 12
min* the moment the human picked, the twelve minutes being their own
deliberation — which is why the rescue holds off until it has seen the session
at work since it was last stirred. The count is the register's proof that the
hold-off is over, and the line the rescue typed echoes, so the span from then on
is the silence since Verkstead spoke.
_Avoid_: Nudge (that is the viewer's signal), retry, reminder, ping, poke

**Stalled**:
A Conversation in a driven state — Grilling, Implementing, Wrapping or
Follow-up — with nothing registered as driving it and nothing on it saying it
is **Stopped**. Nothing is moving the work and nothing is saying so, which is
the one condition Verkstead has to notice on its own account. A condition an
active state can be in rather than a state of its own — the Conversation is
still Grilling or Implementing or Wrapping or Follow-up, and that is the half
of it that is wrong.

The condition rather than the record of it. A sweep looks every minute and
**stops** what it finds, by circumstance rather than by anybody's decision, so
what the human sees is a Conversation stopped with a Notice on it and a Resume
to press — and what a restart sees is one it may take up unasked.

Judged by whether a driver — a grilling session, the watcher a Pick armed on
one, a runner loop, a wrap-up's watchers, the task seeing a follow-up's session
out — is registered, rather than by how long nothing has happened. Wrapping
idles for days under live watchers and is perfectly healthy; so are the gaps
between an unattended run's Steps. Draft, Done and Closed are never stalled,
nothing being supposed to drive them.
_Avoid_: blocked on you (the mark a stall is precisely without), stopped (what
a stall becomes, not what it is), state, stuck, hung, idle

**Archived**:
A Closed Conversation the human has taken off the sidebar, there being nothing
left to read on it. A fact about the list and nothing else: the Timeline, the
branch and the Conversation's own page are exactly where they were, and opening
it by its URL shows all of it. Offered on a Closed Conversation alone — a
Conversation still being worked on belongs on the list it is being worked from,
so it is closed first and archived after. **Close and archive** is that order
in one press, for a Conversation the human is finished with and finished
looking at; it refuses what closing refuses and nothing more.

Reversible, which is what tells it from **Locked**: nothing is confirmed,
because the archiving itself loses nothing. The two words are not each other's
— one is a Question Set settling for good, this is a Conversation leaving a
list. What archiving does start is the Cleanup's clocks — a **Trimmed**
Conversation some days on, a **Deleted** one later where the settings turn
that on — and unarchiving stops them; what a cleanup has taken by then stays
taken, which is those two entries' story rather than this one's.

Two ways back, and they are different things. **Unarchive** takes it out for
good, and the Conversation is on the sidebar again as it was. **Show archived
conversations** is a way of looking rather than a change to anything: with it
on, what has been archived is drawn in its ordinary place; with it off, it is
not. That is the human's standing choice rather than a device's, so it is kept
beside the archivings and read back on every load.

And a **Steer** is a third, which nobody presses as one. Only a Closed
Conversation is ever archived and a steer is the one move out of Closed, so
steering an archived Conversation anywhere — Done included — takes it out for
good, in the same move, and the Cleanup's clocks stop with it. An
**Investigating** steered out of one ends by going back to Closed, and lands
there on the sidebar: the answer is on the Timeline, and putting it away again
is the human's press.

**In a cluster that switch is one switch for the whole Merged List, and it is
the opened device's.** The choice is about a list, and the list in front of them
is every **Member**'s merged with that device's own — so the position that
device's switch stands at is what governs every member's rows, and each member
is *asked* with it rather than told to change its own: a member's own switch is
its standing choice for the browser in front of *it*, and a hub writing it would
be one device changing what another one sees. The moment the switch moves, every
list the hub holds is read again, each of them having been fetched under the
position before it. And whether the switch is worth drawing folds the same way —
*anything archived anywhere* — so a device with nothing of its own still draws
it while a member has something behind it, that being the only way a member's
archived rows could be brought back.
_Avoid_: locked (the Question Set word), deleted, hidden, closed (the state
being archived, not the archiving), done, restore or unhide (the word is
unarchive)

**Trimmed**:
An **Archived** Conversation the Cleanup has taken the bulk out of: the full
agent output, the transcripts and the session records are gone, while every
card on the Timeline stays — the Brief, the Question Sets, the commit
summaries, the pull request — so the record still reads whole, and a Share of
it is the Share it always was, a Share never having included what trimming
takes. Named on the Conversation's page, and a card whose drill-down is gone
says so rather than breaking; nothing anywhere announces a trim to come, only
one that has happened. On by default, three days after the archiving, with the
checkbox and the days in the settings' Cleanup section; a fresh archiving makes
a Conversation trimmable again, so one steered back to life and put away again
has its new bulk taken too.
_Avoid_: pruned, compacted, cleaned (the sweep's word, not the state's)

**Deleted**:
A Conversation the Cleanup has removed for good: every row it owned, Timeline
and all, gone from the sidebar even under Show archived, its URL answering
plainly that there is no such conversation. The one thing in Verkstead that
forgets, so it ships off — thirty days after the archiving where the settings
turn it on, and never anything the human did not archive first. It touches
nothing outside Verkstead's own record: the git branch stays, because a branch
is the repository's and may hold work worth reading, and a published Share
stays published, because publishing it was deliberate.
_Avoid_: purged, erased, removed, archived (deletion is the end of an archived
Conversation, not a kind of archiving)

**Unseen**:
A Conversation Verkstead has told the human about and they have not looked at
yet. The only thing in the record about the person rather than about the work,
and kept on the server for that reason: a mark held in a browser would be one
their phone had never heard of, and news read on the phone would leave the
laptop's sidebar still calling for attention.

One thing writes it: the wrap-up that carries the work to **Done**, in the same
breath as the push it sends about it. A milestone nobody was watching happen is
what a mark saying *look here* is for — and a **Steer** to Done is the human's
own act, so it pushes nothing and marks nothing. Opening the Conversation is
what takes the mark away, said by the browser in a call of its own rather than
happening on the way past a read — and **Closed** takes it away too, that being
the human saying the work is over wherever it had got to: nothing about a Closed
Conversation asks for them, the news it was carrying included.

Drawn as the same accent disc a Conversation waiting on the human carries: one
mark meaning *look here*, because two would be a list to decode instead of one
to glance down. Which of the two it is is in the row's read-aloud label, and
where both are true the waiting is what is said — a Conversation with something
to answer is asking for a reply, one with news is only asking to be read.
_Avoid_: unread (nothing here is a message), badge, alert, notification (that is
the push, this is what is left behind it), new

**Blocking Ask** / **Store-and-nudge Ask** / **Deferred Ask**:
The three ways an agent puts a Question Set to the human. A **Blocking Ask** idles
the session until the Response arrives, as every ask does in askance. A
**Deferred Ask** does not idle it: the Set waits in the Timeline and its
Answers are folded into a later session's prompt. Work blocks only on Questions
whose Answers affect work about to be done.

`verkstead ask --deferred` is the third one, and that difference is the session's
alone: it is the agent saying it will carry straight on, on every backend. Both
land on the Timeline, both leave the Conversation *blocked on you*
and both notify the human's devices; a deferred one says on the Timeline that it
is deferred, and its badge says no agent is waiting rather than that one has
disconnected. What is deferred is how it was asked rather than anything in the
Set, so it is kept beside the stored body rather than in it.

A **Store-and-nudge Ask** is the two halves the other way round, and is the
ordinary ask on a backend that cannot hold a shell command open for hours: the
Set is *stored* as a deferred one is, so `verkstead ask` returns at once and the
session ends its turn — and a session is *idling* on it all the same, waiting
for the line Verkstead types into its terminal when the Response lands, which it
answers by fetching the Answers with `verkstead answers`. Which of the two an
ordinary ask is is the backend's fact rather than the Set's: the CLI asks the
same way everywhere, and the server reads the agent type of the session that
asked. What the human sees is a deferred-shaped ask, because nothing is holding
a connection open on it; what differs is underneath, where everything that
decides a session's fate — the Rescue, a wrap-up's proposals,
the locking of what a gone session left open — counts it as a question somebody
is standing behind.

The **nudge** in that name is one line typed into the session's terminal, down
the channel the Rescue types through and a watcher's keystrokes take — not the
viewer's **Nudge**, which is a signal to a browser and reaches no agent. It is
written as the human would write it and names the Set and the command that
fetches it, because a session that has ended its turn has neither in front of
it; the line and the Enter behind it are typed a moment apart, an interface
reading a burst as a paste. It is typed wherever the Response arrived from and
only where there is a session idling on that Set to type it at. Nothing goes on
the Timeline for it — it is Verkstead speaking to an agent rather than anything
the work has got to — and the session's own Capture holds it, the same account
the Rescue gives of itself.

**And the same line is what a Blocking Ask falls back to when its wait is
gone.** The wait is what delivers a blocking ask, and a wait is a shell command
a harness is running in the background: a harness that stops one leaves a Set
answered, a session alive and nothing between them — a Conversation nobody can
move, which is the Rescue's own case and the one shape of it the Rescue cannot
see, because there is something open on the Conversation. So a blocking ask
answered and not collected is nudged like a stored one, after a window long
enough that a wait merely reconnecting is never spoken over.

What decides that is the **Delivery** and never the badge: *answered, with no
Delivery* is the whole of the condition.

The **folding** is the far end: when a session is started to build, every
answered stored ask of that Conversation nobody has been told about goes into
its prompt, oldest first, under the documents the prompt is built from — a
Deferred Ask, which had nobody to tell from the start, and a store-and-nudge one
whose session went before it fetched. Each is
folded once, and that it was folded is recorded rather than worked out from what
is answered. **The digest names whatever was attached to each Answer**, under
the decision it came with and by the path the session reads it at, because the
session it is folded into never saw the file handed over — and the summary a
relaunched grilling is primed with, being the same digest, names them the same
way. The one session never folded into is a relaunched grilling, which
is already primed with everything the Conversation has answered.
_Avoid_: sync/async ask, hard/soft question, urgent question

## Question Sets

**Question Set**:
A batch of Questions submitted together by one agent, or by Verkstead itself,
with a Preface and a title. The unit that lands on a Conversation's Timeline, gets answered, and is
locked. Reached through the Conversation it was asked from and nowhere else:
a second way in would be a second thing to keep true. While it waits, its sheet
is also where the work is widened: an **Addition** picked at any Answer, or a
**Set-level Attachment** put at the comment box (ADR-0028).
**A Set may be Verkstead's own** (ADR-0029, *Verkstead asks with a Question Set
of its own*). Verkstead asks one where declared work wants a device that is
asleep or not yet permitted, and where an agent's `verkstead transfer` names
one. It is drawn *asked by Verkstead* on the Timeline and the sheet, and it
reaches the phone as any open Set does. Its Options are what the human can do:
*Move to* each unpermitted device, against *Run it here* (or *Keep it here*,
on the agent's call). No agent waits on it, so **a handler of Verkstead's
settles it** the moment the Response is stored, from either way a Response
comes in, and runs the Option picked. While it is open it holds the work's
place, and for a sleeping device it is the wait: no Option means *wait*.
_Avoid_: request, batch, ticket

**Unreadable**:
What a stored Question Set is when the build looking at it cannot deserialize
the body it was written as — ordinary schema movement, a field having left. It
is drawn as a row saying so, on the Timeline it has always been on, with the
stored body reachable and nothing offered to answer or lock it by. The rule
is ADR-0006's, applied to the Sets themselves: keep what was written and defer
rendering it, so that one record the schema has outrun costs its own row and
never the Timeline around it. Nothing rewrites a body to make it readable —
it is the record of what was asked, and a later Verkstead should find it as it
was written. Distinct from Unanswered, which is a Question the human left open.
_Avoid_: corrupt, invalid, broken, unparseable, legacy

**Preface**:
The markdown context that accompanies a Question Set, giving the human
everything needed to understand the Questions without seeing the agent's
session.
_Avoid_: description, context, body

**Postscript**:
Optional markdown the agent closes a Question Set with, rendered in the
section that closes the page, above the set-level comment box it shares that
section with — open-ended invitations only: suggested discussion topics, or
whatever else the human might take up in their comment. Never carries a
decision, however small — anything decidable, even a trivial yes/no, is a
Question. Named in the table of contents like the Preface, and headed for
the box alone on a Set that closed without one. Not a Question: a blank
comment beneath it means nothing to add, never Unanswered.
_Avoid_: epilogue, closing, anything-else question, trailing decision

**Question**:
A single labelled decision put to the human. Carries an agent-supplied opaque
label (e.g. `Q7`), markdown prose text, and optionally Options and
Sub-questions.
_Avoid_: item, prompt

**Sub-question**:
A leaf Question nested one level under a Question, labelled by letter
(e.g. `Q7a`). Sub-questions never have their own Sub-questions.
_Avoid_: child question, part

**Heading**:
A Question carrying Sub-questions and no Options of its own. Its text heads
them rather than asking anything: it is drawn without a field, and no Answer
comes back for it — a Response carrying one is refused. Read off the shape,
never declared.
_Avoid_: group, parent question, section

**Option**:
One discrete choice offered on a Question or Sub-question, numbered `.1`,
`.2`, … Its text is a label rather than prose, so markdown in it is inline
markup only. At most one Option per question is the Recommendation.
_Avoid_: choice, answer option

**Recommendation**:
The Option the agent marks as its preferred answer (the grammar's `★`).
_Avoid_: default, suggestion

**Answer Table**:
A question's Options declared with tabular data, one row per Option, drawn
by the viewer as a table whose rows are the selectable Options — the row is
picked in place of a list entry, and the Recommendation and the selection
are marked on the row.
_Avoid_: options table, comparison table (the Guide's generic layout
advice), grid

**Answer**:
The human's resolution of one Question or Sub-question: a selected Option,
free text, and/or a file put on it — **a file alone is an Answer**, handing
something over being answering, so the sheet sends a question carrying one and
nothing else as answered rather than Unanswered, and the record's own rows are
what the server counts where it checks a Response. A Question left without any
of the three at submission is Unanswered.
_Avoid_: reply, response (that's the whole Set)

**Unanswered**:
The explicit state of a Question the human chose not to resolve when
submitting. The agent must treat it as still open — typically because the
set-level comment redirects the discussion.
_Avoid_: skipped, blank

**Response**:
The submitted collection of Answers (and Unanswered markers) for a Question
Set, plus an optional set-level comment. What the waiting agent receives.
May contain zero Answers.
**An Answer with files on it carries them as an `attachments` list**, each by
the path that session reads the file at — filled in from the record on the way
out rather than sent in, so what is stored is what the human submitted and one
Response shape comes back from a held wait and a fetch alike. An Answer with
no files carries no list.
**And what came with it as an `added` list**, beside `attachments` and filled
the same way: each **Addition** the Submit applied, in words and with where it
is — under the Answer it was picked at, or on the Response itself for the
comment box's.
_Avoid_: submission, result

**Addition**:
Something picked on a waiting Question Set's sheet to give the work more than it
was started with (ADR-0028): a declared **MCP server**, a registered Repo as a
**Companion Repo**, a read-only Companion opened up to read-write, or a device
ticked as a **Permitted Device**. Picked from the Attach menu on an **Answer**
field, under that Question's label, or on the set-level comment box, under none.
One Set adds each thing once.
**Recorded the moment it is picked, applied at Submit.** It is a row on the Set,
so it survives a reload and shows on another device, and its × takes it off;
nothing reaches the Conversation until the transaction that stores the Response.
Its state says where it has got to: **pending** while the Set waits, **applied**
once the Submit has put it on the Conversation, **struck** where it never will
be — a lock or a Close settled the Set without it, or a **Transfer** carried the
Set to a device holding no Repo it matches, which the chip says in words.
**Every question before anything is made.** A server whose declaration has gone,
a Repo unregistered since, a fetch that fails or a branch already taken refuses
the Submit by name, with the Answers kept on the sheet.
**Only what changes the sandbox restarts the agent**: a companion, an opened-up
companion or a server, where the session that asked is idling on that very Set,
is ended and carried on in a wider one — the second occasion of a **Carried
Conversation**. A device tick and a file restart nothing, and a Deferred Ask's
additions reach the next launch.
**Pending ones cross with the record on a Transfer**: a companion is matched on
the far end by the rule the Companion rows use and struck where it matches
nothing, a server crosses by name and meets the far end's own declarations at
Submit, and a tick crosses as it is.
_Avoid_: grant, extra, request, attachment (that is a file), upgrade (the Steer's
word for one kind)

**Set-level Attachment**:
A file put at a Question Set's set-level comment box rather than on an Answer
(ADR-0028). Keyed by the Set alone, it answers nothing: a Set with one and no
Answers is as unanswered as it was. The Response carries it in a set-level
`attachments` list, the prompt lists it under the Set's title with no Question,
and the settled Set draws it under the comment. See **Attachment**.
_Avoid_: comment attachment, Set file, general attachment

**Diff**:
The uncommitted changes (including untracked files) of the Worktrees a Question
Set was asked from, read by the server as it arrives and attached to it, so code
approval can happen in the web UI. The server knows which Conversation a Set was
asked from and can read those Worktrees itself, so nothing about it is taken on
trust from what was sent.
One block per repository a session may write in — the Conversation's own first,
then each read-write Companion Repo — each named by its Repo. A repository with
a clean Worktree contributes no block, and every one of them clean is a Set with
no Diff. The page draws the blocks under one *Diff* heading and labels every one
of them but the Conversation's own drawn alone — an unlabelled block means the
work's own repo, so naming it there would be naming it twice, and a companion's
block is named however alone it is. Which is the rule a commit card follows,
asked the same way round.
**A picture file is drawn as a picture.** A file with a picture's extension — an
SVG, or any format the Code pane opens as a picture — is drawn in the Diff as a
picture rather than read as code: *Before* and *After* side by side for an edit,
one picture for a file added or removed, on a chequerboard, and a press opens it
at full size. Nothing is stored for it: every file in a patch names its exact
bytes by git's blob ids, and the viewer fetches a picture by that id out of the
repository its block came from as the fold scrolls near — the Worktree standing
in for a file not yet staged, while it still matches. A picture no longer there
to fetch falls back to an SVG's hunks, or a line for a raster. The same in a
commit's pane, which reads through the same renderer, and a Share carries its
pictures inside the file ([ADR-0026](docs/adr/0026-pictures-in-the-diff.md)).
_Avoid_: patch, changeset

**Diagram**:
A mermaid fence in a Preface, a Question or a Postscript, rendered visually
in the viewer.
Degrades to its readable source text whenever it cannot render.
_Avoid_: chart, graph, figure

**Gutter**:
The reserved left-hand area every section of a Set page keeps when the
window is wide, one shared width across the page. Structural marks live in
it — Question labels, an Answer Table's radio-and-number column, the Diff's
line numbers — and content starts at its right edge, so all reading shares
one left axis. Invisible in itself: a section with nothing to hang there
reserves it empty. Sub-question labels stay inline with their text rather
than hanging in it.
_Avoid_: margin, sidebar, left rail

**Guide**:
The agent-facing usage instructions shipped inside the CLI and printed by
it, so an agent needs nothing beyond the binary to learn how to ask. A core
that every ask needs, plus any Topics fetched when their task arises — since
the gates Topic was retired the core is the whole of it. **One document,
tailored at print time**: what an ask waits for is the backend's channel, and
how one is *run* is the backend itself — a synchronous shell call given a long
timeout is not a backgrounded one a harness wakes — so those two sections are
spliced in at their own grains and everything about writing a Set is written
once. Which backend the reader is comes off the agent type Verkstead sets in
every sandbox; a Guide printed outside one is Claude's, which is the blocking
ask a human at a terminal has.
_Avoid_: help, manual, docs

**Topic**:
A task-scoped section of the Guide, split out so an agent pays its reading
cost only when the task is at hand — at which point it is required reading,
never optional. There are none at present: the gates Topic was the only one,
and it went when the last gate did.
_Avoid_: section, chapter

**Locked**:
What a Question Set becomes once it is settled — its Response delivered, or a
Set nobody will ever answer put away unanswered: by the human, from the page it
is on, or by Verkstead where the asking is over — a grilling relaunched over the
session that asked, or the Conversation itself closing. Permanent decision
history, and no place of its own to browse: a locked Set stays on the Timeline
it was asked from, saying what became of it, and takes no Response ever again.
Locking one by hand is the single irreversible act in the workbench, which is
why it is the single one confirmed in as many words. Nothing leaves a Timeline.
**A lock may carry a line** saying what settled the Set, drawn under it on the
card and the sheet. Only Verkstead writes one, on a Set of its own. When a
sleeping device answers before the human does, the move runs and the Set is
locked with *nuc-win answered, so the work moved there.* An answered Set can
carry a line too. *Move to* a device that is both unticked and asleep leaves
the Set answered, not locked, with *nuc-win was permitted, and isn't awake
yet.* beside the answer, and the asleep Set goes up in its place.
_Avoid_: archived (**Archived** is a Conversation coming off the sidebar, which
is reversible and about a list rather than about a Set), filed, history, log

**Liveness**:
Whether an agent is currently connected and waiting on a Question Set
("agent waiting" vs "agent disconnected"). Display state only — never causes
automatic withdrawal, and never stands in for a **Delivery**: an agent that
took its Response and exited is as disconnected as one that was killed, and
only the second is worth acting on.
_Avoid_: connection status, presence

**Delivery**:
The moment a Set's Response was handed to a session — by the wait that was
holding open for it, or by the fetch a session came back with. One per Set,
however many times it is fetched afterwards: what is recorded is that the
Answers reached somebody, not how often they were read.

Written for every kind of ask, which is the half of this that earns its keep. A
stored ask already says when its Answers went into a prompt — that is the
folding — and a Blocking Ask has no such record, because a wait that ends is a
wait that delivered. A wait that is *killed* is the case that made this a thing
to write down: without it, a Set answered and collected and a Set answered and
abandoned are the same record, and the second is a Conversation nobody can move.
Read by the nudge and by nothing else.
_Avoid_: receipt, acknowledgement, collection, read (that is a human and an
Unseen Conversation), folding (that is a stored ask's Answers reaching a
*later* session's prompt)

**Nudge**:
The data-free signal telling an open viewer page where the world moved — what
kind of thing changed, and which Conversation it belongs to where one does —
so the page re-reads only what it shows of that. It points and never carries:
what changed rides no Nudge, and the page fetches it the ordinary way. A Nudge
of a kind the page does not know, a reconnected stream, and a page returning
to visibility each fall back to re-reading everything — which is also the
whole meaning of the push-relayed Nudge. A query whose rendering holds reader
state must still reconcile its re-reads, or be `static` where its payload
cannot change (ADR-0005).
**And it says whose news it is, where it is not this device's own.** A page reads
a **Member's** Conversation through the device it opened, so that member's news
arrives on the same stream: the device holds one Nudge stream to each of its
members and announces what comes down one under that **Device Id**, which is what
the viewer's table keys its invalidation by — ids being each device's own and
colliding by construction. A Nudge naming no device is this device's own and is
the signal it has always been. One kind exists for the stream itself rather than
for anything in the world: *everything* of one device's, which is what a stream
that has just been taken up says, having no way to know what it missed while it
was down. A member that is not answering is not announced about at all: the page
keeps what it last read and goes stale, exactly as it does when its own stream is
down. See **Relay**, which is the hop those streams come back over.

**Not the carrier for a notification**, which is a sentence where a Nudge only
points. News worth a human's attention goes out on two other carriers instead:
the phones' push, and **the notice stream** — `/api/ui/push/notices`, which tells
the desktop app on the same machine every notice the phones get, in the same
words and whether or not any phone is subscribed, because Electron ships without
the push client a browser's subscription needs. Kept under the push prefix, so it
is never served over the link: a member's news reaches it the way it reaches the
phones, relayed, with the device in front.

Not the nudge in **Store-and-nudge Ask**, which is a line of English typed into
an agent's terminal. This one is a signal to a browser and never leaves the
viewer.
_Avoid_: tick, refresh signal, ping, change event, notification

**Update Notice**:
The banner the viewer shows when the server has learned that a newer release
exists than the one it is running, linking to the update instructions — the
README's *Updating* section. On a desktop install it carries this device's
**Update** in place of the link, through the same confirm card as the device's
Devices row. And wherever a member's row offers **Update**, whatever this
device was installed as, it carries **Update all**, which tells every member
that can update itself to do so and then updates this device last, where this
device can update itself ([ADR-0027](docs/adr/0027-cluster-updates.md)). The
banner itself still only informs, and nothing is installed until a press.
_Avoid_: upgrade prompt, new-version alert

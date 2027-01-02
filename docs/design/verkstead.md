# Verkstead — design

Decided in the grilling session of 2026-08-20. This document is the durable
record of that session; the MVP roadmap under `docs/roadmaps/mvp/` references
it rather than restating it.

Verkstead (Norse *verk*, work + *stead*: a workshop) is a management platform
for agentic coding. Everything is driven from a web GUI; a background
orchestrator creates worktrees, runs and monitors sandboxed claude sessions,
puts question sets and commits to the human, and executes task lists and
staged roadmaps unattended. It replaces the combination of askance (question
channel), tobico-skills/roadrunner (workflow + driver), and tobico-scripts
(sandbox wrappers) with one product.

```mermaid
flowchart LR
  SPA[Workbench SPA, 3-pane] --> SRV[Verkstead server]
  PWA[Phone PWA] --> SRV
  SRV --> DB[(SQLite)]
  SRV --> ORC[Orchestrator]
  ORC --> WT[Worktree in bwrap sandbox]
  WT --> AG[claude session]
  AG -- askance CLI --> SRV
  SRV -- github plugin --> GH[GitHub PRs and CI]
```

## Product decisions

- **A clone of askance, diverging freely.** Verkstead starts from askance's
  full history and keeps its architecture: Rust workspace + SolidJS SPA in one
  binary, SQLite store, SSE nudges, web push, server-side rendering of
  everything agent-written. *Why:* askance already holds the hard non-UI
  parts — store, push, PWA, markdown/diff/mermaid rendering — and the phone
  answering flow keeps working throughout the build.
- **askance remains a separate, maintained product.** No ongoing code sync, no
  shared crates, and **no wire-compatibility obligation** — Verkstead may
  break the `/api/v1` protocol whenever that helps.
- **Backend in Rust.** roadrunner's core (next-step decisions, git-observed
  done-signals, PTY session capture) is small, well-tested TypeScript; it gets
  ported into the server rather than run as a sidecar.
- **Frontend grows out of the existing SolidJS SPA**, becoming a fully
  responsive 3-pane workbench from day one (no desktop-only phase).
- **Private until it works.** Published as OSS later. Repo:
  `github.com/tobico/verkstead`.
- **NixOS-only for the MVP.** Linux/bwrap is a hard requirement; other systems
  can come later. Shipped like askance: one binary, NixOS module, systemd
  hardening. (*revised 2026-09-01, desktop stage 04*: later came. The desktop
  roadmap ships the app on Linux and on macOS, and a Mac runs sessions as well
  — over Apple's own sandbox rather than bwrap, to one description of what a
  session may reach, said in [ADR-0012](../adr/0012-desktop-tray-binary.md).
  The headless daemon, the one binary and the NixOS module are unchanged.)
  (*revised 2026-09-05, windows sessions stage 01*: that note ended "and
  Windows is still without sessions". Windows runs them now, on a ConPTY of
  Verkstead's own and in a fresh profile per Conversation — and with no
  boundary around them at all, so the agent runs with the human's own account's
  reach and the workbench says so on every session and every Conversation
  Terminal. [ADR-0014](../adr/0014-windows-sessions.md) is why the terminal and
  the Sandbox land as two stages rather than one; the AppContainer of its third
  is what takes the note away again.)
  (*revised 2026-09-06, windows sessions stage 03*: it did. A Windows session
  runs inside an AppContainer now, so the one description of what a session may
  reach has a third rendering and there is no unsandboxed session on any
  platform — the note is gone from the composer, the session pane and the
  Terminal pane, and the value the three drew it from is gone with it. What is
  different about this rendering is that reach is an access-control entry on the
  human's own directories rather than a mount or a policy, so a container is per
  Conversation, goes with the Worktree, and is swept at the next startup where a
  crash left one standing.)
  (*revised 2026-09-10, windows sessions stage 04*: the mechanism changed and
  the rendering stayed. An AppContainer cannot host the agent — it refuses a
  path *resolution* however well the path is granted, and will not start msys2
  at all — and a restricted SID list, a deny-only account SID and an integrity
  ceiling each broke node, both PowerShells or `bash` when they were probed on
  a real machine. So a Windows session runs as a **local account of
  Verkstead's own**, which the machine finds nothing unusual about. Everything
  above about entries on the human's own directories is unchanged; what changed
  is whose SID they name. The costs are an elevated verb once at install, one
  account for the whole installation rather than one per Conversation — so a
  session can reach every live Conversation's Worktree, and not the human's
  machine — and a launcher process that makes the pseudoconsole on the far side
  of the boundary.)
- **Single user, no app-level auth; the tailnet is the perimeter.** Unchanged
  from askance.
- **Fresh database.** No import of askance history.

## Domain model

- **There is no boundary above the sandbox** (*revised 2026-09-06, onboarding
  stage 01*: this bullet described **watched paths**, a rule said in two places
  — the environment at installation and the workbench settings — that Verkstead
  refused to operate outside of, and from within which repos were registered and
  agent accounts named. It is retired;
  [ADR-0015](../adr/0015-open-boundary-and-workbench-key.md) is why, and the
  workbench key is what covers what it half-covered). A repo is registered from
  any absolute path that is a repository root with a default branch, an agent
  profile names an account anywhere of the shape its harness keeps, and both are
  anywhere the server can read. What keeps a session's reach to its own
  conversation is the **sandbox** — the worktree, the repo's git directory, the
  account and nothing else of the machine — composed from the repo and the
  profile that conversation names, which is the whole of what it reaches. A
  path the server cannot see is refused as *missing*, which is what a hardened
  nix unit's namespace makes of a directory the module was not told to bind.
- A **conversation** is the core entity: attached to a repo and a base commit,
  starting from a **brief** (an editable markdown document). The base commit
  defaults to the default branch's tip at grill start; overriding it is picking
  another of the repo's branches out of a dropdown, local or remote-tracking,
  which is stored by name and resolved at grill start the same way (*settled
  2026-08-24, building ui-refinements*: it took a typed commit before, resolved
  and pinned when it was typed). Each conversation owns one branch and one
  worktree; the branch name is prefilled randomly and customizable while the
  brief is drafted — and the prefill is Verkstead's own name rather than one
  anybody chose, so a draft still carrying it is titled *Draft* everywhere and
  its branch field stands empty, the random name being drawn nowhere at all
  (*refined 2026-08-29, building optional-steps-and-auto-branch*). Worktrees
  live under Verkstead's own data directory and are kept until the conversation
  is closed — *corrected 2026-08-20, building stage 02*: this said "archived",
  and there is no archive action on a conversation. Closing is what the teardown
  hangs off, and it leaves the branch alone.
- **States:** Draft → Grilling → Direction → Implementing → Wrapping → Done
  is **Develop**'s ladder, and a ladder is now a Process's to declare rather
  than a shared enum — *corrected 2026-11-23, building stage 11*: this said
  *Lifecycle*, and there is no such enum. A state is the word the
  `conversations.state` column holds, read against the manifest of the Process
  the Conversation is on (ADR-0030, *Process*); Draft, Done and Closed are
  Verkstead's own, which no Process declares and none returns to.
  *Blocked on you* is a badge on any active state, not a state. Closing
  is possible from any state, and **Closed** is a state of its own — off the
  ladder rather than on it, since every other state is somewhere the work has
  got to. A conversation that is closed or Done is got back into by steering
  it, a steer into Grilling being what opens a new brief round (*refined
  2026-08-26, building close-and-retirements*). A steer out of an archived
  conversation unarchives it, whatever the target, in the store's own
  transaction for the steer rather than in its handler: the Cleanup trims and
  deletes by the archiving alone, so an archiving left standing would trim a
  live conversation's output under its session (*refined 2026-10-19, building
  unarchive-on-steer*). **Follow-up** sits beside the
  ladder the way Closed sits off it: a steer from Done, Wrapping or Closed, on
  work that is already on a pull request, opens a session the human asks and is
  asked in until they are finished with it. It ends when the session runs
  `verkstead done`, which is refused until the human has ticked **Nothing
  else** on the newest round they answered (*refined 2026-09-18, building
  agent-signals-done*: it was that mark plus the session going idle with
  nothing left open); the conversation then re-enters Wrapping over the same
  pull request — with the checks put back to waiting where the follow-up
  pushed — and settles to Done the ordinary way (*added 2026-08-27, building
  follow-ups*).
- **The rescue.** A session that goes idle with nothing open and nothing to
  show for itself leaves a conversation nobody can move: the human sees only
  what arrives as a question set, and none has. So Verkstead types a canned
  line into the running session — the channel a watcher's keystrokes take —
  telling it to carry on where it has a next step, to run `verkstead done`
  where its work is finished, to run `verkstead waiting` where background work
  of its own is still running, and otherwise to summarize where it has got to
  and ask what to do next, as a set.
  The line and the enter after it are typed a moment apart, because an agent's
  terminal interface reads the two arriving together as a paste and a return
  inside a paste is a line break rather than a send. **It never stops a
  session** (*refined 2026-09-18, building agent-signals-done*: it was twice at
  most, then a stop saying the session would not ask). A rescue the session
  answers puts the count back to nothing; after three unanswered in a row
  Verkstead escalates instead — a notice on the timeline and a push to the
  human's devices, the conversation reading *blocked on you* — and holds off
  until the session is seen working again. What happens next is the human's:
  typing into the screen, steering, or Stop. A session that has declared a wait
  with `verkstead waiting` is at work rather than idle, and is not spoken to.
  Follow-up is where it started, the state where an idle session is exactly the
  failure (*added 2026-08-27, building follow-ups*). It now watches **every
  session Verkstead launches**, one loop with the state's own done-indicator as
  its parameter: a grilling's artifact, a backlog step's task file, an inline
  implementation's, an instruction's or a fix's commit, a follow-up's
  Nothing-else mark — *refined 2026-09-18, building agent-signals-done*: the
  parameter is now the session's done signal, which is what ends every kind of
  session, so one that landed its work and said nothing is exactly a session to
  speak to. A session with a set open is waiting on the human and one still
  printing is at work, so neither is ever spoken to (*refined 2026-08-27,
  building follow-ups*). And it waits for a word after
  every **stir** — the session's launch, an answer arriving, a line it typed
  itself — because what carries an answer to a session is a chain of hops
  Verkstead can see none of, and one slower than the grace looked exactly like
  a session gone quiet: it interrupted a grilling that was working, which then
  sent the human a question set nobody needed. So the grace runs from the
  session's own first word after the stir rather than from the stir, with a
  five-minute ceiling for the one that died mid-wait and will never speak. The
  line is conditional for the same reason — carry on if you have a next step,
  ask only if you are blocked — so that a rescue typed on a guess that was
  wrong costs a quiet turn rather than a set on somebody's phone (*refined
  2026-08-29, refining rescues*).
- **Agent profiles** are minimal: name, claude home dir + config file pair, the
  list of models that account can run — plus an agent-type discriminator so
  other backends can slot in later. The model
  list is the profile's own rather than one list shared by all of them, and it
  has no default entry: the profile says what is available and the pick is made
  where a session is set up. Account separation: a session is given
  something out of the profile's own account and no other. *Refined
  2026-09-17, building built-roots/01-claude-root*: the pair is no longer
  bind-mounted whole. A session's `~/.claude` is a **built root** under
  `homes/<id>` in the data directory, holding the account's credentials file
  (linked), the Repo's and the Worktree's `projects/` entries (joined) and a
  `settings.json` Verkstead writes; `~/.claude.json` is a copy, merged back at
  session end. See [ADR-0011](../adr/0011-agent-backends.md). *Which backends, settled 2026-08-29 in
  [ADR-0011](../adr/0011-agent-backends.md)*: Codex, Grok Build and OpenCode
  spend the other three slots, each at full parity. A new-type profile stores
  **one** home directory rather than claude's pair — the whole account lives
  under it — and the form offers a type only once its stage has landed.
  *Refined 2026-09-18, building built-roots/02-three-roots-and-memory*: a Codex,
  Grok Build or OpenCode session is not given that home whole either. It gets a
  built root by the same rule as Claude's — the login linked, the memory store
  (`sessions/` and `memories/` for Codex, `sessions/` and `memory/` for Grok
  Build, OpenCode's whole data directory) joined, and a configuration file
  Verkstead writes carrying only how the account reaches its model. And every
  profile gains a **memory** switch, on by default: off, the store is the
  root's own and empty, and the session's transcript is read out of the root.
  *Refined 2026-09-18, building built-roots/03-instructions-text*: a fourth part
  beside those three, on every harness — the settings page's **Instructions**
  text, written into the root as the file that harness reads for its global
  instructions (`.claude/CLAUDE.md`, `.codex/AGENTS.md`, `.grok/AGENTS.md`, or
  `AGENTS.md` in OpenCode's config directory), verbatim and alone. Written
  rather than joined, so it is Verkstead's own file and nothing of it is
  written back, and a text nobody has typed is no file at all.
- **Pairings.** What runs a conversation's sessions is a profile *and* one of
  that profile's models, picked together. Each conversation fixes **two** of
  them before grilling starts: one for grilling, one for implementation work
  (today's split: grill on fable, implement on opus) — *refined 2026-08-29,
  building optional-steps-and-auto-branch*: **three**, the wrap-up's review
  having a pairing of its own, because reviewing is a fresh set of eyes on
  what was built. Every other session a wrap-up dispatches is the work itself
  carrying on and runs under the implementation one. Every picker offers the
  pairings as one flat list, a row per profile-and-model combination — a
  two-stage profile-then-model picker was considered and rejected, since it
  costs a tap every time and the counts stay small. Two of the pickers carry a
  row that is not an account at all, **No grilling** and **No review**: picking
  one settles that role the way a pairing does and runs no session there (*same
  refinement*). All of them are fixed when the work starts, alongside the
  branch, the base commit and the brief: what runs the work is settled before
  the work begins rather than swapped underneath it. Each repo remembers the
  set it was last started with, so the next conversation on it arrives with
  every picker filled — a prefill the human may change, kept server-side so a
  phone and a desk share it. *Revised 2026-09-25, grilling
  conversation-processes*: which roles a conversation fixes is its
  **Process**'s — all three for Develop, implementation and review for Review
  and Tinker, implementation alone for Investigate and Fix Merge Issues — and
  **No grilling** is retired, a brief that wants no interview being the Tinker
  Process rather than a hole in Develop; *No review* stays, on Develop and
  Tinker. The three pickers become one **Agent** control whose shape is the
  Process's: the flat dropdown where one role is used, a panel like the Repo's
  holding the role pickers where several are. See
  [ADR-0020](../adr/0020-a-conversation-has-a-process.md).
- **Sandbox configuration** (extra read-write binds such as build caches,
  network policy) is one set every sandbox gets. It is configured in two places
  — `--sandbox-bind DIR`, and the same grammar in the workbench settings
  (*revised 2026-08-30, grilling configurable-paths*; *settled 2026-08-20,
  building stage 02*, this was the installer's alone, because each bind is a
  hole in the boundary and widening one was held to be theirs). A bind could
  also name a repo — `--sandbox-bind NAME=DIR`, given only to sessions working
  in the repo registered under that name — and that grammar is gone (*revised
  2026-09-15, building settings-ui-tidy*): a bind is a build cache or a package
  registry, which is the machine's rather than one repository's, and the scoped
  half was configuration the workbench could not draw and a second rule to read
  every entry by. The flag refuses one by name; an entry still in it in
  `config.yaml` reaches no session, draws no row and is dropped from the file by
  the next save the **Sandbox binds** part of that device's tab makes (*revised
  2026-12-16, building devices-section/02-a-members-sandbox-over-the-relay*: it
  was the Sandbox pane's, that section being gone — see the cards-and-panes
  bullet below). It is the only path list left of the two that were said this
  way (*revised 2026-09-06, onboarding stage 01*: the watched paths were the
  other, and went). The two sets union, and each keeps
  its own answer to a bind that is not there: the flag's refuses startup, the
  setting's is skipped for that session with a line in the log. What makes the
  browser half safe is not that a bind stopped being a hole but that reaching
  the page is already reaching the machine — the
  tailnet is the perimeter and there is one human behind it — while a *phone* is
  no place to be told a typo cost every session its start. On a hardened nix
  install the unit's namespace still binds what the module was given, so a
  settings entry outside it saves, says on the page that the server cannot see
  it, and does nothing until the installer widens the unit. Letting a
  **conversation** allow another repository into its own sandbox is the
  companion-repos bullet below (*settled 2026-08-27, staging companion-repos*;
  this said "wanted and is not built"): the sandbox takes a composed list, so it
  was a source to add rather than anything to undo.
- **The shared Rust build cache was the first of these controls** and is still
  the only one that is on with nothing configured (*settled 2026-08-29,
  grilling shared-rust-build-cache*; it was written up as "the one deliberate
  exception" to an installer-only rule the bullet above no longer states —
  *revised 2026-08-30, grilling configurable-paths*). It is a hole the
  **server** opens in every sandbox by default, and the checkbox that closes it
  is in the workbench settings. It was taken on the rule that *a human should never
  have a worse experience for not having checked the settings*: every
  conversation cold-built otherwise, because `target/` is inside a worktree that
  is deleted on close and the cargo registry landed in a per-session tmpfs
  `$HOME`. What sets it apart from a `sandboxBinds` entry is still worth saying
  and is now about defaults rather than about who may configure it: this hole is
  one directory of Verkstead's own making, holding nothing but build output, so
  it can be opened for somebody who never asked and the only control over it is
  the one that *takes it away*. Every bind in the **Sandbox binds** part of a
  device's tab is somebody else's directory, and is opened only because it was
  typed there (*revised 2026-12-16, building
  devices-section/02-a-members-sandbox-over-the-relay*: it was the Sandbox
  pane's list, and is that device's own now — see the cards-and-panes bullet
  below).
- **Companion repos** (*settled 2026-08-27, staging companion-repos — being
  built by that roadmap*): a conversation may add other registered repos to its
  sandbox, each read-only or read-write. Configured while the brief drafts — an
  ellipsis menu beside the branch row (the one `Menu` component, extended to
  nest) adding a row per companion: a base-branch picker like the main one, a
  mode switch, and for read-write a branch-name field that mirrors the main
  branch name until one is typed. The conversation's own repo and duplicates
  are refused. Frozen at grill start with the branch and base, and read from
  then on off the Brief's details pane, which summarises the whole of a
  conversation's configuration — the worktree directories and the picked
  pairings included, neither of which is shown anywhere today. A steer may add
  companions or upgrade read-only to read-write — never remove or downgrade —
  and an upgrade fetches and cuts from the branch's fresh tip. **Always a
  Verkstead worktree; the human's checkout never enters a sandbox**: read-only
  checks out detached at the selected branch's resolved commit (which also
  sidesteps git's refusal to check a branch out twice), read-write always cuts
  a new branch, exactly as the main repo does. Fetch-then-resolve per companion
  at grill start, refusals naming the companion, teardown at close keeping the
  branches. The sandbox binds each companion's worktree and git common dir by
  mode, and what a session builds in one with is the sandbox configuration every
  session gets (*revised 2026-09-15, building settings-ui-tidy*: it composed
  that repo's own per-repo binds in as well, until those went); the prompt
  carries one neutral companion listing and no instructions — the agent decides
  from the brief what to use. Visibility: a commit sweep per read-write
  companion with repo-labeled commit events, and Set diffs composed server-side
  per repo (the main repo's diff derivation moves server-side too, for
  consistency).
  Pipeline: **full, per touched companion** — the finish session pushes and PRs
  each companion holding commits by that repo's own review process, a touched
  companion without a PR is a deliberate stop, each PR gets its own checks and
  comments watchers, one review session and one Set cover all the PRs, and Done
  waits for every PR to settle; the merge is still not waited on. Roadmap
  stages inherit the companion set, read-write branches named per stage.
- **Repo files stay the source of truth** for task lists (`.tasks/`) and
  roadmaps (`docs/roadmaps/`). Verkstead parses and renders them; it never
  owns them. *Why:* keeps the skills' formats and the done-signal design
  (a commit is the one report that can't be half made) intact.

## Workflow

- **Grilling.** "Start grilling" creates the branch + worktree and launches a
  grilling session under the conversation's grilling pairing — *refined
  2026-08-29, building optional-steps-and-auto-branch*: the button reads
  "Start work", one press covering both ways a conversation starts, and on
  **No grilling** the same press lands it Implementing with an inline session
  on the brief alone. *Revised 2026-09-25, grilling conversation-processes*: the
  one press starts whichever the conversation's **Process** is, and grilling is
  Develop's — **No grilling** is retired, the brief that wants no interview
  being a **Tinker** conversation, which the same press lands in Follow-up. See
  [ADR-0020](../adr/0020-a-conversation-has-a-process.md). Question sets
  and captured output stream into the timeline. The agent proposes wrap-up as
  a final question set, carrying the direction chooser.
- **Direction.** The agent recommends inline / task list / staged roadmap with
  rationale; the human picks on that set, and the pick goes back to the
  still-living grilling session. That session then produces what was picked —
  the `.tasks/` backlog, the `docs/roadmaps/` staging, or (for **inline**) a
  handoff document — and the session's `verkstead done`, refused until the
  picked direction's artifact is committed on the branch, is what moves the
  conversation on (*refined 2026-09-18, building agent-signals-done*: it was
  the artifact landing plus quiet). Inline needs the handoff because its
  builder is a fresh session under the implementation pairing: the grilling
  session cannot simply continue, the accounts differ (ADR-0008).
- **Two kinds of ask.** *Blocking* asks work as in askance: the session idles
  until the answer arrives. *Deferred* asks don't block; they sit in the
  timeline awaiting answers, which are folded into a later session's prompt.
  Work blocks **only** on questions whose answers affect upcoming work.
- **No commit gates.** The agent commits on its own; review happens later.
  What the gate's summary did survives without it (*settled 2026-08-24,
  building commit-summaries; refined 2026-08-26, building design-fixes; refined
  2026-09-02, building timeline-pinned-polish*): a code commit carries an
  agent-written summary as its message body — prose first, then the delta
  diagram the retired gates topic taught — and the sweep keeps the body
  (trailers stripped) so the commit's pane shows it as a headed Message above
  the diff. Nothing of it is on the card, which is the subject and the size of
  the change: the account of a change is read at the depth it was written for.
  Bookkeeping commits (plans, roadmaps, the finish, ADRs) stay subject-only,
  and a commit without a summary draws as it always did.
  Auto-advance runs the whole pipeline unattended: fresh session per task,
  tasks auto-advance, stages auto-continue, and the finish sequence (push +
  draft PR per the repo's review process) runs without approval. Merging stays
  a human act. Every run ends on a PR and pushes after its last commit, so any
  of them — a backlog's finish, an inline implementation, a roadmap's own
  session — can land the whole of its work and still stop short of the PR.
  One that did gets a session sent for the PR alone, told the work is already
  built, and the stop is what is left if that leaves none either. Resume takes
  the same go rather than repeating the Notice: an empty `.tasks/` is read
  against the branch, which tells a backlog worked through from one that never
  landed.
- **Adding from an answer** (*settled 2026-10-29, building
  add-to-running-conversation*). A question set is where the human finds out
  the work needs more than it was given, so every answer field and the
  set-level comment box carry the composer's Attach menu: a file, a declared
  MCP server, a registered repo as a companion, a read-only companion opened up
  to read-write, and a device ticked under *May be transferred to*. A pick is
  recorded on the set at once, as a file on an answer is, and applied in the
  transaction that stores the response, which carries an `added` list beside
  `attachments`. Only what changes the sandbox (a companion or a server) ends
  the session idling on that very set and carries it on in a wider one, the
  carried conversation's machinery on the device it never left; a device tick
  and a file restart nothing, and a deferred ask's additions reach the next
  launch. Every question a checkout turns on is asked before anything is
  ended, so a refusal keeps the answers on the sheet. Pending picks cross with
  the record on a transfer, a companion the far end has no repo for arriving
  struck. A file at the comment box is a set-level attachment, the set's rather
  than an answer's. See [ADR-0028](../adr/0028-adding-from-an-answer.md),
  which amends ADR-0021 (declared MCP servers) and extends ADR-0020's
  *Transfer*.
- **Verkstead asks with a question set of its own** (*settled 2026-10-30,
  building platform-placement stage 04*). Verkstead used to speak only in
  notices. Now, where work that wants a platform finds that platform's device
  linked but not permitted, or permitted but asleep, it puts a set of its own,
  drawn *asked by Verkstead*. The set offers *Move to* each unpermitted device
  against *Run it here*, and a handler of Verkstead's runs whichever is
  pressed. An agent's `verkstead transfer` to such a device is the same set
  with *Keep it here* in place of *Run it here*: a request rather than a
  refusal. The open set holds the work's place and is the wait for a sleeping
  device. That device answering moves the work and locks the set with a line
  saying so. No device of the platform linked at all is still a notice, and
  the work runs here. See
  [ADR-0029](../adr/0029-work-is-placed-by-platform.md).
- **Wrap-up phase, per PR.** After a PR opens: the agent re-reviews the PR in
  a fresh context and raises a question set for any issues it finds;
  meanwhile Verkstead monitors the CI run and dispatches fix sessions on
  failure — **until two in a row push nothing, then a blocking ask** (*refined
  2026-12-31*: it was two fix attempts whatever came of them, which stopped a
  check that was being got somewhere with). A session the kernel ended for its
  memory is not one of the two: it is carried on, under the memory kills' own
  brake ([ADR-0032](../adr/0032-a-session-has-a-memory-ceiling.md)). And each
  is told how the last few in that repository ended and what they last said, so
  that it starts from what they left. Nothing is dispatched
  and nothing is stopped while nobody has read the branch yet (*refined
  2026-12-05, fixing main's CI*): the review is started beside the watchers
  rather than in front of them, so a suite already red when the PR opened could
  have both of a check's attempts spent in the window before the review reaches
  the Worktree — and the poll after the last of them stopped the run over a
  branch no session had read. It holds off until the branch has been read once
  and no longer, so a check red while a cut-off review is picked up again is
  still a fix session's. **And the waiting has a floor**: a review session that
  could not be started at all — no account left to run it under, no sandbox to
  run it in — stops the run and says so, that being the one way a reading never
  arrives and so the one way the hold-off would never end. A check that goes
  red while the review holds the Worktree folds into that session instead
  (*refined 2026-08-24, building propose-then-fix wrap-up*): the woken review
  reads the PR's check state with the answers and fixes what is failing beside
  the findings, spending none of the check's two attempts, because an attempt
  is what a dispatched session costs. New PR comments (from
  the human or others) are detected by polling and dispatch a batch session
  that **proposes before it fixes** (*refined 2026-08-24, building
  propose-then-fix wrap-up*): comments standing when the review starts go into
  the review's own set, and a batch said after it gets one session inside the
  bundled responding skill, which puts what it would do as its own small set
  and lands what the human accepts. A comment is the human saying what is
  wrong, not an instruction to a session. Each of those sets offers **every
  credible way of fixing a finding as an option of its own**, with leaving it
  alone always among them (*refined 2026-08-26, building wrapping-fix*), rather
  than a fix-it-or-leave-it pair. **Verkstead ends both kinds of session
  itself** (*refined 2026-08-26, building wrapping-fix*): every session is an
  interactive agent, which idles when its work is done rather than exiting, and
  waiting to see one exit was waiting for something that never came. *Refined
  2026-09-18, building agent-signals-done*: the rule was quiet for a grace with
  no unanswered blocking ask of its own; it is now the session's
  `verkstead done`, which locks a blocking set of its own still open and leaves
  a deferred ask standing. **What a review left behind is read off the branch
  and the session, never off the record** (*settled 2026-08-26, building
  wrapping-fix*): the session that read the picks is the one that carried them
  out, so its ending cleanly is the whole of its report, a fresh `.tasks/`
  backlog on the branch is what sends spun-off work back to be built, and one
  that dies is a stop. *Refined 2026-12-04, building resume-carry-ons*: that
  stop's Resume **carries the dead session on** rather than meaning the review
  over from the start — ADR-0030's reading, the session that read the branch and
  made the findings being the one participant worth having back — with the
  Question Set it was idling on left open across the stop and the fresh reading
  kept as the fallback. Every way back in means it: the press, a restart's
  startup pass, a login's own carry-on after a sign-out, and an arrival.
  Nothing is dispatched from what was picked. Commit feedback consolidates here:
  there are **no
  per-commit review states**; commits are viewable events, and the wrap-up
  phase is where problems get raised. The next stage starts only after
  wrap-up completes. *Refined 2026-09-29, building
  parallel-stages/04-the-scheduler*: what a settling wrap-up starts is **every
  stage of its roadmap whose dependencies have settled**, rather than the one
  after it — the order is no longer the schedule. A roadmap declares what each
  stage stands on, on the stage's own line in `ROADMAP.md`, read afresh off the
  top of its chain at every start; **a roadmap that declares nothing runs
  strictly in order** exactly as it always did, each stage standing on the one
  before it, so there is one scheduler rather than two. How many run together is
  a setting — three stages of one roadmap unless somebody says otherwise — and a
  stage waiting on the human or waiting to join takes a place. A stage that
  halts **before it has joined** holds up only the stages that stand on it,
  where one halted after it has joined holds up every later join. So a wrap-up
  still starts nothing until it completes, and it is no longer the only thing a
  stage is waiting for. *Refined 2026-09-29, building
  parallel-stages/05-the-server-wide-limit*: *how many run together* is **two
  settings rather than one** — three stages of one roadmap, and **four
  Conversations across the whole server**, whatever roadmap or Process those
  belong to, so that one roadmap cannot take the whole server by default. Both
  are in force and a stage that starts spends one of each: a place on the server
  is taken by every Conversation with a session running or a driver registered,
  of any kind, so a grilling and a Review being worked beside a roadmap stand in
  front of its next stage as its own siblings do. **Only what Verkstead starts
  by itself is held back** — a press goes ahead over the limit and what it made
  is counted from then on — and **waiting for a place is a third way a stage is
  neither started nor halted**, beside waiting on a dependency and waiting to
  join. A place comes free when a Conversation of any kind finishes or stops,
  which is not a settle, so the server looks over the roadmaps it is driving as
  one comes free — with a slow look behind that for the ways one can come free
  unannounced — and starts what waited, oldest roadmap first. The halted
  stage is where the two limits part: it keeps its place under its own roadmap's
  until it is Resumed or closed, and holds none on the server, nothing being
  left running or driving it. See [ADR-0021](../adr/0021-parallel-stages.md).
  *Refined 2026-10-19, building roadmap-review-gate*: **a stage that stands on
  no other stage stands on the roadmap's own wrap-up.** The roadmap is on the
  record from the moment its commit lands, and a look made then found its first
  stage standing on nothing and started it — before the roadmap's pull request
  had been reviewed, so a stage could be built on a roadmap the review was about
  to change. So a root is not ready until the roadmap's own Conversation has
  settled, read the way a stage's settling is: it reached Done, by its wrap-up
  or by a steer, or was closed having wrapped up. The rule is in the one reading
  of what may start, so a look, a settle, the card and the pane cannot disagree
  — the pane says a held root is *waiting on the roadmap's review*. A roadmap
  adopted stage by stage, with no Conversation that wrote it, holds nothing; nor
  does a press of *Continue a roadmap*, which is the human asking rather than
  the scheduler deciding. ADR-0021 is unchanged: what a declared stage stands on
  is still what its line says. *Refined 2026-11-29, building
  closing-says-what-it-strands*: **the close that stops a roadmap being carried
  on says what it stranded.** A look reads each roadmap from the foot of its
  chain and stops at a foot with no Worktree, which a closed Conversation is, so
  *it starts when one of them comes free* was the last word said on a stage
  nothing was ever going to start. The close that takes away the last thing
  carrying a roadmap on — its foot, or the last stage of it in flight, there
  being no settle left to read it off — now says on its own Timeline which
  stages won't start by themselves and that *Continue a roadmap* starts them.
  What would start is read as though every place were free, the question being
  what this close stranded rather than what the machine has room for. A close
  with a stage of the roadmap still in flight says nothing, that stage's settle
  being the roadmap carrying itself on; and nothing is said of a roadmap whose
  own Conversation was closed before it ever wrapped up, whose roots read as
  ready only because that hold has gone — a roadmap the human dropped is not
  work to offer back at the moment they dropped it. *Refined 2026-12-01,
  building stages-in-sequence/01*: running a roadmap's stages side by side is a
  **choice, and off where nobody has made it** — a tick on the Scheduling pane,
  `at_once.stages_side_by_side` in the file (*revised 2026-12-16, building
  devices-section/03-the-work-settings-become-the-clusters*: a **replicated
  record** now, the cluster's rather than each device's — the key taken up out
  of the file once and dropped, see
  [ADR-0033](../adr/0033-a-setting-is-the-clusters-or-the-devices.md) — so the
  tick is one tick wherever it is made, and the limit under it is the half of
  that pair still said in a machine's own file, on that machine's tab).
  Unticked, every roadmap is driven one stage at a time: the ready set is the
  same one and the lowest-numbered ready stage starts alone, so the roadmap's
  branches are one chain, every stage cut from the top of it, and every join
  rebase moves nothing — which is what putting a fanned-out roadmap back into
  sequence to merge it had been costing.
  The scheduler alone is what reads it: `ROADMAP.md` keeps the true dependency
  record either way, so the tick reaches roadmaps already in flight at their
  next start, and *Continue a roadmap* starts one stage while it is off. The
  limit it stands over keeps its value and its meaning for when it goes back
  on. See [ADR-0031](../adr/0031-stages-in-sequence.md).
- **Stages always stack.** The next stage's branch stacks on the unmerged
  predecessor (`gh stack`), per the repo's stacked review process — *refined
  2026-08-21, building stage 04*: per the mechanism that repo **records**, in
  the `### Stacking roadmap stages` block of its `docs/agents/git-workflow.md`.
  Verkstead reads whether the block is there and the session follows what it
  says. *Refined 2026-09-09, building stage-stands-on-its-predecessor*: the
  block decides what the session does about the **pull request**, and no longer
  where the branch starts. Where the branch starts is git's question — **is the
  stage before this one in the branch this one would come off?** — and a stage
  stands on its predecessor whenever the answer is no, block or no block,
  because a base without the work being built on is the wrong base whatever a
  repo has written down. Reading only the block, a repo that had written nothing
  got every stage off the default branch, including the ones whose predecessor
  was sitting unmerged on a pull request: a whole stage built without the stage
  it builds on, found by the stage's own session a grilling round later. Where
  no block is recorded the pull request carries the stage before it until that
  one merges, and the timeline says so — still no convention invented on the
  repo's behalf, because the one thing Verkstead decides here is the one thing
  it always decided. *Refined 2026-09-29, building
  parallel-stages/03-joining-the-chain*: the predecessor stops being what a
  stage stands on. A roadmap is **one chain of branches in the order its stages
  finish** — its bottom the roadmap's own branch while that is unmerged — and a
  stage is **cut from the highest settled stage in that chain**, so it is built
  on everything the roadmap has finished rather than on the one stage in front
  of it. **The join is at the finish**: a stage whose tasks are all done waits
  until every stage already in the chain has settled, rebases onto the top of
  it, and only then pushes and opens its pull request. So no pull request
  anybody has started reading is ever rewritten — a stage is rebased once,
  before it has one — and what it costs is that the joins are the one thing a
  roadmap does in single file. Where the branch starts and what it ends up
  stacked on are two facts now, settled a stage apart; the block still decides
  what the session does about the pull request, and the rebase happens block or
  no block. In a roadmap run in order the top of the chain is what the stage was
  cut from, the rebase moves nothing, and nobody sees a difference. *Refined
  2026-09-29, building parallel-stages/04-the-scheduler*: **running in order is
  now one of the two ways a roadmap runs** rather than the way every roadmap
  runs. It is what a roadmap that declares nothing gets, and what a declared one
  gets wherever its declarations happen to form one line; a declared roadmap
  running its stages side by side is the case the chain and the join were built
  for, and it is now reachable.
- **The brief freezes at grill start.** A later round adds a new brief
  event rather than editing the old one. Until then it is edited where it
  stands, with no mode to enter and no Save to press (*settled 2026-08-24,
  building workbench-refit*): the field is always there, it grows with what is
  in it, and it keeps itself whenever the typing stops for a moment and on the
  way out of the field.
- **A conversation is driven or it is stopped** (*settled 2026-08-24, building
  halt-and-resume; refined 2026-08-25, building one-stop; refined 2026-08-26,
  building close-and-retirements*). Whatever stopped it — a session that fell
  over, checks that would not go green, a driver a restart took away, an
  account out of usage window, a Stop the human pressed —
  Verkstead records the one stop on the conversation and writes a stop notice
  on its timeline saying what stopped, why, and what the evidence was. Nothing
  advances past a stop, and the status button says the conversation is waiting.
  Getting going again is one standing **Resume**, recomputed from the lifecycle
  and the branch rather than replaying whatever failed; steering the work is
  what **Steer** is for, so Resume carries nothing. **A press either starts the
  work or changes nothing** (*refined 2026-12-05, fixing main's CI*): a Resume
  refused over a session already working in the worktree — two agents in one
  worktree being what every launch is arranged against — leaves the stop exactly
  where it stands rather than taking the badge away. The stop is the only thing
  a wrap-up's watchers end on, so one cleared with nothing started leaves them
  polling and dispatching over a conversation the human has been told stopped,
  and refuses every press after it on that same registration. The badge stays,
  and the press after it does the lot. The recompute is what a
  fresh session is primed from, and it is the second half of the press rather
  than the whole of it (*refined 2026-11-25, building cutoff-carry-on*): where
  the session it stopped had not finished its step, the press resumes **that
  session's own conversation** with the harness's own resume, and the job is
  then its turn's to decide rather than something the recompute derives over
  the top of it. Which of the two it was is a clause on the timeline. Every way
  back in does it — the press, a login's own carry-on after a sign-out, a
  restart's startup pass, an arrival — and a conversation that finished its
  step still gets the recompute, there being no conversation to lose. See
  [ADR-0030](../adr/0030-a-cut-off-session-is-carried-on.md). **And a fifth way
  back in is nobody's press at all** (*refined 2026-12-04, building
  fix-oom/04-carried-on*): a session the kernel killed for passing its memory
  ceiling leaves no stop to be pressed, so the server writes the notice and
  drives the next launch itself, off the fact it recorded at the reap — and
  that carried session is the one told why it stopped, in a sentence naming the
  figure it passed. Every driver that would otherwise stop the run asks first,
  the decision being one wherever the work was being built. It is the first
  row of the conversation actions menu (*refined 2026-08-30, building
  status-button*),
  above the stops because it is the one go among them — so it is reached from
  the button that says nothing is driving this, and from the sidebar's
  right-click, which drops the same rows. A follow-up whose round was over is
  recomputed like everything else: a fresh session on the brief its steer
  opened it with and the rounds already answered, read off the timeline the way
  a relaunched grilling reads what it settled (*refined 2026-08-27, building
  follow-ups*) — and one whose session was taken away mid-sentence is carried
  on instead, which is the conversation ADR-0030 was written for. What replaced
  roadrunner's three remedies: retry is Resume, take over manually is the stop
  already standing, and abort is **Close**.
- **Usage limits.** When a claude account exhausts its window mid-run, the
  conversation stops the way every other stopped conversation does — one
  notice, one status, one Resume — and push-notifies. The reset time rides on
  the stop as words to read rather than as a moment anything acts on: no stop
  resumes itself, so this one waits for the same press (*refined 2026-08-25,
  building one-stop*). The words are on the Resume row of the actions menu,
  which is the press they are about — this being the one stop that waits for
  that press *and* for an account (*refined 2026-08-30, building status-button;
  refined 2026-09-02, building timeline-pinned-polish*).
- **No cap on concurrent sessions** across conversations.

## Execution and sandboxing

- **bwrap, minimum surface**, evolved from `tobico-scripts/bin/sandbox`:
  - **rw:** the conversation's worktree; the repo's common `.git` directory;
    a built root at `~/.claude` and a copy of the profile's `.claude.json` at
    `~/.claude.json`, both under `homes/<id>` in the data directory, with the
    account's credentials file and the Repo's and Worktree's `projects/`
    entries bound into the root — never the account's `~/.claude` whole
    (*refined 2026-09-17, building built-roots/01-claude-root*); likewise a
    built `~/.codex`, `~/.grok` or OpenCode config and data directory for the
    other three, with the memory store bound in only where the profile's memory
    switch is on (*refined 2026-09-18, building
    built-roots/02-three-roots-and-memory*); and in each of those roots the
    settings page's **Instructions** text, written as the file that harness
    reads for its global instructions, where one has been typed (*refined
    2026-09-18, building built-roots/03-instructions-text*)
  - **ro:** `/nix` and system paths
  - **tmpfs:** `/tmp`; everything else in HOME absent
  - `~` inside is the home of whoever runs the server, at the same path — the
    packaged unit says outright what that home is, `services.verkstead.home`,
    defaulting to `/var/lib/verkstead/home`, because systemd would otherwise
    derive `/var/empty` from the service user's passwd entry (*settled
    2026-08-20, building stage 02*). Nothing is read out of it any more
    (*refined 2026-08-23, building intentional-credentials*)
  - **Credentials and identity are said rather than found** (*settled
    2026-08-23, building intentional-credentials*): a token in `secrets.yaml`
    in the Data Directory, handed to each session as `GH_TOKEN`, which `gh`
    honours natively — so no gh files are inside a sandbox at all and the host's
    `~/.config/gh` is no longer bound in — and a `git_author` in `config.yaml`
    beside it, handed over as `GIT_CONFIG_COUNT` and the pairs it counts, which
    is also how the sandbox sets `gh auth git-credential` as the credential
    helper for `https://github.com` and rewrites SSH GitHub remotes to HTTPS so
    a push authenticates with the token instead of failing on absent keys, with
    `GIT_TERMINAL_PROMPT=0` so one that still cannot authenticate says so
    instead of asking a terminal nobody is at. The host's `~/.gitconfig` is no
    longer bound in either. Both files are read at every session spawn, so
    anything rotated applies from the next session; a missing, empty or
    unparseable file configures nothing rather than refusing to start, and with
    no author git's own "tell me who you are" stands. Both files are read and
    written through `/api/ui/settings` as well as by hand — the token
    write-only, coming back as its last four characters and the moment
    `secrets.yaml` was written, and a saved one verified against the Forge
    through its plugin so the answer names the account it authenticates as, or says
    in words why nobody could be asked. The save lands either way: a token is
    pasted once out of a page that will not show it again (*refined 2026-08-23,
    building intentional-credentials*). *Refined 2026-10-16, grilling authors*:
    the author and the token are one **Author** of several, keyed by a uuid,
    every Repo records which is its, and everything above — the environment a
    session is handed, every `gh` call, every fetch and push of Verkstead's
    own and every share it publishes — reads by the Repo, so no session holds any other Author's token; one
    list across a cluster, mirrored the way Profiles are with a copy of each
    token in every device's `secrets.yaml` —
    [ADR-0025](../adr/0025-a-repo-has-an-author.md).
  - **A shared Rust build cache, on by default** (*settled 2026-08-29, grilling
    shared-rust-build-cache*): one directory the server resolves at startup —
    `--build-cache-dir`, `VERKSTEAD_BUILD_CACHE_DIR`, else
    `$XDG_CACHE_HOME/verkstead`; the packaged unit passes `/var/cache/verkstead`
    — bound writable at the same path inside, with `CARGO_HOME` in it so crates
    are downloaded once for the machine. It is the one directory outside the
    Data Directory Verkstead *creates*, because a feature on by default cannot
    ask for a `mkdir` first. Where the server resolved an `sccache` off its own
    `PATH` — which the module arranges by putting it on the service's path —
    that binary is bound read-only at `/verkstead/bin/sccache` and named
    absolutely as `RUSTC_WRAPPER`, with `SCCACHE_DIR` and `SCCACHE_CACHE_SIZE`
    beside it, so the compiling is cached too.

    **Verkstead runs the sccache server itself** (*settled 2026-08-29, reviewing
    shared-rust-build-cache*), in a sandbox of its own holding the worktrees
    directory and the cache and nothing else it keeps. An sccache server is
    what executes `rustc` — the client in a sandbox only hands it a command
    line — and every sandbox shares the host's network, so clients left to
    start their own all reach for one port: the session that lost the race has
    its compiles run inside the winner's sandbox, where its worktree is not
    bound, and the build **fails** rather than merely missing the cache
    (reproduced in a pair of sandboxes; `error: could not compile`). The
    worktrees directory whole rather than one worktree, so a conversation
    grilled later is one the running server can already compile for. Not on the
    host, because `rustc` runs proc macros while it compiles and the database
    and the settings files are in the Data Directory's root, outside the one
    bind it gets. Started before the first session of a conversation whose repo
    has a root `Cargo.toml`, so a machine that never builds Rust never runs one,
    and started again when the size changes because sccache reads it once.
    Without one it degrades rather
    than failing: the downloads are still shared, a startup line says the
    compiling is not, and the composer warns on a repo with a root
    `Cargo.toml`. `CARGO_INCREMENTAL` is deliberately untouched — cargo builds
    dependencies non-incrementally already, which is exactly what sccache can
    cache, and the workspace's own crates stay incremental in the worktree's
    `target/`. A shared `CARGO_TARGET_DIR` was rejected: its lock serialises
    concurrent sessions and artifacts collide across feature sets. One global
    cache for every repo and every profile — cross-project poisoning was raised
    and accepted, sessions already sharing one uid and the whole host network.
    The checkbox and the size are `rust_build_cache` in `config.yaml`, read at
    every spawn, so a change applies to the next session; absent means on at
    30G. Named for Rust so a sibling can stand beside it later. (*revised
    2026-09-30, language descriptors stage 01;
    [ADR 0021](../adr/0021-language-descriptors.md)*: the sibling arrived as a
    grammar rather than as a second key. A language is a **descriptor** — data:
    a label, the manifests that detect it, the variables a session is given and
    the capabilities it names — and Rust's is a YAML file embedded in the
    binary, in the grammar an installer writes. `config.yaml` carries a
    `languages:` map merged over the built-ins key by key, `null` taking a
    variable out, with `enabled` and `size` as keys of the same entry and the
    only two the settings page writes; `rust_build_cache` is still read as
    Rust's two, and the map wins where both are written. What a descriptor
    cannot say is a command to run, so the sccache half stays the server's own
    behaviour, named by Rust's descriptor and switched on by that name. And the
    compile server comes up on the **switch** rather than on a manifest: the
    wrapper variable is every session's whatever the Repo holds — a manifest is
    often not at the root of one — and a Repo handed it with no server of
    Verkstead's up is a client that starts one inside its own sandbox, which is
    the hazard this exists to remove. Detection is left to the composer's
    warning alone.)
    (*revised 2026-09-30, language caches stage 03;
    [ADR 0021](../adr/0021-language-descriptors.md)*: **C/C++ compiles
    through the same compile server**, as a second descriptor naming the same
    capability — one server, one store, one size. It sets CMake's
    `CMAKE_C_COMPILER_LAUNCHER` and `CMAKE_CXX_COMPILER_LAUNCHER` and nothing
    else, which CMake 3.17 and later reads when a build directory is first
    configured, with the Makefile and Ninja generators only. `CC` and `CXX`
    were asked for and withdrawn: they reach builds that are not C++ projects —
    a Rust crate's C build script, a native Python or Node extension, Go with
    cgo — and beside a launcher can wrap one compile twice. Meson finds the
    sccache on the `PATH` itself; plain Makefiles, Bazel, and CMake's Visual
    Studio and Xcode generators get nothing, so a Windows Repo is cached only
    where it configures with Ninja, and MSVC's `/Zi` debug info is not
    cacheable at all. vcpkg and conan stores were offered and declined. Because
    sccache hashes a C/C++ compile with its absolute paths and every Worktree
    is a path of its own, the server is started with `SCCACHE_BASEDIRS` naming
    every Worktree — honoured from sccache 0.14.0, ignored before it, so an
    older one misses across Conversations without failing — and, reading it
    once, is restarted for a new Worktree only while no session is running.
    The compile server writes each object where the compile names it, so a
    build directory outside the Worktree, or a compiler reached only through
    one Conversation's own binds, fails the compile rather than missing.)
    (*revised 2026-11-19, plugins stage 02;
    [ADR 0030](../adr/0030-plugins.md)*: a descriptor is a **Language
    plugin's** `language` entry, the seven shipping as six built-in plugins,
    Rust and C/C++ one plugin for their one compile server. The switch is that
    plugin's tick on the Plugins page and the size its `size` setting, and
    both are the cluster's record rather than a device's `config.yaml` key:
    each device's `enabled` and `size` — `rust_build_cache`'s too — were taken
    up once, on winning and the larger size winning, and are not read again;
    the settings page writes no key of a `languages:` entry. An installer's
    entry still merges over the language of its name, and one naming a
    language no plugin provides is drawn as a plugin of its own.)

    **Compile caching is off on Windows, and the downloads are not** (*settled
    2026-09-06, the AppContainer stage's probe;
    [ADR 0014](../adr/0014-windows-sessions.md)*). A session there runs inside
    an AppContainer, and a probe run twice on a real Windows 11 machine found
    every connection from inside one to `127.0.0.1` and to the machine's own
    LAN address timing out — and the sccache client it ran panicked reading its
    own configuration before it reached the network at all. So the server looks
    for no `sccache` on that platform, sets no `RUSTC_WRAPPER`, and starts no
    compile server for one to reach: a client that cannot reach a server is
    every Rust build inside failing rather than one missing a cache. The cache
    directory itself is granted to the container read-write with `CARGO_HOME`
    inside it exactly as elsewhere, because a directory is a directory. The
    settings page says which of the two kinds of *not cached* a server is in,
    so that a Windows one is not told to install something it could not use.
    (*revised 2026-09-10, windows sessions stage 04*: back on, and the reason
    for it went rather than the reasoning. A Windows session runs as an
    ordinary local account now, which reaches the loopback the way everything
    else on the machine does, and is handed a real profile the sccache client
    finds its configuration in. So the server looks for an `sccache` on all
    three platforms, sets `RUSTC_WRAPPER` where it finds one, and runs the
    compile server as the same account a session is — a compile server started
    as the human would be every dependency's proc macro running with the
    database and the settings files in reach. The settings page's third answer
    went with the third reason: what is left everywhere is *no sccache
    installed*, which is something to go and do.)
  - Nix dev-shell autodetection kept (wrap in `nix develop` only when a shell
    attribute actually evaluates)
  - This drops today's blanket rw bind of all of `~/src`.
- **Full network** inside the sandbox; filesystem is the boundary. Leave a
  seam for a proxy allowlist later.
- **A memory ceiling per session on Linux, the second bound beside
  the filesystem** (*settled 2026-12-03, grilling fix-oom;
  [ADR-0032](../adr/0032-a-session-has-a-memory-ceiling.md)*). The filesystem
  says what a session may reach and said nothing about what it may take, and an
  **Annex** proved what that costs: a `bun test` inside one Conversation grew to
  46 GB of a 47 GB box, the kernel OOM-killed it, systemd's default
  `OOMPolicy=stop` ended `verkstead.service` over it, every other session went
  with it, and the restart's own carry-on resumed the agent that ran the test so
  it ran the test again, round after round of it before anybody looked.

  So each Linux session is launched into a cgroup of its own, under the subtree
  systemd delegates to the unit, with `memory.max` at the ceiling,
  `memory.swap.max` at zero so nothing of a session reaches swap, and
  `memory.oom.group` set so the kernel kills every process in the cgroup
  together rather than whichever one was fattest; the session's `/tmp` tmpfs is
  sized at the ceiling too, being the machine's memory under another name; and
  the cgroup is torn down when the session ends, however it ends. A **Terminal**
  and a Profile's login are launches of the same Sandbox and so are bounded the
  same, with the Terminal saying on its own screen what killed its shell — the
  one of the three a human is watching as it happens.
  `OOMPolicy=continue` on the unit is the line behind it — a kill the ceiling
  never covered is still no reason to end every other session. The ceiling is the
  **device's** own figure rather than a work setting mirrored across the cluster:
  `session_memory_ceiling` in `config.yaml`, read at every spawn, over the default
  the installation passed — `--session-memory-ceiling SIZE`,
  `VERKSTEAD_SESSION_MEMORY_CEILING`, which the packaged module passes as 8 GB and
  a Keeper's generated flake may set to suit its Annex's RAM. The key is the
  **Memory Ceiling** part of that device's tab in the **Devices** section
  (*revised 2026-12-16, building
  devices-section/02-a-members-sandbox-over-the-relay*: it was the third part of
  the settings page's Sandbox section, which is gone — see the cards-and-panes
  bullet below, and
  [ADR-0033](../adr/0033-a-setting-is-the-clusters-or-the-devices.md) — so the
  figure of any device of the cluster is read and written from any other over
  the relay, and an unreachable member's tab offers no field at all), so a
  figure changed from a phone applies to the next session and leaves whatever
  is running alone; absent, empty or unreadable is the default rather than a
  refusal to start, and the flag is the one half of the pair that refuses a
  figure it cannot read.

  **What the kernel did is read where the session is reaped**: `oom_kill` in that
  cgroup's `memory.events`, before the cgroup goes, a process killed for memory
  being otherwise indistinguishable from any other signal kill. Best effort — a
  failed read or a cgroup already gone is *not a memory kill* rather than a reap
  that failed. A **Memory Kill** is then carried on by the server itself rather
  than left waiting for a press: a **Notice** on the Timeline, the harness's own
  resume, and the one sentence that makes this the single amendment to
  [ADR-0030](../adr/0030-a-cut-off-session-is-carried-on.md) — the carried
  session is told it passed the ceiling, and what the ceiling was, so it narrows
  the work instead of running the same thing again. Three consecutive kills on
  one Conversation stop it for the human instead, as Verkstead's own brake with
  the push that goes with one, and a session that ends without a kill resets the
  count. The seatbelt and the Windows account renderings have no such cgroup and
  no ceiling, so a session on either is never a memory kill.
- **The packaged unit's hardening opens exactly as far as a sandbox needs**,
  established by starting one under the unit rather than reasoned about:
  `RestrictNamespaces` narrowed to an allow-list of the namespaces bwrap
  creates — `net` stays denied — and `ProtectHostname`, `ProtectKernelLogs`,
  `ProtectKernelTunables` and `ProcSubset` dropped, the last three because each
  covers part of `/proc` and the kernel then refuses the sandbox its own.
  `MemoryDenyWriteExecute` goes too, for a reason that is not bwrap's: the
  filter is inherited by everything inside, and `claude` is node, which aborts
  where it cannot make what it wrote executable. `PrivateUsers`, an empty
  `CapabilityBoundingSet` and `ProtectProc` look like blockers and are not, so
  they stay. (*settled 2026-08-20, building stage 02*) *Refined 2026-12-03,
  building fix-oom/02-killed-alone*: one more opens, and it is the first here
  that a sandbox never asked for. `ProtectControlGroups` goes from `true` to
  `private`, because the memory ceiling above wants a cgroup subtree the server
  can write and `true` remounts the whole of `/sys/fs/cgroup` read-only over the
  delegation — a server that cannot so much as `mkdir` in the subtree it was
  handed, and a session with no ceiling at all. `private` gives up none of the
  protection: the unit is put in a cgroup namespace whose root *is* its own
  cgroup, and the rest of the machine's control groups are not there to be seen
  rather than merely read-only. It is also where the server *finds* its subtree
  — at `/sys/fs/cgroup` itself.
- **Question delivery:** the sandbox gets a conversation-scoped server base
  URL injected, so the bundled askance-lineage CLI attributes every set
  explicitly — no inference from project/branch. The variable is
  `VERKSTEAD_SERVER`: the session wrote `ASKANCE_SERVER` because the rename
  was not yet firm, and it was settled on 2026-08-20 in favour of renaming
  the whole agent-facing surface, since the real askance stays installed on
  the host.
- **Skills are bundled.** Verkstead ships its own adapted fork of the
  tobico-skills set (gates removed, wrap-up added) and installs it into each
  sandbox; `~/src/tobico-skills` is no longer bound in. *How, settled
  2026-08-20 building stage 02*: they ride inside the binary as the viewer
  does, are written out under the data directory at startup — replacing
  whatever an earlier binary left — and every sandbox binds that directory
  read-only over `~/.claude/skills`, hiding any the account itself keeps.
  *Where, refined 2026-08-29 in [ADR-0011](../adr/0011-agent-backends.md)*:
  the mount moves to `/verkstead/skills`, a path no backend owns. *Refined
  2026-09-17, building built-roots/01-claude-root*: nothing is bound over
  `~/.claude/skills` any more. A session's `~/.claude` is a built root that
  holds none of the account's skills, so there is nothing there to hide. What
  puts a session *inside* a skill is the prompt: installing one is not invoking
  one, and a sandbox has no global `CLAUDE.md` to say what the session is for,
  so the prompt names the skill by path above the Brief and the skill carries
  the ask instruction in its own text. *Refined 2026-09-18, building
  built-roots/03-instructions-text*: a root may hold a global instructions file
  now — the settings page's **Instructions** text, written in as the file its
  harness reads — so the reason is narrower than "there is no such file". That
  file is the human's own words to every session of every conversation and
  never a place for Verkstead to say which skill this one is running, and the
  host's own is not bound in at all, so the prompt is still where a session is
  sent into a skill. *Refined 2026-11-18, building plugins/07-skill-packs*: the
  thirteen are one Skill Pack named `verkstead`, installed under
  `skills/verkstead/` and named `<pack>/<skill>` — a session is sent to
  `/verkstead/skills/verkstead/grilling/SKILL.md` — so the mount holds a
  directory per pack ([ADR-0030](../adr/0030-plugins.md), *Skill packs*). The
  pack is the built-in plugin `plugins/verkstead/`, read through the manifest
  reader an installed plugin's pack is; an installed plugin's pack is written
  out beside it, under `skills/<pack>/`, while that plugin is loaded. A
  session is bound the shipped pack and the packs its Conversation attached, a
  directory each, rather than the whole of `skills/`: a pack written out for
  one Conversation is not in another's sandbox, and the attached ones are
  listed under `# Skill packs` in its prompt beside `# MCP servers`. A pack is
  also one of the things an answer can add (ADR-0028), picked beside the
  servers and, like them, a change to the sandbox that carries the session
  waiting on that set on.
- **Verkstead itself reaches GitHub through the built-in GitHub plugin's wasm
  component** (CI status, PR commit lists and comments), which speaks REST and
  GraphQL to the one outbound host its manifest asks for — a component per
  call, authenticating as the same configured token the sessions get, set in
  `GH_TOKEN` in that call's environment and read from `secrets.yaml` at the
  moment of the call so a rotation applies without a restart (*refined
  2026-08-23, building intentional-credentials; crossed the plugin boundary
  2026-11-22, Set 1768, Q36*). Where the Repo's Author holds
  no token for its Forge, the Forge is not asked at all and the work is treated
  as the Forge being out of reach — the host's own login no longer stands in
  (*refined 2026-11-22, Set 1878, Q3*). One token per Forge per Author, the
  Author record carrying a digest of each beside the GitHub one older members
  read. **And `gh` is gone from the server** (*2026-11-22, roadmap stage
  plugins/12*): it is no program Verkstead runs, the suites stand an HTTP
  stand-in behind GitHub's own component rather than a script where `gh` went,
  and whether a session would find a `gh` extension is read off the directory
  it would be in under that session's home. Sessions keep using `gh` inside the
  sandbox — it is the Forge's declared tool — for pushing and for `gh stack`,
  with the pull request itself opened by `verkstead pull-request open`.
- **Full Captures** are stored per session; the timeline event summarizes (turn
  count, and what the run was launched under), the details pane shows
  everything. The turns are the session's own Transcript, counted as the pane
  draws them, and a session that keeps no log shows no count at all — a line
  count off the terminal read 0 for every session whose interface redraws
  itself (*refined 2026-08-23, building agent-output-polish*).

## UI

Fully responsive 3-pane hierarchy: pick, read, look into. On the workbench that
is conversations list → timeline of the selected conversation → details pane of
the selected event; on the settings it is the same conversations list → the
settings themselves → whichever of them is being rewritten.

**The frame is one shared component and both pages stand on it** (*settled
2026-08-29, building settings-redesign*): the grid, the dividers, the widths and
the one-pane walk are the frame's, and what stands in each pane is the page's.
The conversations list rides along everywhere because it is the app's navigation
rather than the workbench's furniture — configuring a machine is done *while*
work is going on, and a settings page that took the list away made the human
leave it to see whether anything had moved. The two pages share one pair of
remembered widths per device rather than a pair each.

The panes are resizable where they stand side by side (*settled 2026-08-24,
building workbench-refit*). Widths are shares of the window rather than fixed
lengths — what is traded away is a part of what this screen has, and no two
screens have the same — and the dividers between the panes drag: both of them
with all three panes up, the sidebar's alone with two (*revised 2026-10-19,
building collapsing-sidebar*: the sidebar's divider stands only where the
sidebar is full, from 100rem, and the middle one wherever the timeline and the
details stand side by side, from 60rem — see the three bands below). Each pane
keeps a floor so none can be dragged away, a double-click on a divider puts the
defaults back, and what a drag settles on is remembered per device. Below the
two-pane breakpoint the layout pages one pane at a time: no dividers, and
nothing remembered is read (*revised 2026-10-19, building collapsing-sidebar*:
it walks the timeline and the details one at a time *beside the collapsed
sidebar*, the conversations no longer being a level of the walk; the middle
divider is the only one, and it is not drawn there). The details pane caps its
content at the 60rem the Set and Settings pages are read at and centres it when
the pane is wider, so a pane dragged to the width of a window is still a pane a
line can be read across.

**Under 100rem the sidebar is collapsed** (*settled 2026-10-19, grilling and
building collapsing-sidebar*). A full column for the list on a laptop was a
quarter of the screen given to something the human glances at, so the frame
with a list stands in three bands:

| Width | Conversations pane | Beside it |
|---|---|---|
| under 60rem | collapsed, 3rem | one pane: the timeline or the details, as the walk names it |
| 60rem to 100rem | collapsed, 3rem | the timeline and the details, the middle divider between them |
| 100rem and up | full, at its remembered share, its divider dragging | the timeline and the details |

The frame with no list — the zero state — keeps its one 60rem line, having
nothing to collapse. **The frame fills the window at every width now**, phones
included: the phone's page scrolled as a document with the pane the walk named
as the whole page, and that is gone — the frame is the window's height, clips,
and each pane scrolls inside it, which is the rule above for panes side by
side, there being a pane beside the strip at every width. The remembered share
is read only in the full band and left exactly as the device settled it in the
other two. The **collapsed** pane is 3rem — a 2rem item with 0.5rem either
side, in rem so it grows with the text — and draws the logo alone at its head,
the New conversation link as a pen-to-square (which the full link carries
before its words as well), each card's first three characters with no ellipsis
and its mark on the line under them, and its foot — the archived switch and
the forwarding reading — as blank paper under the foot's rule. Only the width
shrinks: the pane is laid out at the width it expands to and clipped down to
the strip, so every part is exactly as tall collapsed as expanded and nothing
moves vertically when it opens. **It expands** to the width it would stand at
full — the remembered share, clamped against the frame the way the full band
clamps it, which on a phone is the 16rem floor — *over* the panes beside it:
the grid column stays 3rem, nothing beside it moves, and the `--lift` shadow
the menus wear says it is on top, in a 150ms transition reduced motion turns
off. Expanded, its left padding is the full sidebar's 1.25rem rather than the
strip's 0.5rem, so the content slides 0.75rem right as the clip opens (*revised
2026-10-19, grilling collapsible-list-fixes*: the strip's padding in both
states had been kept so no card slid under an arriving pointer, but the
expanded list then sat unevenly against the full one; the hover's waiting for
the pointer to settle, below, means the slide is over before the pointer
reaches a card). **A mouse settling on it, a keyboard focus inside it, or a
tap** expands it, and which collapses it again is read per gesture off the
pointer's type, the way the sidebar's drag already reads it. A mouse's hover
is the page's rather than the browser's `:hover` (*revised 2026-10-19, grilling
collapsible-list-fixes*): it expands the pane once the pointer over the strip
has slowed under 250px a second or sent no move for 60ms, so a pointer flung
off the window's left edge — which crosses the strip faster than either — never
flashes it open and shut, and a deliberate reach still opens it at once; it
collapses 150ms after the pointer leaves, and a pointer back inside that keeps
it open; a press on a card leaves it open, and nothing inside having focus is
still what lets it collapse. Only a mouse arms it, so a browser's `:hover`
standing where a finger tapped never holds the pane open. A finger's first tap on the strip expands it and does nothing else, the
pane as a whole being the one target while it is 3rem wide, and a tap on a
card or the link then goes where it was put and collapses the pane, as does a
tap anywhere outside it — which lands on what was tapped, there being no wash
behind the pane to catch it. A long press that lifts a card holds it open for
the length of the drag. **The pane beside the strip draws the strip's edge**,
there being no divider beside a collapsed list: the one pane under 60rem, the
timeline from there, and the details wherever there is no timeline beside them
— the compose page and a one-Event Conversation — rather than nothing at all.
**In the app the list's head is no drag region while it is collapsed**
(*settled 2026-10-19, grilling collapsible-list-fixes*): Electron hands the
page no pointer events over a drag region, so on Linux and Windows alike — a
probe on Electron 43.1 under X showed it — the pane lost its hover the instant
the pointer reached the title row and collapsed under it on its way to the
gear, which no mouse could then press. Nor, while the list is expanded, are
the heads of the panes beside it (*revised 2026-10-19, review of
collapsible-list-fixes*): the expanded list lies over the start of the head
beside it, the gear included, and where two regions overlap Electron goes by
the one later in the document, so the pointer lost the list the moment it
crossed the strip's edge in the title row. Collapsed, the pane beside the strip
keeps its head, the window's width, to drag by, and the full sidebar from
100rem keeps its own. **With nothing open it stands expanded**: the root
address is *nothing open*, empty paper with the list over it until a card is
picked, so Back out of a Conversation on a phone arrives at the list rather
than at a level of its own. **The timeline's and the settings pane's
← Conversations are gone** with that level, the conversations being beside
them at every width; ← Timeline and ← Settings stay. On a Mac **the list's head
drops one band below the traffic lights** wherever the frame measures a left
inset, a 3rem strip having no room to pad its logo past the lights the way the
full head did, so the lights keep their place in a strip of paper above the
logo, the logo never jumps as the pane opens, and full screen — which answers
no inset — puts the head back at the top. **Width alone decides which the
sidebar is**: there is no pin and no manual collapse, the toggle being one
more control and one more remembered state for a pane that opens under the
pointer anyway. Considered and rejected, so they are not reopened: collapsing
only in the two-pane band, which left a phone's one-pane walk with a level of
its own just for the list; hover alone on a touch screen, which has nothing to
hover with; a fixed 16rem expansion, when the width the human dragged the full
sidebar to is the width they chose for it; a fixed delay before a hover expands it,
which makes every reach for the list slower to save a pointer crossing the
strip a flicker — waiting for the pointer to slow, above, is what was settled
instead, a hand arriving on purpose having slowed by the time it arrives; and a half-collapsed state between the two, a third width to lay
every part of the pane out at for nothing either of the others lacks.

**A Conversation whose record is the one Event has no timeline pane at all**
(*settled 2026-09-02, building brief-details-view*), which is every draft
nothing has happened to yet: there is nothing to read on such a record — one
card, under a header saying what the sidebar row beside it already says — so the
level is not drawn and the details pane takes its column as well as its own. The
whole pane goes rather than most of it: no strip of what its head carried, no
pins and no status. The narrow layout's walk skips it in both directions, so
opening the Conversation lands on the composer and Back out of the composer is
Back out of the Conversation. The one border left is the sidebar's own, moving
the sidebar's own width, and what this device settled the timeline's column at is
left untouched — a second Event of any kind brings the three panes back exactly
as they were.

**Where the panes stand side by side the page behind them never scrolls**: the
frame is the window's height, each pane scrolls on its own and keeps the scroll
when it runs out, and the frame both clips what stands past its bottom edge and
is what everything in it is laid out from. The last of those is the one that
keeps being left off, and it is the one that cannot be seen: without it an
absolutely positioned element is measured from the document rather than from the
frame, and something nobody can see makes the page as tall as wherever it landed.
Scrolling that page moves the whole workbench off the screen rather than moving
anything in it, which is why this is a rule and not a preference.

The details pane is the one selected thing and nothing else: with nothing
selected it is blank, and a narrow layout offers no way to page into it
(*settled 2026-08-24, building workbench-refit*). That is nearly always an
Event; the backlog and the roadmap are the exceptions, being read off the
worktree rather than recorded, so their cards name them by a word where every
other card names an id — the roadmap carrying its own directory name, a worktree
being allowed any number of roadmaps where it has one `.tasks/`.

**Every details pane has a path of its own** (*settled 2026-08-29, building
settings-redesign*), nested under the Conversation — `events/:id`, `backlog`,
`roadmaps/:name` — or under `/settings` — `git`, `profiles/:id`, `repos/:id`,
with `new` standing where an id stands for the two that add one. The ids sit
behind a segment of their own so they can never be read as the panes named by a
word beside them. Selection is derived from the URL rather than held beside it,
so a pane survives being navigated away from and can be linked to. **Page-level
navigations push and detail changes replace**: entering a Conversation or the
settings is a page, walking between the details of one is not, so Back from a
details pane leaves what it was nested under rather than stepping back through
everything that was looked at.

**Opening a conversation lands on the end of its record** (*settled 2026-08-29,
building settings-redesign*): the last event that has a pane behind it is
selected and the URL is rewritten to its path, so the human arrives at where the
work got to. The *last openable* one, because a record very often ends on
something with nothing to show — a move, a manual task (*revised 2026-09-23,
building steer-timeline-item*: a steer that carried no document was one of these
too, and is not now — every steer opens, drawing the form it settled; and where
a pending steer stands the landing is on that instead, the item the timeline
draws past the end of the record; *revised 2026-10-16, building
memo-card-title*: and where no steer is pending but a Question Set is still
waiting on the human — blocking, disconnected or deferred alike — the landing is
on the oldest such Set rather than the end, so a memo or a commit landing after
a Set cannot carry the selection past one nobody has answered, and the timeline
keeps that Set in view rather than following past it to the bottom; a share,
where nobody answers, still lands on its end). It is the page's rather than the card's — the
sidebar has no timeline to pick from — and it happens only where the path names
no pane already: a cold load of a details pane keeps its own selection. The
timeline follows its bottom the way a running session's output does — pinned
to the end until the human scrolls up, and again once they come back down. A
phone lands on the timeline with the newest thing marked open, never carried
past the record into the details.

**And the selection stays at that end** (*settled 2026-09-03, building
auto-advance*): a timeline landed on the end of its record **auto-advances**,
opening each event that arrives with a pane behind it, so a human watching a
session work is shown what it just did rather than what it had done when they
opened it. There is nothing on screen for the mode — the newest card is open,
and an open card looks like an open card — and nothing turns it on but arriving
at that end: a press on a sidebar row, or the redirect a conversation is started
or drafted with, both of them a navigation naming no pane. Picking anything by
hand ends it — every card on the record, every pinned card, the share button —
because somebody who has said what they want to be looking at should not have it
taken off them by the next thing a session does. The next arrival begins it
again, and so does sending an answer from a Set's pane (*revised 2026-10-16,
building memo-card-title*): a phone reaches a Set's pane only by tapping its
card, so without it a phone that answered would be left on the answered Set
rather than carried on to the next waiting one or the end. A Timeline still
waiting on a Set advances only as far as that Set, and stays there until it is
answered. A cold load of a details pane never begins it: a kept link is a request
to be shown that one thing.

What a Conversation needs settling before it runs — repo, branch, base commit,
the Process, its Pairings, the readiness verdict — stands on the **composer**, which is the
details pane a drafting Brief opens, drawn as the composer of a chat app: one
box at the app's measure holding the document as the field it is written in,
the setup as a row of borderless label-over-value dropdowns along the inside of
its bottom edge — Repo first, whose one flat panel holds which repo the work is
in, the branch, the base and the companions, then the three role Pairings — and
the press that starts the work under the box, against its right edge. *Revised
2026-09-25, grilling conversation-processes*: the row reads **Repo**,
**Process**, **Agent**, the Process picked between the two and the three role
pickers folded into the one Agent control, as ADR-0020 sets out. Switching
a draft's repo resets its base to the new repo's default and drops a companion
that has become its own repo, leaving the branch name and the Pairings alone;
it is refused, and the picker reads disabled, from the moment a worktree exists —
and on a draft adopting a roadmap, whose repo the roadmap settled rather than the
human: only the roadmap's name is kept, so work moved off would be adopting a
name rather than a roadmap. A draft holding a pull request is refused by a name
of its own, for the same reason said about a number: `#41` is a fact about one
repository, and the same number in the next one along is a different pull request
or none at all.
It is the pane for a Conversation while it drafts, whatever the Brief's own
freeze — an adopting draft gets it with the box locked to the stage's rendering
and the *Continue* press where the start would be. Past drafting a frozen
Brief opens the read-only pane instead, and the repo name, the worktree path
and the conversation state are drawn nowhere on the record: it tells that
story itself.

**The same composer stands with nothing behind it, as the compose page**
(*settled 2026-09-02, building brief-details-view*), reached from a New
conversation link at the head of the sidebar and drawn on the two-pane frame the
one-Event layout uses. What it holds — repo, brief, branch, base, companions,
pairings — is kept on the device the way an answer sheet's draft is, so a reload
or a closed tab loses nothing, and nothing reaches the server until a press.
**Start** creates the Conversation, replays every touched field through the
per-field setup endpoints and kicks the work off; **Save as draft**, quieter and
beside it, stops after the fields. Creating needs a repo and nothing else, so the
quieter press waits on that alone; the other carries a grilling start and waits
on what one has always waited on — a brief, and every role the Process uses
answered — drawing inert short of that and saying what is missing when it is
pressed, exactly as the composer's own start does, and naming the roles as
that Process has them. Both land in the Conversation they made, and a
successful create clears what the device was holding. There is no batched create and no second set of validation rules: a
field the server refuses leaves the rest of the work on a part-set draft, and the
refusal is carried to that draft's own composer to be read where the field is.
Its role pickers are the one **Agent** control the composer's are, in whichever
shape the Process asks for, and each of them stands on what the picked repo was
last grilled with, read off the repo and re-read whenever it is switched, so the
page shows what a draft created there would have arrived showing — shown and not
held, so a picker left on it sends nothing at create and the server's own
prefill answers for it.

**Other actions is one menu with a level per action** (*settled 2026-09-08,
building improve-pr*). The compose page's *Adopt a roadmap* dropdown was drawn
only while a roadmap was abandoned, and a second action beside it — wrapping up
a pull request Verkstead did not open — would have made two dropdowns that each
came and went with a list. So there is one, **Other actions**, drawn whenever
the box is empty and nothing is loaded, and each action is a nested level in
the shared menu's one card: **Continue a roadmap** and **Wrap up a pull
request**, a level with nothing under it greyed rather than hidden, because a
menu that says what it offers is worth more than one that says nothing until
there is something. The human-facing words are the friendlier ones; *adopt*
stays the name in the code and the vocabulary, widened to cover both. The open
pull requests are read off GitHub through the configured `gh` when the page
opens — every registered Repo with a remote, any author, forks left out — and
never kept, a list GitHub owns being one Verkstead should not hold a second
opinion about. A pull request already on a Conversation's record is listed and
leads there, Closed included, since the branch is that Conversation's and a
steer is its way back into Wrapping. Loading one prefills the box with the
title and description as an editable Brief rather than locking it to a card, a
pull request being the one thing adopted that brings words of its own and the
one the human is likeliest to have something to add to. Taking it up records
the head at take-up as the base commit with GitHub's base branch beside it, so
the Timeline draws only what Verkstead adds from there; the pull request's own
commits are its own record. Recording the pull request is the move from Draft
into Wrapping, and the wrap-up is untouched: the Review Pairing picker was
already the whole of review-or-not, and a review-only mode that stopped short
of the checks and comments was not worth a state of its own. What such a
Conversation is short of is a Direction — there was no round to pick one in —
and it is written where it first means anything rather than invented at the
press: a review answered into splitting work out has made the work a backlog,
so the move back down the ladder records **task list** where the record has
none. Without it the Conversation would be building with nothing saying how,
which is the record a pressed Resume refuses on by name.

*Revised 2026-09-25, grilling conversation-processes*: the review-only mode
judged not worth a state above is worth a **Process** — two of them. **Wrap up
a pull request** and the list of open pull requests behind it go; a pull
request or a branch is named in the brief of a **Review** or **Fix Merge
Issues** conversation instead, the first a wrap-up with its review and the
second one narrowed to what GitHub refuses a merge for, stacks included.
*Continue a roadmap* stays the one level of Other actions, a roadmap being the
one thing adopted that brings a brief of its own. The take-up rules above —
the head at take-up as the base commit, GitHub's base beside it, a head that is
ahead or diverged refused by name — stand, run at Start rather than from a
press of their own. See
[ADR-0020](../adr/0020-a-conversation-has-a-process.md).

*Revised 2026-12-02, grilling takeup-diverged-branch*: a head branch whose local
copy has **gone its own way** is no longer refused. Origin is the authority over
everything the take-up settles and this repository's copy of the branch is a
copy, so the way on is the copy going — and the press asks first, the way it
already asks about a close that would discard uncommitted changes and about the
human's own checkout standing on the branch. The stop names the branch, the
commit it stands at and how many commits of its own would go; *Start anyway*
moves the branch on to origin's tip as a compare-and-set and takes up, and the
Timeline says what went. The say-so is for *this take-up*, so a take-up refused
after the move puts the branch back where it stood — which leaves a branch merely
caught up as the one move there is nothing to undo. And the stop is drawn only
where the press could go through: git holds one checkout per branch, so a branch
standing where neither a switch nor a close frees it is refused by name rather
than asked about. **Ahead stays refused**: discarding there would lose
commits with nothing newer replacing them, and the way on is a push. Discarding
unasked was rejected, a diverged branch being able to hold work written here and
never pushed; so was confirming only where the local commits are not
patch-equivalent to origin's, the confirm costing one press and never being
wrong. The two readings that only look diverged — a git that would not say how
the two stand, and a branch `for-each-ref` lists and `rev-parse` will not
resolve — get the same stop and say they cannot be told apart from it. The
refusal stays as the backstop for divergence found after the closes, which no
confirmation covers.

*Revised 2026-09-27, roadmap stage processes/05*: that went in, and the level,
the list, the `gh` read behind it, the start that loaded a pull request and the
*Wrap up* press on the draft's pane are all gone. So **Other actions** holds one
level and is drawn as the menu it always was — greyed while there is nothing to
continue rather than hidden, because what the paragraph above settled is that a
control saying what it offers beats a dropdown that comes and goes with a list,
and one level left is no reason to go back to the dropdown. Nothing about the
pull request is touched either: the Brief is the human's, and loading one no
longer prefills anything, so opening the compose page asks GitHub nothing at all.
The record of what was taken up stays and is written by the Review's own Start,
which is what a Conversation's Process is read back off — so a **Draft** from
before the Process, started off the retired level, reads as a Review with that
pull request's URL in its Target field and starts through the new path.

**And with nothing to list, that page is the whole of the app** (*settled
2026-09-08, onboarding stage 04*). The **zero state** is a fact about the
sidebar's list rather than about a first run: it holds while that list *as
filtered* is empty — no unarchived Conversation, and the archived ones either
absent or hidden — and it is left the moment anything is in that list, a
Conversation created or *Show archived* switched on. So it is decided where the
list is read rather than in the route table, a redirect written into the routes
being a second opinion about a list only the sidebar reads. `/` replaces itself
with `/compose` — replaces, so that Back does not walk into a page that will
only redirect again — and the page stands on the frame with no conversations
pane at all: one pane across the window, no divider and no width to remember.
The wordmark takes the pane title's place with the gear after it, both of them
the sidebar's until now and drawn by one component either page can use. The
archived switch is pinned to the page's bottom-left and drawn only where
something is archived, which the server says beside where the switch stands: the
list is filtered in SQL, so an empty one cannot be told apart from one with
archived rows hidden behind it, and a switch that could bring nothing back is a
control with no state to be in. Switching it on brings the sidebar back with them
in it, a list with the archived in it not being an empty list. The settings page
keeps its sidebar throughout — it is a list of its own, and a settings page with
no way back to the conversations is one somebody has to type their way out of.

Timeline events:

| Event | In timeline | In details pane |
|---|---|---|
| Brief | inline, always: the server's rendering clamped to three lines under an ellipsis, drafting or frozen | the composer while its round drafts — one box holding the field that saves itself with the setup along its bottom edge, and the start under it; the frozen document and what the round was configured with, once it is past drafting |
| Agent output | *Agent run*, turn count and liveness mark, over the reading of what it was launched under; pinned as well while it runs | Transcript or Screen |
| Question set | table of #, question, answer | full answer-set document |
| Commit | subject, +/− and changed-line counts | boxed Message (diagram drawn) above the server-rendered diff viewer, a picture file drawn as Before and After (ADR-0026) |
| Task list | inline, pinned *and* on the record where the backlog landed | every task document, each a boxed markdown section in backlog order |
| Stage list | inline, pinned *and* on the record where the roadmap landed | every stage brief, each a boxed markdown section in roadmap order, done state on the heading |
| PR | name + id, pinned *and* on the record where it happened | fetched commit list and comments |
| Notice | inline, nothing to do about it | — |

- **A stop is a notice and nothing to answer** (*settled 2026-08-24, building
  halt-and-resume*): what stopped, why, and both blocks of evidence — the
  worktree as git saw it, and the tail of what the last session said — written
  as one markdown notice on the timeline. There is nothing on it to press,
  because there is nothing to decide about it: what the conversation is waiting
  on is the stop beside it, and Resume in the status button's menu is what
  answers that.
- **Pinning is the fixed set** (the running session, task list, stage list, PR)
  with a floating summary box at the top of the timeline; no manual pin/unpin.
  They come in one order and are drawn in it — **the running session, then PR,
  then task list, then roadmap** (*settled 2026-09-02, building
  pinned-carousel-order; refined 2026-09-02, building timeline-pinned-polish*):
  the session leads because it is what the conversation is *doing*, the PR
  behind it as the one of the rest with anything on it to answer, where the two
  lists are read off the worktree with nothing on them to do, and the lists
  follow in the order the work goes through them. The order is the server's,
  decided where the pinned list is built. **The session is the one that comes
  and goes**: it is pinned while something is writing into it and nowhere at all
  otherwise, so a finished conversation carries no card claiming a run that
  stopped — and the deck holds its place by which card it is rather than by
  where it sits, a list that grows and shrinks at its head being one an index
  cannot be remembered across. More than one pinned card is a carousel rather
  than a stack (*settled 2026-08-24, building workbench-refit*): everything
  pinned is held above the record, so a stack of them is what the record gets
  pushed down by. Dots beneath say how many there
  are and which is showing, arrows over the card's edges turn it where there is
  a pointer, and a swipe across it does where there is not. What fronts on
  opening is the card the conversation is blocked on — a PR with feedback
  waiting — and otherwise the first of the fixed order; nothing is remembered
  between visits, and a single pinned card gets none of the furniture. A pinned
  card that is also a moment on the record is drawn in both places — one card,
  the same behaviour either way, and the same selection behind both — because a
  record with the moment folded out of it would be a record missing it. All
  four are: the session at the moment it started, the PR at the moment the
  finish step opened it, and the two lists at the moment they landed on the
  branch (*settled 2026-08-26, building design-fixes*). The lists differ in
  where their content comes from — the row carries a stamp and nothing else,
  and the card at it is `.tasks/` or `docs/roadmaps/` read live at the moment
  somebody looks, exactly as the pinned copy is. Conversations from before the
  rows existed are not backfilled: they keep their pinned cards alone.
- **A checklist card shows five entries, not all of them** (*settled
  2026-08-28, building design-fixes*): the task list and the stage list window
  to five real entries around the places the work is at, held inside the list's
  ends — none of ten done shows 1–5, five of ten shows 4–8, nine of ten shows
  6–10, and a list with every box ticked shows its last five. A plain ellipsis
  row marks whichever end has entries out of sight, and does not count against
  the five. A card that grew with the backlog would push the record it is pinned
  above off the screen; the progress line on it still counts the whole list, and
  the details pane it opens still holds every entry, which is where the whole
  list is read. **Where the work is at is one place on a backlog and as many as
  a roadmap has stages in flight** (*refined 2026-09-30, building
  parallel-stages/06-every-stage-in-flight*): the first entry that is not done
  while nothing is in flight, which is every backlog and a roadmap nobody is
  running, and otherwise every stage the record has a Conversation on — in
  progress, waiting to join or halted — none of which is dropped to hold the
  card at five, three stages running being three rows whatever gives way for
  them. What is left of the five goes on closing the gaps between them and then
  on their neighbours, and stages too far apart to join up are drawn as
  stretches with an ellipsis row saying what is out of sight between them as
  well as at the ends. Neither of the two waits nothing has started is in
  flight, and for the one reason: what each of them waits for is somewhere else.
  A stage waiting on another waits on the work the card is already showing; a
  stage waiting for a place waits on the machine, and a wide roadmap on a busy
  server has as many of those as it has roots, so a card keeping a row for each
  would grow with the queue — which is the one thing the window is there to
  stop. Both are drawn where the window reaches them, as the neighbours they
  are, and both say their own word when it does. **And a stage's row leads
  to the Conversation working it** (*settled 2026-09-30, building
  parallel-stages/06-every-stage-in-flight*), which is the one place a card in
  this app has a second target on it: everywhere else the whole surface is the
  one press, and a pull request's way out to GitHub was taken off its card for
  exactly that. What earns it here is that the card is a list of work rather
  than one thing — a reader following a roadmap wants the Conversation a stage
  is being worked in, not a brief they have read — and the target is the row,
  which is the thing they were already reading. Which Conversation a stage is,
  is the record's, off the same row its state came from, so a row cannot lead to
  one Conversation while saying where another had got to; every standing the
  record holds keeps its link, a settled stage's being where its pull request
  and its review are. A stage the record holds no row for — one nothing has
  started, one worked by hand or by the old tools — is not a press, and the card
  under it opens the roadmap as it does from its head and from everywhere else
  on it.
- **A session's liveness is a mark rather than a word**, and the same mark
  everywhere it is said — the sidebar card, the agent-output row and the
  details pane above the record. A slowly turning ring while the session is
  working, the same ring empty once it has gone quiet, and nothing at all once
  it is over; `prefers-reduced-motion` holds it still. Quiet is the server's
  judgement, three seconds with nothing printed, computed on every read and
  announced at both crossings — a session going quiet is exactly when it stops
  producing the nudges that would carry the news, and what carries it speaking
  again reaches the conversation being watched rather than the sidebar's list.
  On the card the waiting dot still outranks both rings, so a grilling sitting
  on an open set is drawn as waiting rather than as idle (*settled 2026-08-23,
  building agent-output-polish*). A session that has declared a wait with
  `verkstead waiting` is working by that judgement until the wait is over, so
  it keeps the turning ring (*refined 2026-09-18, building
  agent-signals-done*).
- **A call and the answer to it are one card** (*settled 2026-08-24, building
  workbench-refit*): on the Transcript a tool call and the result answering it
  are a single fold — the tool and its one line while it is shut, what it was
  called with above what it said back once it is open. Two rows were two things
  to open for one thing that happened, and the second of them said *Result* and
  nothing else. Which two go together is the name the log gave the call, carried
  on both turns and joined by the pane rather than by the server, so a call whose
  tool is still running opens on its own and grows its answer where it stands.
  Success is quiet and a failure says *failed* in the summary line, in the
  stopped-run red — a session's one bad call is then findable without opening
  the ninety-nine good ones.
- **Starting work is one menu** (*settled 2026-08-24, building
  workbench-refit*): a button at the top of the sidebar drops the registered
  Repos, and the Repo pressed is the Conversation started. Under them, behind a
  rule, is *Adopt a roadmap* — every abandoned roadmap there is, flat and named
  with its Repo and the stage a press would start. Both were permanent
  furniture before: a form of three controls, and a stack of notices under it
  that the conversations were pushed down by. Nothing is waiting on the human
  in either, which is what says they belong behind a press — and the roadmaps
  are still not dismissible, because the group is in the menu every time it
  opens and a roadmap's score is the repository's to keep. The menu closes on a
  choice, on escape and on a press outside it, and hands the focus to the first
  Repo as it opens.
- **Sidebar is manually ordered**; conversations needing attention carry a
  marker icon and border. At its head a gear opens the settings and reads as
  open while they are what is being looked at, and at its foot — pushed down by
  the room the list leaves over, so it stands against the bottom of a short list
  and after the last card of a long one — is the archived switch. Both were rows
  of a ⋯ menu until the gear replaced it (*settled 2026-08-29, building
  settings-redesign*): a menu of one way out and one switch is a press with a
  press in front of it, and the gear is the same kind of thing the cards below
  it are — something in this pane that is selected and opened into the pane
  beside it. The ⋯ at the head of a Conversation's timeline went the same way in
  the end, into the status button: what there is to do about a Conversation is
  reached from the thing that says where it stands (*settled 2026-08-30,
  building status-button*). That button sits at the *foot* of the sticky block,
  under the pinned cards, because a line of chrome along that edge is what says
  where the block ends (*refined 2026-09-02, building timeline-pinned-polish*).
  **And the timeline's own header says the Repo understated beside the branch
  it is titled by**, in the pattern the card that opened it draws its name and
  its Repo in — so the card and the header read as the one name said twice, and
  two drafts, both titled *Draft*, are told apart on the header by the only
  thing that differs (*settled 2026-08-30, building status-button*). The branch
  is held to one line and cut at the front, in both places, so the header's own
  controls keep the top right and the sidebar's rows keep one height (*refined
  2026-09-02, building timeline-pinned-polish*).
- **The presses that end a conversation happen at the press** (*settled
  2026-09-03, building eagerly-update-conversations*). Close, Close and
  archive, Archive and Unarchive draw their outcome the moment they are
  pressed — the menu shuts, the pane reads as closed, the row leaves or rejoins
  the sidebar — and the request runs behind the page. Closing is what made it
  worth doing: the handler stops the running session and waits for the task it
  was on, gives back a worktree per repository, deletes the handoff directory,
  locks the open Question Sets and sweeps the worktrees directory, all inside
  the POST, and the menu row used to sit disabled reading *Closing…* for the
  whole of it. The other three joined it so the menu behaves the one way
  throughout. What a press said is held over the reads rather than written into
  them — this page is re-read on every Nudge — and let go of once a read has
  landed since the press did, so nothing flicks back to the old state in
  between and nothing is uncovered by a read that never answered: the request
  behind a press comes back whether or not anything was read, and a page
  released on that alone would take a close back the first time a refetch fell
  over. A press refused, or a request that fell over, rolls the page back and
  says the reason in a toast: the reason alone, the row reappearing being what
  says which conversation it is about. Success says nothing, the human having
  watched it happen. A press made while the one before it is still out — the
  Archive the menu offers the instant Close is pressed — waits for it and is
  dropped if it failed, the state it assumed being gone. **Resume, the two
  stops and Steer are deliberately not among them**: each ends in a session
  actually starting or stopping, which the page cannot truthfully draw ahead of
  the server, so they keep the pending label on the row and answer a refusal
  with the card over the page. And **the close runs on a task of its own** that
  its handler still waits for: the page no longer says *not yet*, so a human
  who presses Close and shuts the tab takes the request away — and the close
  gives the worktrees back before it writes the record, so one cancelled
  between the two would leave a conversation with nowhere to work.
- **Push notifications** for needs-you — a blocking question set, a stop
  Verkstead decided on, an exhausted usage window, a rescue escalated after
  three unanswered lines among them — **and
  milestones** (PR opened, stage complete, conversation done). A stop nobody
  chose sends nothing: a restart picks that one up unasked, so waking a phone
  about it would be asking for something that is already happening; neither
  does the human's own Stop, they being the one person it would be telling
  their own news (*settled 2026-08-24, building halt-and-resume; refined
  2026-08-25, building one-stop*).
- Question sets are answerable in the workbench and on the phone alike.
- **Everything the human configures is one page**, `/settings`, the one
  place the sidebar leads out to (*settled 2026-08-23, building
  intentional-credentials*). It opens on **Git**, which is everything git is
  told: the GitHub token and the git author, saved together because the server
  writes both files in one request, and under them how a conflicted pull request
  is resolved and whether Done shares the record to that pull request, each
  saving itself on the pick or the tick (*revised 2026-09-15, building
  settings-ui-tidy*: it was **GitHub and git author** at `/settings/github`,
  with the resolution a card and pane of its own at `/settings/conflicts` that
  described both strategies and warned what a rebase force-pushes; both slugs
  are no such page now rather than redirects, and what a rebase costs is said in
  `CONTEXT.md` rather than beside the choice). The token field is write-only:
  what is shown of a saved one is its last four characters and when it was
  written, with replace and clear as presses of their own, and the account
  GitHub verified it as after a save.
  *Refined 2026-09-18, building built-roots/05-first-run-hygiene*: above the
  field is what a token has to be able to do — `repo` and `workflow` on a
  classic one and `gist` as well for a share, Contents, Pull requests, Issues
  and Workflows to write and Actions to read on a fine-grained one. It stands
  whether or not a token has been saved, which is what tells it from the lines
  under it about the one that was; it is the same words on the wizard's git
  step, drawn from one module; and it is on the page rather than in `CONTEXT.md`
  because the push that needs those scopes is a session's, made inside the
  sandbox, so a refusal for a missing one comes back naming no scope at all.
  With either setting missing the page says
  so and says what it costs: sessions that cannot reach GitHub, commits that
  fail asking who the author is.
  *Refined 2026-10-16, grilling authors*: the section keeps that shape and
  gains a dropdown at its head picking which **Author** the fields are about,
  with **Add author** at its foot, drawn only once there are two
  ([ADR-0025](../adr/0025-a-repo-has-an-author.md)).
  Under the Git section are the Agent Profiles and the Repos, which had pages of
  their own until they were folded in here — all of it is settled once and then
  left alone, and `/profiles` and `/repos` are no such page now rather than
  redirects. **A repository is registered from the new conversation page rather
  than from here** (*revised 2026-09-15, building settings-ui-tidy*: the section
  carried a plus that opened the registration at `/settings/repos/new`; **Open
  repo** and **Create repo** at the foot of the Repo dropdown are the same form
  and are the way in now, which is where somebody is when they find they have
  nowhere to work).
- **The page is read as cards and panes** (*settled 2026-08-29, building
  settings-redesign*). Everything on it that used to open a modal is a card in
  the middle pane and a details pane beside it: everything git is told as one
  git card, each Agent Profile, the Repos as one card — **Sandbox**, at
  `/settings/sandbox` directly below the git card, whose pane holds three parts
  under a heading each (*revised 2026-10-12, building compose-page-ui-fixes*:
  the two were sections of their own, **Language support** at
  `/settings/languages` and **Sandbox binds** at `/settings/sandbox-binds`, and
  both slugs are no such page now rather than redirects; they are one question,
  what the sandbox a session starts in holds). **Build caches**, the first part,
  was Language support, and holds
  one row per language — its checkbox, and beside it a link saying what its
  cache holds against its size, `Cache usage: 3.2/30GB`, which opens a panel
  holding the size and everything else about that language's store (*revised
  2026-10-12, building language-support-settings*: the size, a Save, what the
  store held, a line per store directory, when it was last swept and a Clear
  hung under every box, which was the same four sentences six times over and a
  line per directory each claiming the size the directories are held to
  together; the sccache warning that stood at the pane's foot is in the Rust and
  C/C++ panels now, and still on the card) (*revised 2026-11-18, building
  plugins stage 02*: a built-in language's row went, its tick, size, cache
  usage and Clear being its Language plugin's, on the Plugins page and in that
  plugin's pane; the part keeps the line saying there is no sccache, at its
  head, and the rows of a language no plugin provides; *and then those*: an
  installer's own language is a Language plugin of its own under Installed, so
  the part draws no language at all, and the card counts binds alone) (*revised
  2026-09-15, building settings-ui-tidy*: it was **Rust build cache** at
  `/settings/build-cache`, whose card said how the cache stood in a sentence and
  whose pane held a switch, a paragraph about it and the size; the old slug is no
  such page rather than a redirect, the way `/profiles` and `/repos` were
  retired), and **Sandbox binds**, the second part, which edits the paths every
  sandbox gets (*added 2026-08-30, grilling
  configurable-paths*; *revised 2026-09-06, onboarding stage 01*: it counted the
  watched paths as well and its pane edited both; *revised 2026-09-15, building
  settings-ui-tidy*: it was **Paths** at `/settings/paths`, over a pane holding
  one **Sandbox binds** subsection and a paragraph about what each entry widens
  — that subsection is the section now, at `/settings/sandbox-binds`, its one
  line says what the section configures, and what it counts and adds is a
  *path*; the old slug is no such page rather than a redirect), and **Memory
  Ceiling**, the third, which is the one field that bounds what a session may
  *take* rather than what it may reach: the figure in force, the device's own
  default in its placeholder, and a line under it where a hand-edit wrote
  something that is not a size (*added 2026-12-04, building fix-oom*; drawn only
  where the platform has a ceiling, so a Mac and a Windows box show the two parts
  above it and nothing else). **That section is gone whole** (*revised
  2026-12-16, building devices-section/02-a-members-sandbox-over-the-relay*,
  [ADR-0033](../adr/0033-a-setting-is-the-clusters-or-the-devices.md)): all
  three parts, and the Smart App Control line that stood over them, are facts
  about one machine, so each is drawn on that machine's tab in **Devices** —
  read and written from any device of the cluster, a member's over the relay
  into that member's own `config.yaml` — and a rump root section would have held
  nothing cluster-wide. `/settings/sandbox` is no such page rather than a
  redirect, the way the two slugs it swallowed are; and the warnings its card
  carried — *No sccache*, *1 bind unseen* — are on the **Devices** card after
  its count, with *Smart App Control enforcing* beside them and for this
  device alone, a member's being on that member's tab.
  And **Instructions**, whose card says whether a text is configured and whose pane
  holds the box that rewrites it, at `/settings/instructions` directly below
  the **Devices** card, which took the slot (*added 2026-09-18, building
  built-roots/03-instructions-text*).
  The Sandbox binds card sat directly below the Repos until it was folded into
  the Sandbox (*revised 2026-09-06, onboarding stage 01*: it sat directly above
  them, because a watched path was what a Repo was registered from and a
  machine with none had nothing to put on that list). **How much runs at once**
  is **Scheduling** now, at `/settings/scheduling`, holding the side-by-side
  tick alone (*revised 2026-10-12, building
  compose-page-ui-fixes*: `/settings/at-once` is no such page now; *revised
  2026-12-16, building devices-section/02-a-members-sandbox-over-the-relay*: the
  **Concurrency** part was this pane's, and is each device's tab's now, beside
  that device's Memory Ceiling — the two numbers answer *how much of this
  machine does Verkstead help itself to*, which is the ceiling's kind of fact
  rather than work policy, while the tick is about how the work is done and is
  the same answer on every device its stages land on. The pane keeps a line
  pointing at where they went, and its card says the mode and no count).
  **Every bind is a row on the pane and a
  row on that pane is every bind**, there being one kind of them (*revised
  2026-09-15, building settings-ui-tidy*: a bind written for a registered Repo
  was drawn on that Repo's own pane, under a **Sandbox configuration** heading,
  and one written for a name nothing held was drawn here as a stray saying so;
  both went with the grammar that made them). The count of binds the server
  cannot see is what the warning on the card is drawn from: a bind that has
  quietly stopped resolving is what nobody goes looking for. **Every section's
  card is one line** — its name at the near end and how it stands at the far one
  in a few words, `3 binds`, cut with an ellipsis rather than
  wrapped, and in the stopped colour where the section is waiting on the human:
  `No GitHub token`, `No sccache`, `1 bind unseen` (*revised 2026-10-12, building
  compose-page-ui-fixes*: each card said how its section stood in a sentence or
  two, which was read once and read past forever after). What is on a card is
  what a list is scanned for and the rest is in the pane — a Profile's account
  paths, the models it lists, its agent type as a field and Remove; a Language
  plugin's size and, under it, each of its stores and Clear (*revised
  2026-11-19, building plugins stage 02*: the Build caches' checkbox per
  language, and behind the link beside it each store's size and Clear). **A Profile's card is one line: the harness's mark, the harness's name,
  and the Profile's own name after an em dash** — "Claude Code — Personal", and
  "Claude Code" for the one nobody named, there being nothing for a name to tell
  it apart from — and at the far end which machine the account is on, where
  it is not this one, and **Log in**, or **Logged in** where it is, for a Claude
  account at home here (*revised 2026-10-12, building compose-page-ui-fixes*:
  the Log in press stood on a line of its own under the name, whether or not
  the account was logged in already), with the warning under it where its
  account has gone (*revised 2026-09-15, building settings-ui-tidy*: it read as the Profile's
  name alone, **Default** where there was none, over a line of every model id
  the account can launch). Adding a Profile is a plus icon on the section's
  heading line, centred on the heading the way every heading row draws what
  stands at the end of it, which opens the same pane blank and reads as open
  while it stands. The two switches that are about the device and the server
  rather than about anything configured stay as they were: notifications on the
  pane head's line, and the update banner above everything.
- **The Repos are one card, counting them, over one pane listing every one by
  name with a Remove beside it** (*revised 2026-09-15, building
  settings-ui-tidy*: each registered Repo was a card of its own, opening a pane
  of its path and default branch, every branch git had, how much work was on it,
  the roadmaps in it nothing was driving, how a conflict in it was resolved, its
  own binds, and Remove at the foot). A row is the name and nothing else: none of
  those facts was stored, each was a git call or a count made every time somebody
  opened one, and each is read where it is used — the branches on a composer, the
  roadmaps waiting in the new conversation dropdown, the resolution once on the
  Git pane for every Repo. **Remove asks once before it acts**, the way a close
  over a run in flight does, because it is one press in a list on a phone rather
  than the last press on a pane about the repository; it is still an
  unregistering rather than a delete, and a Repo with a live Conversation on it
  still refuses, in words, under the row the press was made on.
- **On the settings page an on/off control is a plain checkbox, and what hangs
  off one is indented under it and greyed while it is off** (*settled
  2026-09-15, building settings-ui-tidy*). The painted switch stays where it
  was — it is a device setting offered inside a page about something else, and a
  track that slides says *this is a thing you flip*. The settings page is a
  form, and a form's answer to *is this on* is the box the browser has drawn
  for that question since there were browsers: no paint over it, the platform's
  own tick and focus ring, and the accent it fills with taken from the page. It
  keeps the switch's one rule, that a control says where things stand rather
  than where somebody pressed — a tick is a request, the box goes straight back,
  and only the answer arriving moves it. Configuration that means nothing while
  its checkbox is off sits in a disabled `fieldset` under it: one attribute, and
  the browser greys every field and press inside, takes them out of the tab
  order and refuses input. Disabled rather than `readonly`, and greyed rather
  than hidden — a field that vanished would say the setting had, and it has not.
  A group may be off for a reason of its own as well as for the box above it:
  the Rust cache's size is sccache's own word, so a server with no sccache has
  nowhere to put it, and the warning saying so stands between the two.
- **A Repo can be taken off the registry** from its own pane (*settled
  2026-08-29, building settings-redesign*) — an unregistering rather than a
  delete, refused while live work is on it. See **Repo** in `CONTEXT.md` for
  what that means and what it leaves alone.
- **Every path is written into one field that browses** (*settled 2026-09-02,
  grilling path-selector*; this revises the stance three module headers stated,
  that a path is typed rather than picked because nothing scans a filesystem to
  offer choices from). The field is the text input it always was, extended with
  a drill-in dropdown: the rows are the entries of the deepest directory the
  text already names, a tap writes that path into the box and opens it, and the
  human closes the dropdown once the box holds what they want. There is no
  picking — closing is how a browse ends, so the box is always the choice and
  what a form sends is what the box holds, browsed or typed. It is served by one
  endpoint answering **one directory per request**, never a walk, because a
  browse is a level at a time and a tree nobody will read the whole of is not
  worth crossing a wire. Every refusal — relative, missing, not a directory,
  unreadable — is a named outcome the dropdown draws where its rows would be
  rather than a status code, a field halfway through a word being the ordinary
  state of one (*revised 2026-09-06, onboarding stage 01*: *outside the
  boundary* was in that list).
- **Every field browses anywhere the server can read**, one scope for all of
  them (*revised 2026-09-06, onboarding stage 01*: there were two, a field whose
  value the boundary bounded browsing inside the watched paths and one it said
  nothing about browsing anywhere; with the boundary gone the second is what is
  left). **That is a wider disclosure than anything else here makes and was
  taken deliberately**: reaching the page is already reaching the machine — the
  tailnet is the perimeter and there is one human behind it — and a field that
  could not reach the directory it is about to be pointed at would be a field
  nobody could fill in. What it discloses is a listing of names.
- **A browse with nothing typed in the field opens on the server's own `HOME`**
  (*added 2026-09-06, onboarding stage 01*). The watched paths were what a
  bounded field started from, and nothing else stands where they were: an empty
  field answered from the top of the machine would open several levels above
  anything the human meant, and `HOME` is where a repository and an agent
  account both actually live. A starting point rather than a ceiling — the
  listing walks up out of it like any other directory, and a `HOME` the server
  cannot read falls back to the top of the machine, which on Windows is the
  drive list rather than a root.

## Build and migration

Five stages, captured in `docs/roadmaps/mvp/`. The session planned four; the
Skeleton was split in two on 2026-08-20, when re-grounding at its start found
it combining a whole-repo rename with a process supervisor.

1. **Workbench** — rename; watched paths and repo registration;
   conversations, briefs and the 3-pane shell; agent profiles.
2. **Grilling** — worktrees and the bwrap sandbox; grilling sessions with
   Captures of what they printed; question sets in the timeline (blocking
   asks only).
3. **Implementation** — direction step, inline and task-list execution,
   commit events with diffs, auto-advance.
4. **Wrap-up** — PR events, gh integration, CI monitoring, the wrap-up loop,
   stacking, staged roadmaps.
5. **Refinement** — deferred asks, usage-limit pausing, manual sidebar
   ordering, milestone notifications, reopening rounds (*retired 2026-08-26,
   building close-and-retirements*: a steer into Grilling opens a round now).

Adoption happens **after stage 4**, when Verkstead covers everything
roadrunner does. Until then roadrunner and the tobico-scripts wrappers stay
untouched and in daily use — and they are the toolchain that builds Verkstead
(this roadmap is executed with `/next-stage`). They retire once stage 3 lands.

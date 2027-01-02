# Agent backends beyond Claude Code

Amends [ADR-0001](0001-blocking-cli-for-agent-integration.md): the blocking
CLI is no longer every backend's channel.

Amended (2026-09-17): **the account is built rather than joined.** A session
is given a root of Verkstead's own seeded from the account by an allowlist, not
the account's directory whole; the cover over `~/.claude/skills` goes with it,
and the bypass that keeps a Claude run unattended is written into the root as
well as passed on the line. See the three *Amended* paragraphs below, and the
[built-roots roadmap](../roadmaps/built-roots/ROADMAP.md).

Amended (2026-09-18): **Codex, Grok Build and OpenCode are built by the same
rule, and every Profile has a memory switch.** Transcript discovery reads the
store where it really is on the host: the account's with memory on, the root's
with it off. See *As built for Codex, Grok Build and OpenCode*.

Amended by [ADR-0021](0021-declared-mcp-servers.md) (2026-09-29): **a session may
be given an MCP server after all — Verkstead's own, never the account's.** The
strip and the write-back below stand word for word: the account's `mcpServers`
are taken out of the copy and are never written or removed on the way back. What
is new is a server *declared* in `config.yaml` and attached to a Conversation,
which every session of that Conversation is launched with. So wherever this
decision says a session has no MCP servers, it means none of the **account's**
rather than none at all.

Amended (2026-11-01): **the Antigravity CLI is the fifth backend**, Google's
`agy`, typed `agy` and shown as *Antigravity CLI*. Decided in the grilling of
2026-11-01 (Sets 1558 to 1562) and built from `.tasks/` on `agy-harness`. The
rules below hold for it unchanged, and what it adds is said here rather than in
a section of its own, measured against agy 1.4.12 on this machine signed out:

- **Only the CLI.** Antigravity is four surfaces on one engine — a desktop
  app, an IDE, a Python SDK and the CLI — and only the CLI runs in a terminal a
  Capture can hold. The others are GUIs and are not backends.
- **The account is `~/.gemini`, found where it holds `antigravity-cli/`**, a
  bare `~/.gemini` being what Gemini CLI left behind. One home, as every
  backend after Claude keeps. Inside it `antigravity-cli/` holds the settings,
  the conversations, `brain/`, the summaries database and the logs, and
  `config/` is the global customisation root — `mcp_config.json`, `hooks.json`,
  `skills/`, `plugins/`. Both are built; with memory on, `conversations/`,
  `brain/` and `conversation_summaries.db` are joined as one, the record being
  what `--conversation <id>` resumes from and the database what finds it. On a
  Mac the database is the root's own instead: a join there is a symlink, and
  agy 1.4.12 refuses to open its database through one, deletes the link and
  makes its own — so the conversation is found in the root's, and the
  human's index gains a Verkstead session's row only when agy next resumes
  it, which it does from the record and `brain/` alone.
- **The login is a file in the account, because the keyring is unreachable.**
  agy keeps its token in the system keyring — Secret Service over D-Bus on
  Linux, Keychain on a Mac, Credential Manager on Windows — and falls to a file
  store where the keyring cannot be reached. A Linux sandbox has no session bus,
  so it cannot; a Mac session is given a seatbelt policy that refuses the
  Keychain's mach services, the first narrowing of that policy's `mach-lookup`,
  so it cannot either — *measured on macOS 15.8:* `com.apple.SecurityServer`
  and `com.apple.securityd.xpc`, refused, leave `security` unable to read or
  write an item and `curl`, `git` over https, name lookups and `id` as they
  were, and agy 1.4.12 signed in by the card on cat.local wrote its token to
  the account's file with no Keychain prompt; and the file both then write is the Profile's login,
  linked into every root and written back as any login is. **The refusal is
  every Mac session's, not agy's alone**, Claude's included: a session that
  reaches the Keychain reaches whatever the human keeps in it. So a Claude
  login kept only in a Mac's Keychain no longer reaches a session there, and
  reads as signed out in it; the fix is the card's login, which runs inside
  the same policy and so writes `.credentials.json` into the account, the file
  every other platform's Claude login already is. On Windows nothing
  refuses the keyring — a session runs as Verkstead's session account, whose
  Credential Manager it reaches like any other, which would make every agy
  Profile on a device share that one vault — so the file store is *asked for*
  there instead. *Measured on agy 1.4.12, Windows 11 build 26200, on winvm:*
  agy has no switch for its store, but it skips the keyring in a session it
  takes for remote, and a process with `SSH_CONNECTION` in its environment
  logs *Using file-based token storage because SSH session detected* and keeps
  its token in the same `antigravity-oauth-token` as on Linux. So every agy
  process on Windows — session, login and signed-out check — is given that
  variable, and the Linux design stands unchanged there: one login file per
  Profile, linked into the root and written back. Rejected: the session
  account's vault, one login per device. agy offers its sign-in address to a
  piped standard input on Windows, but it reads the code off its console
  (`CONIN$`) and never off the pipe, and the console a process started as the
  session account gets is a hidden one nobody can type into. So on Windows the
  login runs where a session does, on a pseudoconsole the launcher makes as the
  account: the code is typed into it, and the address is read off what it
  draws. **Verkstead runs the login** for this
  harness as ADR-0022 runs Claude's — agy's headless sign-in prints an address
  and reads a code from standard input, the same conversation over pipes — and
  ADR-0022's *Claude only* is amended to say so. Rejected: lending the human's
  own keyring entry to sessions, one login per machine rather than per Profile
  and a `/logout` inside a session signing the human out; and an API key alone,
  which forgoes the Gemini subscription the human signs in with.
- **The launch line** is `--model`, the Brief by `--prompt-interactive`,
  `--dangerously-skip-permissions`, `--conversation <id>` to continue, and an
  `--add-dir` per Companion Repo; and a session-only `--settings` JSON carrying
  `toolPermission: always-proceed`, `allowNonWorkspaceAccess` for the skills
  and the handoff outside the Worktree, the Worktree and its companions as
  `trustedWorkspaces`, `altScreenMode: never` and `runningLightSpeed: off`.
  Nothing of that is written into the account. The written `settings.json`
  carries only what names a provider — `modelProvider`, `customModelsConfig`,
  `gcp` — the way every other written configuration does. Effort and
  telemetry are left as the account has them; the mode stays agy's default,
  since `auto` turns its own terminal sandbox on and bwrap is already the
  boundary.
- **It draws inline**, so unlike the three before it the Capture is a record
  again; which reading its idle signature takes is measured and written as a
  constant like the others'. **Its ask channel is measured first**: agy's shell
  tool takes a timeout and has a background form, and whether it holds
  `verkstead ask` for hours without a paid turn decides blocking against
  store-and-nudge by the rule above, the Guide tailored to whichever it is.
  *Measured signed in:* `run_command` turns the ask into a background task
  after `WaitMsBeforeAsync`, the turn ends, and agy wakes the session with the
  output when it returns — a hold of over an hour with no model turn spent — so
  agy **blocks**, with a *Running the ask* of its own. The signature is the
  at-work label `esc to cancel`, codex's reading; and a signed-in account's
  first run, a colour picker and the terms, is marked over in every root.
- **Its own record is not text, so the Transcript reads a different file.**
  The record `--conversation` resumes is a database per conversation under
  `conversations/`, with no public schema. What agy also writes is a
  transcript per conversation, a line per step appended as the step finishes,
  and that is what is followed — ADR-0006 unchanged, the Claude follower's
  mechanism, and a fifth kind of line beside the four. *Measured signed in:* no
  transcript is written into the Worktree, hook or none; it is
  `brain/<id>/.system_generated/logs/transcript_full.jsonl` in agy's own
  directory, beside a compact `transcript.jsonl` that truncates large content
  and writes tool arguments as strings of themselves, so the full one is read.
  The session is found through the summaries database — the newest row naming
  this Worktree written since the launch, sub-agents left out — Codex's rule
  against a third store, and the id it answers goes on the record at once; the
  log is then the lookup that id names. Where the log is never written the
  session is Capture-only, said in the log. The resume is `--conversation <id>`
  after the Brief, which agy runs as the next turn of that conversation; the
  memory sync carries the conversation's database and its brain directory by
  that id, and not the summaries database, which is the human's index of every
  conversation — agy 1.4.12 resumed a conversation it had no row for and wrote
  the row itself. `.gemini/` is still written into the Worktree's
  `info/exclude` at launch, so neither the Diff nor a commit picks up what agy
  makes there. Antigravity's own artifacts under `brain/` — its task list,
  plan and walkthrough — are left for later.
- **Defaults and the rest.** Pro for grilling, Flash for implementation and
  review, the ids read off `agy models` — which, to an account on Google's
  starter quota, lists no Pro: Gemini 3.8 Flash at `high` grills and at
  `medium` builds until an account that lists one says otherwise. No usage-limit phrase until one is
  seen. The wizard gets a row and the vendor's installers: one file at
  `~/.local/bin/agy` on Linux and a Mac, `%LOCALAPPDATA%\agy\bin\agy.exe` on
  Windows, self-updating, no versions directory. Full parity on all three
  platforms, the Mac and Windows tasks placed on their devices.

Verkstead runs its sessions on one coding agent, and the `AgentType`
discriminator has sat in the Profile with one value in it since the store was
written — "so a second backend slots in beside `claude` rather than having to
be migrated in underneath it". This decision spends that slot three times:
**Codex** (OpenAI's `codex`), **Grok Build** (xAI's `grok`) and **OpenCode**
(`opencode`) become backends a Profile can name, each at full parity — not
merely launchable with the Capture as the record, but driven through every
state with a Transcript reader and a usage-limit phrase of their own.

The launch line turned out to be the shallow coupling. What actually bound
Verkstead to Claude Code was everything around it: the skills mounted over
`~/.claude/skills`, the blocking ask that assumes an agent can hold a shell
command for hours, quiet detection calibrated to an inline terminal drawing,
the Transcript found by the session id Verkstead names at spawn, and the one
usage-limit sentence. Each of those gets a rule here rather than a special
case per backend.

## The ask channel is a property of the backend

The Blocking Ask assumes holding a shell command open for hours costs
nothing. That is true of Claude Code (a background command the harness wakes)
and of OpenCode (a synchronous shell tool that accepts any timeout the model
passes, holding no model turn open) — and false of Codex and Grok Build,
whose shell tools yield after seconds and have the model *poll* the running
command, each poll a full paid model turn. An ask held that way burns tokens
for hours and has documented wedge bugs.

So each backend asks on the channel it can afford:

- **Blocking** — Claude Code and OpenCode. `verkstead ask` as today.
- **Store-and-nudge** — Codex and Grok Build. `verkstead ask` stores the Set
  and returns at once, as `--deferred` does, and the agent ends its turn. When
  the Response lands and the asking session still runs, Verkstead types one
  line into its terminal — the channel Rescue already uses — telling it to
  fetch the answers with **`verkstead answers`**, a new command that prints a
  stored Set's Response. A session that has gone by then is not a lost
  Response: the answers fold into the next session's prompt the way answered
  Deferred Asks already do.

Store-and-nudge is the Deferred Ask machinery — the same stored Set, the same
folding rule — with one thing added underneath it: **a store-and-nudge Set is
a state of its own**, and not a Deferred Ask wearing a nudge.

It has to be, because the two mean opposite things to everything that reads
them. A Deferred Ask is excluded from `store::unanswered_set_since`
(`d.set_id IS NULL`) precisely because it is a Set nobody is idling on, and
both halves of the run read that exclusion: the enders through
`runner::asking`, and Rescue through `runner::open`. A store-and-nudge Set
stored as a deferred one would therefore look like a session that went quiet
having asked nothing — ended by the quiet grace, and prodded twice and then
stopped by Rescue, before the human had answered and so before there was any
session left to nudge. The new state is **counted as open** by both, and the
session waits on its answers exactly as a blocking one does.

Which is also what keeps `--deferred` meaning what it means on these
backends: a Set nothing is idling on, and one the nudge leaves alone.

A session learns which channel is its own from the Guide: Verkstead sets the
agent type in the sandbox environment, and `verkstead guide` prints the
asking instructions for that backend. One Guide, tailored at print time —
not a fork of the skills per backend, and not a longer prompt.

Amended: **the two blocking backends share a channel and not a mechanism, so
the Guide's *Running the ask* is per backend rather than per channel.** Claude
Code makes the call a background one and is woken when it returns; opencode
runs it synchronously inside the model's turn. Which kinds of ask a backend
has stays the channel's, because that is the whole of what a channel decides.

And what an OpenCode session has to be told is **pass a large timeout**,
measured against opencode 1.18.25: the shell tool takes any positive timeout
in milliseconds and holds the command for it, but a call that passes none is
killed at its default — two minutes, which is what its own description tells
the model — and `verkstead ask` waits on a human with a phone. So Verkstead
does both: the Guide says to pass one, and the sandbox raises the default
underneath it with `OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS`, so a
session that ignored its Guide still holds. Measured on that release against a
stand-in provider: a `verkstead ask` held 170 s and came back with the Response
as its tool output seconds after the human answered; the same call with no
timeout and no variable was killed at exactly 120 000 ms; and with the variable
set and no timeout passed it held past the default and came back.

Amended (opencode 2): **the variable is gone, and the Guide's instruction is
now the whole of it.** opencode 2 honours no such name — with it set to a day
2.4.2 still killed a shell call at exactly 120 s, and 2.3.0's binary does not
carry the name at all; what is left of the spelling in there is the passthrough
list for Claude Code's own `BASH_DEFAULT_TIMEOUT_MS`. No configuration key
replaces it either: that release's schema has timeouts for MCP and for a
provider and none for the shell tool. A timeout the agent *passes* is still
honoured, which is the half the Guide asks for.

**The loss is taken rather than worked around.** What went is the second line
of defence — the one that held a blocking ask open under a session that ignored
its Guide. What stands is the instruction, and behind it the unanswered Set
itself, which counts the session as open whatever its terminal does. A session
that ignores its Guide now loses an ask two minutes in and carries on without
the answer; the alternative was launching through a wrapper of Verkstead's own,
which is a shell between the agent and every command it runs for one default's
sake.

**A held ask is a session at work, and not a quiet one.** opencode animates the
dial beside its status bar for as long as the shell tool holds the command —
writing every 20–40 ms — and on 2.x it has said `state=working` before the turn
started and says nothing else until the turn is over, so a session waiting on
the human reads *at work* by this backend's own word, and neither the enders nor
Rescue nor the byte-quiet long-stop is anywhere near it. The unanswered Set that
holds such a session open is therefore the second line of defence here rather
than the only one, which is the right way round: it is what stands the day the
report stops coming or the renderer settles, and it is what Verkstead's own
suite proves against a session that has said its turn is over and gone quiet.

## Quiet is read off the screen for a full-screen TUI

All three new backends draw full-screen TUIs, and none is confirmed
byte-silent when idle — spinners and frame-rate-matched renderers keep
writing to the terminal. The three-second byte-quiet rule that idling, Rescue
and session-ending stand on was calibrated to Claude Code's inline drawing
and does not carry.

For these backends, idle is judged by **parsing the drawn screen** — the
Screen Verkstead already holds for the live view — for that backend's
at-the-prompt state. The mark is one signature constant per backend, the same
bargain the usage-limit phrase already makes: the wording is the backend's
and will move, so it is kept in one place and costs one edit when it does.

The three-second byte-quiet mark does **not** count as idle on a TUI backend:
a TUI that falls silent for a moment mid-turn would read as idle and be
rescued out from under its own work. A **long** byte-quiet does, and has to.
A signature that has drifted reads as a session that never goes idle, and
nothing in the run catches that on its own: Rescue's precondition is quiet, so
`until_it_will_not_ask` never reaches the rescue below it; every ender —
`quiet_and_nothing_asked`, `committed_and_quiet`, `nothing_else_and_quiet` —
gates on the same clock; and no session carries a cap on its life. A drifted
signature would otherwise be a session running for ever, holding its Worktree,
with the backlog stopped and nothing in front of the human to say so.

So a TUI backend keeps byte-quiet as a **long-stop**, measured in minutes
rather than seconds — well past any gap a redrawing TUI leaves — and a session
that crosses it is idle whatever its screen says. A drifted signature then
lands in front of the human as the ordinary would-not-ask stop: one slow round
rather than never.

Claude Code stays on the three-second byte-quiet, which works and stays
measured on what it was calibrated for.

Amended: **a signature reads one of two ways, and which way is a fact about
the backend rather than a choice.** Both assumptions above were checked
against the real codex when its stage was built, and both came out the other
way round for it:

- **Its waiting frame is its working frame.** The screen codex leaves when its
  turn is over and the screen it draws mid-turn differ by one line — the
  `Working (12s • esc to interrupt)` status line, which is there while it
  works and gone when it is waiting. The composer, its `Ask Codex to do
  anything` placeholder and the bar under it stand in both, so there is no
  at-the-prompt state to parse. What the constant can be is the *at-work* line,
  and standing then says the opposite of what it says above.
- **It is byte-silent at its prompt.** Not one byte once the frame settles,
  where mid-turn it repaints every 33 ms without a gap.

So the constant per backend stands, and what it says about the session is the
backend's too: a prompt line *standing* says stopped, an at-work line *going*
says stopped. The second is half an answer rather than a whole one — the line
is equally missing from the frame of a session that has drawn nothing yet, and
from every frame of a session drawing a wording this build has never seen — so
the ordinary three-second quiet is asked for beside it. That is what keeps a
drifted at-work phrase from reaping a session mid-work: a TUI at work
repaints, and one that is repainting is never quiet. Where the phrase drifts
the other way and never goes, the long-stop below is still what catches it,
unchanged.

The three-second mark counting for one reading and not the other is not a
softening of the rule above. It is that rule's own reasoning applied to a
different screen: a moment's silence mid-turn says nothing about a session
whose at-work line is standing, and it is only ever consulted once that line
has gone.

Amended again: **Grok Build reads the same way round as codex**, measured
against grok 1.0.13 on a hundred-column terminal with a stand-in API behind it.

- **Its waiting frame is its working frame.** The composer, its `❯`, the
  `grok-4.6 · always-approve` label on its border and the `Shift+Tab:mode` and
  `Ctrl+x:shortcuts` hints beside it stand in both. What is there only while a
  turn runs is the live status line — `⠧ Responding… 5.7s … [stop]` — and the
  `Esc:cancel` hint on the row under the composer, which go and come together:
  across a turn sampled once a second, both were in every working frame and in
  none of the resting ones. The constant is the hint, the hints being the row
  grok draws at the foot of every frame where the status line is drawn only
  mid-turn.
- **It is byte-silent at its prompt**, and emphatically: not one byte in ninety
  seconds of sitting there. Mid-turn the widest gap between reads was 208 ms
  once it had drawn its first frame, so the three-second quiet asked for beside
  the hint is never met while it works.

So both backends that ship a signature so far read by an at-work line, and the
at-the-prompt reading stands unused for the backends that will draw a prompt of
their own.

Amended a third time: **OpenCode reads that way round as well**, measured
against opencode 1.18.25 on a hundred-column terminal with a stand-in provider
behind it.

- **Its waiting frame is its working frame.** The composer, the `Build auto ·
  <model>` label on its border and the `tab agents` and `ctrl+p commands` hints
  stand in both. What differs is the status bar at the foot of the frame: while
  a turn runs it is a progress dial and an `esc interrupt` label, and at rest it
  is the project's path instead. Across two turns of one session sampled once a
  second — a tool call and then a streamed reply, twice — the label was in every
  working frame and in none of the resting ones. The constant is the label
  rather than the dial in front of it, the dial's cells filling and emptying
  every frame where the label does not move.
- **It is byte-silent at its prompt**: not one byte in the 106 seconds it was
  left sitting there. Mid-turn the widest gap between reads was 86 ms once it
  had drawn its first frame, so the three-second quiet asked for beside the
  label is never met while it works. Before that first frame the widest gap was
  1.4 s, which is the startup the quiet is there to cover.

So every backend that draws a screen has now been measured and every one of them
reads by an at-work line. The at-the-prompt reading stands unused: what it is
there for is the backend that turns out to differ, and none has.

Amended a fourth time (opencode 2): **OpenCode is no longer read off its screen
at all, because it says what it is doing.** Measured against opencode **2.3.0**
on Linux, driven under a pseudo-terminal with a stand-in provider behind it.

opencode 2 writes an operating system command numbered 7501 whenever what it is
doing changes — the sequence a terminal that understands one draws a spinner on
its tab off. Across one session it wrote these, in this order:

```text
ESC ] 7501 ; ? ESC \
ESC ] 7501 ; state=idle:app=opencode ESC \
ESC ] 7501 ; state=working:app=opencode:title=R3JlZXRpbmc= ESC \
ESC ] 7501 ; state=working:id=ses_dddf2a62cffeBPZywTtkczzkHj:app=opencode:title=R3JlZXRpbmc= ESC \
ESC ] 7501 ; state=clear:id=ses_dddf2a62cffeBPZywTtkczzkHj ESC \
ESC ] 7501 ; state=idle:app=opencode ESC \
```

- **The payload is colon-separated `key=value` fields.** The keys 2.3.0's own
  emitter carries are `state`, `id`, `app`, `title`, `msg`, `progress` and
  `kind`; `title` and `msg` are base64, which is what keeps a colon out of a
  value. Two are read and the rest are decoration.
- **`state` is the judgement.** The states 2.3.0 wrote are `idle`, `working` and
  `clear`, and the ones it names in its own capability handshake are `idle`,
  `working`, `done`, `blocked` and `error`. `working` alone is a session with
  something going on, so the reading is that one word against all the others —
  which puts a sixth word opencode adds on the right side of the question
  without an edit.
- **`id` is the row in the store**, `ses_` and thirty characters, and it is the
  same string `session_v2.id` holds. It appears once there is a session to name:
  the first two reports of the session above carried none. So the id arrives on
  the terminal rather than being looked for, and the finder in the store reader
  stays behind it as the answer for a session that never reports one.
- **It is unconditional.** The `?` sequence is a query, and a terminal that
  handles it answers with the states it supports. Verkstead's pseudo-terminal
  answers nothing, and 2.3.0 reported throughout anyway. The query carries no
  `state`, so it reads as nothing to say.
- **It is byte-silent once the turn is over.** The reports above landed at
  1.70 s, 1.86 s and 3.99 s after launch, and the session then printed not one
  byte for the forty seconds it was left sitting there. So the three-second quiet
  asked for beside the report is met at rest and never met mid-turn.

The reading is therefore the at-work line's arithmetic with the agent's own word
where the frame was: `working` holds the session at work, anything else starts
the three-second quiet, and the long-stop stays behind all of it for the session
whose `working` never clears. **And a session that has reported nothing is read
by its silence**, which is Claude's own rule standing in: the sequence is
opencode's and will move, and a build that stopped writing it would otherwise be
a build every session of which was at work from its launch to the long-stop.

**What it costs is a scanner that buffers across reads.** A read off a
pseudo-terminal lands wherever the kernel put it, so a sequence falling across
the boundary is the ordinary case — the same thing the Capture already holds the
beginning of a character for. Nothing else in the server extracted an escape
before this: the Capture only *skips* them, and the screen model's vt crate
keeps the grid without exposing a payload.

**And the at-work label retires with it.** `esc interrupt` was read off
opencode 1.18.25 and is not what this build launches; what replaces it is the
word above, and nothing is left reading opencode's status bar.

**And opencode takes the alternate screen, with no flag to keep it inline.**
codex and grok each take `--no-alt-screen` because the Capture is the record of
what a session did and an alternate screen is a record thrown away as the
program leaves it. opencode's help offers no such flag, and `\e[?1049h` is
among the first bytes it writes. Two consequences, both measured rather than
reasoned about:

- **The Screen still reads.** The screen model already tracks which buffer is in
  front, so the idle judgement above and a human watching a live session both
  see the frames opencode is drawing.
- **The Capture replayed holds none of the session.** A clean exit writes
  `\e[?1049l`, and the grid a replay of the whole Capture then leaves is what
  was on the ordinary buffer: opencode's farewell banner, naming the session's
  id and the command to resume it, and nothing of the conversation. Every byte
  is still in the Capture — what is gone is the grid they drew. So for this
  backend the record a human reads back is the session store rather than the
  Capture, which is what the Timeline draws from anyway.

**The inline alternative is `--mini`**, the minimal interface opencode offers:
it writes no `\e[?1049h` at all, and it carries the same `esc interrupt` label
in a status bar of its own, so the signature reads under either. It is not
reached for here, because what it costs is the interface a human attaching to
the Screen gets and what it buys is a record this backend does not depend on.
It is what to reach for the day the Capture has to be that record.

Amended (opencode 2): **it is a subcommand now, `opencode mini`, and it costs
the approvals bypass.** 2.3.0's `mini` takes `--model`, `--prompt`, `--session`,
`--fork`, `--replay` and `--agent`, and no `--auto` — so a session launched
that way would stop at the first approval nobody is there to give. The
alternative is still there the day the Capture has to be the record, but it is
no longer free: it would want the bypass said some other way first.

## The skills move to a neutral path

The bundled skills mount at **`/verkstead/skills`** for every backend, Claude
Code's sessions included, and the prompts and the skills' cross-references
name that path. `~/.claude/skills` was Claude's own place; a neutral one is
nobody's, and it sits beside `/verkstead/bin`, which the sandbox already
makes. (Grok Build and OpenCode discover Claude-style skill directories
natively, and Codex reads whatever path the prompt names — the mount point
never needed to be Claude's, only *a* path the prompt could say.) The skills'
own Claude-specific wording — background-shell advice and the like — is
generalised per backend as part of the move.

**The hiding the old mount did is kept, deliberately.** Landing at
`~/.claude/skills` covered whatever the account had there, and that was the
point of the path as much as the mounting was: an account's own skills are
hidden rather than merged with, because a Profile is an account to run as
rather than a second opinion about how to work. A mount that has moved away
covers nothing, and a Claude session would find the human's own skills again
— including an older fork of the ones Verkstead ships, which is the case the
hiding was for. So an **empty directory is bound read-only over
`~/.claude/skills`** beside the new mount, and each new backend's own
discovery path is covered the same way as its stage lands — except where that
path is inside the account home itself, as Codex's and Grok Build's both are.
Covering `~/.codex/skills` or `~/.grok/skills` would hide the skills those
programs ship as well as the ones the account added, and the home is the whole
of what a Profile of either type names, so such a home is left as the account
keeps it.

Amended (2026-09-17): **the cover goes, because there is nothing under it.** A
session's `~/.claude` is now built rather than joined — see the next section's
amendment — and a built root holds no skills of the account's to hide. The
hiding this paragraph argued for is kept by omission instead: what is not in
the allowlist is not in the root.

## A Profile is one home directory, except Claude's pair

Each new backend keeps its whole account under one relocatable home — Codex
under `~/.codex`, Grok Build under `~/.grok`, OpenCode under its XDG config
and data directories. A new-type Profile therefore stores **one home
directory**, bound where that backend expects it (OpenCode's XDG paths
pointed into it) — the amendment below gives a session a root built out of it
instead; Claude keeps its existing directory-plus-config-file pair,
already stored and already working. The Profile form takes a per-type shape,
and offers a backend only once its stage has landed — a type that cannot
launch would be a lie in a picker.

Amended (2026-09-17): **what a Profile stores is unchanged; what a session is
given of it is built.** The first Windows install to run a real session showed
what joining the account whole costs: the human's plugins and hooks ran in
every session and failed on every tool call, a session wrote a path inside the
sandbox's ephemeral storage into the human's plugin registry, an in-session
login and an in-session prompt rewrote the human's real files, and every
repository's transcripts were readable — and this repository's own Linux
sessions were doing the same, unnoticed, through the read-write bind. So a
session runs in a **built root** under the Conversation's profile, seeded by an
allowlist that is the same rule for every harness: the **credentials**, linked
so a login from inside lands in the account; the **memory store** — Claude's
entries under `projects/` for the Repo and its Worktree and no other
repository's, Codex's and Grok's `sessions/`, OpenCode's data directory — shared
when the Profile's memory switch says so, on by default; a **configuration
file Verkstead writes**, carrying only what names a model provider; and an
**instructions file** from the settings page, in place of the human's own
global one. Nothing else of the account is there — and an MCP server a
Conversation attached is Verkstead's own rather than the account's, which is why
it is not an exception to that; see
[ADR-0021](0021-declared-mcp-servers.md). Claude's `.claude.json` is
copied rather than linked, pre-seeded with the Repo's trust, and written back
at session end as ADR-0014 decided, because a re-login from inside a run has
to reach the account. ADR-0014 built that write-back for Windows's hard links
alone; a copy follows nothing on any platform, so it now runs on Linux and a
Mac too.

**As built for Claude**, the allowlist and the write-back came out narrower than
the paragraph above in three places:

- **The written `settings.json` carries two keys of the account's:
  `apiKeyHelper` and `env`**, where the account's own file has them, beside
  `skipDangerousModePermissionPrompt`. Those two are how an API-key login
  reaches the model. Nothing else is carried — no `hooks`, `enabledPlugins`,
  `permissions` or `statusLine` — because an allowlist stays closed when Claude
  adds a key, and a denylist would not. An account with no `settings.json`, or
  one that does not parse, still gets the bypass key. The file is not written
  back.
- **The `.claude.json` copy has `mcpServers` taken out**, at the top level and
  under each `projects` entry. Those are the human's own MCP servers, the same
  leak as plugins. Which is not the same as a session having none: a server
  Verkstead was *told* about and a Conversation attached is written into the root
  by Verkstead, and this strip is what keeps it the only one there — see
  [ADR-0021](0021-declared-mcp-servers.md).
- **The write-back of `.claude.json` is a merge by key, not a copy of the
  whole file.** A copy never shares an identity with the account's file, so
  the identity check alone would write it back after every session. Sessions
  run in parallel, so the last to end would undo what another session, or the
  human's own `claude`, wrote in the meantime; and a whole-file write-back of a
  copy without `mcpServers` would delete the human's servers. So the copy as
  given is kept as a baseline. At session end, only the top-level keys and the
  single `projects` entries whose value changed from that baseline are written
  into the account's file as it is by then, and a key the session removed is
  removed. `mcpServers` is never written or removed, at either level. The trust
  seeded into the copy reaches the account only in an entry the session itself
  changed. A session that changed nothing leaves the account's file byte for
  byte as it was. This narrows ADR-0014's whole-file write-back, and the human
  approved it.

Rejected: launch flags — `--setting-sources`, `--settings` — which close the
inheritance and leave the write-through open; `--safe-mode`, which takes the
Repo's own `CLAUDE.md`, the skills and MCP with it; and building Claude's root
alone, which the human turned down for consistency.

**As built for Codex, Grok Build and OpenCode** (2026-09-18), each allowlist
was read off a real install. Six things are recorded beside the paragraph
above, the last of them settled in review:

- **The memory switch is on every Profile, Claude's included**: a `memory`
  column beside the account, added in place by a migration, on by default and
  on for every Profile that already existed. Off, nothing of the account's
  store is made or joined, and each of its directories is the root's own and
  empty — for Claude, an empty `projects/`. The login and the written
  configuration are the same either way.
- **Codex's store is `sessions/` and `memories/`, and none of its databases.**
  The human chose `memories/`, which holds `MEMORY.md` and
  `memory_summary.md`, beside the rollouts. `archived_sessions/` is not in it,
  and nor is any SQLite database at the top of `~/.codex` — `state_5.sqlite`,
  `memories_1.sqlite`, `thread_history_1.sqlite`, `logs_2.sqlite`,
  `goals_1.sqlite`, `queue_1.sqlite` in codex 0.154. A database linked a file at a
  time loses its write-ahead-log siblings and will not open, so each is the
  session's own and starts empty. A fresh state database beside a shared `sessions/` does no
  paid work: codex fills it from the rollouts as it starts, and the `memories`
  feature, which would summarise them with a model, is off unless `[features]`
  turns it on, which the written file never carries. `codex login` writes
  `auth.json` in place, so a link stays the account's file. The written
  `config.toml` carries `model_provider` and `model_providers`.
- **Grok Build's store is two directories, not the files the roadmap named.**
  Read off grok 1.0.13: `memory/` holds a global `MEMORY.md` and a directory per
  repository, each with a `MEMORY.md` and an `index.sqlite`; `sessions/` holds
  the session logs and a `session_search.sqlite`. Both databases run in
  write-ahead-log mode, so `index.sqlite` is never linked on its own: `sessions/`
  and `memory/` are joined whole, each database with its siblings. The human
  agreed. Grok has no one key that names a provider, so its written
  `config.toml` carries what its configuration reference gives to reaching a
  model and signing in to one: `model`, `model_providers`, `auth_provider`,
  `auth`, `grok_com_config`, and `endpoints.models_base_url` and
  `endpoints.models_list_url`. **And its login is a copy on Linux.** grok saves
  `auth.json` only by renaming a file over it, and a bind refuses the rename
  (`grok logout` inside fails with *Resource busy*), so on Linux the login is
  copied in, owner-only, and merged back by login scope at session end with the
  merge `.claude.json` uses. The human chose this. On a Mac and on Windows the
  rename replaces the link, and the ordinary write-back hands it back. Because a
  Linux session's HOME is the server's own, a root bound at `~/.grok` would hide
  `~/.grok/bin`, where xAI's installer puts `grok`, so read-only `PATH`
  directories under a root's name are bound again after it.
- **OpenCode's data directory is joined whole with memory on**, as decided: it
  holds `opencode.db`, and the login is rows inside it. With memory off it is
  the root's own and the database starts empty.
  The config directory is built either way and
  holds only an `opencode.json` carrying the account's providers, read from
  `opencode.json` and then `opencode.jsonc`, comments allowed, the later file's
  keys winning.

  Amended (opencode 2): **that is both spellings of the key, each carried under
  its own name.** `providers` is 2.x's and `provider` is 1.x's, and 2.3.0 reads
  either — the same entry under either name put its model in `opencode models`,
  and under a third name put nothing there, because what reads the older one is
  a normaliser inside opencode that converts a 1.x entry before merging the two.
  So neither key is moved to the other: the conversion is opencode's, on a shape
  Verkstead does not read.

  **Re-read off a real opencode 2.3.0**, a fresh account in a scratch HOME that
  had run one session, the 1.18.30 list this replaces having named files 2.x
  does not write. The store is in write-ahead-log mode — `pragma journal_mode`
  answers `wal` — but its `-wal` and `-shm` siblings stand beside it **only
  while a session runs**: watched through a turn, the three were there mid-turn
  and the one was there a moment after opencode exited, which folds the log back
  in and removes them. So a join still takes the directory rather than a file,
  and a sibling that is not there is an account at rest rather than a failure.

  **And what the siblings are worth was measured rather than assumed**, the 1.x
  wording having been that a database without them will not open. Eight captures
  taken through one real 2.3.0 session: the three files together read thirteen
  and then fourteen `session_message` rows, where the same capture's database
  alone read twelve throughout, with a log that grew to 342 KB. So the file
  carried alone opens perfectly well and comes up *older*, saying nothing about
  it — which is worse than a refusal, and is the reason the three go together as
  a rule rather than when the timing happens to matter.
  Beside the store 2.3.0 writes `log/opencode.log`, which records every run's
  whole command line and so the Brief under `--prompt`; `snapshot/<project
  id>/<sha1 of the session's directory>`, a git repository per directory whose
  `objects/info/alternates` borrows that directory's own `.git/objects`;
  `shell/`, keyed the same way; and `repos/`, which a local session leaves
  empty. **No `mcp-auth.json`** — the string is not in the 2.3.0 binary at all —
  and no `auth.json`: 2.3.0 reads one only in an `import_legacy_credentials`
  migration that takes a 1.x file into the `credential` table, and writes none.
  The config directory of that account was **empty**: opencode 2.3.0 puts
  nothing of its own there, so the allowlist's one `opencode.json` is the whole
  of what a mirror has to carry. And the **background service** registers under
  `$XDG_STATE_HOME/opencode/service.json` rather than in the config directory —
  with an `opencode-drive/instances/<id>.json` beside it — so a session whose
  fresh HOME resolves the XDG defaults inside it cannot find the human's
  registration even before `--standalone` stops it looking.

  Amended (opencode 2): **the login is not a file, so it is lent rather than
  linked.** The 1.x reading was that `auth.json` alone went into a root sharing
  no memory, hard-linked or bound, and that `opencode auth logout` rewrote it in
  place so the link stayed the account's file. Read off a real opencode 2.3.0:
  there is no `auth.json` anywhere in an account. The credentials are rows of a
  `credential` table — `id`, `integration_id`, `label`, `value`, `connector_id`,
  `method_id`, `active`, `time_created`, `time_updated` — inside `opencode.db`,
  and `value` is one of `{"type":"oauth",…}`, `{"type":"key",…}` or
  `{"type":"external",…}`, which is what the binary's own schema annotations say
  and what the store refuses anything else as.

  So the two things Verkstead did with that file are done two other ways.
  **Whether an account holds a login is one read-only `SELECT` against
  `credential`**, asked of the store at the file name Verkstead pins — a row is
  a login, an empty table or no store is none, and a store this build cannot
  open says nothing of the kind rather than refusing anything. **And moving one
  is `opencode auth export` and `opencode auth import`**, which 2.x grew for
  exactly this: `export` prints the credentials as JSON on standard output and
  `import` reads the same JSON back on standard input, so neither end has to
  know the schema and a release that moves a column moves both halves with it.
  The pair was chosen over writing rows directly because it is the supported
  door and it survives the schema drifting; the cost is two runs of the harness
  per session, each about a second on 2.3.0 and each bounded at thirty.

  Measured on 2.3.0, end to end: an account holding one `{"type":"key",…}`
  credential exported
  `[{"id":"cred_…","integrationID":"anthropic","label":"work","active":true,"value":{…}}]`,
  which `auth import` in an empty account answered with *Imported 1 credential*
  and a matching row. An empty account exports `[]`, which imports as *Imported
  0 credentials*; the same JSON imported twice says *Imported 0 credentials,
  skipped 1 already present*, so a lend is idempotent by credential id and the
  ending can hand back the whole set rather than work out what the session
  added. Bad input exits 1 with a complaint on standard error that names the
  path it failed at and never the value there.

  **`--standalone` on both halves, always.** opencode 2 talks to a background
  service of the human's unless it is told not to, and that service serves
  whichever account started it: an `auth list` run without the flag left an
  `opencode serve --service` behind bound to the first account asked, and every
  later ask against another account came back *Managed service port 49374 … is
  already in use*. A lend that reached that service would read one account's
  credentials and write them into another.

  **What `export` prints is secrets**, so it goes from one process's output
  straight into the other's input and is dropped: no log, no record, no
  refusal, and nothing of it written to a file of Verkstead's own. What the log
  carries is that a login was lent, or that it could not be, and the one-line
  complaint the harness made.

  **Where it runs, and when.** A root sharing its memory has the account's own
  store, credentials and all, so nothing is lent and nothing handed back. A root
  sharing none has a store of its own: the export runs against the account and
  the import against the root, immediately after the rendering has made that
  directory — any earlier and it would be emptied with it — and only where this
  launch built the root rather than shared one still running. As the session
  ends, the same pair runs the other way, which is what carries a login the
  human made *inside* a session to the session after it. A lend that fails
  starts the session anyway: OpenCode needs no login, and a session with none
  says so on its own screen, which beats a session refused for a login the human
  may not have made yet.

  **But a sign-out made inside such a session stays inside it.** The pair
  carries credentials one way only: `auth import` adds rows and deletes none,
  and an export that comes back `[]` is nothing to import rather than something
  that failed — so the ending stops there and the account keeps what it lent.
  Somebody who signs out inside a memory-off session to change provider finds
  the old login lent straight back to the session after it. The 1.x reading did
  propagate it, `auth logout` rewriting the hard-linked `auth.json` in place so
  that the sign-out was the account's own, and this is the one thing that
  reading bought which this one does not. Carrying it across would mean working
  out which credential ids the root no longer has and running a logout per id,
  which is exactly the schema knowledge the `export`/`import` pair was chosen to
  avoid. A session sharing its memory is unaffected: its store *is* the
  account's, so a sign-out in it is the account's at once. Taken rather than
  paid for, and written here so that it is read rather than rediscovered.

  **And an account mirror carries no OpenCode login at all.** A store is not a
  file an allowlist can carry — it is the memory channel's, whole and with its
  write-ahead-log siblings — and a login may not ride on memory, which is
  optional, capped and newest-whole. So an OpenCode mirror holds its
  `opencode.json` and nothing else, and the lend above is asked of that mirror
  exactly as it is asked of a local account: a session that logs in gives its
  login back to the mirror it ran from, where the next session under that
  Profile finds it, and the device the account is bound on is told nothing. The
  write-back across the link, and the sign-out note beside it, are the four
  file-keeping harnesses' and not this one's.

  **But the memory channel carries the store, and so the rows ride with it.**
  A Profile sharing its memory syncs `opencode.db` whole — narrowing further
  means writing rows of opencode's own schema — and a login is rows of that
  file, so credentials cross a link on the memory channel as a side effect of
  the memory crossing it. Which is within one Account: its own store moving
  between its own sessions and its own devices, under a Profile the human bound
  and a switch the human turned on, and not one account's credentials reaching
  another's. The grilling for the 2.x port ruled out version gates on transfer
  and on the mirror, so nothing blocks it. What it is *not* is the channel
  anything relies on — memory is optional, capped and newest-whole, and a
  session that shares none is exactly the session the `export`/`import` pair
  above exists for. Said here rather than left to be rediscovered: the sentence
  before this one, read alone, says no OpenCode login ever crosses a link.
- **Discovery reads where the store really is on the host, not the built root.**
  The roadmap said every transcript reader would look in the session's root.
  That holds only with memory off, where the root under `homes/<id>` is the one
  place the log is. With memory on, a Linux join is a bind inside the session's
  namespace, so the root on the host holds an empty directory and the log is in
  the account. So Claude's glob of `projects/`, Codex's rollout match, Grok's
  named session and OpenCode's database each look in the account's store when
  memory is on, and in the root on the host when it is off.
- **Nothing of a Conversation is emptied while something of it is running**,
  on every platform rather than on Linux alone. Stage 01 shared a Linux root
  something was running in, because emptying it would unmount what is joined
  into the running session. On a Mac and on Windows the `homes/<id>` directory
  *is* the HOME, holding every root of the Conversation, and a terminal
  opening there emptied it — which with memory off deletes the only copy of a
  running session's transcript and memory, and an OpenCode database it is
  writing. So the register that says what is running in which root says as well
  whether anything is running in the HOME, and a launch into one that is
  keeps it: nothing emptied, nothing rewritten, and any directory of its own
  root that is missing made so that what it joins has somewhere to land.

A login made inside where the account had none is handed to the account at
session end on all three platforms, for every harness. And the Windows grant
follows each allowlist rather than Claude's: an entry on each built directory,
one on each directory joined into it, and one on a linked login, and none on an
account directory as a whole — an OpenCode data directory joined whole being a
joined directory, granted as one. The check for files on another volume names
the login, which is the only thing a root joins by hard link.

## Unattended is the product's promise

Verkstead passes each backend's approval-bypass flags itself:
`--dangerously-bypass-approvals-and-sandbox` for Codex (its own sandbox
refuses to start inside bwrap, and bwrap is already the boundary — the flag
was `--yolo` when this was written and codex has since dropped that spelling),
`--always-approve --sandbox off` for Grok Build for the same reason, the
permission configuration for OpenCode — and Claude Code moves to the same
rule, carrying `--dangerously-skip-permissions`, rather than the Profile's
own settings being what keeps a run unattended. What stops a session doing
harm is the Sandbox, which is unchanged; a backend stopping to ask approval
mid-run stalls a run nobody is watching.

Amended (2026-09-17): **the flag alone is not enough on a fresh account.**
Claude Code asks once, interactively, before it honours
`--dangerously-skip-permissions`, and records the answer in the account's
`settings.json`; a fresh account has never answered, and a session on a
pseudoconsole with nobody at it parked there for good. Every Linux session
here had an account that answered once by hand, which is why it was never
seen. So the answer is written into the built root's `settings.json` by
Verkstead — `skipDangerousModePermissionPrompt` — beside the flag on the line,
the way Codex's Worktree trust is already said on its line. `--print` was
suggested and is not the fix: the Screen, the Hold, quiet detection and the
Rescue all stand on the terminal. **`bypassPermissionsModeAccepted` is not
seeded** into the `.claude.json` copy, though the roadmap first named it:
Claude Code 2.1.268 moves that key out of `.claude.json` and into
`settings.json` as it starts, and the settings key already answers the same
consent.

Amended: **OpenCode's bypass is `--auto` on the launch line**, rather than the
permission configuration this paragraph first named. So every one of the four
says its approvals in the same place — one flag apiece on the line Verkstead
builds — and nothing about approvals lives in the sandbox's environment, where
the two things this backend *is* told there are both about something else: the
name of its store and how long its shell tool holds a command. opencode has no
sandbox of its own to switch off, so the flag is the whole of it.

Amended again (opencode 2): **`--auto` survives, `--standalone` joins it, and
the model comes off the line altogether.** Read off opencode 2.3.0 and the
2.4.2 docs:

- **`--standalone`**, because opencode 2 talks to a background service by
  default — one process per machine, outside any sandbox, holding every
  session's state. A sandboxed session must be whole in itself, so every launch
  runs a private server instead. This is the safety half of the port and goes
  on every line, opening or resuming.
- **`--auto` is still the one approvals flag**, so the paragraph above stands
  for all five backends.
- **The model is no longer on the line.** 2.3.0's TUI rejects `-m` and
  `--model` outright — it prints its help and exits — and the `mini` subcommand
  that does take `--model` has no `--auto`, which is the bypass this whole
  launch stands on. So the Pairing's model is written into the `opencode.json`
  Verkstead already writes for the session, as its top-level `model` key:
  `opencode debug config` read one back as the provider and the model it splits
  into. A model the account cannot reach is *silently* dropped for the newest
  available rather than refused; that silence is accepted, because the banner
  opencode draws names what is really running and the human reads it on the
  Screen.
- **And the sandbox's environment now says one thing rather than two**: the
  name of the store. See the amendment under *Running the ask* for the one that
  went.

*Amended 2027-01-02.* **That silence is not accepted after all, and the
reaching it papered over is fixed as well.** The paragraph above took opencode's
own banner as enough, on the grounds that it names the model really running. It
is not enough: a session named `lmstudio/qwen4-35b-a3b` ran a free model of
opencode's own for a whole Conversation, and the first anybody knew of it was
the human asking why. Nothing on the Timeline, in the log or in a Notice said
a word, and the banner is only read by somebody already looking at the Screen
for another reason.

Two things go wrong at once, and each has its own fix.

- **A local model server is not where opencode looks, inside an Annex.**
  opencode carries the origin of each in its own binary —
  `http://127.0.0.1:1234` for LM Studio, `http://127.0.0.1:11434` for Ollama,
  and no environment variable moves either — so it looks on the box's own
  loopback. A model server the human runs is on its **Keeper**'s side of that,
  which is why a Profile listed on the Keeper names models no session in the box
  can reach: the list is taken where the form is drawn, and the session runs
  somewhere else. So the `opencode.json` a root is given now names an origin for
  each of them, pointed at the address the Annex's `kept_by` already records
  with the Keeper's peer port taken off — the Windows side of WSL's NAT on the
  default networking, the loopback under mirrored. An account that names one of
  those providers itself keeps its own origin, under either spelling of the
  carried key, so a server the human runs *in* the box is still reached where
  they have said so.
- **And a model that still cannot be reached is a session refused rather than a
  session swapped.** What opencode swaps in first is its own provider's models,
  which answer without a login and so are always there — so a session whose
  model is somebody else's is given `OPENCODE_DISABLE_FREE_MODELS=1` and does
  without them. Never a session running a model of opencode's own: the switch
  takes that provider away whole — with it set, `opencode models` for an account
  reaching nothing else printed nothing at all, `opencode/big-pickle` going with
  the `-free` ids — so such a session would have nothing left to run.

*Amended the same day, on review.* **The switch is not the refusal, and the
refusal is Verkstead's.** The paragraph above said opencode would refuse the
session itself once its own provider was gone. It does not: the switch takes one
pool of models out of what a swap lands on and does not stop the swap. Driven
against 2.3.0 with the `opencode.json` of the fix above in place:

- LM Studio answering and the named model absent — the session came up on
  `ajax-9b`, a sibling of the model it was named, and ran, with only the banner
  saying which model that was.
- Nothing answering at that origin — it came up on `lmstudio/openai/gpt-oss-20b`
  out of opencode's own catalogue and looped `ECONNREFUSED` until it exited
  non-zero.

`No model is available for session …` happens only where no origin is written
for the provider at all. Writing one makes the provider **explicit**, and
opencode keeps an explicit provider's catalogue models listed whether or not
anything answers — so the first half of this amendment is itself what put
something back in the pool the second half had just emptied.

So the refusal is taken off opencode and made Verkstead's own. Before a session
is launched, where its model names one of the two providers looked for on a
loopback, Verkstead asks that origin what it is serving — LM Studio's
`/api/v1/models` and Ollama's `/api/tags`, the endpoints opencode discovers them
by, read off the same binary — and refuses the launch where the model is not
among them or nothing answers, naming the model and the origin on the Timeline.
One HTTP call to a server on this machine or just across its Keeper's NAT, so a
press waits milliseconds for it.

The switch stays, narrowed to what it really is: one provider a swap cannot land
on, and the one the session in the report landed on. Its cost is recorded with
it — a session on somebody else's model cannot reach an opencode model from
`/models` either, for as long as it runs.

**And the rule about an account's own origin is narrowed twice**, the same
review having found it wrong in both directions:

- **Naming the provider is not saying where it is.** opencode prefers the
  configuration's origin only where `settings.baseURL` is really a string, so an
  account that names `lmstudio` to add a model of its own, or a header, has left
  the question open and was falling back to the loopback. What settles it is an
  origin in the entry — `options.baseURL`, `settings.baseURL`, or 1.x's `api`
  shorthand, which the normaliser folds into the first. Where none is there, the
  Keeper's origin goes *into* the account's entry rather than over it, under the
  spelling that entry already uses, so what the human said about the provider
  stays beside it.
- **An origin does not cross a link.** A session under a Profile bound on
  another device runs on a mirror of that account, and the account's providers
  cross the link inside it. An origin among them is the *sending* device's
  answer to where a model server is — its own loopback, as often as not — so
  carried whole it settled the receiving device's question on the sending
  device's behalf, which is this bug again between two machines. A mirror is
  composed with no origin for either local provider and carries none out of the
  account either: what crosses names the provider and not where it is, and the
  receiving device's own root answers that.

Which is the rule the rest of this ADR already holds to, arrived at late and
then arrived at twice: a backend that gives less is made to say so rather than
left to paper over it — see *Parity where the backend gives less*. The first
attempt papered over it with a switch, which is the failure that rule is about.

So OpenCode is the one backend whose model is a file rather than an argument,
and the one whose written configuration says anything about what to run.

The host provides the binaries, as it provides `claude` today: the installer
puts `codex`, `grok` and `opencode` on the system profile the sandbox
already reads, and a Profile whose binary is missing fails at session start,
named in the Capture.

Amended (opencode 2): **which release the binary is, is a reading of its own —
one the record keeps, and one that refuses a press.** The 1.x launch arm is
gone with the port: the model came off the line, the store's tables moved, the
login stopped being a file. A session started on a 1.x opencode would therefore
not fail at the launch but several minutes later, somewhere strange — so the
release is read in front of the press instead.

- **`opencode --version`, run on the host.** Read off the two real binaries:
  opencode **1.19.6**, the last of the 1.x line, prints `1.19.6`, and opencode
  **2.3.0** prints `opencode v2.3.0`, both on standard output with an exit of
  0. So the reading takes a version with an `opencode` word and a `v` in front
  of it where they are there, and reads nothing else at all: a program
  answering `--version` its own way is no answer rather than a release.
- **No `--standalone` on this one**, alone among the invocations Verkstead
  makes of opencode 2. `--version` starts no background service — measured on
  2.3.0 — and the flag is exactly what a probe of an unknown binary cannot
  assume.
- **In a home of Verkstead's own**, under the Data Directory: `--version`
  writes opencode's whole directory skeleton before it answers, and neither
  the human's home nor an account's is the place for it. The release is a fact
  about the install, so the answer is the same whichever account would have
  run on it, and it is kept per harness rather than per Profile.
- **Asked once per press and remembered in between**, which is the sign-out
  check's own arrangement: a process spawned is not something a Profile list
  being drawn can afford, and the next press asking again is what lets a human
  refused over a 1.x install update it and have the press after go through.
- **A 1.x install is a broken Profile**, refused by name through the surface
  every other broken Profile is refused through, pointing at setup. Not an
  error and not a silent fallback.
- **And setup is what it points at**, so the dependencies step asks the same
  question: its OpenCode row reads *there, and the wrong line* on a 1.x
  install, and the press replaces the install — the npm package having changed
  with the major. That row asks blocking and remembers nothing, somebody
  standing at that step waiting for an install to land, where the press's
  reading is remembered between presses. See ADR-0016's *Installing what is
  missing*.
- **And every session's record names the release that ran it**, beside the
  Profile, the model and the harness. That is what makes a behaviour measured
  off a transcript — an escape shape, a store schema — attributable to a
  release afterwards, and it is the whole of what version-awareness buys:
  there is no gate anywhere else, and transfer and mirror stay ungated
  deliberately.

A binary that answers with neither a 1.x nor a 2.x version, or does not answer,
stays what the existing readings make of it — missing, or broken — and this
adds no suspicion beyond the 1.x case.

## Parity where the backend gives less

- **Transcript discovery.** Grok Build takes a session id at launch as
  Claude does, so its log is named. Codex and OpenCode take none, so theirs
  is *found*: the log that appears in the account's session store for the
  session's worktree after launch, matched on working directory and start
  time. (Amended 2026-09-18: in the account's store where the Profile shares
  its memory, and in the built root on the host where it does not — see *As
  built for Codex, Grok Build and OpenCode*.) ADR-0006's rules are unchanged — lines stored verbatim, parsed at
  render time, the Capture the complete record wherever no log is found.

  **Amended: OpenCode's store is a database, not a file of lines**, read off
  opencode 1.18.25. The account keeps one SQLite database under its data
  directory — the file whose name Verkstead pins, so a beta install's is not
  a second guess — in write-ahead-log mode, with a row per session and a row
  per record within it, and every record's payload JSON text. The plan above
  expected JSON files appended to; they are gone.

  What survives is every rule and none of the mechanism. *Which* session is
  Codex's question asked in SQL rather than off a first line: the row whose
  recorded directory is this Conversation's Worktree and which was created at
  or after launch, newest first, and the session opencode started for itself
  rather than one it started under that. *Following* is the same bargain in
  the store's own terms — the cursor is the highest record sequence already
  taken, and each poll takes what has arrived past it. And *storing* is
  ADR-0006 unchanged: the payload reaches the Transcript byte for byte, with
  opencode's own kind and the sequence around it, parsed at render time.

  The database is opened read-only while opencode writes it, and a poll that
  cannot read is a poll that looks again — the store is not there for a
  session's first seconds, and the writer holds the lock from time to time
  after that. **A store this build cannot read leaves the session
  Capture-only**, said in the log rather than silently: the layout is
  opencode's own and moves between releases, and none of that may fail a
  session when the Capture is a complete record on its own.

  Amended again (opencode 2): **the tables moved, and the rule that a record is
  appended moved with them.** Read off a real opencode 2.3.0 on Linux, driven
  against a stand-in provider so that the store was written by opencode rather
  than described. What is there now is `session_v2`, a row per session, and
  `session_message`, a row per message with the conversation inside it. The
  `session` table is gone; `event` is still there and nothing writes to it. A
  `session_part` table is there too and stays empty — it is filled only under
  the `experimental.part_rows` flag, which is off in a release, and a Transcript
  may not hang off a flag.

  Three of the four rules survive untouched. *Which* session is the same two
  tests asked of `session_v2`: the row whose recorded directory is this
  Conversation's Worktree, created at or after launch, newest first, and not one
  opencode started under its own. *Storing* is ADR-0006 unchanged: the payload
  reaches the Transcript byte for byte, with opencode's own kind — the message's
  `type` column, as `event.type` was before it — and the sequence around it.
  And the read-only, poll-again, Capture-only failure modes are as they were,
  that last one now covering the 1.x store this reader has left behind as much
  as the 3.x one it has not met.

  **What changed is *following*, because 2 rewrites a row where 1.x appended
  one.** opencode writes an assistant message as the model starts a step and
  rewrites that one row as the words stream, as each tool is called and as each
  answers. So a poll that took the row as it found it would put half a sentence
  on the Transcript and, the poll after, the whole of it again — and nothing a
  renderer can do fixes that, a row read twice being indistinguishable from a
  row written twice. **So the cursor takes the row opencode has finished
  writing and no other**, said by `time.completed` being there, and the reading
  **stops** at the first row that has not: a turn typed at the prompt while the
  agent works is a finished row of a *higher* sequence, and a cursor that jumped
  to it would leave the reply behind for good.

  That is still parsed at render time and not here. Which rows a poll may take
  is asked of the store, in SQL, the way the finder's directory test is; what
  any of them *says* is nobody's business until the renderer has it.

  **And it is live at the step rather than the turn**, which is close enough to
  what 1.x drew: opencode stops the model at every tool call, so one Brief is a
  row per step rather than one row, and each step's words and calls land as its
  tools answer. A turn put to the session, written once, lands at once.

  Amended a third time (opencode 2.3.0): **the finder is no longer the first
  answer to *which* session, only the standing one.** opencode 2 reports the
  row's id on its own terminal, in the state sequence above, from the moment
  there is a row — so the id arrives before anything has been written into it,
  and it is the session's own word rather than a match on a directory and a
  moment. Where it comes, the reader is told which row to read and the two
  tests are never asked; where it never comes — a build that stopped reporting,
  an interface of one that never did — the finder answers exactly as it did
  before, which is why it stays.

  Amended a fourth time (opencode 2.4.2, read off a real one on Windows):
  **the conversation moved out of the message row, and the directory is not
  spelled this platform's way.** Two findings of the Windows pass, each of
  which the reader was wrong about and neither of which showed up on Linux.

  `session_part` does not stay empty. The flag that filled it on 2.3.0 is how
  2.4.2 writes a conversation down: every assistant row's `content` is `[]`,
  and what the model said is a row apiece beside it — a `reasoning`, a `text`,
  a `tool` carrying its input and its answer or its error, each the same shape
  it had inside the row. So a message is handed over **with its parts**, under
  a key of its own on the line, and the renderer draws the parts where a line
  carries any and the message's own content where it carries none. Both
  releases go on being read, and neither payload is parsed on the way through:
  it is two readings of a store rather than two renderings of a conversation,
  and ADR-0006 is untouched again. A Transcript may not hang off a flag, which
  is why 2.3.0's empty table was left alone; a release that writes a
  conversation there is not a flag.

  And the directory column is written with forward slashes on every platform.
  A session started in `C:\…\proj` records `C:/…/proj`, and so do the
  `project` and `worktree` rows it is listed against — so the finder, holding
  a Windows path against that column, matched nothing at all on the platform,
  silently and for every session. It now asks for **either spelling**, this
  platform's and opencode's, rather than being taught the one shape it was
  read off; and the one write an arrival makes puts the Worktree there the way
  opencode would have. That write was never what made a resume work — the same
  2.4.2 resumed a session whose row had been rewritten with backslashes and
  came up exactly where it said — so this is the row reading as opencode's own
  beside the rows it is listed against, rather than a fix to the resume.

  Confirmed a fifth time on a Mac (opencode 2.4.1 off the Homebrew bottle and
  2.4.2 off npm): the parts are where the conversation is there too, and the
  XDG layout under the home is where the store is on all three platforms, so
  neither reading above is a Windows peculiarity. What *is* the Mac's own is
  opencode's scratch directory, which lands outside the home there and is
  shared by every session on the box — recorded where the platforms' answers
  are compared, at `sandbox::temporary_inside`, because what decides it is the
  environment a session is given rather than anything this backend does.
- **Usage limits.** The phrases ship as known — Codex's is confirmed, and so
  is the wording Grok Build gives a free account — and the rest are filled in
  when first observed; until then such a stop lands as an ordinary stall,
  caught by the ordinary rules. OpenCode retries provider limits internally
  before surfacing anything, so its phrase may stay empty for a long time, and
  that is fine. **A backend with no phrase is skipped rather than matched
  against nothing**: the matcher compares the opening of a line against the
  phrase, so an empty one matches every line there is.
  **And a carried-on claude session is watched with the latch already raised**
  (*refined 2026-12-04, after a carried-on run was stopped at once by the
  banner its resume drew*). The phrase is read in all
  three records a session leaves for every backend, as it always was — but
  claude writes its banner into its own log as a line of the conversation and
  draws every message of one it resumes, that one among them, so the banner the
  run stopped on lands back on the terminal and the frame of a session whose
  window has come back, and the run stopped again on the first flush. The
  sign-out's answer — reading the phrase in the log alone, which is what
  [ADR-0022](0022-verkstead-runs-the-login.md) settled for claude's `/login`
  line — is no answer here: claude writes this one as a record of its own kind
  rather than as the failed turn's answer, and a record of that kind is read as
  the backend's own bookkeeping, so the Transcript never carries it and reading
  the phrase there alone would be reading it nowhere. So what the carry-on gets
  is the latch the repaints are already held off by, raised from the start: the
  redraw is the wait that has already been stopped on, the first look that finds
  no banner in any record with the session still printing lets it go, and a
  window really run out of after that is a new wait with a stop of its own. One
  line per backend says which of them draws what it resumes, and only claude's
  has been watched doing it.
- **No account switching**, unchanged: an exhausted Profile is a wait on any
  backend, never a reason to spend a different one.

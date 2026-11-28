# Onboarding

Builds on [ADR-0015](0015-open-boundary-and-workbench-key.md): the wizard is
designed for a Verkstead with no Watched Path and a workbench key.

A fresh Verkstead is unusable until four things are true, and today nothing
says which of them is false. The server never checks for `bwrap`, `git` or an
agent binary — a missing one is a session that silently fails to start,
logged and nothing more. Nothing reads `~/.claude` to offer a Profile, nothing
reads `~/.gitconfig` to offer an author, and the compose page draws an empty
Repo dropdown with no word about why. The adoption docs carry the whole of the
setup as prose. This decision replaces that prose with an **onboarding mode**
the server enters at startup, and gives the compose page a zero state and a
way to make a repository.

## Onboarding mode

**Evaluated once at startup.** The server computes whether the objective is
met — a sandbox, `git` and at least one harness present; at least one Agent
Profile; a git author — and enters onboarding mode where it is not. The mode
stays on until the wizard finishes and never re-enters until the next start:
deleting the last Profile mid-run is the settings page's empty state to say,
not a return to the wizard. There is no skip. The GitHub token is the one
thing the wizard asks for that does not gate it, because GitHub may not be in
use at all; git is not optional, so the author is.

**One page, one endpoint.** The wizard is `/setup`, the current step kept on
the device; every other URL redirects there while the mode is on. `GET
/api/ui/onboarding` is its model: the mode, the platform and distro, each
dependency's presence, and which steps stand met. It probes on every read —
the probes are cheap — and the wizard re-reads it every ten seconds while a
step is unmet and on window focus, which the app already does. Nothing runs
when nobody is looking. Nothing is folded into the settings view: the verdict
is a different question from what is configured.

**Present means a session would find it.** A session resolves `claude`, `git`
and the rest on the PATH inside the Sandbox, and every probe resolves on that
same list, read once at startup and held where the sandbox and the probes
both read it. **That list is the server's own `PATH`, in the order it was
written** (amended 2026-09-08 — it was a fixed list of system directories
until then): Verkstead's own `bin` first, then the entries of the `PATH` the
server was started with, then the machine's fixed list as a floor,
`/usr/local/bin` among it because that is where `npm install -g` on the Debian
family puts a binary. First occurrence wins, empty and relative entries are
dropped, and an entry neither under the server's home nor under the
platform's floor is dropped too, since a session could not reach it — which is
what removes the `/mnt/c/...` entries WSL appends. Every entry that remains
under the server's home is bound read-only into the sandbox, the rule the
Windows boundary already applied. For every name the wizard has a row for,
kept in one constant, a symlink is followed and the directory it lands in is
bound read-only where that is under the home, so Claude's native install —
`~/.local/bin/claude` linking into `~/.local/share/claude/versions/` — is
found and launched; a target elsewhere, or a dangling link, is not found. Every
Claude session runs with `DISABLE_AUTOUPDATER=1`, so no session writes into
the human's install. Nothing is added the `PATH` did not name — on Linux: a
Mac's floor carries the home's `.local/bin`, for the reason *Macs* below
gives, and the NixOS module's service user has no `~/.local/bin` of the
human's, which stays a follow-up. The row says where the name
resolved and what it links to, and a name seen on the server's `PATH`
somewhere a session cannot reach reads absent with a note saying so. The Linux
sandbox row is a trivial `bwrap` run rather than a PATH lookup, because
unprivileged user namespaces can be off and the AppImage cannot carry
`bwrap`; a failure's stderr is shown under the row. On macOS `sandbox-exec`
is on every Mac and the row is simply ticked; on Windows it reads *not
applicable* with the existing unsandboxed note and passes. `gh` is an
optional row: shown present or absent with its instruction, never gating.

**Instructions per OS.** The distro is read from `/etc/os-release`, `ID` then
`ID_LIKE`; the detected tab opens and the others stay reachable in case it is
wrong. macOS, Windows, NixOS, Ubuntu, Fedora, Debian and Arch — each with its
derivatives — get exact commands for `bwrap` and `git`; a harness gets the
exact command where the OS has a package for it (nixpkgs, Homebrew, npm) and
a link to the vendor's install page where not, each saying where the binary
must land. Claude's row leads with the native installer on every Linux tab and
on Windows, saying `~/.local/bin` must be on the `PATH` of the shell Verkstead
is started from and the server then restarted, the `PATH` being read once;
on a Mac it leads with the same installer and needs no such note, `~/.local/bin`
being on the Mac floor — see *Macs* below, which is also where the two Mac
tabs come from.
Every tab draws the real list a session looks on, sent on the wire, rather
than prose about it. Any other Linux gets the generic list of what is needed.
The step waits for **Continue** — it never advances under somebody's hands.

**Accounts are detected in the server's HOME**: `~/.claude` with
`~/.claude.json`, `~/.codex`, `~/.grok`, and opencode's XDG pair; on Windows
under `%USERPROFILE%`. Each is offered ticked where its harness is present,
listed unticked and greyed where not. A ticked account becomes a Profile with
a **null name** and every model this build knows for that harness, both
editable later on the settings page. A name is for telling two accounts of
one harness apart, which is rare, so at most one Profile per harness may be
unnamed, and an unnamed one shows no name wherever the harness mark and the
model already say enough — reading *Default* only where a name must be shown.
Nothing found says what to run to make one (`claude` once, then log in),
keeps probing on the same cadence, and offers the manual form under it.

**The step's Continue needs a Profile**, ticked or made in the manual form —
one of the three the objective is, and the only one a step could otherwise
walk past. Unticking everything and pressing Continue would clear the mode
with nothing saved and land on exactly the empty state a skip was rejected
for, until the next start put the human through the wizard again. The
dependency step has its rows and the git step has its required fields; this
is the same rule said for the step that had none.

**The git step asks for what git needs**: author name and email, required,
and the token, optional. The settings module's rule is *told, not found*, and
a prefill the human confirms is still telling: name and email come from the
server's own `git config --global`, the token from `GH_TOKEN` or
`GITHUB_TOKEN` in the server's environment and then from the host `gh`'s own
login, each labelled with where it was found and none saved until Continue.
The GitHub login is shown from verifying the token, never typed. Saving goes
through the settings save the page already has, verification included.

## Installing what is missing

*Amended 2026-09-11.* The dependency step drew every missing dependency's
install command and waited for it to be pasted into a terminal on the server
machine. Now **an absent row carries a checkbox** where its tick would be, the
gating rows ticked by default and the rest not, and **Next installs what is
ticked** — pressable once the present rows plus the ticked ones would meet the
objective. Nothing says in advance which rows cannot be installed here.

**The privilege comes through the `Elevate` seam the Remote access pane
already uses**: the desktop app with a screen hands the server the platform's
own password dialog, and a server started any other way is handed none. So the
dialog appears on the machine running Verkstead, and a server with no way to
ask — the NixOS service, a headless `verkstead serve`, the app over SSH —
sends every ticked row to the hint screen without asking. **One dialog per
Next**: the distribution's package manager run directly, naming every ticked
package, with `nodejs` and `npm` added where an npm harness is ticked and the
`npm install -g` joined onto the same line. `apt` has its list brought up to
date in front of that install and joined to it with `;` — a stale list is an
install that fails fetching a version the pool has dropped, and there is no
second dialog to retry on, while a refresh that could not reach one source is
no reason to refuse the packages the archive still carries. `dnf` refreshes
itself and `pacman`'s refresh is Arch's own `-Syu`, which is more than a press
of Next asked for. The vendor installers run after it
**as the user**, never elevated: Anthropic's for Claude Code, xAI's for Grok
Build, and Homebrew's where an Apple-silicon Mac has no `brew`, after one
elevated step makes its prefix — what a Mac installs is *Macs* below. Every
Windows install goes through the runas arm. A run is a
sequence of units, one command each; cancel finishes the unit under way and
skips the rest.

*Amended (opencode 2).* **The OpenCode row is where setup became an upgrade
path**, and it is the only row that is.

The port to opencode 2 dropped the 1.x backend rather than keeping it beside
the new one, which leaves every 1.x install on every machine something setup
has to lift — a Profile whose `opencode` reports 1.x is refused at Start by
name, pointing here (ADR-0011's *which release the binary is*). Four things
follow, each read off the real packages and the real npm:

- **The row's "is it there" became "is it there and 2.x".** The dependencies
  step runs `opencode --version` on what its `PATH` walk found, which is the
  same reading the press makes, and a 1.x answer is the row saying what it
  found and offering the install that replaces it. A harness that would not
  answer, or answered with no version in it, is left exactly as the walk found
  it: this adds the one suspicion it can name and no others.
- **The npm package changed, so the old one is removed first.**
  `@opencode/cli` is opencode 2 and `opencode-ai` is opencode 1 — whose
  `latest` is still `1.19.6` — and both ship a program called `opencode`.
  Measured against npm 11.19 and `@opencode/cli` 2.4.2: an install onto a
  prefix whose `bin/opencode` is the other package's exits non-zero with
  `EEXIST … Remove the existing file and try again` and lands nothing at all,
  so an upgrade that left the old package where it was would be a press that
  changed nothing. `npm uninstall -g opencode-ai` on a machine that never had
  it answers `up to date` and exits 0, which is what lets the removal stand in
  front of every install of this row rather than behind a question about what
  is installed. One removal line and one install line, inside the one dialog a
  press is.
- **The Intel Mac's vendor script is retired for npm.** `@opencode/cli` names
  twelve native packages as optional dependencies, `-darwin-x64` among them, so
  that machine has a package where it had none; the script it ran installs the
  1.x line and refuses 2.x outright. The unit runs as the user like everything
  else on that arm, and where that Mac has no `npm` — node being the human's
  own there, Homebrew having dropped the machine — the row goes to the hint
  screen saying so. What a `-g` install lands in is nowhere worth writing down,
  as on a Linux: `/usr/local/bin` is on the Mac floor already.
- **And Apple silicon stays Homebrew's.** Its stable formula is already 2.x and
  `brew install` upgrades a formula that is installed and outdated unless
  `HOMEBREW_NO_INSTALL_UPGRADE` says otherwise, so that arm is an upgrade path
  without naming a second command. The Annex is untouched: its nix expression
  already lands a 2.x opencode.

**A directory Verkstead installs into is `session_path`**, a list in
`config.yaml` composed ahead of the server's own `PATH` entries under the same
rules, read at startup and grown mid-run when an install lands. This is the
one amendment to *nothing is added the `PATH` did not name*: an install the
human ticked is a directory they were told about, which is the settings
module's *told, not found* rather than the guess that rule refused.

**The Windows sandbox row is the session account.** It read *not applicable*
and passed; it is now probed, present when the local account this Data
Directory's sessions run as exists, and it gates the step, since no session
starts without it. A ticked row runs `verkstead session-account create`
elevated, and the pipe is re-opened granting the new account, so nothing
restarts. The by-hand line on the hint screen names this server's Data
Directory, which is why the reading carries it: an account is named after the
directory whose sessions run as it, and a bare line resolves the platform's
default instead — a different account, on a row that gates the step, and on the
one screen a server with a Data Directory of its own is most likely to reach.

**Three screens.** The checkboxes; then an install screen with a progress bar
of one unit per ticked row and a status line naming the phase and the machine
the dialog is on, which moves on by itself when the run ends — to the next step
when every ticked row is present, to the hint screen otherwise; and the hint
screen, drawing only the ticked rows still absent with the failure under each,
the OS tabs, the PATH list and the restart note, its Next held with a counter
beside it until every ticked row is detected, and Back to the checkboxes. The
page polls every two seconds while a run is going. The install endpoint answers
only while onboarding mode is on, and every button in the wizard read Next —
until *The rail* below, which also changed how the hint screen is reached.

## Macs

*Amended 2026-09-22.* Two things the Mac story above assumed stopped being
true. A Mac app started from the Dock has launchd's `PATH` and never sees
`~/.local/bin`, which is why the Mac tab led with Homebrew's `claude-code`
cask and the planner installed it — and Homebrew has dropped Intel Macs: its
installer refuses them outright and its formulae there get no bottles, so a
`brew install gh` on one compiles from source, and the elevated step that made
its prefix fails before that on `chmod /usr/local`, a directory every Catalina
or later Mac already has and none will let be changed.

**The Mac floor carries the home's `.local/bin`**, at its head, composed
against the server's home rather than written as a string, and granted and
link-followed the way any `PATH` entry under the home already is. This is the
Mac half of *nothing is added the `PATH` did not name* reversed: on Linux the
rule stands because the human's own `PATH` is the authority, and from the Dock
there is no such `PATH` to consult — launchd's four directories are nobody's
choice. Linux keeps the rule.

*Amended 2026-10-19.* **And the home's `.cargo/bin` beside it**, behind
`.local/bin` and for its reason: rustup's installer puts that directory on a
`PATH` through a shell profile, which the Dock never reads, so a Mac whose Rust
was rustup's had no `cargo` in a session started from the Dock — and with no
`rustup` on the `PATH`, no rustup home granted either.

**And a Mac's local installs lead its system directories whichever way the
app was started.** Composed as it was, a session from the Dock had launchd's
`/usr/bin` ahead of the floor's `/opt/homebrew/bin`, so Apple's older tools
shadowed Homebrew's — the other way round from the same app started in a
terminal. On a Mac the floor's install half — `~/.local/bin`, the two Homebrew
prefixes and `/usr/local/bin` — is composed ahead of whichever of the server's
own entries the system half already names, and behind every other one; the
system half goes under the lot, first occurrence still winning. **It is the
system half of that `PATH` the installs lead and only that**: what a profile
put in front of `/usr/bin` it meant to be found first — a version manager's
shims, a `~/bin`, a toolchain of somebody's own — and a floor that led those
would hand a session Homebrew's `node` over the one the human selected. From
the Dock there is no such ordering to keep: launchd's four directories are the
whole of that `PATH` and every one of them is the system half, so there the
installs lead all of it. A terminal reads as it always did, and the Dock now
reads the same as the terminal.

**Claude is Anthropic's installer on every Mac.** The cask existed for the
Dock's `PATH` alone; with `~/.local/bin` on the floor the installer that stays
current works from either launch, and it is the one every other tab leads
with. The cask is gone from the planner and the tab.

**An Intel Mac is not Homebrew's.** `Machine` reads the architecture once —
`hw.optional.arm64`, which answers for the Mac rather than for the slice the
server happens to run as, so a server under Rosetta still reads as Apple
silicon — and the wizard has two Mac tabs, `MacOs` and `MacOsIntel`, detected
the way the Linux tabs are, drawn beside each other and both reachable. Beside
each other because the strip scrolls on a phone and the human reading it is the
one the detection went wrong about, so the other Mac is the tab next door
rather than the one past every Linux. The Intel tab has no Homebrew line above
it and says in one sentence why it differs. Its planner runs no
`brew` and raises nothing: Claude and Grok run their vendors' own
installers as the user, each landing under the home and written to
`session_path`, and OpenCode is an `npm install -g` as the user — see the
opencode 2 amendment above, which is also why it is no longer the third of
those scripts; `gh` is GitHub's release zip, the version taken from the
`releases/latest` redirect at install time, unpacked into `~/.local/bin` as the
user; `git` and Codex go to the hint screen — `xcode-select --install` opens
Apple's own dialog, and Codex has neither a script nor a package a Mac without
Homebrew can use, so its row links to its releases and says where the binary
lands. Apple silicon keeps Homebrew for everything but Claude, and its prefix
step names `/opt/homebrew` outright rather than asking `uname -m` for it: that
arm is reached for no other Mac, and `uname` answers for the slice the process
is — a shell a translated process starts is translated too, so under Rosetta it
named Intel's `/usr/local` and raised the `chmod` that fails.

**git on a Mac counts only with the command line tools.** Every Mac has
`/usr/bin/git`, and without the tools it is a stub that opens Apple's install
dialog — so the probe ticked git on a Mac where a session's `git` would fail.
The Mac git row is present where the resolved `git` is not Apple's stub, or
`xcode-select -p` says the tools are installed; a failure's words go under the
row, and the probe never runs the stub itself. **Nor does the git step**: its
prefill reads `user.name` and `user.email` out of the resolved `git`, and on the
stub that is the same dialog, so where the resolved `git` is Apple's and the
tools are missing it offers nothing and the human types the two fields. Both Mac
tabs' git rows lead with `xcode-select --install`, Apple silicon keeping
`brew install git` as the alternative.

## The rail

*Amended 2026-10-25.* The wizard was redrawn to the *B · Rail* design, whose
boards and notes are under `docs/design/setup-wizard/`. The objective, the
met-only reopening and the absence of a skip past the objective all stand;
what changed is how the page says them.

**The page is a rail beside a paper.** From the app's 60rem breakpoint the three
steps stand in a rail down the left, each a press only once it is met and not
open — an unmet step is text, because pressing it would be the skip this
decision refused — with a met step's summary under it and, at the rail's foot,
a line naming the machine being read and how often. Below 60rem the rail folds
into a header of the brand, a strip of the three steps and a **Steps** press
that opens the same list in a sheet. **The onboarding reading carries the
machine's name** for that line, the hostname the install run's status line
already says: a phone walking the wizard is not standing at the box, and the
name is how it knows which box it is reading.

**Every button names what it does.** Where every press read Next, the
dependency step's reads *Install N* for the N rows ticked, the accounts step's
*Keep N profiles* for the N accounts ticked, and the author step's *Finish
setup*; each reads Next only where there is nothing to install or keep and the
step is already met. A press that is held says why in a short line beside it,
in place of the note that stood under it.

**The hint screen is reached from the checkboxes.** It was reached only after
a run, over the ticked rows that run left absent. *Install by hand instead* on
the checkbox screen now opens it over every missing row, for somebody who
would rather type the commands, and a run still ends on it where a ticked row
failed. Either way **its Next is released on the step's objective** — a
sandbox, `git` and one harness present — rather than on every row it lists,
so an optional row nobody wanted never holds it. After a run, while a row the
run failed is still missing, it reads **Skip**: the objective is met and the
press leaves that row behind, which is not the skip the objective refused. The
OS tabs became one select, opening on the detected distro as the tab did, and
a failure's words sit behind a *Failed* pill on its row rather than open under
it.

**The token stops the wizard only for a refusal or a missing scope.** A token
GitHub verified used to hold the last step for one more press, so the login
could be read before going on. *Finish setup* now saves and finishes in one
press where GitHub's answer is clean, and stays on the step only where GitHub
refused the token or it lacks a scope Verkstead uses, saying which in a
callout; pressing it again goes on without putting that right, the token being
outside the objective.

## The zero state

The wizard ends on the compose page, and the compose page has a **zero
state** that is a fact about the list rather than about onboarding: whenever
the sidebar's list *as filtered* is empty — no unarchived Conversation, and
archived ones either absent or hidden — the sidebar is not drawn, `/`
redirects to `/compose`, the wordmark and the gear take the pane title's
place, and the archived switch is pinned to the page's bottom-left, hidden
when nothing is archived. Switching it on with archived Conversations present
brings the sidebar back with them in it, because a switch pinned to a page
has to show something when pressed. The settings page keeps its sidebar.

## Repositories that do not exist yet

A fresh install has no Repo to compose against, so the Repo dropdown grows two
rows at its foot, behind a rule: **Create repo** and **Open repo**, each a
modal, serving the compose page and a draft's composer alike — one control,
so a draft moved onto a repo made there is the same move as picking a
registered one.

Create takes a parent directory and a name. The parent is browsed from the
server's `HOME`, which is where ADR-0015 starts an unbounded browse and the
only answer a first run has, there being no last parent to remember yet. It
makes the directory, runs `git init` on `main`, and commits a `README.md`
holding the name as the configured author — an empty repository has a default
branch but no commit, and a Conversation cannot take a base from one. When a
token is saved it offers **Create on GitHub too**, ticked and private,
through `gh repo create` after the initial commit; without a token it says a
remote is needed before the work is finished, since the pipeline ends in a
push and a pull request. Open is the registration form's path field in a
modal, browsing anywhere with repositories marked, refusing as the settings
page does. Either way the Repo is registered and becomes the draft's.

## Considered Options

- **A live onboarding predicate**, re-entering the wizard whenever the
  objective stops being met. Rejected: deleting a Profile mid-run would drop
  the human into a first-run page over work they have.
- **A skip.** Rejected: nothing runs short of the objective, and the empty
  states it would fall through to are the ones the wizard exists to replace.
- **Gating on the token and the author too**, or on neither. Rejected for
  the shape above: git is a dependency and its author is what git asks for;
  GitHub is a choice.
- **Probing on the server's PATH and binding what was found into every
  sandbox.** Rejected at first: a `node`-based install needs `node` bound in
  too, and a directory of the human's read-only in every session is a hole.
  Reversed on 2026-09-08, when a distribution's own `claude` on Ubuntu under
  WSL proved too old to connect and the native installer's `~/.local/bin` was
  the only current one: the hole is bounded to the per-user directories the
  `PATH` names and the link targets under the home, `node` under nvm sits in
  one of those directories already, and a harness the human cannot run is the
  larger failure. What stays rejected is binding anything outside the home on
  the `PATH`'s account — such an entry is dropped instead.
- **Adding `~/.local/bin` whether or not the `PATH` names it**, and **reading
  the login shell's `PATH` by running the shell.** Rejected: the first hands a
  session a directory the human never put on their `PATH`, and the second
  spawns a shell whose rc files can hang or print. The server's own `PATH` is
  the one the human started it with. The first was reversed for Macs alone on
  2026-09-22 — see *Macs* — because from the Dock there is no `PATH` the human
  put anything on; the second stays rejected on both.
- **Leaving launchd's order as it was**, the git probe covering the one case
  that failed outright. Rejected on 2026-09-22: a session that finds a
  different tool depending on how the app was started is the thing *present
  means a session would find it* exists to rule out.
- **Homebrew on an Intel Mac**, kept where one is already installed. Rejected
  on 2026-09-22: the installer refuses Intel and the formulae get no bottles,
  so the one route that works on every Intel Mac is the vendors' own.
- **One macOS tab with both Macs' commands on every row.** Rejected: the
  detected tab is the one the human reads, and a row saying two things is a
  row somebody has to work out.
- **gh's `.pkg` behind the password dialog**, landing in `/usr/local/bin`.
  Rejected: the zip lands as the user with no dialog, in the directory the
  floor already looks in.
- **Codex from npm on an Intel Mac.** Rejected: it needs a `node` the machine
  has no Homebrew to bring, and a hint row that links to the releases asks
  for less.
- **Probing on the sandbox PATH as it was.** Rejected: only nix and the
  Fedora and Arch distro packages land on it.
- **A server timer that nudges the page.** Rejected: the probes are cheap
  and the page already re-reads on focus; probing on read means nothing runs
  unwatched.
- **Advancing a step by itself when its rows tick.** Rejected as jarring.
- **A separate GitHub username field.** Rejected: the login is a fact the
  token verification already returns.
- **An empty initial commit**, or none. Rejected: a README is what a fresh
  repository conventionally holds, and no commit leaves the draft without a
  base.
- **A projects-directory setting** in place of the paths step. Rejected: the
  modal asks for a parent directory, and nothing else needed one.
- **A password field in the wizard**, so a phone could drive a headless
  server through `sudo`. Rejected: a password typed into the workbench is a
  secret on the wire the seam already avoids, and the machines with nobody at
  them are the machines whose instructions the hint screen keeps.
- **One dialog per ticked row.** Rejected: the packages are one package-manager
  command, and a dialog per row is the same password typed five times.
- **Claude's packaged install under elevation**, landing in `/usr/local/bin`
  where no PATH question arises. Rejected: the packaged one is the one that
  goes stale, which is why the tab leads with the native installer.
- **Holding the installed-into directory for this run only**, or in the
  database. Rejected: the next start would lose it, and a directory the human
  cannot see is one they cannot correct.
- **A restart after the session account is made.** Rejected: the pipe can be
  re-opened with the grant, and a wizard that asks for a restart mid-step is
  the terminal it was replacing.
- **Saying in advance which rows need a step by hand.** Rejected as clutter
  on the checkbox screen; the hint screen says it where it matters.

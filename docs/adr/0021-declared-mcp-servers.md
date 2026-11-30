# Declared MCP servers

Amends [ADR-0011](0011-agent-backends.md), which says a session is given no MCP
servers at all: the `.claude.json` copy has `mcpServers` taken out at the top
level and under each `projects` entry, the written configuration file carries
none, and neither is ever written back. That rule stands — **the account's own
servers are still never carried into a Built Root, and still never touched on
the way out.** What this adds is a way in that is not the account's: a server
declared in Verkstead's own `config.yaml` and attached to the Conversation that
wants it.

The reason the account's are stripped is that a Built Root is an allowlist. A
human's `~/.claude` holds plugins, hooks, skills and servers they chose for
themselves, and a session that inherited the lot would be running under a
configuration nobody had decided on for it — see ADR-0011's *the account is
built rather than joined*. An MCP server is the sharpest case of that: it is a
credential and a network reach, handed to an unattended agent.

But the capability itself is not the problem, and taking it away left no way to
give an agent the one tool it actually needed for a piece of work. So the
capability comes back as something **said** rather than something **found** —
which is the rule `crates/server/src/settings.rs` is built on, and the same move
the git author and the global instructions were made by.

Amended by [ADR-0028](0028-adding-from-an-answer.md) (2026-10-29): **a server
may also be attached after the work has started, from an Answer.** Picked on a
waiting Question Set's Attach menu, it is put on the Conversation by the Submit
that answers the Set, by name, and the session waiting on that Set is carried on
in a Built Root written with it. Attached and removed while the round drafts and
fixed once the work starts still holds for the Brief's chips; this is a second
moment, beside it, and nothing still takes a server off.

## The decision

An **MCP server** is declared once for the installation, in a new section of the
settings page, and **attached** to a Conversation from the Attach button where
its Brief is written. Every session of that Conversation, on whichever harness
runs it, is launched with the servers that Conversation attached — and with
nothing else.

Settled in the grilling of 2026-09-29. Each of the following was decided there,
and the alternative named is what was turned down.

- **HTTP only. No stdio.** A declaration is a name and a URL, and the form
  offers no command, no arguments and no transport to choose. A stdio server is
  a child process the agent starts inside its own sandbox: an executable that
  would have to be on the session's `PATH`, inside a namespace built to hold
  exactly what Verkstead put there, doing whatever that binary does. That is a
  hole in the sandbox rather than a setting, and it is the sandbox that makes an
  unattended session safe to run at all. Remote servers are reached over the
  network the session already has.

- **Static headers only. No OAuth.** A declaration carries header values typed
  once and sent as they were typed. An OAuth flow needs a browser, a redirect
  and a token that expires, none of which a machine working through a backlog at
  three in the morning has. A header is what a service's own documentation gives
  for exactly that case.

- **Header values are secrets, and they never come back.** They go the way the
  GitHub token goes — written where a secret is written, never returned to the
  page, never in a view, never in a log. What comes back about one is that it is
  set. **But they are readable by Verkstead**, because a session has to be
  handed them: this is a secret kept from the page and the wire rather than a
  secret kept from the machine, and it is not hashed.

- **A chip is a reference by name, read at each launch.** What a Conversation
  stores is the name it attached, and the URL and the headers are read out of
  the settings at the moment a session starts — the declaration out of
  `config.yaml`, and the header values out of `secrets.yaml` beside it
  (*amended*: the declaration is a replicated record in the database now —
  see the amendment at the end). So
  correcting a URL fixes every Conversation that attached that server, and
  nothing goes stale. Which is why **the name is the identity** — lowercase
  letters, digits and hyphens, unique among the declarations, refused at the
  moment it is typed if it is neither — and why **a server is never renamed**:
  every chip pointing at it refers to it by that name, and changing one is
  deleting the declaration and making another. The alternative was copying the
  URL and headers onto the Conversation, which would have frozen a credential
  into a record and left a rotated one broken everywhere.

- **Servers belong to the Conversation, and freeze with its Brief.** Attached
  and removed while the round drafts, fixed once the work starts, and drawn as a
  read-only row afterwards — exactly what an Attachment does, and for the reason
  an Attachment does it: what a session was given is part of the record of what
  it did.

- **Every session of the Conversation, on all four harnesses.** Not the grilling
  alone and not the implementation alone. A Conversation that needed a server to
  understand the work needs it to do the work and to review it, and a rule that
  held for one role would be one somebody had to remember.

- **All of a server's tools are allowed. No per-tool filter.** What a filter
  would be protecting against is the server itself, and the decision to trust
  one was made when it was attached. A per-tool allowlist is also a list that
  goes stale the first time the server adds a tool, silently, with nothing to
  say so.

- **An unreachable server never holds a launch.** A session starts, is handed
  the configuration, and whatever the harness makes of a server that will not
  answer is the harness's own business to say inside the session. The
  alternative — a reachability check at launch — would make a network blip a
  Conversation that did not start, which is the failure mode this whole system
  exists to avoid. What does get tried is a declaration **on save**, once, while
  the human is looking at the page: that is the moment a wrong URL is worth
  saying something about, and it is a report rather than a refusal.

- **And one rule for later: a harness that cannot take an HTTP MCP server is
  launched without it, and the chip says that harness does not take it.**
  Nothing is built for this now, because all four harnesses take one. It is
  recorded so that the fifth is a line in a table rather than a decision taken
  again — and so that the answer, when it comes, is a session that runs and a
  chip that says what it did not get, rather than a launch refused.

## What this does not change

The strip and the write-back are ADR-0011's, unchanged. The account's
`mcpServers` are taken out of the `.claude.json` copy at both levels, are never
written or removed on the way back, and the configuration file Verkstead writes
still carries nothing of the account's beyond what it says about reaching a
model. A session with no attached server has no MCP server at all, which is
every session that ran before this and every Conversation that attaches none.

The declarations live in `config.yaml` and follow that file's contract: read at
the moment they are needed, so a change reaches the next session without a
restart, and an absent, empty or unparseable key is no servers rather than an
error. *Amended — see below: they are not kept in `config.yaml` any more.*

## Amended: the declarations are the cluster's

*Amended 2026-10-28, by [ADR-0028](0028-records-are-the-clusters.md).* The
declarations are **not kept in `config.yaml`** any more. Each is a Replicated
record in the database, the cluster's rather than one device's, under a uuid:
its name, its URL and its header names. `config.yaml`'s `mcp_servers:` is taken
up into the table once and dropped, each declaration under a uuid derived from
its name so that one declared by hand on two devices becomes one record, and
the header values in `secrets.yaml` are keyed by that uuid rather than the name
from the same move on.

What stands: the name is still the identity the agent and the chips see, never
renamed, and what a Conversation holds. What moves: a removal is a deletion
stamp, and **declaring a removed name again is a new record** under a new uuid
— so it never inherits the old one's values. Names are unique among the live
declarations, refused at the press against every one this device holds,
whoever wrote it.


## Amended: OpenCode's entry on opencode 2, and Code Mode

*Amended 2026-11-28, with the port of the OpenCode backend to opencode 2.* The
entry Verkstead writes for a declared server is `mcp.servers.<name>` rather than
the 1.x `mcp.<name>`, and it carries one key it did not carry before:
`codemode: false`.

Read off a real **opencode 2.3.0**. `opencode mcp add --url <url> --header
<name>=<value> <name>` writes exactly that shape itself, its schema's
`Config.MCP` is `{timeout, servers}`, and a session reads `config.mcp.servers`.
The 1.x shape is still read — a key under `mcp` that is neither `servers` nor
`timeout` is taken as a legacy entry and moved in beside these — so what is on
the record still launches; this is the shape a new one is written in.

**Code Mode is the part that is a decision rather than a rename.** On by
default, it stops exposing a server's tools under their own names and gives the
session one `execute` tool taking JavaScript, where the same tool is reached as
`tools.<server>.<tool>()`. A Conversation's skills are told their tools are
named `<server>_<tool>` — ADR-0011's instructions text, per harness — and that
name is the one a skill writes down, so Code Mode is turned off for Verkstead's
entries. Measured twice over one server, against a server that recorded what it
was asked: with the key absent the session called `execute {"code": "return
await tools.verkstead.ping()"}`, and with it `false` it called `verkstead_ping`.
Both reached the server; only the second answers to the name.

The account's own servers are untouched by this, because the account's `mcp` is
not among what a root carries — so nothing turns Code Mode off anywhere but on
the Conversation's own entries, and how the human works outside a session is
their business.

**And still nothing is written about approvals.** opencode 2 takes an ordered
array of action, resource and effect rules under `permissions`, over an
allow-everything base; the file written for a 1.x session carried no
`permission` of any shape to port into it, and the one approvals bypass stays
`--auto` on the launch line, which is ADR-0011's. Measured on 2.3.0: a session
launched `--auto` against a file with no such key called an attached server's
tool with no prompt in front of it. A key that changes nothing is a key not
written, which is what was decided about codex's per-server approval mode.

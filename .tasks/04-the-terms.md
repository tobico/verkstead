# 04. The terms

## What to build

CONTEXT.md is the vocabulary, and two of its terms now describe something that
is no longer there. This task rewrites them against the pane as the three tasks
before it left it.

**Devices** records today that it is the third section of the **Remote Access**
pane, and says in as many words that a settings section of its own *was
considered and not taken*. That is the choice
[ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md) reverses,
so the paragraph making it goes and the term describes what is there instead: a
settings section of its own, a card in the middle pane, and a pane whose body is
a tab per device — this device first, then the members, each labelled with the
hostname and the OS mark; a tab holding the reading, Unlink and Update; a pending
join as a tab of its own; and linking behind a ghost **+**. What the term says
about the reading being answered fresh off the machine rather than out of the
settings, about being drawn whatever Tailscale is doing, and about what an
install can and cannot update itself onto, all stands — none of it changed.

**Its *Becoming* pointer keeps the half that is stage 02's.** The pointer names
the whole of what the roadmap brings — the tab per device, and the whole Sandbox
pane and the at-once numbers on each tab. The first half is what this stage made
true and comes off the pointer into the term proper; the second is stage 02's and
stays a pointer, naming the roadmap that lands it.

**Remote Access** keeps its reading of Tailscale's four states, its serve
checkbox, its QR login link and its **Reset key** whole — all of that is still
exactly what the pane is. What goes is the paragraph making Devices a third
section of it, the paragraph about the card's clause counting the devices linked,
and its *Becoming* pointer, which has nothing left to point at once the list has
gone.

The **_Avoid_** line on each term stays as it is: the words to avoid for a thing
do not change with where it is drawn.

**And nothing else needs rewriting here.** `docs/design/verkstead.md` has one
sentence this roadmap rewrites, and it is stage 02's — the one saying the Memory
Ceiling is part of the settings page's Sandbox section. The ADRs and the earlier
roadmaps' briefs say the list is a section of the Remote Access pane and are left
alone: an ADR is a record of a decision taken at a time, and ADR-0033 amends
ADR-0020 rather than editing it.

## Acceptance criteria

- [ ] The **Devices** term describes the section as it now is — the card, the tab
      strip, a tab's reading and presses, the pending tab and the **+** modal —
      and no longer records it as a section of the Remote Access pane, nor as a
      section of its own that was considered and not taken.
- [ ] The Devices term's *Becoming* pointer names only what stage 02 brings, and
      the **Remote Access** term has no *Becoming* pointer left and nothing about
      the list or the linked count.
- [ ] The _Avoid_ lines on both terms are unchanged, and no live document outside
      the ADRs and the earlier roadmaps' briefs still says the Devices list is a
      section of the Remote Access pane.

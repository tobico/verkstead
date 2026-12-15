# 01. The section, holding the list as it is

## What to build

The **Devices** section comes into being and takes the list whole, unchanged in
shape. Nothing is redrawn here: a human who opens the new pane sees exactly the
list the **Remote Access** pane's third section was showing, working exactly as
it did. What changes is where it lives, and that Remote Access no longer has it.

**The opening.** A `devices` word joins the settings' openings, which is the one
list the card, the path arithmetic and the route table are all written from — a
word added there arrives with the route that reaches it. It takes a deep-linked
child as well, `devices/<device-id>`, on the pattern a Plugin's settings pane
already uses: a word that also takes a child segment. (The Agent Profiles are
*not* the pattern — `profiles` is a bare segment with no word of its own.) The
arithmetic for the child lands here even though nothing draws a tab until task
02; what stands in that segment is read in task 02, and a kept link reaching the
page is this task's business.

**The card**, third in the middle pane, where the Sandbox card stands today.
Sandbox moves down one place for this stage, its own section emptying in stage
02. The card's line says *N devices linked* — *other* devices, this one being
the row the list already holds, nought said as a sentence rather than as a
silence — counted off the rows the reading holds rather than answered beside
them, so the sentence and the list cannot come to disagree. And after it,
*update available* where any device of the cluster is behind the latest stable
release, which is the one thing on this page somebody would want to be told
without opening the pane.

**The pane** holds the whole of what moved: this device's row and the members',
the Discovered list, the typed-address form, the pending rows, Unlink, both
Updates and the confirm cards in front of them. The two hooks that carry this
device's Update and *Update all* move with it — they are exported today and the
Update Notice banner imports them, along with the confirm card they draw, so the
banner's import follows them to their new home. *Update all* itself stays on
that banner and is not touched.

**Remote Access is left with three things**: the Tailscale reading in its four
states, the serve checkbox, the QR login link and the workbench key. Its card's
line is Tailscale alone, the devices clause gone with the list.

**And the push notification path.** A device asking to link, and a device that
could not be updated, both land the human on the Remote Access pane today. Both
now land on the Devices pane, which is where the modal is raised and where the
member that would not update is drawn. This is the one change outside the viewer,
and it is a path string and its tests — the server's own, and the desktop app's
sample path alongside them.

**The tests move with the slice.** Roughly the back three-quarters of the
viewer's remote suite is about devices rather than about Tailscale; it becomes a
suite of its own, module doc and all, leaving the remote suite about the machine
being reachable. The fixtures it reads are written by the server's suite and
there are none to invent — the eight standing cover every case drawn here.

## Acceptance criteria

- [ ] `/settings/devices` holds everything the Remote Access pane's third
      section held, all of it working as it did: Unlink with its confirm card,
      this device's Update and a member's with theirs, the Discovered list with
      Add on each row, the typed-address form, and a pending join's Cancel and
      Dismiss.
- [ ] The Devices card is third in the middle pane and says *N devices linked*,
      counted off the rows, with *update available* after it where any device is
      behind. The Remote Access card's line is Tailscale alone, and nothing
      device-shaped is left on its pane.
- [ ] `/settings/devices` and `/settings/devices/<device-id>` both reach the
      page over the real route table, and a push about a device asking to link
      or a device that could not be updated lands on the new path.
- [ ] The devices tests are a suite of their own and the viewer suite is green —
      one file more than it started with, and the same number of tests.

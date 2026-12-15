# 01. A member's settings arrive on its tab

## What to build

The settings read takes a device, and a device's tab draws that device's own
settings — read over the Relay where it is a member, off this machine where it
is this device. This is the first relayed settings read the viewer makes, and
the two parts of the Sandbox pane that are only ever read go on the tab to
prove it: the **Smart App Control** line and the build-cache note.

**The read takes a device and is keyed by one.** A member's settings are
fetched through the hop under that device's id, and the answer is cached per
device so that two tabs never share one reading. Everything else the page
reads off the settings — the credentials pane, Cleanup, Scheduling, the
Instructions — goes on reading this device's, unchanged: they are the
cluster's work settings and have no device in them.

**A tab says which device it is to everything drawn inside it**, rather than
each part being handed a device as a prop. The viewer already has one account
of which device a pane is reaching, and the parts that go onto a tab in the
tasks after this one — the binds' path field among them — already read it;
threading a prop through each would be a second account of the same fact.

**Smart App Control goes where it was said.** It is a reading of one Windows
machine, drawn in the wizard's own words and read long after onboarding, so a
Windows member's tab is where its state is now read from a phone. A device
whose reading says nothing — every Mac and every Linux box — draws no line, as
the pane draws none here today.

**The build caches follow it.** Whether sccache is there to be handed to a
session is a fact about one machine's disk, so the note belongs on that
machine's tab. A language's own cache stays its plugin's.

**An unreachable member's tab asks it nothing.** Where the membership's last
dial found nothing, the tab draws the identity it already drew and a line
saying the device cannot be reached — and makes no settings read at all, so a
sleeping laptop is not something the page sits spinning on.

**And a refusal that came back from the hop is a verdict.** The Relay answers
for a member it could not reach, and that answer is said on the tab rather than
retried: the viewer already knows a relayed refusal from a local one and
already declines to make it again. What the tab draws is the words the hop
gave, under the device it was asked about.

**The root Sandbox section is left exactly as it is**, still drawing and saving
this device's build caches, binds and ceiling. Both places read the settings
for the length of this task and the next: the page is whole at every commit,
and the root section goes in task 03 once every part of it has a tab to stand
on.

## Acceptance criteria

- [ ] A member's tab draws that member's Smart App Control line and
      build-cache note, read over the Relay under that device's id, and this
      device's tab draws its own; a device whose reading has no Smart App
      Control draws no line.
- [ ] Two tabs open in turn each draw their own device's reading — no tab
      shows another's — and the settings the rest of the page reads are still
      this device's.
- [ ] An unreachable member's tab says the device cannot be reached, draws
      nothing of its configuration and makes no settings read; a refusal that
      came back from the hop is said on the tab and not retried.
- [ ] The root Sandbox card and pane are untouched and still say and save this
      device's own.
- [ ] The component suite covers a member's tab fed that member's settings, a
      tab whose member is unreachable, and one whose read is refused by the
      hop.

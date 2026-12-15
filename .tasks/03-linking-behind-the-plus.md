# 03. Linking behind the +, and a pending join as a tab

## What to build

The two halves of linking go behind a ghost **+** at the end of the tab strip,
and a join waiting to be confirmed becomes a tab of its own.

**The + and its modal.** The **+** is drawn as a ghost tab at the end of the
strip — it is not a device, and the strip is what it stands in — and it opens the
app's one `Modal` component. The modal holds both halves of linking together,
which is the whole reason it exists: the **Discovered** list with **Add** on each
row, and the typed-address form for the devices a browse cannot reach, a Windows
machine and the WSL on it among them. Nothing draws Discovered or the form
outside it.

**The browse is held open by the list being read**, and the modal keeps that
property rather than arranging it: the server drops a browse nothing has read for
five minutes, the asking on its own interval is what says somebody is still
looking, and the modal builds its children only while it is up — so a browse
starts when the modal opens and is dropped when it closes, which is right. The
interval goes with the modal too, so nothing is asked of the server while nobody
is looking, and the read made on opening starts a fresh browse.

**The empty list reads as one still listening**, not as a network with nothing on
it: a browse is cold when it starts, so the first answer is empty however many
machines are out there and the rows arrive over the seconds after it.

**The typed-address form stands open inside the modal.** It is behind a dropdown
on the pane today because a field standing under the list for good was the one
form most visits had no use for — and the modal is now the thing that is hidden,
so a dropdown inside it would be the same door asked twice. A port stays optional:
every device answers on the peer port unless its host was told another.

**A pending join is a tab of its own**, holding the waiting card: the glass where
an OS mark stands on a device's tab, which device is being waited on, the address
that was dialled, and **this device's own fingerprint** — the modal on the far
end draws the same string, and the pair exists for one person reading a phone and
another reading a screen to compare by eye. A tab rather than a row inside the
**+** modal precisely because that comparison is made while walking to the other
machine, and a row the modal took away with it would vanish at the worst moment.

Three things such a tab can say, two of them over: it is waiting; the human at
the other machine said no; or nobody answered inside ten minutes. A refusal
outranks an expiry. **Cancel** while it waits and **Dismiss** once it is over are
the same press, and a tab that is over is left standing rather than taken away —
somebody pressed Add and is owed the answer. Nothing has been agreed while such a
tab is drawn, so it is not a member and counts for nothing on the Devices card's
count.

## Acceptance criteria

- [ ] A ghost **+** at the end of the strip opens one modal holding the
      Discovered list with Add on each row and the typed-address form, and
      nothing draws either of them outside it; the strip with nothing linked is
      one tab and the **+**.
- [ ] The browse runs while the modal shows and is dropped when it closes, the
      asking on its interval going with it, and an empty list reads as one still
      looking rather than as nothing found.
- [ ] A pending join is a tab holding the waiting card with this device's own
      fingerprint, reading waiting, refused or expired, with Cancel while it
      waits and Dismiss once it is over — and counting for nothing on the
      Devices card.
- [ ] Add from a Discovered row names the device rather than one of its
      addresses, and both presses leave a pending tab out of the answer they
      come back with.

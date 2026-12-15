# The Devices section

The settings page gets a **Devices** section of its own. The list of devices —
the rows, Add, the Discovered list, the pending joins, Update and Unlink —
leaves the **Remote Access** pane, where it has been the third section since
cluster mode first drew it, for a card in the middle pane and a pane whose body
is a tab per device: this device first, then the members by name, each labelled
with the hostname and the OS mark. A tab holds what the row held — the reading,
*this device* or Unlink, and Update where the install can update itself — a
pending join is a tab of its own holding the waiting card, and a ghost **+** tab
opens a modal holding both halves of linking. Remote Access is left with what is
about reaching *this* machine: the Tailscale reading, the serve checkbox, the QR
login link and the workbench key.

**No storage changes.** This stage moves and redraws what exists, and the one
thing it touches outside the viewer is the path a push notification lands on.
Behind it is [ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md),
which reverses the choice CONTEXT.md recorded under **Devices**: the list has
since grown the Discovered rows, the pending joins and a per-row Update, and
stage 02 of this roadmap puts each device's whole Sandbox configuration on its
tab — which is more than a section of somebody else's pane carries.

Roadmap stage: [01: The Devices section](docs/roadmaps/devices-section/01-the-devices-section.md)

## Tasks

- [ ] 01: The section, holding the list as it is — [details](01-the-section-holding-the-list.md)
- [ ] 02: The rows become tabs — [details](02-the-rows-become-tabs.md)
- [ ] 03: Linking behind the +, and a pending join as a tab — [details](03-linking-behind-the-plus.md)
- [ ] 04: The terms — [details](04-the-terms.md)

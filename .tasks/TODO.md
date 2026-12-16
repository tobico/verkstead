# A member's sandbox over the relay

Every device's tab in the **Devices** section carries that device's whole
**Sandbox configuration** — the Smart App Control line, the build-cache note,
the Sandbox binds, the Memory Ceiling and the at-once numbers, each drawn only
where that device has one — and it is read and written from any device of the
cluster. A member's tab reaches that member's own settings endpoint over the
Relay, so an edit made on a phone lands in that member's `config.yaml` at once;
an unreachable member's tab says the device cannot be reached and offers
nothing to edit. The root **Sandbox** section disappears, and **Scheduling** is
left holding the side-by-side switch and its explanation alone.

**No storage change and no server change.** The binds and the ceiling stay
`config.yaml` keys and the settings endpoint is already served to members over
the Relay — what changes is who can reach them, which is the first relayed
settings read and write the viewer makes. Behind it is
[ADR-0033](docs/adr/0033-a-setting-is-the-clusters-or-the-devices.md), which
turned replicated per-device records down in favour of the hop, and ADR-0032,
whose Memory Ceiling moves onto the tab beside the at-once numbers the code
already calls the same kind of fact.

Roadmap stage: [02: A member's sandbox over the relay](docs/roadmaps/devices-section/02-a-members-sandbox-over-the-relay.md)

## Tasks

- [x] 01: A member's settings arrive on its tab — [details](01-a-members-settings-on-its-tab.md)
- [x] 02: The Memory Ceiling moves, and the save with it — [details](02-the-memory-ceiling-moves.md)
- [x] 03: The binds move, and the root section goes — [details](03-the-binds-move-and-the-section-goes.md)
- [x] 04: The at-once numbers move, and Scheduling keeps the switch — [details](04-the-at-once-numbers-move.md)
- [x] 05: The words catch up — [details](05-the-words-catch-up.md)

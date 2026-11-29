# opencode-2-port

Port the OpenCode backend from opencode 1.x (`opencode-ai`, last 1.19.6) to
opencode 2.x (`@opencode/cli`, 2.4.2 at planning), with parity to what the 1.x
backend does today: launch, approvals bypass, transcript, resume, memory sync,
account mirroring, MCP and idle detection.

The grilling settled the shape, and the pick that matters most: **1.x is
dropped in this work**, not kept beside 2.x — setup upgrades every install it
finds, and a Profile whose `opencode` still reports 1.x is refused at Start by
name, pointing at setup. The *render* side keeps parsing the 1.x lines already
on the record, because the record outlives the backend. Everything below was
measured against a real opencode 2.3.0 on Linux and the 2.4.2 docs and npm
packages; each task re-verifies the behaviours it leans on against the real
2.x it runs, naming the release, before trusting them. Tests run on a fake
opencode and 2.x store fixtures, as the suite does today.

## Tasks

- [x] 01: Launch on the 2.x line — [details](01-launch-on-the-2x-line.md)
- [x] 02: Read the 2.x store — [details](02-read-the-2x-store.md)
- [x] 03: The state escape — [details](03-the-state-escape.md)
- [x] 04: Resume and carried sessions — [details](04-resume-and-carried-sessions.md)
- [x] 05: Logins as credential rows — [details](05-logins-as-credential-rows.md)
- [x] 06: Memory sync and the mirror on the 2.x store — [details](06-memory-sync-and-the-mirror.md)
- [x] 07: MCP and permissions in the written config — [details](07-mcp-and-permissions.md)
- [x] 08: The version on the record, and the 1.x refusal — [details](08-version-on-the-record.md)
- [x] 09: Installs move to @opencode/cli — [details](09-installs-move-to-opencode-cli.md)
- [x] 10: The Windows pass — [details](10-the-windows-pass.md) — on windows
- [ ] 11: The macOS pass — [details](11-the-macos-pass.md) — on macos

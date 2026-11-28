# 07. MCP and permissions in the written config

## What to build

Move the two 1.x shapes in the opencode config Verkstead writes to their 2.x
forms, so a 2.x session sees Verkstead's MCP server and runs under the
approvals the backend intends.

- **MCP servers** move from the 1.x top-level `mcp` key to 2.x's
  `mcp.servers`. Verkstead's entry stays what it is in substance — a remote
  server at the Guide's URL with no OAuth — written in whatever field shape
  the 2.x schema wants. The v2 docs also describe `{env:VAR}` substitution in
  config values; use it only if the entry actually needs it.
- **Permissions** take 2.x's shape: `permission` became a `permissions`
  array of action/resource/effect rules with an allow-all base policy.
  `--auto` from task 01 remains the one approvals-bypass flag per ADR-0011 —
  the config carries rules only if the 1.x config carried an equivalent;
  port what is there, add nothing new.

Both shapes were read off the 2.4.2 docs, not measured — so this task's first
move is to verify them against the real 2.x on this machine (the schema it
ships, and a session actually connecting), naming the release. Tool naming
must come out unchanged: skills address tools as `<server>_<tool>`, and a
session's tools must still answer to those names.

## Acceptance criteria

- [ ] A 2.x session sees Verkstead's MCP server and calls its tools, with the
      `<server>_<tool>` names skills already use.
- [ ] The written config validates against the 2.x schema — nothing under the
      dead 1.x keys — and stored 1.x configs are not touched.
- [ ] The `mcp.servers` and `permissions` shapes are re-verified against a
      real 2.x, release named.

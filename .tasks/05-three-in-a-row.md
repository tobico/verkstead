# 05. Three in a row stops for you

## What to build

The auto-continue from task 04 needs a hard bound, or a session that simply
reruns the thing that ran away hits the ceiling again, carries on again, and the
loop is back — quieter, but still burning an account.

Count **consecutive memory kills** on a Conversation. The first two carry on as
task 04 describes. **The third stops the Conversation for the human** — a real
stop that waits for a press and sends a push — instead of carrying on. This is
Verkstead's own brake: it does not auto-resume on a restart, and it tells the
human, because now there is something for them to decide.

The count is **consecutive**: a session that ends without a memory kill resets
it, so an occasional kill scattered across a long Conversation never accumulates
to a stop. Only three in an unbroken row do.

The stop's notice says what it is — a Conversation stopped because it kept
running out of memory — and the push names the branch, following `docs/copy.md`.
It is reported as Verkstead's decision, which is what makes the push go and what
keeps a restart from picking it up unasked.

Shared server logic, unit-testable: two kills in a row carry on, the third stops
with a push, and a clean session between kills resets the count. The end-to-end
proof under real kills is task 07.

## Acceptance criteria

- [ ] The third consecutive memory kill stops the Conversation for the human with
      a push; the first two carry on.
- [ ] A session that ends without a memory kill resets the count, so occasional
      kills never accumulate to a stop.
- [ ] The stop is recorded as Verkstead's own decision, so a restart does not
      resume it unasked.

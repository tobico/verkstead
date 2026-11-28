# 05. Logins as credential rows

## What to build

Move the backend's whole idea of an OpenCode login from the 1.x `auth.json`
file to where 2.x keeps it: `credential` rows in the store.

The 2.x store carries a `credential` table (id, integration_id, label, value,
…), and the CLI grew `auth export` and `auth import` — export prints the
credentials as JSON. **That JSON is secrets**: it never reaches a log, a
record, or an error message.

Three things change:

- **Holds a login** stops being a file-exists check on `auth.json` and
  becomes a read-only SELECT against `credential` in the Account's mirrored
  store. An Account with a credential row holds a login even with no
  `auth.json` anywhere.
- **Lending a login into a Built Root** goes through the `auth export` /
  `auth import` round trip: export from the Account's mirror, import inside
  the root. The grilling chose the CLI pair over writing rows directly — the
  pair is the supported door, and it survives schema drift. Lending must not
  lean on memory sync having carried the database: memory is optional,
  capped, and newest-whole, and a login may not ride on it.
- **A login made inside a session comes back the same way**: export from the
  session's store, import into the Account's mirror, so the next session
  under that Account is signed in too. This replaces whatever the mirror
  allowlist did for `auth.json` — take the `auth.json` entry out of the
  allowlist once nothing produces the file, and leave `opencode.json` in.

What does not change: OpenCode still needs no login to start
(`needs_a_login()` stays false), and no version gate guards any of this —
the grilling ruled version gates out of transfer and mirror entirely.

## Acceptance criteria

- [ ] An Account whose mirrored store has a credential row counts as holding
      a login, by a read-only SELECT, with no `auth.json` in sight.
- [ ] A session under that Account starts signed in, through export/import,
      and a login made inside a session reaches the Account for the session
      after it — both suite-covered.
- [ ] No credential value appears in any log, record or refusal, and the
      export/import round trip is re-verified against a real 2.x, release
      named.

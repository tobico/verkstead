//! The OpenCode login a sandbox test lends, and the stand-in `opencode` that
//! lends it.
//!
//! One module rather than a copy per suite, for `session_home`'s reason and
//! after its failure: the suites that ask are not all on one platform.
//! `sandbox` is Linux's alone and `sandbox_macos` is a Mac's, so an answer
//! kept in the first is one the second cannot see — which on a Mac is not a
//! failing test but a suite that will not compile, and no other machine says a
//! word about it.
//!
//! Gated no narrower than its callers, which is the whole of why it is gated at
//! all: the stand-in is a `/bin/sh` script and nothing under Windows asks for
//! one. A suite that comes to ask from there widens this to match rather than
//! spelling its own answer.

#![cfg(unix)]

use std::path::{Path, PathBuf};

/// And the login it holds, in the one shape an OpenCode login has anywhere
/// outside its store: what `opencode auth export` prints.
///
/// **Not a file in the account.** opencode 2 keeps its credentials as
/// `credential` rows in `opencode.db` and writes no `auth.json` at all, so
/// there is no login file for a root to be given — what crosses between an
/// account and a root is this JSON, through `auth export` and `auth import`.
/// The shape is 2.3.0's own, read off a real round trip.
pub(crate) const OPENCODE_CREDENTIALS: &str = r#"[{"id":"cred_01","integrationID":"anthropic","label":"work","active":true,"value":{"type":"key","key":"the login"}}]"#;

/// And what a session logs in to inside, which is what has to reach the account
/// for the session after it.
pub(crate) const OPENCODE_LOGGED_IN: &str = r#"[{"id":"cred_02","integrationID":"opencode","label":"made inside","active":true,"value":{"type":"key","key":"logged in inside"}}]"#;

/// And what a stand-in `opencode` keeps that JSON in, under whichever data
/// directory it is run with: the suite's stand-in for the `credential` rows of
/// a store.
///
/// A file rather than a database, because what these tests are about is which
/// account's credentials reach which root and when — and a real store would
/// put the whole of opencode's schema in the suite to say the same thing. The
/// `SELECT` against a real `credential` table is proved where it is read, over
/// a store written with opencode's own DDL: see `tests/suite/profiles.rs`.
pub(crate) const OPENCODE_STAND_IN_CREDENTIALS: &str = "credentials-export.json";

/// A stand-in `opencode` that answers the two halves of a lend — see
/// [`OPENCODE_STAND_IN_CREDENTIALS`].
///
/// `auth export` prints what the account it is run against holds, `[]` where it
/// holds nothing; `auth import` reads the JSON on standard input and keeps it.
/// Both insist on `--standalone` and exit non-zero without it, because a lend
/// that reached the machine's background service would read one account's
/// credentials and write them into another — which is the one thing the real
/// pair is always given that flag for.
///
/// Anything else it is asked, it sits on: that is the session itself, and these
/// tests run their own probe rather than this.
pub(crate) fn opencode_stand_in(at: &Path) -> PathBuf {
    let script = at.join("opencode");

    std::fs::write(
        &script,
        format!(
            r#"#!/bin/sh
held="$XDG_DATA_HOME/opencode/{kept}"

case "$1 $2" in
  "auth export")
    case " $* " in *" --standalone "*) ;; *) echo 'no --standalone' >&2; exit 1;; esac
    if [ -f "$held" ]; then cat "$held"; else printf '[]\n'; fi
    ;;
  "auth import")
    case " $* " in *" --standalone "*) ;; *) echo 'no --standalone' >&2; exit 1;; esac
    mkdir -p "$XDG_DATA_HOME/opencode"
    cat > "$held"
    printf 'Imported 1 credential\n'
    ;;
  *)
    echo "the stand-in was asked $*" >&2
    exit 64
    ;;
esac
"#,
            kept = OPENCODE_STAND_IN_CREDENTIALS,
        ),
    )
    .unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    script
}

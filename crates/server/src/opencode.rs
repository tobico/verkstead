//! An OpenCode login, which on the 2.x line is not a file.
//!
//! **opencode 2 keeps its credentials in the store.** Read off opencode 2.3.0:
//! `opencode.db` under the data directory carries a `credential` table — `id`,
//! `integration_id`, `label`, `value`, `connector_id`, `method_id`, `active`
//! and the two timestamps — and there is no `auth.json` anywhere in the
//! account. The 1.x line's file is gone with the line, so everything Verkstead
//! did by looking at that file, linking it into a root and handing it back is
//! done here instead, through the two doors opencode offers:
//!
//! - **A read-only `SELECT`**, for whether an account holds a login at all. It
//!   is somebody else's database and Verkstead is a reader of it (ADR-0006), so
//!   the question is asked of the one table and nothing is written.
//! - **`auth export` and `auth import`**, for moving one. The pair is the
//!   supported door: `export` prints the credentials as JSON on standard
//!   output and `import` reads the same JSON back, so neither end of a lend has
//!   to know the schema, and a release that moves a column moves both halves
//!   with it.
//!
//! **`--standalone` on both, always.** opencode 2 talks to a background service
//! of the human's unless it is told not to, and that service serves whichever
//! account started it — measured on 2.3.0, where an `auth list` run without the
//! flag left an `opencode serve --service` behind bound to the first account
//! asked, and every later ask against another account came back
//! *Managed service port 49374 … is already in use*. A lend that reached that
//! service would read one account's credentials and write them into another.
//!
//! **What `export` prints is secrets.** It is carried from one process's output
//! straight into another's input and dropped; nothing of it reaches a log, a
//! record or a refusal. What goes in the log is that a login was lent, or that
//! it could not be, and the exit status that said so.
//!
//! **Read off a real opencode 2.3.0.** The round trip was measured end to end:
//! an account holding one `{"type":"key",…}` credential exported
//! `[{"id":"cred_…","integrationID":"anthropic","label":"work","active":true,
//! "value":{…}}]`, which `auth import` in an empty account answered with
//! *Imported 1 credential* and a matching `credential` row. An account with
//! none exports `[]`, which imports as *Imported 0 credentials*; a second
//! import of the same JSON says *Imported 0 credentials, skipped 1 already
//! present*, so a lend is idempotent by credential id. Bad JSON exits 1 with a
//! schema complaint on standard error that names the path it failed at and not
//! the value there.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use crate::sandbox::{OPENCODE_CONFIG_INSIDE_HOME, OPENCODE_DATA_INSIDE_HOME, OPENCODE_DB_FILE};
use crate::unseen::Unseen;

/// How long one `auth export` or `auth import` is waited on before it is given
/// up and killed: **thirty seconds**, which is [`crate::models`]'s bound for
/// the same reason.
///
/// Both commands are a private server started, one statement run and the
/// server stopped; 2.3.0 does the round trip in under two seconds. The bound is
/// for the run that hangs — a plugin the account's configuration names that
/// waits on a network that never answers — because what waits on this is a
/// session starting.
const LIMIT: Duration = Duration::from_secs(30);

/// How often a run that has not finished yet is asked whether it has.
const ASKED: Duration = Duration::from_millis(50);

/// How long the `SELECT` waits on a store opencode itself is writing.
///
/// Short, for [`crate::records`]'s reason: what asks this is a form being
/// drawn or a session being started, and an answer that cost a second of
/// somebody's wait is worse than one that said *no login* and was asked again.
const WAIT_FOR_THE_WRITER: Duration = Duration::from_millis(250);

/// The store an OpenCode account whose home is `home` keeps its credentials in.
///
/// **The file name Verkstead pinned rather than the one opencode would choose**
/// — see [`OPENCODE_DB_FILE`], which is what every session of an account is
/// told to write, and so what every reader of one opens.
pub(crate) fn store_of(home: &Path) -> PathBuf {
    home.join(OPENCODE_DATA_INSIDE_HOME).join(OPENCODE_DB_FILE)
}

/// Whether the OpenCode account whose home is `home` holds a login.
///
/// **One read-only `SELECT` against `credential`**, and the row's contents are
/// never looked at: what is asked is whether there is one. An account with a
/// credential row holds a login with no `auth.json` anywhere, which on the 2.x
/// line is every account there is.
///
/// `false` is every way the answer is no and every way it cannot be had: an
/// account that has never run a session has no store, a store this build cannot
/// open is one that says nothing, and a store with no such table is a shape
/// this does not recognise.
///
/// **What the answer is is the record, not a decision.** None of those stops a
/// session, because OpenCode needs no login to start — see
/// [`crate::store::AgentType::needs_a_login`] — and every reading of the answer
/// short-circuits on that same question: a Profile's `login` comes from
/// `crate::profiles::lends`, which never asks this unless the harness needs a
/// login, and the binding column it is written to has one reader,
/// `binding.login || !harness.needs_a_login()`. So nothing an OpenCode Profile
/// offers turns on this today, and nothing here should be read as deciding what
/// a card offers or what a binding says it can lend. What it is for is the
/// account's state written down truthfully, against the day the answer is acted
/// on — which is also why it has to hold for an account **at rest**, the state
/// a Profile list asks it in and the one its first test never reached.
///
/// **A read-only open reaches that store**, which is not obvious and is worth
/// the sentence: opencode keeps its store in write-ahead-log mode, and an
/// account at rest has had the log folded back in and both siblings removed as
/// its last session exited, so what is left is the one file. SQLite opens a WAL
/// database read-only when the `-wal` is missing or empty and the directory can
/// be written — since 3.22.0, and the 3.46.0 `sqlx` links is measured doing it
/// in [`tests::an_account_at_rest_holds_the_login_its_last_session_left`]. Not
/// every SQLite will: the `sqlite3` Apple ships refuses the same file. Which is
/// what the test is there to catch, the day the linked one changes its mind.
pub(crate) async fn holds_a_login(home: &Path) -> bool {
    let store = store_of(home);

    if !tokio::fs::metadata(&store)
        .await
        .is_ok_and(|at| at.is_file())
    {
        return false;
    }

    let reading = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(
            SqliteConnectOptions::new()
                .filename(&store)
                .read_only(true)
                .create_if_missing(false)
                .busy_timeout(WAIT_FOR_THE_WRITER),
        );

    let held: Result<(i64,), sqlx::Error> = sqlx::query_as("SELECT COUNT(*) FROM credential")
        .fetch_one(&reading)
        .await;

    reading.close().await;

    match held {
        Ok((held,)) => held > 0,

        Err(error) => {
            tracing::debug!(
                error = ?error,
                store = %store.display(),
                "an OpenCode account's store could not be asked whether it holds a login, so \
                 the account reads as signed out",
            );

            false
        }
    }
}

/// Lend the login of the OpenCode account whose home is `from` to the one whose
/// home is `into`, running `program` for both halves.
///
/// **Export and import, and nothing of the JSON between them kept.** What comes
/// back says whether a login landed: `true` where `import` took one, `false`
/// where there was none to lend or either half refused. Nothing refuses a
/// session — an OpenCode session with no login is a session that says so on its
/// own screen — so the caller logs this rather than acting on it.
///
/// **Neither home is the other's**, and that is the whole shape of it: a root
/// that shares its account's data directory *is* the account's store and has
/// nothing to be lent.
///
/// Blocking: two runs of opencode, each bounded by [`LIMIT`].
pub(crate) fn lent(program: &Path, from: &Path, into: &Path) -> bool {
    let credentials = match exported(program, from) {
        Ok(credentials) => credentials,

        Err(why) => {
            tracing::warn!(
                error = %why,
                program = %program.display(),
                "an OpenCode account's login could not be exported, so the session starts \
                 signed out",
            );

            return false;
        }
    };

    // An account with no login exports an empty list, which is nothing to
    // import rather than something that failed.
    //
    // **Which is also why a sign-out does not travel.** The ending runs this
    // the other way round, root to account, and an empty export there is the
    // human having signed out inside the session: the account keeps what it
    // lent and lends it back to the next one. 1.x carried it, the rewritten
    // `auth.json` being the account's own file through the link. Recorded in
    // ADR-0011's login amendment rather than fixed — undoing it means working
    // out which ids went and running a logout apiece, which is the schema
    // knowledge this pair exists to avoid.
    if empty(&credentials) {
        tracing::debug!(
            program = %program.display(),
            "the OpenCode account holds no login to lend, so the session starts signed out",
        );

        return false;
    }

    match imported(program, into, &credentials) {
        Ok(()) => true,

        Err(why) => {
            tracing::warn!(
                error = %why,
                program = %program.display(),
                "an OpenCode account's login could not be imported into a session's root, so \
                 the session starts signed out",
            );

            false
        }
    }
}

/// What `opencode auth export` prints for the account whose home is `home`.
///
/// **Secrets, and treated as such**: the bytes go to the caller and nowhere
/// else, and what is said about a run that failed is its status and its
/// standard error, neither of which carries a credential value — measured on
/// 2.3.0, whose schema complaint names the path it failed at and not what was
/// there.
fn exported(program: &Path, home: &Path) -> io::Result<Vec<u8>> {
    let mut command = std::process::Command::new(program);

    said(&mut command, home)
        .args(["auth", "export", "--standalone"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let printed = bounded(command.spawn()?)?;

    match printed.status.success() {
        true => Ok(printed.stdout),
        false => Err(refused("export", &printed)),
    }
}

/// And `opencode auth import` of `credentials` into the account whose home is
/// `home`, read on its standard input the way the command's own help says.
fn imported(program: &Path, home: &Path, credentials: &[u8]) -> io::Result<()> {
    use std::io::Write;

    let mut command = std::process::Command::new(program);

    said(&mut command, home)
        .args(["auth", "import", "--standalone"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut running = command.spawn()?;

    running
        .stdin
        .take()
        .expect("a piped standard input is there to write")
        .write_all(credentials)?;

    let printed = bounded(running)?;

    match printed.status.success() {
        true => Ok(()),
        false => Err(refused("import", &printed)),
    }
}

/// The account `home` is, said to a run of opencode: the two XDG directories a
/// session would be given, the store name Verkstead pinned, and the home itself
/// as the directory the command runs in.
///
/// The same two directories [`crate::models`] says, and said the same way: the
/// account is one home with opencode's own two inside it, so the variables are
/// the parent of each — opencode joins its own name on.
fn said<'a>(command: &'a mut std::process::Command, home: &Path) -> &'a mut std::process::Command {
    command
        .env("XDG_CONFIG_HOME", base(home, OPENCODE_CONFIG_INSIDE_HOME))
        .env("XDG_DATA_HOME", base(home, OPENCODE_DATA_INSIDE_HOME))
        .env("OPENCODE_DB", OPENCODE_DB_FILE)
        .current_dir(home)
        .unseen()
}

/// `home` with the directory `inside` is under, which is the XDG variable
/// opencode resolves `inside` against — [`crate::models`]'s own helper, said
/// again here rather than made public there.
fn base(home: &Path, inside: &str) -> PathBuf {
    let inside = Path::new(inside);

    home.join(inside.parent().unwrap_or(inside))
}

/// Wait on `running` for [`LIMIT`], and kill it where it outlasts that.
///
/// Polled rather than waited on with a deadline, there being no such wait in
/// the standard library and no reason to take a dependency for one: the two
/// commands this runs answer in about a second, so what the poll costs is one
/// ask that finds them finished.
fn bounded(mut running: std::process::Child) -> io::Result<std::process::Output> {
    let began = Instant::now();

    loop {
        if running.try_wait()?.is_some() {
            return running.wait_with_output();
        }

        if began.elapsed() >= LIMIT {
            let _ = running.kill();
            let _ = running.wait();

            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("opencode did not answer within {} seconds", LIMIT.as_secs()),
            ));
        }

        std::thread::sleep(ASKED);
    }
}

/// What a refused run of `auth <word>` is said as: its status and the one line
/// it complained with.
///
/// **The complaint and not the input.** opencode 2.3.0's own messages carry no
/// credential value — *Expected array*, *Integration not found: nosuch*, and a
/// schema complaint naming `[0]["value"]` — and what this hands on is that
/// line, trimmed to one.
fn refused(word: &str, printed: &std::process::Output) -> io::Error {
    io::Error::other(complained(
        word,
        &printed.stderr,
        &printed.status.to_string(),
    ))
}

/// The sentence itself, off the bytes rather than off a process — see
/// [`refused`], whose whole middle this is.
fn complained(word: &str, stderr: &[u8], status: &str) -> String {
    let complaint = String::from_utf8_lossy(stderr);

    match complaint.lines().find(|line| !line.trim().is_empty()) {
        Some(complaint) => format!("opencode auth {word} refused: {}", complaint.trim()),
        None => format!("opencode auth {word} exited {status}"),
    }
}

/// Whether what `auth export` printed is an account with no login: the empty
/// list, however it is spaced.
///
/// Read of the shape rather than of the bytes, so that a release printing `[]`
/// on one line and one printing it over two read alike.
fn empty(credentials: &[u8]) -> bool {
    match serde_json::from_slice::<serde_json::Value>(credentials) {
        Ok(serde_json::Value::Array(held)) => held.is_empty(),

        // Anything else is handed to `import`, which is the half that judges
        // the shape: a release that prints a listing this does not recognise is
        // one whose own import still reads it.
        _ => credentials.iter().all(u8::is_ascii_whitespace),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The store an OpenCode account keeps its credentials in, with the one
    /// table this reads made the way opencode makes it.
    ///
    /// **opencode 2.3.0's own DDL**, copied off `.schema credential` on a store
    /// a real session wrote, so that a column moving under this is a failing
    /// test rather than an account that quietly reads as signed out. Nothing
    /// else of that schema: what the rest holds is opencode's business, and a
    /// fixture that copied it would claim to know more of it than this reads.
    async fn a_store(home: &Path) -> sqlx::SqlitePool {
        std::fs::create_dir_all(home.join(OPENCODE_DATA_INSIDE_HOME)).unwrap();

        let store = sqlx::SqlitePool::connect_with(
            SqliteConnectOptions::new()
                .filename(store_of(home))
                .create_if_missing(true)
                // The mode opencode keeps its own store in, which is what a
                // reader of it has to be able to read.
                .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal),
        )
        .await
        .unwrap();

        sqlx::raw_sql(
            "CREATE TABLE `credential` (
                 `id` text PRIMARY KEY,
                 `integration_id` text,
                 `label` text NOT NULL,
                 `value` text NOT NULL,
                 `connector_id` text,
                 `method_id` text,
                 `active` integer,
                 `time_created` integer NOT NULL,
                 `time_updated` integer NOT NULL
             );",
        )
        .execute(&store)
        .await
        .unwrap();

        store
    }

    /// An account holds a login when its store holds a `credential` row, and
    /// none when that table is empty — with no `auth.json` in sight, there
    /// being none anywhere on this line.
    #[tokio::test]
    async fn an_account_holds_a_login_by_the_credential_row_in_its_store() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();

        assert!(
            !holds_a_login(home).await,
            "an account that has never run a session has no store to hold one"
        );

        let store = a_store(home).await;

        assert!(
            !holds_a_login(home).await,
            "nor does one whose credential table is empty"
        );

        sqlx::query(
            "INSERT INTO credential
                 (id, integration_id, label, value, connector_id, method_id,
                  active, time_created, time_updated)
             VALUES (?, 'anthropic', 'work', ?, NULL, NULL, 1, 0, 0)",
        )
        .bind("cred_01")
        .bind(r#"{"type":"key","key":"the login"}"#)
        .execute(&store)
        .await
        .unwrap();

        assert!(
            holds_a_login(home).await,
            "and one with a row in it holds one"
        );
        assert!(
            !home.join(".local/share/opencode/auth.json").exists(),
            "with no auth.json in sight"
        );

        // And taken out again, which is what `opencode auth logout` leaves.
        sqlx::query("DELETE FROM credential")
            .execute(&store)
            .await
            .unwrap();

        assert!(
            !holds_a_login(home).await,
            "a login logged out of is a login gone"
        );

        store.close().await;
    }

    /// And the account **at rest** holds it too, which is the state a Profile
    /// list asks in.
    ///
    /// A session that has exited folds the write-ahead log back into the store
    /// and takes both siblings away — measured on Linux, and written down at
    /// [`crate::sandbox::root`] — so what the reader is handed is the one file.
    /// The test above keeps the writing pool open throughout and so never sees
    /// that: it proves the `SELECT` against a store somebody is holding, which
    /// is the one state no Profile list is ever in.
    ///
    /// What this pins is that a read-only open still reaches such a store. It
    /// does on the SQLite `sqlx` links, and not on every SQLite there is — see
    /// [`holds_a_login`].
    #[tokio::test]
    async fn an_account_at_rest_holds_the_login_its_last_session_left() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();

        let store = a_store(home).await;

        sqlx::query(
            "INSERT INTO credential
                 (id, integration_id, label, value, connector_id, method_id,
                  active, time_created, time_updated)
             VALUES ('cred_01', 'anthropic', 'work', '{}', NULL, NULL, 1, 0, 0)",
        )
        .execute(&store)
        .await
        .unwrap();

        // The last session of that account ending: the log folded back into
        // the store, and the store let go of.
        sqlx::raw_sql("PRAGMA wal_checkpoint(TRUNCATE);")
            .execute(&store)
            .await
            .unwrap();
        store.close().await;

        // And the account as that leaves it, made by **copying the one file**
        // rather than by taking the siblings away beside it. The same state,
        // and the only way to reach it that every platform allows: Windows
        // refuses to unlink a file something still holds, and whether SQLite
        // has let go of a `-wal` by the time a pool says it is closed is its
        // business rather than this test's.
        let resting = tempfile::tempdir().unwrap();
        let at = store_of(resting.path());

        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::copy(store_of(home), &at).unwrap();

        assert_eq!(
            std::fs::read_dir(at.parent().unwrap()).unwrap().count(),
            1,
            "the store is the one file an account at rest is left with"
        );
        assert!(
            holds_a_login(resting.path()).await,
            "and the login in it is still a login"
        );
    }

    /// And a store this build cannot make sense of says nothing of the kind:
    /// not a login, and not a refusal either.
    #[tokio::test]
    async fn a_store_whose_shape_this_build_does_not_know_reads_as_signed_out() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();

        std::fs::create_dir_all(home.join(OPENCODE_DATA_INSIDE_HOME)).unwrap();
        std::fs::write(store_of(home), b"not a database at all\n").unwrap();

        assert!(!holds_a_login(home).await);
    }

    /// A stand-in `opencode` that answers the two halves of a lend, keeping
    /// what it is given in a file under whichever data directory it is run with
    /// — the suite's stand-in for `credential` rows.
    ///
    /// It insists on `--standalone` and exits non-zero without it, because a
    /// lend that reached the machine's background service would read one
    /// account's credentials and write them into another.
    #[cfg(unix)]
    fn a_stand_in(at: &Path, refusing: bool) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let script = at.join("opencode");

        std::fs::write(
            &script,
            format!(
                r#"#!/bin/sh
{refuse}
held="$XDG_DATA_HOME/opencode/credentials-export.json"
case " $* " in *" --standalone "*) ;; *) echo 'no --standalone' >&2; exit 1;; esac

case "$1 $2" in
  "auth export") if [ -f "$held" ]; then cat "$held"; else printf '[]\n'; fi ;;
  "auth import") mkdir -p "$XDG_DATA_HOME/opencode"; cat > "$held" ;;
  *) echo "asked $*" >&2; exit 64 ;;
esac
"#,
                refuse = match refusing {
                    true => "echo 'Expected array' >&2; exit 1",
                    false => "",
                },
            ),
        )
        .unwrap();

        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        script
    }

    /// A lend is an export from one account and an import into the other, with
    /// nothing of the JSON left anywhere between them.
    #[cfg(unix)]
    #[test]
    fn a_lend_carries_the_credentials_from_one_account_into_the_other() {
        let dir = tempfile::tempdir().unwrap();
        let program = a_stand_in(dir.path(), false);

        let from = dir.path().join("account");
        let into = dir.path().join("root");
        let held = from.join(OPENCODE_DATA_INSIDE_HOME).join(KEPT);

        std::fs::create_dir_all(from.join(OPENCODE_DATA_INSIDE_HOME)).unwrap();
        std::fs::create_dir_all(&into).unwrap();
        std::fs::write(&held, CREDENTIALS).unwrap();

        assert!(lent(&program, &from, &into));
        assert_eq!(
            std::fs::read_to_string(into.join(OPENCODE_DATA_INSIDE_HOME).join(KEPT)).unwrap(),
            CREDENTIALS,
            "the credentials are in the other account's store",
        );

        // And back the other way, which is the ending: what the one that was
        // lent to has now is what goes home.
        std::fs::write(into.join(OPENCODE_DATA_INSIDE_HOME).join(KEPT), MADE).unwrap();

        assert!(lent(&program, &into, &from));
        assert_eq!(std::fs::read_to_string(&held).unwrap(), MADE);
    }

    /// An account with no login lends none, and that is not a failure: the
    /// empty list is nothing to import.
    #[cfg(unix)]
    #[test]
    fn an_account_with_no_login_lends_none() {
        let dir = tempfile::tempdir().unwrap();
        let program = a_stand_in(dir.path(), false);

        let from = dir.path().join("account");
        let into = dir.path().join("root");

        std::fs::create_dir_all(from.join(OPENCODE_DATA_INSIDE_HOME)).unwrap();
        std::fs::create_dir_all(&into).unwrap();

        assert!(!lent(&program, &from, &into));
        assert!(!into.join(OPENCODE_DATA_INSIDE_HOME).join(KEPT).exists());
    }

    /// And a harness that refuses lends none either, which is a session that
    /// starts signed out rather than one refused.
    #[cfg(unix)]
    #[test]
    fn a_harness_that_refuses_lends_none_and_nothing_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let program = a_stand_in(dir.path(), true);

        let from = dir.path().join("account");
        let into = dir.path().join("root");

        std::fs::create_dir_all(from.join(OPENCODE_DATA_INSIDE_HOME)).unwrap();
        std::fs::create_dir_all(&into).unwrap();

        assert!(!lent(&program, &from, &into));
    }

    /// Where the stand-in above keeps what it is given, and the two JSON
    /// listings these move about.
    #[cfg(unix)]
    const KEPT: &str = "credentials-export.json";
    #[cfg(unix)]
    const CREDENTIALS: &str = r#"[{"id":"cred_01","integrationID":"anthropic","label":"work","active":true,"value":{"type":"key","key":"the login"}}]"#;
    #[cfg(unix)]
    const MADE: &str = r#"[{"id":"cred_02","integrationID":"opencode","label":"made inside","active":true,"value":{"type":"key","key":"logged in inside"}}]"#;

    #[test]
    fn an_empty_export_is_an_account_with_no_login() {
        assert!(empty(b"[]"));
        assert!(empty(b"[]\n"));
        assert!(empty(b"[\n]\n"));
        assert!(empty(b""), "and a release that printed nothing at all");
    }

    #[test]
    fn an_export_holding_a_credential_is_a_login_to_lend() {
        assert!(!empty(
            br#"[{"id":"cred_1","integrationID":"anthropic","label":"work","active":true,
                  "value":{"type":"key","key":"the secret"}}]"#
        ));
    }

    #[test]
    fn a_listing_this_build_does_not_recognise_is_handed_on_rather_than_dropped() {
        assert!(
            !empty(b"{\"credentials\": []}"),
            "a shape this does not read is import's to judge",
        );
    }

    #[test]
    fn the_account_is_said_as_the_two_directories_opencode_joins_its_name_onto() {
        let home = Path::new("/accounts/work");

        assert_eq!(
            base(home, OPENCODE_CONFIG_INSIDE_HOME),
            Path::new("/accounts/work/.config"),
        );
        assert_eq!(
            base(home, OPENCODE_DATA_INSIDE_HOME),
            Path::new("/accounts/work/.local/share"),
        );
    }

    #[test]
    fn the_store_is_the_file_name_verkstead_pinned() {
        assert_eq!(
            store_of(Path::new("/accounts/work")),
            Path::new("/accounts/work/.local/share/opencode/opencode.db"),
        );
    }

    #[test]
    fn a_refusal_says_the_complaint_and_carries_nothing_of_the_input() {
        assert_eq!(
            complained("import", b"Expected array\n  at [0][\"value\"]\n", "exit 1"),
            "opencode auth import refused: Expected array",
        );
    }

    #[test]
    fn a_run_that_complained_about_nothing_is_said_as_its_status() {
        assert_eq!(
            complained("export", b"", "exit status: 1"),
            "opencode auth export exited exit status: 1",
        );
    }
}

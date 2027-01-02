//! The one-time rewrites a database written by an older Verkstead needs, run as
//! it is opened.
//!
//! Every other schema statement here is a `CREATE TABLE IF NOT EXISTS`: the
//! shape is declared, and a database that already has it is left alone. What
//! lives in this module is the other kind — a rewrite of rows that are already
//! there, run once because the thing they described has been replaced by
//! something else.
//!
//! And three of them are about a Conversation ending on more than one pull
//! request: what a fix session was counted against, what a settled suite was
//! about, and which pull request a comment somebody was sent to deal with was
//! left on, are all a pull request's rather than a Conversation's now.
//!
//! And six are about one repository holding more than one — a **stack**, whose
//! pull requests are a chain of branches each based on the one below. What was
//! keyed by the repository is keyed by the pull request: the record of what was
//! opened, how its checks are getting on, whether GitHub can merge it, where it
//! has got to, what a wrap-up has settled about it, and what its checks have been
//! given. The first of the six brings the head branch with it, a fact GitHub told
//! Verkstead that nothing used to write down.
//!
//! Two of them are a `NOT NULL` going away, which SQLite cannot do in place at
//! all: an Agent Profile may go unnamed now, and so may the record of what a
//! session ran under, so each table is rebuilt beside itself with the rows
//! copied across.
//!
//! And a third is a `UNIQUE` going the same way, for the same reason and by the
//! same recipe: two devices of a cluster may call an account the same thing, so
//! a Profile's name is unique among *this* device's own rows and the rule is a
//! partial index, which a column constraint cannot be.
//!
//! And a fourth is a key changing type: a Profile is named by a uuid rather
//! than by its integer (ADR-0028), so `profiles` and everything that names one
//! are rewritten in one go — see [`profiles_that_were_numbered_here`]. Like the
//! ranks below, half of it is the serve's: which device a Profile was minted
//! on, and the account mirrors on disk named by the integer.
//!
//! Eleven of them are a column arriving rather than rows moving between tables —
//! the branch name somebody settled on, whether a branch is still waiting to
//! be named, whether a session is idling on a stored
//! ask, the branch a Conversation's base was resolved through, whether a commit
//! is a merge, which Answer an attached file was put on, whether a Profile
//! shares its account's memory, the question a half-written steer would open
//! an investigation on, the branch a recorded pull request merges into,
//! which stage of its roadmap a stage Conversation is, and where a Conversation
//! sits in the sidebar — which is the same kind of one-time rewrite: the rows
//! already there are given the value that says what was true of them before the
//! column existed.
//!
//! **And one of the eleven is filled from outside this run**, which makes it the
//! only rewrite here that is not finished by the time a database is open: a Rank
//! carries the device that issued it (ADR-0020, *Ranks*), and the device
//! identity is read out of the very pool this is running inside — so nothing in
//! here can know the id. The column arrives empty at the open like any other,
//! and [`rank_the_conversations`] is what fills it, taking the id and called by
//! the serve once the identity is issued and before any route is answered.
//!
//! **And it is the one rewrite that takes a table away.** The places the sidebar
//! used to be ordered by are what those ranks are computed from, so `placements`
//! is dropped in the same transaction that reads it — which is why that drop
//! lives over there rather than here: this module runs at the open and that one
//! runs at the serve, so a drop here would be a drop before the read.
//!
//! **And one rewrite here is about no column of this module's at all.** The
//! **birth key** every Conversation carries arrives as a table of its own, which
//! a `CREATE TABLE IF NOT EXISTS` declares over in [`super::births`] — but the
//! rows already there still have to be given the key that says what was true of
//! them before it existed, and that key names a device. So
//! [`stamp_the_births`] sits beside [`rank_the_conversations`] and is called the
//! same way, for the same reason and at the same moment.
//!
//! **And one goes the other way, taking columns into a table**: a
//! Conversation's roles are its Process's rather than Verkstead's three
//! (ADR-0030, *Process*), so the three Profile columns that held its Pairings
//! become rows keyed by the role's name — see [`pairings_that_were_columns`],
//! which runs last because the rewrites above it still name those columns.
//!
//! [`record_the_repo_authors`] is the third of that kind: the uuid every
//! Repo is recorded as is minted in `config.yaml`, which nothing
//! here can see, so the serve hands it in once the settings files are moved.
//!
//! Each is written to be safe against a database that has already had it, and
//! what says whether there is anything to do is the presence of what it
//! rewrites rather than a version number kept somewhere. So a database opened
//! twice is rewritten once, and one made from scratch this morning has nothing
//! here to do at all.

use anyhow::{Context, Result, bail};
use sqlx::SqlitePool;

use super::conversations::State;
use super::stops::Decision;

/// Run whatever this database still needs, in the order it needs them.
pub(crate) async fn apply(pool: &SqlitePool) -> Result<()> {
    stops_recorded_the_old_way(pool).await?;
    conversations_that_were_aborted(pool).await?;
    commits_that_named_no_repo(pool).await?;
    pull_requests_that_named_no_repo(pool).await?;
    fix_attempts_that_named_no_repo(pool).await?;
    settlements_that_named_no_pull_request(pool).await?;
    addressed_comments_that_named_no_pull_request(pool).await?;
    conversations_whose_branch_name_had_no_owner(pool).await?;
    conversations_whose_branch_nobody_was_naming(pool).await?;
    stored_asks_nobody_was_idling_on(pool).await?;
    conversations_that_recorded_no_base_branch(pool).await?;
    commits_that_never_said_they_were_merges(pool).await?;
    attached_files_that_named_no_answer(pool).await?;
    conversations_that_had_no_rank(pool).await?;
    profiles_that_had_to_be_named(pool).await?;
    sessions_that_had_to_name_a_profile(pool).await?;
    profiles_that_had_no_memory_switch(pool).await?;
    pending_steers_that_had_no_investigation(pool).await?;
    pull_requests_that_were_one_per_repository(pool).await?;
    check_rollups_that_named_no_pull_request(pool).await?;
    merges_that_named_no_pull_request(pool).await?;
    standings_that_named_no_pull_request(pool).await?;
    settlements_that_were_one_per_repository(pool).await?;
    fix_attempts_that_were_one_per_repository(pool).await?;
    fix_attempts_that_named_no_head(pool).await?;
    pull_requests_that_named_no_base_branch(pool).await?;
    stages_that_never_said_which_one_they_were(pool).await?;
    memos_left_before_there_were_titles(pool).await?;
    previews_suggested_before_there_were_descriptions(pool).await?;
    profiles_whose_name_was_unique_everywhere(pool).await?;
    author_mirrors_that_are_records_now(pool).await?;
    profiles_that_were_numbered_here(pool).await?;
    profiles_that_are_records_now(pool).await?;
    profile_mirrors_that_are_records_now(pool).await?;
    pairings_that_were_columns(pool).await
}

/// Move the three Pairing columns of `conversations` into
/// `conversation_pairings`, keyed by the **role's name**, and take them away.
///
/// A Conversation's roles are its Process's (ADR-0030, *Process*), and a plugin
/// may name one nobody here has used before — so which roles a Conversation has
/// settled something about is a set of rows rather than a set of columns. The
/// three Verkstead knows are written in under the words they were always stored
/// under, `grilling`, `implementation` and `review`, which are the words
/// `pairing_models` and `skipped_roles` have held beside them all along: nothing
/// a picker draws changes, and nothing else in the database is rewritten.
///
/// **Last of the rewrites**, because the ones above it name those columns while
/// they are still there — see [`profiles_made_records`], which takes their
/// foreign keys off.
///
/// **A column that is not there is nothing to move**, which is what covers a
/// database written before there was a Review role at all: it has two of the
/// three, each moved in, and its review reads as nothing picked — exactly what
/// the column that used to be added for it held. What such a Conversation's
/// review runs under is still the building Pairing, decided above the store.
///
/// Safe to run twice: what says whether there is anything to do is the columns
/// still being on the table, and after the first run none of them is.
async fn pairings_that_were_columns(pool: &SqlitePool) -> Result<()> {
    const COLUMNS: [(&str, &str); 3] = [
        ("grilling_profile_id", "grilling"),
        ("implementation_profile_id", "implementation"),
        ("review_profile_id", "review"),
    ];

    let mut tx = super::writing(pool, "moving the Pairing columns into their own table").await?;

    for (column, role) in COLUMNS {
        let there: Option<(i64,)> =
            sqlx::query_as("SELECT 1 FROM pragma_table_info('conversations') WHERE name = ?")
                .bind(column)
                .fetch_optional(&mut *tx)
                .await
                .with_context(|| {
                    format!("looking at whether conversations.{column} is still there")
                })?;

        if there.is_none() {
            continue;
        }

        sqlx::query(&format!(
            "INSERT INTO conversation_pairings (conversation_id, role, profile_id)
             SELECT id, ?, {column} FROM conversations WHERE {column} IS NOT NULL
             ON CONFLICT (conversation_id, role) DO NOTHING"
        ))
        .bind(role)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("moving conversations.{column} into its own table"))?;

        sqlx::query(&format!("ALTER TABLE conversations DROP COLUMN {column}"))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("taking conversations.{column} away"))?;
    }

    tx.commit()
        .await
        .context("moving the Pairing columns into their own table")
}

/// Make every Agent Profile of this device's own a **Replicated record**, its
/// account's paths **this device's binding** of it (ADR-0028), and take the
/// foreign keys off everything that names one.
///
/// **The foreign keys go** because a record is nobody's to cascade from: the
/// three Pairing columns of a Conversation, a half-written steer's and the
/// Repo's memory of its last Pairing named `profiles(id)`, and a Profile that
/// is a record is no row there. The columns keep their uuids — the same ones,
/// since a record is taken up under the uuid its row carried — so every
/// Pairing draws the Profile it drew. A column is put beside itself, filled and
/// put in its place, as the uuid rewrite above did; `repo_pairings`, whose
/// column cannot be null, is rebuilt beside itself.
///
/// **The take-up** is `profiles::take_up`, once — what says it has been is
/// the facility's own `replicated_taken_up`. The mirrors stay rows of
/// `profiles` for the step after — see
/// [`profile_mirrors_that_are_records_now`].
///
/// Foreign keys off on the one connection, for the reason the rebuilds above
/// say. Safe to run twice: what says whether there is anything to do is a
/// foreign key still naming `profiles` and the kind not yet taken up.
async fn profiles_that_are_records_now(pool: &SqlitePool) -> Result<()> {
    let mut conn = pool
        .acquire()
        .await
        .context("making the Profiles records")?;

    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .context("holding the foreign keys off while the Profiles become records")?;

    let made = profiles_made_records(&mut conn).await;

    let restored = sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .context("putting the foreign keys back on");

    made?;
    restored?;

    Ok(())
}

/// Write every **Profile mirror** held under its home's uuid down as a record
/// of that uuid and its home's binding, stamped older than anything, and take
/// the row away (ADR-0028) — see `profiles::mirrors_written_down`. A mirror
/// held from before the uuids stays a row, provisional, until its home's
/// records arrive to bridge it by.
///
/// Safe to run twice: what says whether there is anything to do is such a row
/// being there, and after the first run none is.
async fn profile_mirrors_that_are_records_now(pool: &SqlitePool) -> Result<()> {
    let mut tx = super::writing(pool, "writing the Profile mirrors down as records").await?;

    super::profiles::mirrors_written_down(&mut tx).await?;

    tx.commit()
        .await
        .context("writing the Profile mirrors down as records")
}

/// That rewrite, in one transaction on the connection whose foreign keys are
/// off.
async fn profiles_made_records(conn: &mut sqlx::SqliteConnection) -> Result<()> {
    use sqlx::Connection;

    let mut tx = conn
        .begin_with("BEGIN IMMEDIATE")
        .await
        .context("making the Profiles records")?;

    for (table, column) in [
        ("conversations", "grilling_profile_id"),
        ("conversations", "implementation_profile_id"),
        ("conversations", "review_profile_id"),
        ("pending_steers", "profile_id"),
    ] {
        let referenced: Option<(i64,)> = sqlx::query_as(&format!(
            "SELECT 1 FROM pragma_foreign_key_list('{table}')
             WHERE \"table\" = 'profiles' AND \"from\" = ?"
        ))
        .bind(column)
        .fetch_optional(&mut *tx)
        .await
        .with_context(|| format!("looking at whether {table}.{column} names profiles(id)"))?;

        if referenced.is_none() {
            continue;
        }

        for statement in [
            format!("ALTER TABLE {table} ADD COLUMN {column}_unkeyed TEXT"),
            format!("UPDATE {table} SET {column}_unkeyed = {column}"),
            format!("ALTER TABLE {table} DROP COLUMN {column}"),
            format!("ALTER TABLE {table} RENAME COLUMN {column}_unkeyed TO {column}"),
        ] {
            sqlx::query(&statement)
                .execute(&mut *tx)
                .await
                .with_context(|| format!("taking the foreign key off {table}.{column}"))?;
        }
    }

    let referenced: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM pragma_foreign_key_list('repo_pairings') WHERE \"table\" = 'profiles'",
    )
    .fetch_optional(&mut *tx)
    .await
    .context("looking at whether repo_pairings names profiles(id)")?;

    if referenced.is_some() {
        for statement in [
            "CREATE TABLE repo_pairings_unkeyed (
                 repo_id    INTEGER NOT NULL REFERENCES repos(id),
                 role       TEXT NOT NULL,
                 profile_id TEXT NOT NULL,
                 model      TEXT NOT NULL,
                 PRIMARY KEY (repo_id, role)
             ) STRICT",
            "INSERT INTO repo_pairings_unkeyed (repo_id, role, profile_id, model)
             SELECT repo_id, role, profile_id, model FROM repo_pairings",
            "DROP TABLE repo_pairings",
            "ALTER TABLE repo_pairings_unkeyed RENAME TO repo_pairings",
        ] {
            sqlx::query(statement)
                .execute(&mut *tx)
                .await
                .context("taking the foreign key off repo_pairings")?;
        }
    }

    let taken_up: Option<(String,)> =
        sqlx::query_as("SELECT kind FROM replicated_taken_up WHERE kind = 'profiles'")
            .fetch_optional(&mut *tx)
            .await
            .context("reading whether the Profiles have been taken up")?;

    if taken_up.is_none() {
        super::profiles::take_up(&mut tx).await?;
    }

    let dangling: (i64,) = sqlx::query_as("SELECT count(*) FROM pragma_foreign_key_check")
        .fetch_one(&mut *tx)
        .await
        .context("checking that nothing was left naming a row that is not there")?;

    if dangling.0 != 0 {
        bail!(
            "making the Profiles records left {} rows naming a row that is not there",
            dangling.0
        );
    }

    tx.commit().await.context("making the Profiles records")
}

/// Name every Agent Profile by a **uuid** rather than by its local integer id,
/// and convert everything that names one (ADR-0028).
///
/// **Each row is given a uuid of this device's minting**: one of this device's
/// own for good, and a mirror provisionally — its home will publish the uuid it
/// minted for the same Profile, and the bridge rewrites the provisional one to
/// that. Either way every Pairing is already a uuid. One of this device's own
/// keeps the integer it had as where it was minted, the device half of that
/// pair arriving at the serve — see [`stamp_the_profiles`]; a mirror keeps the
/// device it is at home on and the integer it had there, which is the same
/// pair said from this side.
///
/// **Every reference follows in the one transaction**: the three Pairing
/// columns of a Conversation and the Profile a signed-out stop is waiting on,
/// the Repo's memory of its last Pairing, a half-written steer, every recorded
/// steer, and the two tables hung off `profiles`. The tables the Profile id
/// was a key of — `profiles`, its two children and `repo_pairings`, whose
/// column cannot be null — are rebuilt the way the rewrites above rebuild one;
/// a column that is one of many on a big table is added beside the old one as
/// text, filled, and put in its place, which SQLite does in place.
///
/// **And the old integers are kept in a table of their own** — see
/// [`renumbered_profiles`] — because a mirror's account is a directory under
/// the Data Directory named by the id, and only the serve can move it.
///
/// Foreign keys off on the one connection, for the reason the rebuild above
/// says, and checked before the commit.
///
/// Safe to run twice: what says whether there is anything to do is the id
/// still being an integer, and after the first run it is text.
async fn profiles_that_were_numbered_here(pool: &SqlitePool) -> Result<()> {
    let kind: Option<(String,)> =
        sqlx::query_as("SELECT type FROM pragma_table_info('profiles') WHERE name = 'id'")
            .fetch_optional(pool)
            .await
            .context("looking at whether a Profile is still numbered")?;

    if kind.is_none_or(|(kind,)| !kind.eq_ignore_ascii_case("INTEGER")) {
        return Ok(());
    }

    // The columns the rebuild carries across, asked for once more for the
    // reason the rewrite above asks for them: a database old enough has had
    // them stripped by an earlier rebuild.
    super::profiles::mirror_columns(pool).await?;
    super::profiles::home_login_column(pool).await?;

    let mut conn = pool
        .acquire()
        .await
        .context("naming every Profile by a uuid")?;

    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .context("holding the foreign keys off while the Profiles are renumbered")?;

    let rebuilt = renumber_profiles(&mut conn).await;

    // However that went, for the reason the rebuilds above put it back.
    let restored = sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .context("putting the foreign keys back on");

    rebuilt?;
    restored?;

    Ok(())
}

/// That rewrite, in one transaction on the connection whose foreign keys are
/// off.
async fn renumber_profiles(conn: &mut sqlx::SqliteConnection) -> Result<()> {
    use sqlx::Connection;

    let mut tx = conn
        .begin_with("BEGIN IMMEDIATE")
        .await
        .context("naming every Profile by a uuid")?;

    // Which uuid each integer became, minted here once per row. Declared by
    // [`super::profiles::apply_schema`] too, so it is there to be read on a
    // database that never needed this.
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS profiles_renumbered (
             was  INTEGER PRIMARY KEY,
             uuid TEXT NOT NULL
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the table that says which uuid each Profile became")?;

    sqlx::query(&format!(
        "INSERT INTO profiles_renumbered (was, uuid)
         SELECT id, {} FROM profiles",
        super::profiles::MINTED_UUID,
    ))
    .execute(&mut *tx)
    .await
    .context("minting a uuid for every saved Profile")?;

    // The shape written out rather than borrowed, for the reason every rewrite
    // here gives.
    sqlx::query(
        "CREATE TABLE profiles_by_uuid (
             id          TEXT PRIMARY KEY,
             name        TEXT,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL,
             memory      INTEGER NOT NULL DEFAULT 1,
             home_device TEXT,
             home_id     INTEGER,
             home_login  INTEGER,
             minted_on   TEXT,
             minted_id   INTEGER
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the profiles table over to be keyed by a uuid")?;

    // In the order they were numbered, which is the order the rows are read
    // back in where two sort alike.
    sqlx::query(
        "INSERT INTO profiles_by_uuid
             (id, name, claude_dir, config_file, model, agent_type, memory, home_device, home_id,
              home_login, minted_on, minted_id)
         SELECT r.uuid, p.name, p.claude_dir, p.config_file, p.model, p.agent_type, p.memory,
                p.home_device, p.home_id, p.home_login, NULL,
                CASE WHEN p.home_device IS NULL THEN p.id END
         FROM profiles p JOIN profiles_renumbered r ON r.was = p.id
         ORDER BY p.id",
    )
    .execute(&mut *tx)
    .await
    .context("carrying the saved Profiles across under their uuids")?;

    // The two tables hung off a Profile, and the Repo's memory, whose Profile
    // column is a key or cannot be null: rebuilt beside themselves.
    for (table, shape, columns) in [
        (
            "profile_models",
            "profile_id TEXT NOT NULL REFERENCES profiles(id),
             position   INTEGER NOT NULL,
             model      TEXT NOT NULL,
             PRIMARY KEY (profile_id, position)",
            "position, model",
        ),
        (
            "profile_homes",
            "profile_id TEXT PRIMARY KEY REFERENCES profiles(id),
             home       TEXT NOT NULL",
            "home",
        ),
        (
            "repo_pairings",
            "repo_id    INTEGER NOT NULL REFERENCES repos(id),
             role       TEXT NOT NULL,
             profile_id TEXT NOT NULL REFERENCES profiles(id),
             model      TEXT NOT NULL,
             PRIMARY KEY (repo_id, role)",
            "repo_id, role, model",
        ),
    ] {
        sqlx::query(&format!("CREATE TABLE {table}_by_uuid ({shape}) STRICT"))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("making the {table} table over to name a Profile by uuid"))?;

        let carried = columns
            .split(", ")
            .map(|column| format!("t.{column}"))
            .collect::<Vec<_>>()
            .join(", ");

        sqlx::query(&format!(
            "INSERT INTO {table}_by_uuid (profile_id, {columns})
             SELECT r.uuid, {carried}
             FROM {table} t JOIN profiles_renumbered r ON r.was = t.profile_id"
        ))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("carrying the {table} across"))?;

        sqlx::query(&format!("DROP TABLE {table}"))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("taking away the {table} table as it was"))?;

        sqlx::query(&format!("ALTER TABLE {table}_by_uuid RENAME TO {table}"))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("putting the rebuilt {table} table where the old one was"))?;
    }

    // And a column that is one of many on a big table: a text column beside
    // it, filled, then put in its place. A Profile the integer named and no
    // row is any more — a recorded steer's, which has no foreign key — lands
    // empty, which is what that steer drew already.
    for (table, column, references) in [
        ("conversations", "grilling_profile_id", true),
        ("conversations", "implementation_profile_id", true),
        ("conversations", "review_profile_id", true),
        ("conversations", "stopped_signed_out", false),
        ("pending_steers", "profile_id", true),
        ("steers", "profile_id", false),
    ] {
        let kind: Option<(String,)> = sqlx::query_as(&format!(
            "SELECT type FROM pragma_table_info('{table}') WHERE name = ?"
        ))
        .bind(column)
        .fetch_optional(&mut *tx)
        .await
        .with_context(|| format!("looking at the {table} table's {column} column"))?;

        if kind.is_none_or(|(kind,)| !kind.eq_ignore_ascii_case("INTEGER")) {
            continue;
        }

        let constraint = if references {
            " REFERENCES profiles(id)"
        } else {
            ""
        };

        for statement in [
            format!("ALTER TABLE {table} ADD COLUMN {column}_by_uuid TEXT{constraint}"),
            format!(
                "UPDATE {table} SET {column}_by_uuid =
                     (SELECT uuid FROM profiles_renumbered WHERE was = {table}.{column})
                 WHERE {column} IS NOT NULL"
            ),
            format!("ALTER TABLE {table} DROP COLUMN {column}"),
            format!("ALTER TABLE {table} RENAME COLUMN {column}_by_uuid TO {column}"),
        ] {
            sqlx::query(&statement)
                .execute(&mut *tx)
                .await
                .with_context(|| format!("naming a Profile by uuid in {table}.{column}"))?;
        }
    }

    sqlx::query("DROP TABLE profiles")
        .execute(&mut *tx)
        .await
        .context("taking away the profiles table as it was")?;

    sqlx::query("ALTER TABLE profiles_by_uuid RENAME TO profiles")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt profiles table where the old one was")?;

    // The drop took the indexes with it, and `apply_schema` has already run
    // this start — so they are made again here, for the reason the rebuild
    // above makes its own.
    for (index, over) in [
        ("profiles_named_here", "(name) WHERE home_device IS NULL"),
        (
            "profiles_one_unnamed_here_per_agent",
            "(agent_type) WHERE name IS NULL AND home_device IS NULL",
        ),
        (
            "profiles_one_mirror_per_home",
            "(home_device, home_id) WHERE home_device IS NOT NULL",
        ),
    ] {
        sqlx::query(&format!(
            "CREATE UNIQUE INDEX IF NOT EXISTS {index} ON profiles {over}",
        ))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("putting the {index} index back on the rebuilt table"))?;
    }

    let dangling: (i64,) = sqlx::query_as("SELECT count(*) FROM pragma_foreign_key_check")
        .fetch_one(&mut *tx)
        .await
        .context("checking that nothing was left naming a Profile that is not there")?;

    if dangling.0 != 0 {
        bail!(
            "naming the Profiles by uuid left {} rows naming a Profile that is not there",
            dangling.0
        );
    }

    tx.commit().await.context("naming every Profile by a uuid")
}

/// Say which device this one is, to the Profiles: the device half of
/// [`super::Profile::minted`], and the device every record and binding taken
/// up or written before the serve said so was written by — which nothing in
/// [`apply`] can know. See `profiles::this_device_is`.
///
/// **The same shape as [`stamp_the_births`], and for its reason**: the device
/// identity is read out of the very pool an open runs on, so the serve calls
/// this once the identity is issued and before any route is answered.
///
/// Safe to run twice: what is said already is left alone.
pub async fn stamp_the_profiles(pool: &SqlitePool, device: &str) -> Result<()> {
    let mut tx = super::writing(pool, "saying which device the Profiles are on").await?;

    super::profiles::this_device_is(&mut tx, device).await?;

    tx.commit()
        .await
        .context("saying which device the Profiles are on")
}

/// Every Profile the switch to uuids renumbered whose integer still has
/// something named by it outside the database: the integer it had, and the
/// uuid it is now.
///
/// What the serve reads to move each mirror's account directory under the
/// Data Directory from the one to the other, and then lets go of with
/// [`renumbering_done`]. Empty on a database that never had an integer.
pub async fn renumbered_profiles(pool: &SqlitePool) -> Result<Vec<(i64, String)>> {
    sqlx::query_as("SELECT was, uuid FROM profiles_renumbered ORDER BY was")
        .fetch_all(pool)
        .await
        .context("reading which uuid each Profile numbered before them became")
}

/// And let go of one, once what was named by its integer has been moved.
pub async fn renumbering_done(pool: &SqlitePool, was: i64) -> Result<()> {
    sqlx::query("DELETE FROM profiles_renumbered WHERE was = ?")
        .bind(was)
        .execute(pool)
        .await
        .with_context(|| format!("letting go of what Profile {was} was renumbered to"))?;

    Ok(())
}

/// Write every **Author mirror** this device held down as a record of the
/// same uuid, stamped older than anything, and take the `author_mirrors` table
/// away (ADR-0028).
///
/// **Stamped older than anything** — at the epoch, by the device it was at
/// home on — so that the real record wins the first pull of any member that
/// holds it, and until then the Author is on the one list under the uuid a
/// Repo here records. A uuid already held as a record is left as it is: that
/// record was written by somebody. The fields are what a mirror held, a name
/// left empty being none.
///
/// Safe to run twice: what says whether there is anything to do is the table
/// being there, and after the first run it is not.
async fn author_mirrors_that_are_records_now(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind("author_mirrors")
            .fetch_optional(pool)
            .await
            .context("looking for the Author mirrors")?;

    if there.is_none() {
        return Ok(());
    }

    let mut tx = super::writing(pool, "writing the Author mirrors down as records").await?;

    sqlx::query(
        "INSERT INTO replicated (kind, uuid, updated_at, deleted_at, written_by, body)
         SELECT 'authors', id, 0, NULL, home_device,
                json_object(
                    'display_name', NULLIF(display_name, ''),
                    'name', NULLIF(name, ''),
                    'email', NULLIF(email, ''),
                    'holds_token', json(CASE WHEN holds_token THEN 'true' ELSE 'false' END)
                )
         FROM author_mirrors
         ORDER BY home_device, id
         ON CONFLICT (kind, uuid) DO NOTHING",
    )
    .execute(&mut *tx)
    .await
    .context("writing the Author mirrors down as records")?;

    sqlx::query("DROP TABLE author_mirrors")
        .execute(&mut *tx)
        .await
        .context("taking the Author mirrors away")?;

    tx.commit()
        .await
        .context("writing the Author mirrors down as records")
}

/// Give every Memo left before a session named its Memo the column that holds
/// the title (ADR-0023, *a memo has a title*).
///
/// Nobody has one: the title arrives with the column, and every row this
/// reaches was left as markdown alone. So the column's own emptiness is the
/// whole of the rewrite and there is no `UPDATE` under it — the card stands the
/// body's first line in for a title it was never given, rather than a title
/// being invented here. See [`super::memos::Memo::title`].
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn memos_left_before_there_were_titles(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('memos') WHERE name = ?")
            .bind("title")
            .fetch_optional(pool)
            .await
            .context("looking for whether a Memo has a title")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE memos ADD COLUMN title TEXT")
        .execute(pool)
        .await
        .context("giving the Memos left before this a title to have")?;

    Ok(())
}

/// Give every Preview suggested before a session could describe one the
/// column that holds the description (ADR-0024).
///
/// Nobody has one: the description arrives with the column, and every row this
/// reaches was suggested as a title and a command alone. So the column's own
/// emptiness is the whole of the rewrite, and its card holds the command alone,
/// as it did.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn previews_suggested_before_there_were_descriptions(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('previews') WHERE name = ?")
            .bind("description")
            .fetch_optional(pool)
            .await
            .context("looking for whether a Preview has a description")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE previews ADD COLUMN description TEXT")
        .execute(pool)
        .await
        .context("giving the Previews suggested before this a description to have")?;

    Ok(())
}

/// Give every stage recorded before Verkstead wrote down *which* stage it was
/// the column that holds the label.
///
/// Nobody has one: the label arrives with the column, and every row this reaches
/// was written when the record held the roadmap alone. So the column's own
/// emptiness is the whole of the rewrite and there is no `UPDATE` under it —
/// which is the record saying what is true. The label is not worked out from the
/// branch the stage was worked on, here or anywhere: a name guessed off a branch
/// is the guess this record exists to stop, and a stage with no label is read as
/// one Verkstead never wrote a label for. See
/// [`super::conversations::StageOf::stage`], which is where the empty slot is
/// read back, and what else it can mean.
///
/// A column arriving on a `STRICT` table rather than a table of its own beside
/// it, which is the choice this module is what makes possible: `ALTER TABLE ...
/// ADD COLUMN` is something SQLite will do in place, and `stage_roadmaps` is
/// already keyed on the Conversation and already says *this one is a stage of
/// something*.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn stages_that_never_said_which_one_they_were(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('stage_roadmaps') WHERE name = ?")
            .bind("stage")
            .fetch_optional(pool)
            .await
            .context("looking for which stage of its roadmap a stage Conversation is")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE stage_roadmaps ADD COLUMN stage TEXT")
        .execute(pool)
        .await
        .context("giving the stages recorded before this a stage to have been")?;

    Ok(())
}

/// Give every pull request recorded before the chain was worth reading the
/// column that holds the branch it merges into.
///
/// Nobody has one: the base arrives with the column, and every row this reaches
/// was recorded when a repository held one pull request and there was nothing
/// above or below it to sit on. So the column's own default is the whole of the
/// rewrite and there is no `UPDATE` under it — which is the record saying what
/// is true. A wrap-up whose rows do not say what sits on what is read in the
/// order they were recorded in, which is the order everything had before there
/// were stacks; see [`super::stack`].
///
/// A column arriving rather than a rebuild, unlike the six above it: nothing
/// about the table's own rule changes, and `ALTER TABLE ... ADD COLUMN` is
/// something SQLite will do in place.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn pull_requests_that_named_no_base_branch(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('pull_requests') WHERE name = ?")
            .bind("base_branch")
            .fetch_optional(pool)
            .await
            .context("looking for the branch a recorded pull request merges into")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE pull_requests ADD COLUMN base_branch TEXT")
        .execute(pool)
        .await
        .context("giving the pull requests recorded before this a base branch to have named")?;

    Ok(())
}

/// Let two devices call an account the same thing: rebuild `profiles` without
/// the `UNIQUE` on the name column, the rule having become this device's own
/// rows'.
///
/// A member's Profile is written down here as a **mirror** — an ordinary row
/// marked with the device it is at home on — and two machines each holding an
/// account called `work`, or each holding the one unnamed Claude account, are
/// two rows this table has to take. So the rule is a partial index over the rows
/// with no home device on them, which a column constraint cannot be; and SQLite
/// cannot drop a column constraint in place, the index behind it being one it
/// made rather than one anybody named.
///
/// The same recipe as [`profiles_that_had_to_be_named`], for the same reason and
/// with the same care: foreign keys off on the one connection, the rebuild in a
/// transaction, `foreign_key_check` before the commit, and the pragma back on
/// however it went. The ids are copied rather than reassigned, so every row that
/// named a Profile still names the same one.
///
/// **Every saved Profile keeps its name and stays this device's own.** Nothing
/// here writes a home device: the rows come across as they stand, and what
/// changes is only what the table is allowed to hold beside them from now on.
///
/// The partial indexes are made by [`super::profiles::apply_schema`], which runs
/// before this and again on every start after it — so what is left here is the
/// rebuild itself and putting the three of them back on the table it made.
///
/// Safe to run twice: what says whether there is anything to do is the table
/// still carrying an index of SQLite's own making, and after the first run it
/// carries none.
async fn profiles_whose_name_was_unique_everywhere(pool: &SqlitePool) -> Result<()> {
    // `origin = 'u'` is an index SQLite made for a `UNIQUE` on a column, which
    // is the one thing this rewrite is about: the three partial rules are
    // `origin = 'c'`, having been created by name.
    let implicit: (i64,) =
        sqlx::query_as("SELECT count(*) FROM pragma_index_list('profiles') WHERE origin = 'u'")
            .fetch_one(pool)
            .await
            .context("looking at whether a Profile's name is unique across every device")?;

    if implicit.0 == 0 {
        return Ok(());
    }

    // And the three columns the rebuild carries across, which a database old
    // enough to have needed the rewrite above no longer has: that one remade the
    // table in the shape it had before any of them existed, undoing what
    // `apply_schema` had just added. Asked for again here rather than once at
    // the start, because this is the last hand the table passes through — so a
    // column is added where it is missing and the rebuild below keeps it,
    // rather than being dropped here and added again afterwards.
    super::profiles::mirror_columns(pool).await?;
    super::profiles::home_login_column(pool).await?;

    let mut conn = pool
        .acquire()
        .await
        .context("letting two devices call an account the same thing")?;

    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .context("holding the foreign keys off while the profiles table is rebuilt")?;

    let rebuilt = rebuild_profiles_for_mirrors(&mut conn).await;

    // However that went, for the reason the rebuild above puts it back: a
    // connection handed to the pool with its foreign keys off would enforce
    // nothing for the rest of the run.
    let restored = sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .context("putting the foreign keys back on");

    rebuilt?;
    restored?;

    Ok(())
}

/// Give every half-written steer from before Investigating was a target the
/// column that holds the question one would be opened on.
///
/// Nobody wrote one: the target arrives with the column, so every row this
/// reaches is a form whose human could not have picked Investigating. So the
/// column stands empty and there is no `UPDATE` under it — which is what the
/// empty slot means anyway, on this column as on every other one of the form's:
/// nothing written. See [`super::pending_steers`].
///
/// A column rather than the follow-up's own read twice, because the form holds
/// one slot per target's payload: a human who wrote a follow-up's brief, moved
/// the picker to Investigating and moved it back would otherwise find their own
/// sentence read back as a question they never asked.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn pending_steers_that_had_no_investigation(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('pending_steers') WHERE name = ?")
            .bind("investigation")
            .fetch_optional(pool)
            .await
            .context("looking for the question a half-written steer would investigate")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE pending_steers ADD COLUMN investigation TEXT")
        .execute(pool)
        .await
        .context("settling the half-written steers from before Investigating was a target")?;

    Ok(())
}

/// That rebuild, in one transaction on the connection whose foreign keys are
/// off.
async fn rebuild_profiles_for_mirrors(conn: &mut sqlx::SqliteConnection) -> Result<()> {
    use sqlx::Connection;

    let mut tx = conn
        .begin_with("BEGIN IMMEDIATE")
        .await
        .context("letting two devices call an account the same thing")?;

    // The shape written out rather than borrowed from [`super::profiles`], which
    // is the rule every rewrite here is written under: this is a shape rows are
    // put into once and never again, and a rewrite that moved with the
    // declaration would make a database opened after the next column arrives
    // come out a different shape from one opened today.
    //
    // The three mirror columns are in it because the declaration has them by
    // the time this runs — `apply_schema` adds them to an old table before the
    // migrations are reached, and the caller above asks for them once more
    // after the earlier rewrite stripped them — so leaving them out here would
    // be taking them away again. And taking one away to add it back afterwards
    // is not the same thing: the pool hands the two statements out to whichever
    // connections are free, and one that has not caught up with the drop would
    // refuse the column as one it already has.
    sqlx::query(
        "CREATE TABLE profiles_named_per_device (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             name        TEXT,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL,
             memory      INTEGER NOT NULL DEFAULT 1,
             home_device TEXT,
             home_id     INTEGER,
             home_login  INTEGER
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the profiles table over with a name two devices may share")?;

    sqlx::query(
        "INSERT INTO profiles_named_per_device
             (id, name, claude_dir, config_file, model, agent_type, memory, home_device, home_id,
              home_login)
         SELECT id, name, claude_dir, config_file, model, agent_type, memory, home_device, home_id,
                home_login
         FROM profiles",
    )
    .execute(&mut *tx)
    .await
    .context("carrying the saved Profiles across")?;

    sqlx::query("DROP TABLE profiles")
        .execute(&mut *tx)
        .await
        .context("taking away the profiles table as it was")?;

    sqlx::query("ALTER TABLE profiles_named_per_device RENAME TO profiles")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt profiles table where the old one was")?;

    // The drop took the partial indexes with it, and the table it replaced them
    // on is gone. They are made again here rather than waited for, because
    // `apply_schema` has already run this start: a server that opened a database
    // needing this rewrite would otherwise enforce neither rule until it was
    // restarted.
    for (index, over) in [
        ("profiles_named_here", "(name) WHERE home_device IS NULL"),
        (
            "profiles_one_unnamed_here_per_agent",
            "(agent_type) WHERE name IS NULL AND home_device IS NULL",
        ),
        (
            "profiles_one_mirror_per_home",
            "(home_device, home_id) WHERE home_device IS NOT NULL",
        ),
    ] {
        sqlx::query(&format!(
            "CREATE UNIQUE INDEX IF NOT EXISTS {index} ON profiles {over}",
        ))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("putting the {index} index back on the rebuilt table"))?;
    }

    // Nothing was left pointing at a Profile that is not there, which is what
    // the pragma above stopped SQLite from checking as it went. The ids were
    // copied, so there is nothing to find — and a rewrite that had lost one
    // would otherwise be a database that opened fine and refused to remove a
    // Profile months later.
    let dangling: (i64,) = sqlx::query_as("SELECT count(*) FROM pragma_foreign_key_check")
        .fetch_one(&mut *tx)
        .await
        .context("checking that nothing was left naming a Profile that is not there")?;

    if dangling.0 != 0 {
        bail!(
            "the rebuilt profiles table left {} rows naming a Profile that is not there",
            dangling.0
        );
    }

    tx.commit()
        .await
        .context("letting two devices call an account the same thing")
}

/// Let a Profile go unnamed: rebuild `profiles` with a nullable name, and put
/// back the index that keeps one unnamed row per harness.
///
/// A name is what tells two accounts of one harness apart, and a harness with
/// one account has nothing to tell apart — so the column that was `NOT NULL
/// UNIQUE` becomes a nullable unique one, and a partial index over `agent_type`
/// carries the second rule beside it. SQLite cannot drop a `NOT NULL` in place
/// and `profiles` is STRICT, so this is the rewrite the tables above it are: a
/// table beside the old one, the rows copied across, the old one dropped and the
/// new one renamed.
///
/// **Every saved Profile keeps its name.** Nothing here writes a null: the rows
/// come across as they stand, and what changes is only what a row is allowed to
/// hold from now on.
///
/// `profile_models`, `profile_homes`, `conversations` and `repo_pairings` name
/// `profiles(id)`, and dropping a table its children still point at is a
/// violation the moment it happens — deferring the check does not help, because
/// what clears a deferred violation is the parent row arriving and the parent
/// rows are already in the table beside it. So this is SQLite's own recipe for
/// the shape change it cannot do in place: **foreign keys off on this one
/// connection**, the rebuild in a transaction, `foreign_key_check` before the
/// commit to prove nothing was left dangling, and the pragma back on however it
/// went.
///
/// One connection rather than the pool, because that pragma is a connection's
/// own — and nothing else is running against this database, a migration being
/// the last thing an open does before the server has started.
///
/// What makes the check pass is the ids: they are copied rather than
/// reassigned, so every row that named a Profile still names the same one.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// still being `NOT NULL`, and after the first run it is not.
async fn profiles_that_had_to_be_named(pool: &SqlitePool) -> Result<()> {
    let required: Option<(i64,)> =
        sqlx::query_as("SELECT \"notnull\" FROM pragma_table_info('profiles') WHERE name = 'name'")
            .fetch_optional(pool)
            .await
            .context("looking at whether a Profile still has to be named")?;

    if required != Some((1,)) {
        return Ok(());
    }

    let mut conn = pool
        .acquire()
        .await
        .context("letting a Profile go unnamed")?;

    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .context("holding the foreign keys off while the profiles table is rebuilt")?;

    let rebuilt = rebuild_profiles(&mut conn).await;

    // However that went. A connection handed back to the pool with its foreign
    // keys off would enforce nothing for the rest of the run, which is a worse
    // thing to leave behind than a migration that failed.
    let restored = sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .context("putting the foreign keys back on");

    rebuilt?;
    restored?;

    Ok(())
}

/// The rebuild itself, in one transaction on the connection whose foreign keys
/// are off.
async fn rebuild_profiles(conn: &mut sqlx::SqliteConnection) -> Result<()> {
    use sqlx::Connection;

    let mut tx = conn
        .begin_with("BEGIN IMMEDIATE")
        .await
        .context("letting a Profile go unnamed")?;

    // The shape is written out rather than borrowed from [`super::profiles`],
    // for the reason the rewrites above say: this is a shape rows are put into
    // once and never again, and a rewrite that moved with the declaration would
    // make a database opened after the next column is added come out a different
    // shape from one opened today.
    sqlx::query(
        "CREATE TABLE profiles_named_or_not (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             name        TEXT UNIQUE,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the profiles table over with a name a Profile may go without")?;

    sqlx::query(
        "INSERT INTO profiles_named_or_not
             (id, name, claude_dir, config_file, model, agent_type)
         SELECT id, name, claude_dir, config_file, model, agent_type FROM profiles",
    )
    .execute(&mut *tx)
    .await
    .context("carrying the saved Profiles across")?;

    sqlx::query("DROP TABLE profiles")
        .execute(&mut *tx)
        .await
        .context("taking away the profiles table as it was")?;

    sqlx::query("ALTER TABLE profiles_named_or_not RENAME TO profiles")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt profiles table where the old one was")?;

    // The drop took the old table's indexes with it, and the rename brought the
    // unique name along inside the new one. What is left is the second rule,
    // which is an index of its own and so is made here — the same statement
    // [`super::profiles::apply_schema`] runs, which had nothing to do on the
    // table this replaced.
    sqlx::query(
        "CREATE UNIQUE INDEX profiles_one_unnamed_per_agent
         ON profiles (agent_type) WHERE name IS NULL",
    )
    .execute(&mut *tx)
    .await
    .context("creating the index that keeps one unnamed Profile per harness")?;

    // Nothing was left pointing at a Profile that is not there, which is what
    // the pragma above stopped SQLite from checking as it went. The ids were
    // copied, so there is nothing to find — and a rewrite that had lost one
    // would otherwise be a database that opened fine and refused to remove a
    // Profile months later.
    let dangling: (i64,) = sqlx::query_as("SELECT count(*) FROM pragma_foreign_key_check")
        .fetch_one(&mut *tx)
        .await
        .context("checking that nothing was left naming a Profile that is not there")?;

    if dangling.0 != 0 {
        bail!(
            "the rebuilt profiles table left {} rows naming a Profile that is not there",
            dangling.0
        );
    }

    tx.commit().await.context("letting a Profile go unnamed")
}

/// And let the record of a session name no Profile: rebuild `session_pairings`
/// with a nullable name.
///
/// The record copies the Profile's name at launch, so that a Profile renamed or
/// deleted afterwards does not take the answer with it — and a Profile nobody
/// named has no name to copy. The wire field was already nullable, where null
/// meant *recorded before Verkstead wrote it down*; it means an unnamed Profile
/// as well now, and both draw as nothing, so no reader changes shape.
///
/// The same rewrite as the one above it and simpler: nothing names
/// `session_pairings`, so the drop is the rows' own foreign key to the Timeline
/// Events and nothing else's.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// still being `NOT NULL`, and after the first run it is not.
async fn sessions_that_had_to_name_a_profile(pool: &SqlitePool) -> Result<()> {
    let required: Option<(i64,)> = sqlx::query_as(
        "SELECT \"notnull\" FROM pragma_table_info('session_pairings') WHERE name = 'profile'",
    )
    .fetch_optional(pool)
    .await
    .context("looking at whether a session's record still has to name a Profile")?;

    if required != Some((1,)) {
        return Ok(());
    }

    let mut tx = super::writing(pool, "letting a session's record name no Agent Profile").await?;

    sqlx::query(
        "CREATE TABLE session_pairings_named_or_not (
             event_id INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             profile  TEXT,
             model    TEXT
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the session_pairings table over with a name it may go without")?;

    sqlx::query(
        "INSERT INTO session_pairings_named_or_not (event_id, profile, model)
         SELECT event_id, profile, model FROM session_pairings",
    )
    .execute(&mut *tx)
    .await
    .context("carrying across what the recorded sessions ran under")?;

    sqlx::query("DROP TABLE session_pairings")
        .execute(&mut *tx)
        .await
        .context("taking away the session_pairings table as it was")?;

    sqlx::query("ALTER TABLE session_pairings_named_or_not RENAME TO session_pairings")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt session_pairings table where the old one was")?;

    tx.commit()
        .await
        .context("letting a session's record name no Agent Profile")
}

/// Give every Agent Profile saved before there was a memory switch the switch,
/// on.
///
/// On because the shared store is what every one of those Profiles has been
/// getting: a session under it was given the account's memory, and the switch
/// arrives as a way to stop that rather than as a way to start it. So the
/// column's own default is the whole of the rewrite, and there is no `UPDATE`
/// under it — see [`super::profiles::Profile::memory`].
///
/// Added in place rather than rebuilt: a column with a constant default is
/// something SQLite can add to a STRICT table without copying a row, and nothing
/// about the table's rules changes with it. It runs after the rebuild above,
/// whose shape predates the switch, so a database old enough to need both gets
/// both in that order.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn profiles_that_had_no_memory_switch(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('profiles') WHERE name = ?")
            .bind("memory")
            .fetch_optional(pool)
            .await
            .context("looking for whether a Profile has a memory switch")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE profiles ADD COLUMN memory INTEGER NOT NULL DEFAULT 1")
        .execute(pool)
        .await
        .context("giving the Profiles saved before this a memory switch that is on")?;

    Ok(())
}

/// Give every commit recorded before a merge was told apart from an ordinary
/// commit the column that says which it is.
///
/// None of them says it is a merge. Whether a commit is one is read off git when
/// the commit is described and kept beside it — see [`super::Commit::merge`] —
/// and every row this reaches was described before there was anything to read it
/// into. So the column's own default is the whole of the rewrite, and there is
/// no `UPDATE` under it: those commits draw the unlabelled card they have always
/// drawn, which is the ordinary one.
///
/// Asking git for them now would be the alternative, and it is a worse answer
/// than the default: a Timeline's worth of git processes at the moment a
/// database opens, over commits a rebase or a collection may have taken away
/// entirely.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn commits_that_never_said_they_were_merges(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('commits') WHERE name = ?")
            .bind("merge")
            .fetch_optional(pool)
            .await
            .context("looking for whether a commit says it is a merge")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE commits ADD COLUMN merge INTEGER NOT NULL DEFAULT 0")
        .execute(pool)
        .await
        .context("giving the commits recorded before this something to say they are not merges")?;

    Ok(())
}

/// Give every attached file written before there were two origins the two
/// columns that say which Answer it was put on.
///
/// None of them was put on one: every row this reaches is the Brief's, because
/// the answer sheet's paperclip arrives with the columns. So the columns' own
/// emptiness is the whole of the rewrite, and there is no `UPDATE` under it —
/// an `answer` row is the only kind that names a Set and a label, and there are
/// none — see [`super::attachments::Origin`].
///
/// Two `ALTER`s in one rewrite, because they are one arrival: an Answer's file
/// names the Set *and* the Question, and a database holding one column without
/// the other would be a row nothing could read as either origin.
///
/// Safe to run twice: what says whether there is anything to do is the first
/// column being absent, and after the first run both are there.
async fn attached_files_that_named_no_answer(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('attachments') WHERE name = ?")
            .bind("set_id")
            .fetch_optional(pool)
            .await
            .context("looking for the Set an attached file was put on")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE attachments ADD COLUMN set_id INTEGER REFERENCES question_sets(id)")
        .execute(pool)
        .await
        .context("giving the files attached before this a Set to have been put on")?;

    sqlx::query("ALTER TABLE attachments ADD COLUMN label TEXT")
        .execute(pool)
        .await
        .context("giving the files attached before this a Question to have been put under")?;

    Ok(())
}

/// Give every Conversation written before the sidebar was ordered by a Rank the
/// column that holds one.
///
/// Empty for every row it adds, which is the one thing this half of the arrival
/// can do: a rank carries the device that issued it and the identity is read out
/// of this very pool, so the id is not something an open can know — see this
/// module's own docs. What fills it is [`rank_the_conversations`], at the first
/// start that has an identity in hand.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn conversations_that_had_no_rank(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('conversations') WHERE name = ?")
            .bind("rank")
            .fetch_optional(pool)
            .await
            .context("looking for where a Conversation sits in the sidebar")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE conversations ADD COLUMN rank TEXT")
        .execute(pool)
        .await
        .context("giving the Conversations written before this somewhere to hold a rank")?;

    Ok(())
}

/// Rank every Conversation that has no rank, in the order the sidebar has been
/// showing them in, each one suffixed with `device` (ADR-0020, *Ranks*) — and
/// then take away the table that order was kept in.
///
/// **The other half of the arrival above**, and the one that needs something an
/// open cannot have: this device's id. So it is not in [`apply`] at all — the
/// serve calls it once the identity is issued and before any route is answered,
/// which is the first moment both the pool and the id are in hand.
///
/// **The order is exactly what the sidebar drew before ranks existed**: what the
/// human placed by dragging, in their place order, with what nobody had placed
/// above it newest first. That rule is what a rank replaces, so this is the one
/// place it is still written down — and a database that opens in some other
/// order would be a human's own list rearranged by an upgrade. Archived rows are
/// ranked along with the rest, in the same order the join would have put them in:
/// they are hidden rather than unordered, and a row with no rank is a row a drag
/// could not move.
///
/// **What is already ranked is left exactly as it is, and the rest goes below
/// it.** In practice there is nothing already ranked — the column arrives empty
/// and this runs before a route can answer, so every row it finds is one from
/// before. Where a start did get in first, its Conversation was ranked above
/// everything a moment ago and the rows from before belong under it, which is
/// what walking on from the foot of the list produces.
///
/// **Then the places themselves go**, in the same transaction: they have become
/// ranks, and a table nothing reads any more is one to be rid of rather than one
/// to leave standing. Which is why the drop is here rather than in [`apply`]
/// with the rest of the schema — [`apply`] runs at the open and this runs at the
/// serve, so a drop over there would be a drop before this read.
///
/// **And a database with no such table is nothing to rewrite.** One made fresh
/// after that drop never had one: every row was ranked as it was started, so
/// there is no unranked row to find and nothing left that could have ordered it.
/// So the table being there is what says there is anything to do here at all,
/// and a missing one leaves before any query rather than failing over a join to
/// a table that has done its job.
///
/// All of it in one transaction: a sidebar read halfway through a ranking would
/// be a list half in one order and half in the other.
///
/// Safe to run twice, and it runs at every start: the first run is the one that
/// finds the table, and after it there is none to find.
pub async fn rank_the_conversations(pool: &SqlitePool, device: &str) -> Result<()> {
    let places: Option<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind("placements")
            .fetch_optional(pool)
            .await
            .context("looking for the places the sidebar used to be ordered by")?;

    if places.is_none() {
        return Ok(());
    }

    let mut tx = super::writing(pool, "ranking the Conversations").await?;

    // The order the sidebar was drawn in before there were ranks: what the human
    // placed, in their place order, with what nobody had placed above it newest
    // first. Minus the archive filter — every row is ranked, drawn or not.
    let unranked: Vec<(i64,)> = sqlx::query_as(
        "SELECT c.id
         FROM conversations c
         LEFT JOIN placements m ON m.conversation_id = c.id
         WHERE c.rank IS NULL
         ORDER BY m.place IS NULL DESC, m.place, c.id DESC",
    )
    .fetch_all(&mut *tx)
    .await
    .context("listing the Conversations that have no rank")?;

    // Where the walk starts: the foot of what is already ranked, so the rows
    // from before go under it. On every database this really finds there is
    // nothing ranked at all, and the walk starts from the first key there is.
    let mut last: Option<String> = sqlx::query_scalar(
        "SELECT rank FROM conversations WHERE rank IS NOT NULL ORDER BY rank DESC LIMIT 1",
    )
    .fetch_optional(&mut *tx)
    .await
    .context("reading the rank at the foot of the sidebar")?;

    for (id,) in unranked {
        let rank = super::ranks::between(last.as_deref(), None, device)?;

        sqlx::query("UPDATE conversations SET rank = ? WHERE id = ?")
            .bind(&rank)
            .bind(id)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("ranking Conversation {id}"))?;

        last = Some(rank);
    }

    // And the table those places were kept in, every row of which is now a rank
    // on the Conversation itself.
    sqlx::query("DROP TABLE placements")
        .execute(&mut *tx)
        .await
        .context("taking away the places the sidebar used to be ordered by")?;

    tx.commit().await.context("ranking the Conversations")
}

/// Stamp every Conversation that has no **birth key** with one naming this
/// device and its own local id (ADR-0020, *Transfer*) — which is exactly what a
/// Conversation that has never moved has.
///
/// **The same shape as [`rank_the_conversations`], and for the same reason**: the
/// key names a device, and the identity is read out of the very pool an open
/// runs on — so nothing in [`apply`] can fill it. The table arrives empty there
/// and this is called by the serve, once the identity is issued and before any
/// route is answered: a sidebar answered ahead of it would be a merged list with
/// rows that could not be told from a copy of somebody else's work.
///
/// **Every row this reaches was drafted here.** Nothing has been transferred to
/// this device before this lands — there was no transfer to make — so the device
/// half is this one's id and the id half is the row's own, with nothing to read
/// off anything and no order to walk in.
///
/// One statement, and it is safe to run twice: what says whether there is
/// anything to do is a row having no key, and after the first run there is none
/// without one. So it runs at every start and finds nothing at all but the first
/// time, and again after a database is opened by a Verkstead too old to stamp
/// what it started.
pub async fn stamp_the_births(pool: &SqlitePool, device: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO births (conversation_id, device, born_as)
         SELECT c.id, ?, c.id
         FROM conversations c
         WHERE NOT EXISTS (SELECT 1 FROM births b WHERE b.conversation_id = c.id)",
    )
    .bind(device)
    .execute(pool)
    .await
    .context("stamping the Conversations of a database written before there were birth keys")?;

    Ok(())
}

/// Record every Repo that has no Author as the Author with the uuid
/// `author` — the one the serve's move of the single `git_author` and
/// `github_token` into the list of Authors has just minted (ADR-0025).
///
/// **The same shape as [`stamp_the_births`], and for a reason of its own**: the
/// uuid is minted in `config.yaml`, which nothing here can see, so the serve
/// calls this once the settings files are moved and before any route is
/// answered. An installation with no Author has nothing to record and never
/// calls it.
///
/// Unregistered Repos too, so that no Repo is ever without an Author: one
/// taken away before the list existed comes back, revived, as the Author it
/// would have had.
///
/// One statement, and safe to run twice: a Repo with a row is left as it is.
pub async fn record_the_repo_authors(pool: &SqlitePool, author: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO repo_authors (repo_id, author)
         SELECT r.id, ?
         FROM repos r
         WHERE NOT EXISTS (SELECT 1 FROM repo_authors a WHERE a.repo_id = r.id)",
    )
    .bind(author)
    .execute(pool)
    .await
    .context("recording the Repos of an installation from before the Author list")?;

    Ok(())
}

/// Give every Conversation written before the base's branch was kept the column
/// that holds its name.
///
/// Nobody has one: the name is recorded where a base resolves, and every row
/// this reaches resolved its own before there was a column to put it in — so the
/// column's own default is the whole of the rewrite, and there is no `UPDATE`
/// under it. Which is the record saying what is true: nothing knows what branch
/// those Conversations came off, and a name guessed at now would be a worse
/// answer than none. They sweep by the Repo's default branch instead — see
/// [`super::Conversation::base_ref`].
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn conversations_that_recorded_no_base_branch(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('conversations') WHERE name = ?")
            .bind("base_ref")
            .fetch_optional(pool)
            .await
            .context("looking for the branch a Conversation's base was resolved through")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE conversations ADD COLUMN base_ref TEXT")
        .execute(pool)
        .await
        .context("giving the Conversations written before this a base branch to sweep by")?;

    Ok(())
}

/// Give every stored ask written before there were two kinds of one the column
/// that says whether a session is idling on it.
///
/// Nobody is: every row this reaches is a Deferred Ask, because store-and-nudge
/// asking arrives with the column. So the column's own default is the whole of
/// the rewrite, and there is no `UPDATE` under it — see [`super::deferrals`].
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn stored_asks_nobody_was_idling_on(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('deferrals') WHERE name = ?")
            .bind("idled")
            .fetch_optional(pool)
            .await
            .context("looking for which stored asks a session is idling on")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE deferrals ADD COLUMN idled INTEGER NOT NULL DEFAULT 0")
        .execute(pool)
        .await
        .context("settling the stored asks written before there were two kinds")?;

    Ok(())
}

/// Give every Conversation written before a branch could be left to its first
/// session to name the column that says whether one is.
///
/// Nobody is: the naming instruction goes out with the start press, and every
/// row this reaches was started before there was one to go out — see
/// [`super::Conversation::naming`]. So the column's own default is the whole of
/// the rewrite, and there is no `UPDATE` under it.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn conversations_whose_branch_nobody_was_naming(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('conversations') WHERE name = ?")
            .bind("naming")
            .fetch_optional(pool)
            .await
            .context("looking for the branch a Conversation is still having named")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE conversations ADD COLUMN naming INTEGER NOT NULL DEFAULT 0")
        .execute(pool)
        .await
        .context("settling the branch names the Conversations written before this carry")?;

    Ok(())
}

/// Give every Conversation written before a branch name had an owner the column
/// that says whose it is, and record the name each of them is carrying as one
/// somebody settled on.
///
/// A branch name used to be one thing — prefilled randomly, typed over or not,
/// and drawn either way. It is two now: the name Verkstead invented at creation
/// and the name somebody settled on, and only the second is ever shown — see
/// [`super::Conversation::branch_named`]. So every row written before this takes
/// the name it has as settled, whichever of the two it really was: it is the
/// name the human has been reading in the sidebar all along, and a Conversation
/// that started reading *Draft* on account of an upgrade would be one they could
/// no longer find.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn conversations_whose_branch_name_had_no_owner(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('conversations') WHERE name = ?")
            .bind("named_branch")
            .fetch_optional(pool)
            .await
            .context("looking for the settled branch name of a Conversation")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE conversations ADD COLUMN named_branch TEXT")
        .execute(pool)
        .await
        .context("giving the Conversations written before this a settled branch name")?;

    sqlx::query("UPDATE conversations SET named_branch = branch")
        .execute(pool)
        .await
        .context("settling the branch names the Conversations written before this carry")?;

    Ok(())
}

/// Attribute every commit recorded before Verkstead swept more than one
/// repository, and rebuild the index that keeps one commit per Conversation.
///
/// A commit used to be the Conversation's and the sha's — one repository per
/// Conversation, so naming it would have been naming the only thing it could
/// be. A Conversation now works alongside companion repos and a read-write one
/// is swept like the work's own, so a commit is the Conversation's, the Repo's
/// and the sha's. Every row already there belongs to the Conversation's own
/// repository, which is what it was possible for it to be.
///
/// The table is rebuilt rather than altered because the rule is declared inline
/// as a `UNIQUE`, and SQLite gives that its own index that no `DROP INDEX`
/// reaches: a column can be added to a table, but the constraint on it is part
/// of the table's own text. So the shape is written out again here, filled from
/// the old rows, and swapped in — which is also what carries the rule forward,
/// the rename taking the index with it.
///
/// The shape is written out rather than borrowed from [`super::commits`], for
/// the reason the stop prose below is: this is a shape rows are put into once
/// and never again, and a rewrite that moved with the declaration would make a
/// database opened after the next column is added come out a different shape
/// from one opened today.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn commits_that_named_no_repo(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('commits') WHERE name = ?")
            .bind("repo_id")
            .fetch_optional(pool)
            .await
            .context("looking for the Repo of a recorded commit")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the commits recorded before this to a repository",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE commits_by_repo (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             sha             TEXT NOT NULL,
             subject         TEXT NOT NULL,
             files           INTEGER NOT NULL,
             insertions      INTEGER NOT NULL,
             deletions       INTEGER NOT NULL,
             UNIQUE (conversation_id, repo_id, sha)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the commits table over with a repository on it")?;

    // Joined to the Conversations rather than sub-selected per row, which is
    // also what leaves behind a commit whose Conversation has gone: there is no
    // repository such a row could be attributed to, and it is on nobody's
    // Timeline to be read off.
    sqlx::query(
        "INSERT INTO commits_by_repo
             (event_id, conversation_id, repo_id, sha, subject, files, insertions, deletions)
         SELECT c.event_id, c.conversation_id, v.repo_id, c.sha, c.subject,
                c.files, c.insertions, c.deletions
         FROM commits c
         JOIN conversations v ON v.id = c.conversation_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the commits recorded before this to a repository")?;

    sqlx::query("DROP TABLE commits")
        .execute(&mut *tx)
        .await
        .context("taking away the commits table as it was")?;

    // Which takes the unique index with it, that being the table's own: the rule
    // the rebuilt table carries is the Conversation, the Repo and the sha.
    sqlx::query("ALTER TABLE commits_by_repo RENAME TO commits")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt commits table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the commits recorded before this to a repository")
}

/// Attribute every pull request recorded before a Conversation could end on more
/// than one, and rebuild the index that keeps one of them per Conversation.
///
/// A pull request used to be the Conversation's alone — one branch per
/// Conversation and one pull request per branch, so naming the repository would
/// have been naming the only thing it could be. A Conversation now ends on one
/// per repository it was worked in: its own, and one per touched read-write
/// companion. Every row already there belongs to the Conversation's own
/// repository, which is what it was possible for it to be.
///
/// The table is rebuilt rather than altered for the reason the commits table
/// above is: `UNIQUE (conversation_id)` is declared inline, SQLite gives it its
/// own index that no `DROP INDEX` reaches, and a `CREATE TABLE IF NOT EXISTS`
/// does nothing at all to a table that is already there. So the shape is written
/// out again here, filled from the old rows, and swapped in — the rename taking
/// the rebuilt rule with it.
///
/// Written out rather than borrowed from [`super::pull_requests`], for that same
/// migration's reason: this is a shape rows are put into once and never again.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn pull_requests_that_named_no_repo(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('pull_requests') WHERE name = ?")
            .bind("repo_id")
            .fetch_optional(pool)
            .await
            .context("looking for the Repo of a recorded pull request")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the pull requests recorded before this to a repository",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE pull_requests_by_repo (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             title           TEXT NOT NULL,
             url             TEXT NOT NULL,
             UNIQUE (conversation_id, repo_id)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the pull requests table over with a repository on it")?;

    // Joined to the Conversations rather than sub-selected per row, which is
    // also what leaves behind a pull request whose Conversation has gone: there
    // is no repository such a row could be attributed to, and it is on nobody's
    // Timeline to be read off.
    sqlx::query(
        "INSERT INTO pull_requests_by_repo
             (event_id, conversation_id, repo_id, number, title, url)
         SELECT p.event_id, p.conversation_id, v.repo_id, p.number, p.title, p.url
         FROM pull_requests p
         JOIN conversations v ON v.id = p.conversation_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the pull requests recorded before this to a repository")?;

    sqlx::query("DROP TABLE pull_requests")
        .execute(&mut *tx)
        .await
        .context("taking away the pull requests table as it was")?;

    // Which takes the unique index with it, that being the table's own: the rule
    // the rebuilt table carries is the Conversation and the Repo.
    sqlx::query("ALTER TABLE pull_requests_by_repo RENAME TO pull_requests")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt pull requests table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the pull requests recorded before this to a repository")
}

/// Attribute every fix session counted before a Conversation could end on more
/// than one pull request, and rebuild the key that keeps the count per check.
///
/// The count used to be the Conversation's and the check's — one pull request per
/// Conversation, so naming the repository would have been naming the only thing
/// it could be. A Conversation now has a suite per pull request, and the same
/// check name red on two of them is two different failures: one spending the
/// other's attempts would stop a run that still had somewhere to go. Every row
/// already there was counted against the Conversation's own repository, which is
/// what it was possible for it to be.
///
/// The table is rebuilt rather than altered for the reason the two above it are:
/// the rule is the primary key, declared inline, and a `CREATE TABLE IF NOT
/// EXISTS` does nothing at all to a table that is already there.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn fix_attempts_that_named_no_repo(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('check_fix_attempts') WHERE name = ?")
            .bind("repo_id")
            .fetch_optional(pool)
            .await
            .context("looking for the Repo of a counted fix session")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the fix sessions counted before this to a repository",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE check_fix_attempts_by_repo (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             check_name      TEXT NOT NULL,
             attempts        INTEGER NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, check_name)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the check fix attempts table over with a repository on it")?;

    // Joined to the Conversations rather than sub-selected per row, which is
    // also what leaves behind a count whose Conversation has gone: there is no
    // repository such a row could be attributed to, and no wrap-up left to read
    // it.
    sqlx::query(
        "INSERT INTO check_fix_attempts_by_repo
             (conversation_id, repo_id, check_name, attempts)
         SELECT a.conversation_id, v.repo_id, a.check_name, a.attempts
         FROM check_fix_attempts a
         JOIN conversations v ON v.id = a.conversation_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the fix sessions counted before this to a repository")?;

    sqlx::query("DROP TABLE check_fix_attempts")
        .execute(&mut *tx)
        .await
        .context("taking away the check fix attempts table as it was")?;

    sqlx::query("ALTER TABLE check_fix_attempts_by_repo RENAME TO check_fix_attempts")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt check fix attempts table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the fix sessions counted before this to a repository")
}

/// Attribute every settled checks row to the pull request it was about, and
/// rebuild the key that keeps one settlement per thing waited on.
///
/// A wrap-up used to wait on three things, all of them the Conversation's. The
/// checks and what has been said are now one per pull request each — a
/// Conversation ends on one per repository it was worked in, each with its own
/// suite and its own conversation — so a settlement is the Conversation's, the
/// pull request's and the thing's. Every settled `checks` and `comments` row
/// already there is the Conversation's own repository's, which is the only pull
/// request it was possible for it to be about; the review stays what it is, one
/// review across the whole of it, and is written against no pull request at all.
///
/// The table is rebuilt for the reason the three above it are, and the column it
/// gains references nothing: the rows about no pull request carry a Repo of zero,
/// which is no repository — SQLite hands rowids out from one — and a reference
/// would refuse them. See [`super::wrap_up`].
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn settlements_that_named_no_pull_request(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('wrap_up_settled') WHERE name = ?")
            .bind("repo_id")
            .fetch_optional(pool)
            .await
            .context("looking for the pull request a wrap-up's settlement is about")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the settled checks of before to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE wrap_up_settled_by_repo (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL,
             waiting_on      TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, waiting_on)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the wrap-up settlements table over with a pull request on it")?;

    // Everything but the review against the Conversation's own repository, which
    // is the whole of what this rewrite decides. Joined to the Conversations for
    // the reason the rewrites above are joined: a settlement whose Conversation
    // has gone has no repository to be attributed to.
    sqlx::query(
        "INSERT INTO wrap_up_settled_by_repo
             (conversation_id, repo_id, waiting_on, at)
         SELECT s.conversation_id,
                CASE s.waiting_on WHEN 'review' THEN 0 ELSE v.repo_id END,
                s.waiting_on, s.at
         FROM wrap_up_settled s
         JOIN conversations v ON v.id = s.conversation_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the settled checks of before to a pull request")?;

    sqlx::query("DROP TABLE wrap_up_settled")
        .execute(&mut *tx)
        .await
        .context("taking away the wrap-up settlements table as it was")?;

    sqlx::query("ALTER TABLE wrap_up_settled_by_repo RENAME TO wrap_up_settled")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt wrap-up settlements table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the settled checks of before to a pull request")
}

/// Attribute every addressed comment to the pull request it was left on, and
/// rebuild the key that keeps one row per comment.
///
/// Which comments have been dispatched about used to be the Conversation's, one
/// pull request per Conversation making the pull request nothing worth naming.
/// A Conversation now ends on one per repository it was worked in, each read on
/// its own interval and each settling on its own, so a row is the
/// Conversation's, the pull request's and the comment's. Every row already there
/// is the Conversation's own repository's, which is the only pull request it was
/// possible for the comment to have been left on.
///
/// The table is rebuilt for the reason the ones above it are: the rule is
/// declared inline as the primary key, so it is the table itself that has to be
/// written out again.
///
/// Safe to run twice: what says whether there is anything to do is the column
/// being absent, and after the first run it is there.
async fn addressed_comments_that_named_no_pull_request(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('addressed_comments') WHERE name = ?")
            .bind("repo_id")
            .fetch_optional(pool)
            .await
            .context("looking for the pull request an addressed comment was left on")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the comments dispatched for before this to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE addressed_comments_by_repo (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             comment_id      TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, comment_id)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the addressed comments table over with a pull request on it")?;

    // Joined to the Conversations rather than sub-selected per row, which is
    // also what leaves behind a comment whose Conversation has gone: there is no
    // pull request such a row could be attributed to, and no wrap-up left to
    // read it.
    sqlx::query(
        "INSERT INTO addressed_comments_by_repo
             (conversation_id, repo_id, comment_id, at)
         SELECT c.conversation_id, v.repo_id, c.comment_id, c.at
         FROM addressed_comments c
         JOIN conversations v ON v.id = c.conversation_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the comments dispatched for before this to a pull request")?;

    sqlx::query("DROP TABLE addressed_comments")
        .execute(&mut *tx)
        .await
        .context("taking away the addressed comments table as it was")?;

    sqlx::query("ALTER TABLE addressed_comments_by_repo RENAME TO addressed_comments")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt addressed comments table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the comments dispatched for before this to a pull request")
}

/// Rebuild `pull_requests` around the pull request rather than the repository,
/// and give every row the head branch column.
///
/// A repository used to hold one of a Conversation's pull requests — one branch
/// per repository and one pull request per branch, so the number was a fact on
/// the row rather than part of its identity. A Conversation wrapping up a
/// **stack** holds several in the one repository, the chain's bases being each
/// other's heads, so what a row is *about* is the Conversation, the Repo and the
/// number together.
///
/// And the head branch arrives with the rebuild, because it is wanted for the
/// same reason: holding a green suite against what origin is holding is a
/// question about one pull request's branch, and several in one Worktree make the
/// checkout the wrong place to ask. Nothing knows the head of a pull request
/// recorded before this without asking GitHub about every one of them, so the
/// column arrives empty — which for the Conversation's own repository is its own
/// branch, the one thing it was possible for it to be, and for a companion's is
/// nothing anybody can recover. See [`super::pull_requests::PullRequest::head`].
///
/// The table is rebuilt rather than altered for the reason every rebuild above it
/// is: `UNIQUE (conversation_id, repo_id)` is declared inline, SQLite gives it its
/// own index that no `DROP INDEX` reaches, and a `CREATE TABLE IF NOT EXISTS`
/// does nothing at all to a table that is already there. The column could have
/// been added in place; the rule could not, so the two go together.
///
/// It runs after [`pull_requests_that_named_no_repo`], whose shape predates the
/// Repo entirely — a database old enough to need both gets both in that order.
///
/// Safe to run twice: what says whether there is anything to do is the head
/// column being absent, and after the first run it is there.
async fn pull_requests_that_were_one_per_repository(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('pull_requests') WHERE name = ?")
            .bind("head_branch")
            .fetch_optional(pool)
            .await
            .context("looking for the head branch of a recorded pull request")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "making the pull requests recorded before this one per pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE pull_requests_by_number (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             title           TEXT NOT NULL,
             url             TEXT NOT NULL,
             head_branch     TEXT,
             UNIQUE (conversation_id, repo_id, number)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the pull requests table over with the number in its rule")?;

    // Every row as it stands, with nothing in the new column: the rows are what
    // they always were, and what changes is what a row is allowed to stand beside
    // from now on.
    sqlx::query(
        "INSERT INTO pull_requests_by_number
             (event_id, conversation_id, repo_id, number, title, url)
         SELECT event_id, conversation_id, repo_id, number, title, url
         FROM pull_requests",
    )
    .execute(&mut *tx)
    .await
    .context("copying the pull requests recorded before this across")?;

    sqlx::query("DROP TABLE pull_requests")
        .execute(&mut *tx)
        .await
        .context("taking away the pull requests table as it was")?;

    // Which takes the old unique index with it, that being the table's own: the
    // rule the rebuilt table carries is the Conversation, the Repo and the number.
    sqlx::query("ALTER TABLE pull_requests_by_number RENAME TO pull_requests")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt pull requests table where the old one was")?;

    tx.commit()
        .await
        .context("making the pull requests recorded before this one per pull request")
}

/// Attribute every check rollup written before a repository could hold more than
/// one pull request to the pull request it was about.
///
/// The one reading of GitHub that never caught up: how a pull request's checks are
/// was keyed by the Conversation alone, from when a Conversation had one pull
/// request to have a suite. It has been wrong since a Conversation could end on a
/// read-write companion's as well — two watchers writing one row, each reading the
/// other's suite, and the card drawing whichever wrote last — and a stack in one
/// repository makes it wrong three ways over. So a row is the Conversation's, the
/// Repo's and the number's, which is what a suite is about.
///
/// Every row already there is the Conversation's own repository's pull request,
/// which is the only one it was possible for it to have been about: what a
/// companion's watcher wrote is indistinguishable from what the work's own wrote,
/// and the reading the record kept is whichever asked last. Taking the work's own
/// is the honest half of a fact that was never two.
///
/// It gains the Repo and the number together, so it is joined twice: to the
/// Conversations for the repository, and to the pull requests for the number that
/// repository holds. Which is also what leaves behind a rollup whose Conversation
/// has gone, and one written against a repository whose pull request has — there
/// is no pull request such a row could be attributed to, and no card left to draw
/// it.
///
/// The table is rebuilt for the reason the ones above it are: the rule is declared
/// inline as the primary key, so it is the table itself that has to be written out
/// again.
///
/// Safe to run twice: what says whether there is anything to do is the Repo column
/// being absent, and after the first run it is there.
async fn check_rollups_that_named_no_pull_request(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('pull_request_checks') WHERE name = ?")
            .bind("repo_id")
            .fetch_optional(pool)
            .await
            .context("looking for the pull request a check rollup is about")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the check rollups of before to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE pull_request_checks_by_number (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             rollup          TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, number)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the check rollups table over with a pull request on it")?;

    sqlx::query(
        "INSERT INTO pull_request_checks_by_number
             (conversation_id, repo_id, number, rollup, at)
         SELECT c.conversation_id, v.repo_id, p.number, c.rollup, c.at
         FROM pull_request_checks c
         JOIN conversations v ON v.id = c.conversation_id
         JOIN pull_requests p
           ON p.conversation_id = c.conversation_id AND p.repo_id = v.repo_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the check rollups of before to a pull request")?;

    sqlx::query("DROP TABLE pull_request_checks")
        .execute(&mut *tx)
        .await
        .context("taking away the check rollups table as it was")?;

    sqlx::query("ALTER TABLE pull_request_checks_by_number RENAME TO pull_request_checks")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt check rollups table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the check rollups of before to a pull request")
}

/// Attribute every merge reading written before a repository could hold more than
/// one pull request to the pull request it was about.
///
/// Whether a branch merges was already a fact about one pull request rather than
/// about the Conversation — that is what made it a table of its own — but it was
/// keyed by the repository, there being one of them in a repository to be about.
/// A stack is several, so a row is the Conversation's, the Repo's and the
/// number's.
///
/// Every row already there is that repository's one pull request, which is the
/// only one it was possible for it to be about, so the number comes off the pull
/// requests table. Joined rather than sub-selected, which is also what leaves
/// behind a reading whose pull request has gone off the record: there is nothing
/// left for it to be about.
///
/// The table is rebuilt for the reason the ones above it are: the rule is declared
/// inline as the primary key, so it is the table itself that has to be written out
/// again.
///
/// Safe to run twice: what says whether there is anything to do is the number
/// column being absent, and after the first run it is there.
async fn merges_that_named_no_pull_request(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('pull_request_merges') WHERE name = ?")
            .bind("number")
            .fetch_optional(pool)
            .await
            .context("looking for the pull request a merge reading is about")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the merge readings of before to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE pull_request_merges_by_number (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             merging         TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, number)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the merge readings table over with a pull request on it")?;

    sqlx::query(
        "INSERT INTO pull_request_merges_by_number
             (conversation_id, repo_id, number, merging, at)
         SELECT m.conversation_id, m.repo_id, p.number, m.merging, m.at
         FROM pull_request_merges m
         JOIN pull_requests p
           ON p.conversation_id = m.conversation_id AND p.repo_id = m.repo_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the merge readings of before to a pull request")?;

    sqlx::query("DROP TABLE pull_request_merges")
        .execute(&mut *tx)
        .await
        .context("taking away the merge readings table as it was")?;

    sqlx::query("ALTER TABLE pull_request_merges_by_number RENAME TO pull_request_merges")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt merge readings table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the merge readings of before to a pull request")
}

/// And every standing the same way, which is the reading that ends the asking.
///
/// The merge's rewrite exactly, one fact along and for one word's sake: a pull
/// request recorded merged or closed is one the sweep after Done never asks about
/// again, and a standing keyed by the repository would take the pull requests
/// beside it in a stack off that sweep with it.
///
/// Safe to run twice: what says whether there is anything to do is the number
/// column being absent, and after the first run it is there.
async fn standings_that_named_no_pull_request(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> = sqlx::query_as(
        "SELECT name FROM pragma_table_info('pull_request_standings') WHERE name = ?",
    )
    .bind("number")
    .fetch_optional(pool)
    .await
    .context("looking for the pull request a standing is about")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the standings of before to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE pull_request_standings_by_number (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             standing        TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, number)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the standings table over with a pull request on it")?;

    sqlx::query(
        "INSERT INTO pull_request_standings_by_number
             (conversation_id, repo_id, number, standing, at)
         SELECT s.conversation_id, s.repo_id, p.number, s.standing, s.at
         FROM pull_request_standings s
         JOIN pull_requests p
           ON p.conversation_id = s.conversation_id AND p.repo_id = s.repo_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the standings of before to a pull request")?;

    sqlx::query("DROP TABLE pull_request_standings")
        .execute(&mut *tx)
        .await
        .context("taking away the standings table as it was")?;

    sqlx::query("ALTER TABLE pull_request_standings_by_number RENAME TO pull_request_standings")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt standings table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the standings of before to a pull request")
}

/// Attribute every settlement written before a repository could hold more than
/// one pull request to the pull request it was about, and rebuild the key around
/// it.
///
/// What a wrap-up waits on is one settlement per pull request for the checks, what
/// has been said and whether the branch merges — and it was keyed by the Repo
/// each was opened in, there being one of them in a repository to be about. A
/// stack is several, each with a suite of its own and a base of its own, so a
/// settlement is the Conversation's, the Repo's, the number's and the thing's.
///
/// Every row already there is that repository's one pull request, which is the
/// only one it was possible for it to be about, so the number comes off the pull
/// requests table. The review is the exception it has always been: one review
/// across the whole of the work, written against no pull request, so it keeps the
/// zero in the Repo column and takes one in the number beside it — see
/// [`super::wrap_up`], where that zero is argued.
///
/// Left-joined rather than inner-joined so the review comes through, and the
/// settlements about a pull request that is not on the record are the ones left
/// behind: there is nothing left for such a row to be about, and no watcher to
/// read it.
///
/// It runs after [`settlements_that_named_no_pull_request`], whose shape predates
/// the Repo entirely — a database old enough to need both gets both in that order.
///
/// Safe to run twice: what says whether there is anything to do is the number
/// column being absent, and after the first run it is there.
async fn settlements_that_were_one_per_repository(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('wrap_up_settled') WHERE name = ?")
            .bind("number")
            .fetch_optional(pool)
            .await
            .context("looking for which pull request a wrap-up's settlement is about")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the settlements of before to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE wrap_up_settled_by_number (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL,
             number          INTEGER NOT NULL,
             waiting_on      TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, number, waiting_on)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the wrap-up settlements table over with a number on it")?;

    sqlx::query(
        "INSERT INTO wrap_up_settled_by_number
             (conversation_id, repo_id, number, waiting_on, at)
         SELECT s.conversation_id, s.repo_id,
                CASE s.waiting_on WHEN 'review' THEN 0 ELSE p.number END,
                s.waiting_on, s.at
         FROM wrap_up_settled s
         LEFT JOIN pull_requests p
           ON p.conversation_id = s.conversation_id AND p.repo_id = s.repo_id
         WHERE s.waiting_on = 'review' OR p.number IS NOT NULL",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the settlements of before to a pull request")?;

    sqlx::query("DROP TABLE wrap_up_settled")
        .execute(&mut *tx)
        .await
        .context("taking away the wrap-up settlements table as it was")?;

    sqlx::query("ALTER TABLE wrap_up_settled_by_number RENAME TO wrap_up_settled")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt wrap-up settlements table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the settlements of before to a pull request")
}

/// And every fix session counted before then the same way, which is the other
/// half of a wrap-up's own bookkeeping.
///
/// The settlements' rewrite exactly, one fact along: a check red on two of a
/// repository's pull requests is two different failures, and a count keyed by the
/// repository would have the bottom of a stack spending the goes of everything
/// above it.
///
/// Inner-joined, there being no row here that is about the wrap-up as a whole: a
/// count is always about one pull request's suite. Which is also what leaves
/// behind a count whose pull request has gone off the record — there is nothing
/// left for it to be a go at.
///
/// It runs after [`fix_attempts_that_named_no_repo`], whose shape predates the
/// Repo entirely.
///
/// Safe to run twice: what says whether there is anything to do is the number
/// column being absent, and after the first run it is there.
async fn fix_attempts_that_were_one_per_repository(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('check_fix_attempts') WHERE name = ?")
            .bind("number")
            .fetch_optional(pool)
            .await
            .context("looking for which pull request a counted fix session was a go at")?;

    if there.is_some() {
        return Ok(());
    }

    let mut tx = super::writing(
        pool,
        "attributing the fix sessions counted before this to a pull request",
    )
    .await?;

    sqlx::query(
        "CREATE TABLE check_fix_attempts_by_number (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             check_name      TEXT NOT NULL,
             attempts        INTEGER NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, number, check_name)
         ) STRICT",
    )
    .execute(&mut *tx)
    .await
    .context("making the check fix attempts table over with a number on it")?;

    sqlx::query(
        "INSERT INTO check_fix_attempts_by_number
             (conversation_id, repo_id, number, check_name, attempts)
         SELECT a.conversation_id, a.repo_id, p.number, a.check_name, a.attempts
         FROM check_fix_attempts a
         JOIN pull_requests p
           ON p.conversation_id = a.conversation_id AND p.repo_id = a.repo_id",
    )
    .execute(&mut *tx)
    .await
    .context("attributing the fix sessions counted before this to a pull request")?;

    sqlx::query("DROP TABLE check_fix_attempts")
        .execute(&mut *tx)
        .await
        .context("taking away the check fix attempts table as it was")?;

    sqlx::query("ALTER TABLE check_fix_attempts_by_number RENAME TO check_fix_attempts")
        .execute(&mut *tx)
        .await
        .context("putting the rebuilt check fix attempts table where the old one was")?;

    tx.commit()
        .await
        .context("attributing the fix sessions counted before this to a pull request")
}

/// Give every counted fix session somewhere to say which commit the branch was at
/// when it was dispatched.
///
/// The count is of sessions in a row that pushed nothing, which is a question
/// about where the branch was as each went — see [`super::fix_attempts`]. A row
/// already there says nothing about that and is left saying nothing, which reads
/// as the count it always was.
///
/// After the two rebuilds above it, each of which makes the table over in a shape
/// from before the column.
///
/// Safe to run twice: after the first run the column is there.
async fn fix_attempts_that_named_no_head(pool: &SqlitePool) -> Result<()> {
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('check_fix_attempts') WHERE name = ?")
            .bind("head")
            .fetch_optional(pool)
            .await
            .context("looking for the commit a counted fix session was dispatched at")?;

    if there.is_some() {
        return Ok(());
    }

    sqlx::query("ALTER TABLE check_fix_attempts ADD COLUMN head TEXT")
        .execute(pool)
        .await
        .context("adding the commit a counted fix session was dispatched at")?;

    Ok(())
}

/// The table the stops of before are kept in, named once: it is gone by the end
/// of this module, and nothing else in the codebase knows the word.
const OLD_TABLE: &str = "interruptions";

/// The word the state off the ladder was stored as while the press was called
/// Abort. Named once here, because this is the module that takes it away.
const OLD_STATE: &str = "aborted";

/// Rewrite the state of every Conversation that was aborted, and the move Event
/// that says it got there, into the word the press is called now.
///
/// The lifecycle is stored as text and a `moved` Event carries the same text as
/// its body, so the old name is written in two places per Conversation. Both
/// move together: a Timeline whose card said Closed above a move that still said
/// `aborted` would be one Conversation described in two vocabularies.
///
/// The Events are not history being rewritten. A move Event records *which state
/// the work moved to*, and that state is the one this codebase calls Closed —
/// the word in the column is the state's name rather than a note somebody typed,
/// and a name is the kind of thing that gets corrected. What ADR-0006 keeps as
/// written is what a session said, which nothing here touches.
///
/// Safe to run twice: after the first there are no rows left saying `aborted`.
/// [`super::State::named`] folds it in regardless, for a database
/// that never came through here.
async fn conversations_that_were_aborted(pool: &SqlitePool) -> Result<()> {
    let mut tx = super::writing(
        pool,
        "renaming the state of every Conversation that was aborted",
    )
    .await?;

    sqlx::query("UPDATE conversations SET state = ? WHERE state = ?")
        .bind(State::CLOSED)
        .bind(OLD_STATE)
        .execute(&mut *tx)
        .await
        .context("renaming the state of every Conversation that was aborted")?;

    // `kind = 'moved'` and nothing wider: `aborted` was a lifecycle word, and a
    // Brief or a handoff that happens to hold it is prose somebody wrote.
    sqlx::query("UPDATE timeline_events SET body = ? WHERE kind = 'moved' AND body = ?")
        .bind(State::CLOSED)
        .bind(OLD_STATE)
        .execute(&mut *tx)
        .await
        .context("renaming the move Event of every Conversation that was aborted")?;

    tx.commit()
        .await
        .context("renaming the state of every Conversation that was aborted")
}

/// Rewrite the stops a Verkstead of before kept in a table of their own into the
/// Notices and stops they are now, and take the table away.
///
/// A stop used to be a row of separate facts joined onto its Timeline Event —
/// which step failed, how it ended, what git made of the Worktree, the tail of
/// what the session said, and whichever of three remedies the human chose. A
/// stop is now four columns on the Conversation and an ordinary **Notice** on
/// its Timeline: prose somebody reads, and one durable fact saying the
/// Conversation is stopped *now*. So the columns become the markdown they would
/// have been written as, and each Event becomes the Notice it would have been.
///
/// The ones still open become stops as well, and Verkstead's own: an open stop
/// of before was a step that failed and a run left waiting on the human, which
/// is exactly the stop a restart leaves alone and exactly the stop the marks are
/// for. A Conversation that is stopped already keeps the stop it has — there is
/// one per Conversation, and the first Notice is the one that explains it.
///
/// One transaction, and the table is dropped inside it: a Timeline holding rows
/// that have been rewritten beside a table that still says otherwise would be
/// two accounts of the same stop.
async fn stops_recorded_the_old_way(pool: &SqlitePool) -> Result<()> {
    let table: Option<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind(OLD_TABLE)
            .fetch_optional(pool)
            .await
            .context("looking for the table the stops of before are kept in")?;

    if table.is_none() {
        return Ok(());
    }

    /// The columns in the order the query below selects them.
    type Row = (
        i64,
        i64,
        String,
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
    );

    let mut tx = super::writing(pool, "rewriting the stops of before").await?;

    let rows: Vec<Row> = sqlx::query_as(
        "SELECT i.event_id, i.conversation_id, i.what, i.how, i.git_status, i.tail,
                i.remedy, i.note, i.settled_at, e.at
         FROM interruptions i
         JOIN timeline_events e ON e.id = i.event_id
         ORDER BY i.event_id",
    )
    .fetch_all(&mut *tx)
    .await
    .context("reading the stops of before")?;

    for (event_id, conversation_id, what, how, git_status, tail, remedy, note, settled_at, at) in
        &rows
    {
        let said = said(
            what,
            how,
            git_status,
            tail,
            remedy.as_deref(),
            note.as_deref(),
            settled_at.as_deref(),
        );

        sqlx::query("UPDATE timeline_events SET kind = 'notice', body = ? WHERE id = ?")
            .bind(&said)
            .bind(event_id)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("rewriting the stop of Event {event_id} as a Notice"))?;

        // Only the open ones. A settled stop is a run that got going again, or
        // one the human ended, and nothing is waiting on either now.
        //
        // The Event's own time rather than this morning's: the stop happened
        // whenever it happened, and a stop stamped with the migration would say
        // the work stopped when the server was upgraded.
        if remedy.is_none() {
            // Only where the Conversation is not stopped already, which is the
            // one stop per Conversation said as a `WHERE`: a Conversation that
            // has one keeps it, and the first Notice is the one that explains it.
            sqlx::query(
                "UPDATE conversations
                    SET stopped_at = ?, stopped_by = ?, stopped_notice = ?
                  WHERE id = ? AND stopped_at IS NULL",
            )
            .bind(at)
            .bind(Decision::Verkstead.stored())
            .bind(event_id)
            .bind(conversation_id)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("recording that Conversation {conversation_id} is stopped"))?;
        }
    }

    sqlx::query(&format!("DROP TABLE {OLD_TABLE}"))
        .execute(&mut *tx)
        .await
        .context("taking away the table the stops of before are kept in")?;

    tx.commit().await.context("rewriting the stops of before")
}

/// One old row as the markdown its Notice holds.
///
/// The same shape a stop's Notice is written in today — the stop, the reason,
/// and both pieces of evidence under headings of their own — because it is the
/// same thing being said, and the human reads the two in one list. Written here
/// rather than borrowed from the half of the server that writes the live ones:
/// this is a shape rows are put into once and never again, and a migration that
/// moved with the prose around it would rewrite yesterday's database differently
/// from today's.
///
/// The remedy is noted at the end where one was chosen, because it is the rest
/// of what happened: a stop somebody answered reads wrong without the answer.
fn said(
    what: &str,
    how: &str,
    git_status: &str,
    tail: &str,
    remedy: Option<&str>,
    note: Option<&str>,
    settled_at: Option<&str>,
) -> String {
    let mut said = format!(
        "**{}** stopped.\n\n{how}\n\n### The worktree\n\n{}\n\n### What the last session said\n\n{}\n",
        opening(what),
        indented(
            git_status,
            "Git had nothing pending, or the repository would not answer.",
        ),
        indented(tail, "It said nothing at all."),
    );

    let Some(remedy) = remedy else {
        return said;
    };

    said.push_str("\n### What was done about it\n\n");
    said.push_str(&chosen(remedy, settled_at));

    if let Some(note) = note.map(str::trim).filter(|note| !note.is_empty()) {
        said.push_str("\n\n");
        said.push_str(note);
    }

    said.push('\n');

    said
}

/// The remedy in a sentence, and when it was chosen.
///
/// A word this Verkstead does not know is written down as it was found rather
/// than refused on, unlike every other stored word here: the row is history by
/// the time this runs, and a database that would not open on account of one
/// would be worse than a Notice naming a remedy nobody remembers.
fn chosen(remedy: &str, settled_at: Option<&str>) -> String {
    let named = match remedy {
        "retry" => "The step was run again",
        "take-over" => "Verkstead stopped driving, and the Worktree was the human's",
        "abort" => "The run was ended here",
        other => return format!("The stop was settled by `{other}`.\n"),
    };

    match settled_at {
        Some(at) => format!("{named}, on {at}."),
        None => format!("{named}."),
    }
}

/// The stop with its first letter up, because it opens the sentence the Notice
/// is.
fn opening(what: &str) -> String {
    let mut letters = what.chars();

    match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => String::new(),
    }
}

/// A block of terminal output as markdown holds it: every line indented by
/// four, which is the one form nothing inside it can break out of.
///
/// `empty` is the sentence that stands in its place where there is nothing to
/// show, and it is prose rather than a block: there is nothing to preserve the
/// columns of.
fn indented(said: &str, empty: &str) -> String {
    let block: Vec<String> = said.lines().map(|line| format!("    {line}")).collect();

    if block.is_empty() {
        return empty.to_owned();
    }

    block.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An open stop reads as the Notices written today read: what stopped,
    /// why, and both blocks of evidence set apart from the prose.
    #[test]
    fn an_open_stop_becomes_the_notice_it_would_have_been() {
        let said = said(
            "the task in .tasks/03-commit-events.md",
            "the session exited with status 1",
            "## task-runner\n M commits.rs",
            "error: could not compile",
            None,
            None,
            None,
        );

        assert_eq!(
            said,
            "**The task in .tasks/03-commit-events.md** stopped.\n\n\
             the session exited with status 1\n\n\
             ### The worktree\n\n\
             \x20   ## task-runner\n    \x20M commits.rs\n\n\
             ### What the last session said\n\n\
             \x20   error: could not compile\n",
        );
        assert!(
            !said.contains("What was done about it"),
            "nothing was done about it: {said:?}",
        );
    }

    /// And a settled one carries what the human chose, with whatever they wrote
    /// beside it — the rest of what happened, which a Notice without it reads
    /// wrong without.
    #[test]
    fn a_settled_stop_says_what_was_done_about_it() {
        let said = said(
            "implementing the work",
            "the session exited with status 1",
            "",
            "",
            Some("retry"),
            Some("try again but leave the migration alone"),
            Some("2026-08-01T09:14:22.000Z"),
        );

        assert!(
            said.contains(
                "### What was done about it\n\n\
                 The step was run again, on 2026-08-01T09:14:22.000Z.\n\n\
                 try again but leave the migration alone\n"
            ),
            "{said:?}",
        );
    }

    /// A remedy word this Verkstead does not know is written down as it was
    /// found. The row is history, and a database that would not open on account
    /// of one would be worse than a Notice nobody quite understands.
    #[test]
    fn a_remedy_nobody_remembers_is_still_written_down() {
        let said = said(
            "grilling the work",
            "it went quiet",
            "",
            "",
            Some("sleep"),
            None,
            None,
        );

        assert!(said.contains("settled by `sleep`"), "{said:?}");
    }
}

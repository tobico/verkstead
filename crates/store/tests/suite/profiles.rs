//! Agent Profiles: what saving one records, what removing one takes with it,
//! and the two Pairings — a Profile and one of its models — a Conversation
//! chooses before it can be grilled.
//!
//! Nothing here checks a path against the filesystem or against the Watched
//! Paths. That is decided above the store, where the boundary lives — these
//! tests are about what is written down and read back.

use std::path::{Path, PathBuf};

use sqlx::SqlitePool;
use verkstead_store::replicated::{Record, merge, records};
use verkstead_store::{
    Account, AgentType, BUILT_IN, Binding, Bindings, CLAUDE_DIR, CONFIG_FILE, Chosen, Clash,
    Deleting, Event, Linking, Pairing, PendingForm, PendingPairing, Picked, Profile, ProfileFacts,
    ProfileRecord, Profiles, Saving, Settled, State, Unbound, bind_profile_here, binding_uuid,
    create_profile, create_profile_holding, delete_profile, load_conversation, load_profile,
    logins_held, open_database, open_pending_steer, profile_arrived, profiles, record_member,
    register_repo, save_pending_steer, set_grilling_pairing, set_implementation_pairing,
    set_review_pairing, settle, skip_review, stamp_the_profiles, start_capture, start_conversation,
    start_in, this_device_called, timeline, update_profile, update_profile_holding,
};

/// The device every Conversation started here is ranked by, named the way a
/// cluster names one (ADR-0020, *Ranks*).
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// A pool over a fresh database, plus the directory keeping it alive.
async fn fresh_pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    (dir, pool)
}

/// A Profile to save, named — the account is made up, because whether it is
/// really there is not this crate's question.
fn facts(name: &str) -> ProfileFacts {
    facts_for(name, claude(name))
}

/// And the same with an account of some other type, for the Profiles that are
/// about the shape rather than about the name.
fn facts_for(name: &str, account: Account) -> ProfileFacts {
    ProfileFacts {
        name: Some(name.to_owned()),
        account,
        models: vec!["claude-opus-5".to_owned()],
        memory: true,
    }
}

/// The Claude account those Profiles run as: the pair, under the account's own
/// directory.
fn claude(name: &str) -> Account {
    Account::claude(
        PathBuf::from(format!("/watched/accounts/{name}/.claude")),
        PathBuf::from(format!("/watched/accounts/{name}/.claude.json")),
    )
}

/// And a Codex one: the single home its whole account is kept under.
fn codex(name: &str) -> Account {
    Account::home(
        AgentType::CODEX,
        PathBuf::from(format!("/watched/accounts/{name}/.codex")),
    )
}

/// And a Grok Build one, which is the same shape under a directory of its own.
fn grok(name: &str) -> Account {
    Account::home(
        AgentType::GROK,
        PathBuf::from(format!("/watched/accounts/{name}/.grok")),
    )
}

/// And an OpenCode one, which keeps one home too — the directory opencode's
/// XDG paths resolve inside rather than a dot-directory of its own.
fn opencode(name: &str) -> Account {
    Account::home(
        AgentType::OPENCODE,
        PathBuf::from(format!("/watched/accounts/{name}/opencode")),
    )
}

/// And an Antigravity CLI one, the `~/.gemini` agy keeps its own directory in.
fn agy(name: &str) -> Account {
    Account::home(
        AgentType::AGY,
        PathBuf::from(format!("/watched/accounts/{name}/.gemini")),
    )
}

async fn saved(pool: &SqlitePool, name: &str) -> Profile {
    create_profile(pool, &facts(name))
        .await
        .unwrap()
        .expect("nothing is called that yet")
}

/// A Profile nobody named, of whichever harness the account is — which is what
/// the wizard's accounts step saves, there being nothing to tell apart.
fn unnamed(account: Account) -> ProfileFacts {
    ProfileFacts {
        name: None,
        account,
        models: vec!["claude-opus-5".to_owned()],
        memory: true,
    }
}

/// The model every made-up Profile here lists, which is the one a Pairing is
/// made of unless a test says otherwise.
const MODEL: &str = "claude-opus-5";

/// A Conversation to hang the two choices off.
async fn conversation(pool: &SqlitePool) -> i64 {
    let repo = register_repo(pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap();

    start_conversation(pool, repo.id, "amber-kestrel", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn a_saved_profile_holds_its_account_and_its_models() {
    let (_dir, pool) = fresh_pool().await;

    let profile = saved(&pool, "work").await;

    assert_eq!(profile.name.as_deref(), Some("work"));
    assert_eq!(
        profile.account,
        Account::claude(
            PathBuf::from("/watched/accounts/work/.claude"),
            PathBuf::from("/watched/accounts/work/.claude.json")
        )
    );
    assert_eq!(profile.models, ["claude-opus-5"]);

    // One value, and the point of it is that the column is there and the shape
    // hangs off it — the second backend slots in beside `claude` rather than
    // being migrated in under it.
    assert_eq!(profile.agent_type(), AgentType::CLAUDE);

    assert_eq!(
        load_profile(&pool, &profile.id).await.unwrap(),
        Some(profile)
    );
}

/// A Profile of a harness this binary does not have — a plugin installed on
/// the device that saved it — is read like any other, by the id the record
/// holds and the paths its binding maps: whether there is a harness to run it
/// on is decided above the store, which draws it broken rather than stopping
/// the read.
#[tokio::test]
async fn a_profile_naming_a_harness_this_binary_has_not_got_is_read_as_it_is() {
    let (_dir, pool) = fresh_pool().await;

    let plugin = "3f0c7a52-9d14-4b8e-a6f1-2c5d8e9b7a40";

    written_by_hand(
        &pool,
        &format!(
            r#"{{"name":"work","harness":"{plugin}","models":["gemini-code"],"memory":true}}"#
        ),
        r#"{"paths":{"state":"/watched/accounts/work/.gemini"}}"#,
    )
    .await;

    let [profile] = <[_; 1]>::try_from(profiles(&pool).await.unwrap()).unwrap();

    assert_eq!(profile.agent_type().word(), plugin);
    assert_eq!(
        profile.account,
        Account::new(
            AgentType::read(plugin),
            [("state", "/watched/accounts/work/.gemini")]
        )
    );
}

/// A built-in's uuid reads as the built-in, so a record that names it by the
/// uuid its plugin is known by is the same harness as one naming it by word.
#[tokio::test]
async fn a_built_in_named_by_its_uuid_is_that_built_in() {
    for built_in in BUILT_IN {
        assert_eq!(AgentType::read(built_in.uuid), built_in.agent_type);
        assert_eq!(
            AgentType::read(&built_in.uuid.to_uppercase()),
            built_in.agent_type
        );
        assert_eq!(
            AgentType::read(built_in.agent_type.word()),
            built_in.agent_type
        );
    }
}

/// An id looked up rather than read is one this process already knows — a
/// built-in's, or one read before — and an id it has never met stays unknown,
/// however often it is asked after.
#[tokio::test]
async fn an_id_looked_up_is_never_kept() {
    let never = "6a0b1c2d-3e4f-4a5b-8c6d-7e8f9a0b1c2d";

    assert_eq!(AgentType::known("codex"), Some(AgentType::CODEX));
    assert_eq!(AgentType::known(BUILT_IN[0].uuid), Some(AgentType::CLAUDE));
    assert_eq!(AgentType::known(never), None);
    assert_eq!(AgentType::known(never), None, "asking did not keep it");

    let read = AgentType::read(never);
    assert_eq!(AgentType::known(never), Some(read));
}

/// **A Claude Profile with its binding as the previous release wrote it** — the
/// pair as two fields and no map — reads back with both paths, under the keys
/// the harness declares them by.
#[tokio::test]
async fn a_claude_binding_the_previous_release_wrote_reads_as_both_paths() {
    let (_dir, pool) = fresh_pool().await;

    written_by_hand(
        &pool,
        r#"{"name":"work","harness":"claude","models":["claude-opus-5"],"memory":true}"#,
        r#"{"claude_dir":"/watched/.claude","config_file":"/watched/.claude.json","login":true}"#,
    )
    .await;

    let [profile] = <[_; 1]>::try_from(profiles(&pool).await.unwrap()).unwrap();

    assert_eq!(profile.agent_type(), AgentType::CLAUDE);
    assert_eq!(
        profile.account.path(CLAUDE_DIR),
        Some(Path::new("/watched/.claude"))
    );
    assert_eq!(
        profile.account.path(CONFIG_FILE),
        Some(Path::new("/watched/.claude.json"))
    );
    assert_eq!(
        profile.account,
        Account::claude("/watched/.claude", "/watched/.claude.json")
    );
}

/// **And a Profile saved now is one the previous release still reads**: the
/// record carries the built-in's word, and the binding the fields it had
/// beside the map of paths. A plugin harness's binding is the map alone.
#[tokio::test]
async fn a_saved_built_in_writes_its_word_and_its_old_binding_fields_beside_the_map() {
    let (_dir, pool) = fresh_pool().await;

    let claude = saved(&pool, "work").await;

    let codex = create_profile(
        &pool,
        &ProfileFacts {
            name: Some("home".to_owned()),
            account: Account::home(AgentType::CODEX, "/watched/accounts/home/.codex"),
            models: vec!["gpt-5".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap()
    .unwrap();

    let plugin = create_profile(
        &pool,
        &ProfileFacts {
            name: None,
            account: Account::new(
                AgentType::read("3f0c7a52-9d14-4b8e-a6f1-2c5d8e9b7a40"),
                [("state", "/watched/accounts/plugin")],
            ),
            models: vec!["gemini-code".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap()
    .unwrap();

    let body = |kind: &'static str, uuid: String| {
        let pool = pool.clone();

        async move {
            let (body,): (String,) =
                sqlx::query_as("SELECT body FROM replicated WHERE kind = ? AND uuid = ?")
                    .bind(kind)
                    .bind(uuid)
                    .fetch_one(&pool)
                    .await
                    .unwrap();

            serde_json::from_str::<serde_json::Value>(&body).unwrap()
        }
    };

    let record = body("profiles", claude.id.clone()).await;
    assert_eq!(record["harness"], "claude");

    let binding = body("profile_bindings", binding_uuid(&claude.id, "")).await;
    assert_eq!(binding["claude_dir"], "/watched/accounts/work/.claude");
    assert_eq!(
        binding["config_file"],
        "/watched/accounts/work/.claude.json"
    );
    assert_eq!(
        binding["paths"],
        serde_json::json!({
            "claude_dir": "/watched/accounts/work/.claude",
            "config_file": "/watched/accounts/work/.claude.json",
        })
    );

    let record = body("profiles", codex.id.clone()).await;
    assert_eq!(record["harness"], "codex");

    let binding = body("profile_bindings", binding_uuid(&codex.id, "")).await;
    assert_eq!(binding["home"], "/watched/accounts/home/.codex");
    assert_eq!(
        binding["paths"],
        serde_json::json!({ "home": "/watched/accounts/home/.codex" })
    );

    let record = body("profiles", plugin.id.clone()).await;
    assert_eq!(record["harness"], "3f0c7a52-9d14-4b8e-a6f1-2c5d8e9b7a40");

    let binding = body("profile_bindings", binding_uuid(&plugin.id, "")).await;
    assert_eq!(
        binding,
        serde_json::json!({
            "paths": { "state": "/watched/accounts/plugin" },
            "login": true,
        })
    );
}

/// A record and this device's binding of it written straight into the table,
/// standing in for a database somebody edited by hand.
async fn written_by_hand(pool: &SqlitePool, record: &str, binding: &str) {
    let id = "0b0e4c1a-5d2f-4e7b-9a3c-6f1d2e3b4a5c";

    for (kind, uuid, body) in [
        ("profiles", id.to_owned(), record),
        ("profile_bindings", format!("{id}/"), binding),
    ] {
        sqlx::query(
            "INSERT INTO replicated (kind, uuid, updated_at, deleted_at, written_by, body)
             VALUES (?, ?, 1, NULL, '', ?)",
        )
        .bind(kind)
        .bind(uuid)
        .bind(body)
        .execute(pool)
        .await
        .unwrap();
    }
}

/// And a Profile of a type whose whole account is one home, with no home
/// recorded, is refused the same way.
///
/// Nothing above the store can write one: a home is put down with the Profile
/// and taken away with it. So what this catches is a record somebody edited by
/// hand — and reading it past as a home of the empty string would be a bind
/// landing on `/`.
#[tokio::test]
async fn a_profile_whose_account_is_a_home_it_has_not_got_is_refused() {
    let (_dir, pool) = fresh_pool().await;

    written_by_hand(
        &pool,
        r#"{"name":"work","harness":"codex","models":["gpt-5-codex"],"memory":true}"#,
        r#"{"claude_dir":"/watched/.claude","config_file":"/watched/.claude.json"}"#,
    )
    .await;

    let refused = profiles(&pool).await.unwrap_err().to_string();
    assert!(
        refused.contains("home"),
        "the refusal should say what is missing, and said {refused:?}"
    );
}

/// A Profile whose account is one home round-trips whole: saved with it, listed
/// with it, loaded with it, and read back as its own type.
///
/// The account's shape is what says the type, so what this settles is that a
/// row written as `codex` comes back as a Codex account and not as a pair of
/// empty strings — the two path columns are NOT NULL and it has nothing to say
/// in them.
#[tokio::test]
async fn a_profile_whose_account_is_one_home_round_trips_with_it() {
    let (_dir, pool) = fresh_pool().await;

    let saved = create_profile(&pool, &facts_for("work", codex("work")))
        .await
        .unwrap()
        .expect("nothing is called that yet");

    assert_eq!(saved.account, codex("work"));
    assert_eq!(saved.agent_type(), AgentType::CODEX);

    let loaded = load_profile(&pool, &saved.id)
        .await
        .unwrap()
        .expect("the Profile was just saved");
    assert_eq!(loaded, saved, "one Profile read back is the one written");

    assert_eq!(
        profiles(&pool).await.unwrap(),
        vec![saved],
        "and so is the same Profile read off the list"
    );
}

/// And the types that each keep one home are told apart by the column rather
/// than by the shape they share.
///
/// What is written down is the same in all of them — nothing in the pair
/// columns, one row in `profile_homes` — so the word in `agent_type` is the
/// whole of what says which account a home is. A Grok Profile read back as a
/// Codex one would be a session launched on the wrong binary under the right
/// directory, and an OpenCode one and an Antigravity CLI one are a third and a
/// fourth word over the same two columns.
#[tokio::test]
async fn the_types_that_each_keep_one_home_read_back_as_themselves() {
    let (_dir, pool) = fresh_pool().await;

    create_profile(&pool, &facts_for("work", codex("work")))
        .await
        .unwrap()
        .expect("nothing is called that yet");

    let saved = create_profile(&pool, &facts_for("xai", grok("xai")))
        .await
        .unwrap()
        .expect("nothing is called that yet");

    let latest = create_profile(&pool, &facts_for("zen", opencode("zen")))
        .await
        .unwrap()
        .expect("nothing is called that yet");

    assert_eq!(saved.account, grok("xai"));
    assert_eq!(saved.agent_type(), AgentType::GROK);

    assert_eq!(latest.account, opencode("zen"));
    assert_eq!(latest.agent_type(), AgentType::OPENCODE);

    let antigravity = create_profile(&pool, &facts_for("zz-gemini", agy("zz-gemini")))
        .await
        .unwrap()
        .expect("nothing is called that yet");

    assert_eq!(antigravity.account, agy("zz-gemini"));
    assert_eq!(antigravity.agent_type(), AgentType::AGY);

    for profile in [&saved, &latest, &antigravity] {
        let loaded = load_profile(&pool, &profile.id)
            .await
            .unwrap()
            .expect("the Profile was just saved");
        assert_eq!(&loaded, profile, "one Profile read back is the one written");
    }

    assert_eq!(
        profiles(&pool)
            .await
            .unwrap()
            .into_iter()
            .map(|profile| profile.agent_type())
            .collect::<Vec<_>>(),
        vec![
            AgentType::CODEX,
            AgentType::GROK,
            AgentType::OPENCODE,
            AgentType::AGY
        ],
        "and each of them off the list is its own type"
    );
}

/// Rewriting one replaces the home rather than adding a second, which is what a
/// table keyed by profile id would otherwise refuse on the second save.
#[tokio::test]
async fn rewriting_a_profile_with_a_home_replaces_the_home() {
    let (_dir, pool) = fresh_pool().await;

    let saved = create_profile(&pool, &facts_for("work", codex("work")))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        update_profile(&pool, &saved.id, &facts_for("work", codex("moved")))
            .await
            .unwrap(),
        Saving::Saved
    );
    assert_eq!(homes(&pool).await, 1, "one home, the one it is under now");
    assert_eq!(
        load_profile(&pool, &saved.id)
            .await
            .unwrap()
            .unwrap()
            .account,
        codex("moved"),
    );
}

/// And removing one takes the home with it, as it takes the models.
#[tokio::test]
async fn removing_a_profile_with_a_home_takes_the_home_it_wrote() {
    let (_dir, pool) = fresh_pool().await;

    let saved = create_profile(&pool, &facts_for("work", codex("work")))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        delete_profile(&pool, &saved.id).await.unwrap(),
        Deleting::Deleted
    );
    assert_eq!(homes(&pool).await, 0);
}

/// A Profile whose type keeps no home writes none: an installation with nothing
/// but Claude Profiles has the empty table it always had.
#[tokio::test]
async fn a_claude_profile_writes_no_home_at_all() {
    let (_dir, pool) = fresh_pool().await;

    let saved = saved(&pool, "work").await;
    assert_eq!(homes(&pool).await, 0);

    assert_eq!(
        update_profile(&pool, &saved.id, &facts("work"))
            .await
            .unwrap(),
        Saving::Saved
    );
    assert_eq!(homes(&pool).await, 0);
}

/// How many homes this device's live bindings hold: one for every Profile
/// whose account is one.
async fn homes(pool: &SqlitePool) -> i64 {
    let (count,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM replicated
         WHERE kind = 'profile_bindings' AND deleted_at IS NULL
           AND json_extract(body, '$.home') IS NOT NULL",
    )
    .fetch_one(pool)
    .await
    .unwrap();

    count
}

/// The list is the Profile's own: a Profile names what its account can
/// actually launch, and each entry is as good as the next.
#[tokio::test]
async fn a_profile_holds_every_model_it_lists_in_the_order_it_was_given() {
    let (_dir, pool) = fresh_pool().await;

    let mut several = facts("work");
    several.models = vec![
        "claude-opus-5".to_owned(),
        "claude-fable-5".to_owned(),
        "claude-haiku-4-5-20251001".to_owned(),
    ];

    let profile = create_profile(&pool, &several).await.unwrap().unwrap();
    assert_eq!(profile.models, several.models);

    let read = load_profile(&pool, &profile.id).await.unwrap().unwrap();
    assert_eq!(read.models, several.models);

    let listed = profiles(&pool).await.unwrap();
    assert_eq!(listed[0].models, several.models);
}

/// The list is replaced rather than added to: it is a handful of lines the human
/// retyped.
#[tokio::test]
async fn rewriting_a_profile_replaces_its_list_rather_than_adding_to_it() {
    let (_dir, pool) = fresh_pool().await;
    let profile = saved(&pool, "work").await;

    let mut shorter = facts("work");
    shorter.models = vec!["claude-fable-5".to_owned(), "claude-opus-5".to_owned()];
    update_profile(&pool, &profile.id, &shorter).await.unwrap();

    let mut shorter_still = facts("work");
    shorter_still.models = vec!["claude-opus-5".to_owned()];
    update_profile(&pool, &profile.id, &shorter_still)
        .await
        .unwrap();

    let read = load_profile(&pool, &profile.id).await.unwrap().unwrap();
    assert_eq!(read.models, ["claude-opus-5"]);
}

/// A Profile saved before the list existed has one model in the old column and
/// no rows in the new table. It reads as the list it always was, and as the
/// Claude account it always was, with nothing for the human to re-enter.
#[tokio::test]
async fn a_profile_written_before_the_list_reads_its_old_model_as_its_only_one() {
    let (dir, pool) = fresh_pool().await;

    sqlx::query(
        "INSERT INTO profiles (id, name, claude_dir, config_file, model, agent_type)
         VALUES ('0b0e4c1a-5d2f-4e7b-9a3c-6f1d2e3b4a5c', ?, ?, ?, ?, ?)",
    )
    .bind("work")
    .bind("/watched/accounts/work/.claude")
    .bind("/watched/accounts/work/.claude.json")
    .bind("claude-opus-5")
    .bind("claude")
    .execute(&pool)
    .await
    .unwrap();

    // Kept where Profiles were kept before they were records, and taken up as
    // the database is next opened.
    sqlx::query("DELETE FROM replicated_taken_up WHERE kind = 'profiles'")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let listed = profiles(&pool).await.unwrap();
    assert_eq!(listed[0].models, ["claude-opus-5"]);
    assert_eq!(listed[0].account, claude("work"));

    let read = load_profile(&pool, &listed[0].id).await.unwrap().unwrap();
    assert_eq!(read.models, ["claude-opus-5"]);
    assert_eq!(read.account, claude("work"));
}

#[tokio::test]
async fn profiles_are_listed_by_name() {
    let (_dir, pool) = fresh_pool().await;
    saved(&pool, "work").await;
    saved(&pool, "anthropic").await;
    saved(&pool, "personal").await;

    let listed: Vec<Option<String>> = profiles(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|profile| profile.name)
        .collect();

    assert_eq!(
        listed,
        [
            Some("anthropic".to_owned()),
            Some("personal".to_owned()),
            Some("work".to_owned())
        ]
    );
}

/// A harness takes one Profile nobody named, and the rule is the index's
/// rather than a look taken in front of the write.
///
/// Per harness rather than outright: the harness's own mark is what tells two
/// unnamed rows apart, so an unnamed Claude Code account beside an unnamed Codex
/// one is two rows nobody could confuse — and a second unnamed Claude is two
/// rows that draw exactly alike.
#[tokio::test]
async fn a_harness_takes_one_profile_nobody_named() {
    let (_dir, pool) = fresh_pool().await;

    let first = create_profile(&pool, &unnamed(claude("work")))
        .await
        .unwrap()
        .expect("nothing of this harness is unnamed yet");
    assert_eq!(first.name, None);

    assert_eq!(
        create_profile(&pool, &unnamed(claude("second")))
            .await
            .unwrap(),
        Err(Clash::DefaultTaken),
    );

    assert!(
        create_profile(&pool, &unnamed(codex("codex")))
            .await
            .unwrap()
            .is_ok(),
        "another harness's unnamed account is not this one's",
    );

    // And the named rows go on beside them, under the rule they always had.
    saved(&pool, "work").await;
    assert_eq!(
        create_profile(&pool, &facts("work")).await.unwrap(),
        Err(Clash::NameTaken),
    );

    assert_eq!(profiles(&pool).await.unwrap().len(), 3);
}

/// And a rewrite is held to both rules the same way: the one unnamed row a
/// harness has is not a row a second Profile can be turned into, and taking the
/// name off the only one there is clashes with nothing.
#[tokio::test]
async fn taking_the_name_off_a_second_profile_is_refused() {
    let (_dir, pool) = fresh_pool().await;

    create_profile(&pool, &unnamed(claude("work")))
        .await
        .unwrap()
        .expect("nothing of this harness is unnamed yet");

    let named = saved(&pool, "anthropic").await;

    assert_eq!(
        update_profile(&pool, &named.id, &unnamed(claude("anthropic")))
            .await
            .unwrap(),
        Saving::DefaultTaken,
    );

    let alone = profiles(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|profile| profile.name.is_none())
        .expect("the unnamed one is on the list");

    assert_eq!(
        update_profile(&pool, &alone.id, &unnamed(claude("work")))
            .await
            .unwrap(),
        Saving::Saved,
    );
}

/// A picker with two `work` rows in it is a picker nobody can use.
#[tokio::test]
async fn a_name_another_profile_already_has_is_refused() {
    let (_dir, pool) = fresh_pool().await;
    saved(&pool, "work").await;

    assert_eq!(
        create_profile(&pool, &facts("work")).await.unwrap(),
        Err(Clash::NameTaken)
    );
    assert_eq!(profiles(&pool).await.unwrap().len(), 1);
}

/// Both rules are per harness: a Codex Profile named like a Claude one is a
/// row of its own harness, told apart by the harness's mark in a picker — and
/// a rename onto a name only another harness holds goes through too.
#[tokio::test]
async fn a_name_another_harnesss_profile_has_is_saved() {
    let (_dir, pool) = fresh_pool().await;
    saved(&pool, "work").await;

    let theirs = create_profile(&pool, &facts_for("work", codex("work")))
        .await
        .unwrap()
        .expect("a Codex Profile is in no Claude Profile's way");

    assert_eq!(profiles(&pool).await.unwrap().len(), 2);

    assert_eq!(
        create_profile(&pool, &facts_for("work", codex("second")))
            .await
            .unwrap(),
        Err(Clash::NameTaken),
        "and two of one harness named alike are still refused",
    );

    let elsewhere = create_profile(&pool, &facts_for("elsewhere", codex("elsewhere")))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        update_profile(&pool, &elsewhere.id, &facts_for("work", grok("elsewhere")))
            .await
            .unwrap(),
        Saving::Saved,
        "a Grok Profile may be called what a Claude and a Codex one are",
    );
    assert_ne!(theirs.id, elsewhere.id);
}

#[tokio::test]
async fn everything_about_a_profile_is_the_humans_to_rewrite() {
    let (_dir, pool) = fresh_pool().await;
    let profile = saved(&pool, "work").await;

    let mut changed = facts("anthropic");
    changed.models = vec!["claude-fable-5".to_owned()];

    assert_eq!(
        update_profile(&pool, &profile.id, &changed).await.unwrap(),
        Saving::Saved
    );

    let read = load_profile(&pool, &profile.id).await.unwrap().unwrap();
    assert_eq!(read.name.as_deref(), Some("anthropic"));
    assert_eq!(read.models, ["claude-fable-5"]);
    assert_eq!(read.account, claude("anthropic"));
}

/// The memory switch is saved as it was set, created or rewritten, and read
/// back the same from the list and from the one row.
#[tokio::test]
async fn a_profile_holds_its_memory_switch_either_way() {
    let (_dir, pool) = fresh_pool().await;

    let created = create_profile(&pool, &forgetting_as("forgetting"))
        .await
        .unwrap()
        .unwrap();
    assert!(!created.memory);
    assert!(
        !load_profile(&pool, &created.id)
            .await
            .unwrap()
            .unwrap()
            .memory
    );

    let remembering = saved(&pool, "remembering").await;
    assert!(remembering.memory);

    assert_eq!(
        update_profile(&pool, &remembering.id, &forgetting_as("remembering"))
            .await
            .unwrap(),
        Saving::Saved
    );

    let listed: Vec<(Option<String>, bool)> = profiles(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|profile| (profile.name, profile.memory))
        .collect();
    assert_eq!(
        listed,
        [
            (Some("forgetting".to_owned()), false),
            (Some("remembering".to_owned()), false),
        ]
    );

    assert_eq!(
        update_profile(&pool, &remembering.id, &facts("remembering"))
            .await
            .unwrap(),
        Saving::Saved
    );
    assert!(
        load_profile(&pool, &remembering.id)
            .await
            .unwrap()
            .unwrap()
            .memory,
        "switched back on, it reads as on"
    );
}

/// A Profile under `name` with its memory switched off.
fn forgetting_as(name: &str) -> ProfileFacts {
    ProfileFacts {
        memory: false,
        ..facts(name)
    }
}

/// Rewriting a Profile under its own name is not a clash with itself.
#[tokio::test]
async fn a_profile_keeping_its_own_name_is_not_refused() {
    let (_dir, pool) = fresh_pool().await;
    let profile = saved(&pool, "work").await;

    let mut same_name = facts("work");
    same_name.models = vec!["claude-fable-5".to_owned()];

    assert_eq!(
        update_profile(&pool, &profile.id, &same_name)
            .await
            .unwrap(),
        Saving::Saved
    );
    assert_eq!(
        load_profile(&pool, &profile.id)
            .await
            .unwrap()
            .unwrap()
            .models,
        ["claude-fable-5"]
    );
}

#[tokio::test]
async fn renaming_a_profile_to_another_ones_name_is_refused() {
    let (_dir, pool) = fresh_pool().await;
    saved(&pool, "work").await;
    let personal = saved(&pool, "personal").await;

    assert_eq!(
        update_profile(&pool, &personal.id, &facts("work"))
            .await
            .unwrap(),
        Saving::NameTaken
    );
    assert_eq!(
        load_profile(&pool, &personal.id)
            .await
            .unwrap()
            .unwrap()
            .name
            .as_deref(),
        Some("personal")
    );
}

#[tokio::test]
async fn rewriting_a_profile_that_is_not_there_says_so() {
    let (_dir, pool) = fresh_pool().await;

    assert_eq!(
        update_profile(&pool, "no-such-profile", &facts("work"))
            .await
            .unwrap(),
        Saving::NoSuchProfile
    );
    assert!(
        load_profile(&pool, "no-such-profile")
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn a_profile_nobody_is_running_under_is_removed() {
    let (_dir, pool) = fresh_pool().await;
    let profile = saved(&pool, "work").await;

    assert_eq!(
        delete_profile(&pool, &profile.id).await.unwrap(),
        Deleting::Deleted
    );
    assert!(profiles(&pool).await.unwrap().is_empty());
    assert_eq!(load_profile(&pool, &profile.id).await.unwrap(), None);

    // A deletion stamp on the record and on this device's binding, both kept:
    // the stamp is what every other device is to learn from it.
    let removed = records::<Profiles>(&pool).await.unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].uuid, profile.id);
    assert!(
        removed[0].removed(),
        "the record carries its deletion stamp"
    );
    assert_eq!(removed[0].fields.name.as_deref(), Some("work"));

    let bindings = records::<Bindings>(&pool).await.unwrap();
    assert_eq!(bindings.len(), 1);
    assert!(bindings[0].removed(), "and the binding goes with it");

    assert_eq!(
        delete_profile(&pool, &profile.id).await.unwrap(),
        Deleting::NoSuchProfile
    );
    assert_eq!(
        update_profile(&pool, &profile.id, &facts("work"))
            .await
            .unwrap(),
        Saving::NoSuchProfile,
        "a removal is final",
    );

    saved(&pool, "work").await;
}

/// A Profile is a record and this device's binding of it: the account's paths
/// are the binding's, kept under `<uuid>/<device>` once the serve has said
/// which device this is — and moved with it when the id it goes by changes.
#[tokio::test]
async fn a_profile_is_a_record_and_this_devices_binding() {
    let (_dir, pool) = fresh_pool().await;

    let before = saved(&pool, "before").await;

    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    let after = saved(&pool, "after").await;

    let written = records::<Profiles>(&pool).await.unwrap();
    assert_eq!(
        written
            .iter()
            .map(|record| (record.uuid.as_str(), record.written_by.as_str()))
            .collect::<Vec<_>>(),
        [
            (before.id.as_str(), THIS_DEVICE),
            (after.id.as_str(), THIS_DEVICE)
        ],
        "a record written before the serve said which device this is is said to be its",
    );
    assert_eq!(written[1].fields.harness, "claude");
    assert_eq!(written[1].fields.models, ["claude-opus-5"]);

    let bindings = records::<Bindings>(&pool).await.unwrap();
    assert_eq!(
        bindings
            .iter()
            .map(|binding| binding.uuid.clone())
            .collect::<Vec<_>>(),
        [
            binding_uuid(&before.id, THIS_DEVICE),
            binding_uuid(&after.id, THIS_DEVICE)
        ],
    );
    assert_eq!(
        bindings[1].fields.claude_dir.as_deref(),
        Some("/watched/accounts/after/.claude")
    );

    stamp_the_profiles(&pool, "ff00ee11dd22cc33bb44aa5566778899")
        .await
        .unwrap();

    assert_eq!(
        records::<Bindings>(&pool).await.unwrap()[0].uuid,
        binding_uuid(&before.id, "ff00ee11dd22cc33bb44aa5566778899"),
        "a binding is where this machine keeps the account, whatever id it goes by",
    );
    assert_eq!(
        load_profile(&pool, &before.id)
            .await
            .unwrap()
            .unwrap()
            .account,
        claude("before"),
    );
}

/// Taken away rather than refused, and the Conversation that had chosen it is
/// nulled out: a Profile is always the human's to be finished with, and what it
/// costs them is a picker to fill in again rather than a removal they cannot
/// make.
///
/// One of the two Profiles here, so that the other says what is *not* touched:
/// a role that named some other account is left exactly as it was.
#[tokio::test]
async fn a_profile_a_conversation_has_chosen_is_removed_and_nulled_out_of_it() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let grilling = saved(&pool, "fable").await;
    let implementing = saved(&pool, "opus").await;

    set_grilling_pairing(&pool, id, &grilling.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &implementing.id, Some(MODEL))
        .await
        .unwrap();

    assert_eq!(
        delete_profile(&pool, &grilling.id).await.unwrap(),
        Deleting::Deleted
    );

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();

    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling()),
        None,
        "the role that named it reads as one nothing has been picked for",
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation())
            .map(|pairing| pairing.profile.id.clone()),
        Some(implementing.id),
        "and the role that named another account is untouched",
    );

    assert_eq!(
        profiles(&pool).await.unwrap().len(),
        1,
        "the Profile itself is gone",
    );
}

/// Every role, not the two a Conversation must have: the review's column is
/// nulled exactly as the other two are.
#[tokio::test]
async fn removing_a_profile_nulls_it_out_of_all_three_roles() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let one = saved(&pool, "work").await;

    set_grilling_pairing(&pool, id, &one.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &one.id, Some(MODEL))
        .await
        .unwrap();
    set_review_pairing(&pool, id, &one.id, Some(MODEL))
        .await
        .unwrap();

    assert_eq!(
        delete_profile(&pool, &one.id).await.unwrap(),
        Deleting::Deleted
    );

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();

    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling()),
        None
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation()),
        None
    );
    assert_eq!(
        conversation.pairings.of(&verkstead_store::Role::review()),
        Picked::Nothing
    );
}

/// The model half goes with the Profile half. A Pairing is both, so a role left
/// holding a model and no account would be half a choice nothing can launch —
/// and it would prefill the picker with a model the next Profile may not list.
#[tokio::test]
async fn removing_a_profile_takes_the_model_paired_with_it_too() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let going = saved(&pool, "fable").await;
    let staying = saved(&pool, "opus").await;

    set_grilling_pairing(&pool, id, &going.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &staying.id, Some(MODEL))
        .await
        .unwrap();

    delete_profile(&pool, &going.id).await.unwrap();

    let paired: Vec<(String,)> =
        sqlx::query_as("SELECT role FROM pairing_models WHERE conversation_id = ?")
            .bind(id)
            .fetch_all(&pool)
            .await
            .unwrap();

    assert_eq!(
        paired
            .iter()
            .map(|(role,)| role.as_str())
            .collect::<Vec<_>>(),
        ["implementation"],
        "the going Profile's model row goes with it and the staying one's stays",
    );
}

/// Past drafting is where this matters most: a Conversation whose Pairings were
/// fixed when its work started is exactly the one that cannot re-choose, and
/// removing its Profile is still allowed.
///
/// What it leaves is a Conversation whose next session starts nothing, to be
/// rescued with a steer — which is the cost the removal is worth paying.
#[tokio::test]
async fn a_profile_a_started_conversation_runs_under_is_removed_all_the_same() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let profile = saved(&pool, "work").await;

    set_grilling_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    assert_eq!(
        delete_profile(&pool, &profile.id).await.unwrap(),
        Deleting::Deleted
    );

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();

    assert_eq!(conversation.state, State::named("grilling"));
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling()),
        None
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation()),
        None
    );
}

/// A role the human picked away is not what a removal leaves behind.
///
/// *No review* is something they chose and *no Profile any more* is not, so the
/// row that runs no session is neither written by a removal nor taken away by
/// one: a Conversation that had picked the review away still has, and one that
/// had paired it reads as unpicked rather than as having turned it off.
#[tokio::test]
async fn a_removal_neither_writes_nor_clears_the_row_that_runs_no_session() {
    let (_dir, pool) = fresh_pool().await;
    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap();

    let kept = start_conversation(&pool, repo.id, "amber-kestrel", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    let paired = start_conversation(&pool, repo.id, "russet-heron", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    let profile = saved(&pool, "work").await;

    skip_review(&pool, kept).await.unwrap();
    set_grilling_pairing(&pool, kept, &profile.id, Some(MODEL))
        .await
        .unwrap();

    set_review_pairing(&pool, paired, &profile.id, Some(MODEL))
        .await
        .unwrap();

    delete_profile(&pool, &profile.id).await.unwrap();

    assert_eq!(
        load_conversation(&pool, kept)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .of(&verkstead_store::Role::review()),
        Picked::Skipped,
        "the choice they made stands",
    );
    assert_eq!(
        load_conversation(&pool, paired)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .of(&verkstead_store::Role::review()),
        Picked::Nothing,
        "and losing an account is not making that choice for them",
    );
}

/// What has already run is not rewritten by a removal.
///
/// A session's record keeps the Profile's *name* rather than its id, so the
/// Timeline goes on saying what ran under what — which is the whole reason it
/// was written down as a copy.
#[tokio::test]
async fn removing_a_profile_leaves_what_ran_under_it_on_the_record() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let profile = saved(&pool, "work").await;

    set_grilling_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    start_capture(
        &pool,
        id,
        Some("a-session"),
        Some(&Pairing {
            profile: profile.clone(),
            model: Some(MODEL.to_owned()),
        }),
        None,
    )
    .await
    .unwrap();

    delete_profile(&pool, &profile.id).await.unwrap();

    let ran = timeline(&pool, id)
        .await
        .unwrap()
        .into_iter()
        .find_map(|on| match on.event {
            Event::AgentOutput(_, ran) => Some(ran),
            _ => None,
        })
        .expect("the session it ran is on the Timeline");

    assert_eq!(
        ran.expect("and it says what it ran under")
            .profile
            .as_deref(),
        Some("work"),
        "a name written down is a name a removal cannot take",
    );
}

/// And a session launched under a Profile nobody named records no name, which is
/// the honest copy: there was no name to take.
///
/// The same null a session from before Verkstead wrote a name down carries, and
/// every reader draws both as the harness and the model alone.
#[tokio::test]
async fn a_session_under_a_profile_nobody_named_records_no_name() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let profile = create_profile(&pool, &unnamed(claude("work")))
        .await
        .unwrap()
        .expect("nothing of this harness is unnamed yet");

    set_grilling_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    start_capture(
        &pool,
        id,
        Some("a-session"),
        Some(&Pairing {
            profile,
            model: Some(MODEL.to_owned()),
        }),
        None,
    )
    .await
    .unwrap();

    let ran = timeline(&pool, id)
        .await
        .unwrap()
        .into_iter()
        .find_map(|on| match on.event {
            Event::AgentOutput(_, ran) => Some(ran),
            _ => None,
        })
        .expect("the session it ran is on the Timeline");

    let ran = ran.expect("and it says what it ran under");
    assert_eq!(ran.profile, None);
    assert_eq!(ran.model.as_deref(), Some(MODEL));
    assert_eq!(ran.agent_type, Some(AgentType::CLAUDE));
    assert_eq!(
        ran.release, None,
        "and no release, this harness having none Verkstead reads",
    );
}

/// And the release the harness was on, where there was one to write down: the
/// version as the harness printed it, which is what makes a behaviour measured
/// off a transcript attributable to a release months later.
///
/// Beside the other three rather than in them, so a session from before this
/// was written down and one whose harness would not say read alike — as
/// nothing — rather than as a guess.
#[tokio::test]
async fn a_session_records_the_release_its_harness_was_on() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let profile = saved(&pool, "work").await;

    set_grilling_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    let pairing = Pairing {
        profile,
        model: Some(MODEL.to_owned()),
    };

    start_capture(&pool, id, Some("on-2-3-0"), Some(&pairing), Some("2.3.0"))
        .await
        .unwrap();
    start_capture(&pool, id, Some("on-nothing"), Some(&pairing), None)
        .await
        .unwrap();

    let releases: Vec<Option<String>> = timeline(&pool, id)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|on| match on.event {
            Event::AgentOutput(_, ran) => Some(ran.and_then(|ran| ran.release)),
            _ => None,
        })
        .collect();

    assert_eq!(
        releases,
        vec![Some("2.3.0".to_owned()), None],
        "the one that was told a release keeps it, and the one that was not \
         has none rather than an empty one",
    );
}

/// Nothing anywhere still names a removed Profile, and the schema is what says
/// where to look.
///
/// The walk is SQLite's own answer rather than a list written here: a table
/// added next year that references `profiles` and is not reached by the removal
/// fails this rather than failing a human years later, when the foreign key
/// refuses a removal they cannot see the reason for. Every table it finds is
/// filled first, so a table reached by the walk and never written in a test is
/// not a walk nobody has run.
#[tokio::test]
async fn a_removal_leaves_no_row_anywhere_that_names_the_profile() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    // A type that keeps a home, so that `profile_homes` has a row for the walk
    // to find: a Claude Profile's account is the pair in its own row, and a
    // fixture made of one would leave that table empty.
    let profile = create_profile(&pool, &facts_for("work", codex("work")))
        .await
        .unwrap()
        .unwrap();

    set_grilling_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();
    set_review_pairing(&pool, id, &profile.id, Some(MODEL))
        .await
        .unwrap();

    // And a steer somebody is part-way through writing, whose Pairing picker
    // names the Profile: the row is beside the Conversation rather than on it,
    // and a removal that missed it would be one SQLite refused.
    open_pending_steer(&pool, id).await.unwrap();
    save_pending_steer(
        &pool,
        id,
        &PendingForm {
            pairing: Some(PendingPairing {
                profile_id: profile.id.clone(),
                model: MODEL.to_owned(),
            }),
            ..PendingForm::default()
        },
    )
    .await
    .unwrap();

    // The Repo's memory of what it was last grilled with, which is the one
    // table naming a Profile that is not a Conversation's own column.
    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    let naming = names_a_profile(&pool).await;

    assert!(
        !naming.is_empty(),
        "the schema has tables that name a Profile",
    );

    for (table, column) in &naming {
        assert!(
            naming_rows(&pool, table, column, &profile.id).await > 0,
            "nothing in {table}.{column} names the Profile, so its removal is \
             something this test never sees happen",
        );
    }

    assert_eq!(
        delete_profile(&pool, &profile.id).await.unwrap(),
        Deleting::Deleted
    );

    for (table, column) in &naming {
        assert_eq!(
            naming_rows(&pool, table, column, &profile.id).await,
            0,
            "{table}.{column} still names the Profile that was removed",
        );
    }
}

/// Every table-and-column pair the schema has naming a Profile, asked of
/// SQLite rather than written down here: every column called for one.
async fn names_a_profile(pool: &SqlitePool) -> Vec<(String, String)> {
    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .fetch_all(pool)
    .await
    .unwrap();

    let mut naming = Vec::new();

    for (table,) in tables {
        // A mirror's own two tables, which a record has no row in, and the
        // recorded steers, which keep the uuid of what was picked for good.
        if ["profile_models", "profile_homes", "steers"].contains(&table.as_str()) {
            continue;
        }

        let columns: Vec<(String,)> = sqlx::query_as(&format!(
            "SELECT name FROM pragma_table_info('{table}') WHERE name LIKE '%profile_id'"
        ))
        .fetch_all(pool)
        .await
        .unwrap();

        naming.extend(columns.into_iter().map(|(column,)| (table.clone(), column)));
    }

    naming.sort();
    naming
}

/// How many rows of one of them name this Profile.
async fn naming_rows(pool: &SqlitePool, table: &str, column: &str, id: &str) -> i64 {
    let (rows,): (i64,) =
        sqlx::query_as(&format!("SELECT COUNT(*) FROM {table} WHERE {column} = ?"))
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap();

    rows
}

/// The two are separate choices because they are genuinely separate accounts and
/// models — grill on fable, implement on opus.
#[tokio::test]
async fn a_conversation_chooses_its_two_pairings_independently() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let fable = saved(&pool, "fable").await;
    let opus = saved(&pool, "opus").await;

    assert_eq!(
        set_grilling_pairing(&pool, id, &fable.id, Some(MODEL))
            .await
            .unwrap(),
        Chosen::Chosen
    );

    // One chosen and not the other, which is the state the next stage refuses to
    // grill from.
    let half = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        half.pairings
            .under(&verkstead_store::Role::grilling())
            .as_ref()
            .map(|p| p.profile.id.clone()),
        Some(fable.id)
    );
    assert_eq!(
        half.pairings
            .under(&verkstead_store::Role::implementation()),
        None
    );

    assert_eq!(
        set_implementation_pairing(&pool, id, &opus.id, Some(MODEL))
            .await
            .unwrap(),
        Chosen::Chosen
    );

    let both = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        both.pairings
            .under(&verkstead_store::Role::grilling())
            .and_then(|p| p.profile.name.clone()),
        Some("fable".to_owned())
    );
    assert_eq!(
        both.pairings
            .under(&verkstead_store::Role::implementation())
            .and_then(|p| p.profile.name),
        Some("opus".to_owned())
    );
}

/// Both halves of the choice come back, and the model is the one that was
/// paired rather than whatever the Profile lists first.
#[tokio::test]
async fn a_pairing_holds_the_model_it_was_chosen_with() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let profile = create_profile(
        &pool,
        &ProfileFacts {
            models: vec!["claude-opus-5".to_owned(), "claude-fable-5".to_owned()],
            memory: true,
            ..facts("work")
        },
    )
    .await
    .unwrap()
    .unwrap();

    set_grilling_pairing(&pool, id, &profile.id, Some("claude-fable-5"))
        .await
        .unwrap();

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    let pairing = conversation
        .pairings
        .under(&verkstead_store::Role::grilling())
        .expect("a Pairing was picked");

    assert_eq!(pairing.model.as_deref(), Some("claude-fable-5"));
    assert_eq!(pairing.runs_on(), Some("claude-fable-5"));

    // And choosing again replaces both halves rather than leaving the old model
    // beside the new Profile.
    set_grilling_pairing(&pool, id, &profile.id, Some("claude-opus-5"))
        .await
        .unwrap();

    assert_eq!(
        load_conversation(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .under(&verkstead_store::Role::grilling())
            .and_then(|pairing| pairing.model.clone()),
        Some("claude-opus-5".to_owned())
    );
}

/// A Conversation that chose a Profile before there was a model to choose
/// beside it goes on running what that Profile carries — which is what carries
/// every Conversation started before pairings existed across.
#[tokio::test]
async fn a_profile_chosen_before_pairings_runs_on_the_model_it_carried() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let profile = saved(&pool, "work").await;

    // The Profile half alone, which is the whole of what an old choice wrote.
    sqlx::query(
        "INSERT INTO conversation_pairings (conversation_id, role, profile_id)
         VALUES (?, 'grilling', ?)",
    )
    .bind(id)
    .bind(profile.id)
    .execute(&pool)
    .await
    .unwrap();

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    let pairing = conversation
        .pairings
        .under(&verkstead_store::Role::grilling())
        .expect("a Pairing was picked");

    assert_eq!(pairing.model, None);
    assert_eq!(pairing.runs_on(), Some(MODEL));
}

/// Both Pairings are fixed when grilling starts, the way the branch, the base
/// commit and the Brief are: what runs the work is settled before the work
/// begins rather than swapped underneath it.
#[tokio::test]
async fn a_pairing_cannot_be_chosen_once_grilling_has_started() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let fable = saved(&pool, "fable").await;
    let opus = saved(&pool, "opus").await;

    set_grilling_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    assert_eq!(
        set_grilling_pairing(&pool, id, &opus.id, Some(MODEL))
            .await
            .unwrap(),
        Chosen::NotDrafting
    );
    assert_eq!(
        set_implementation_pairing(&pool, id, &opus.id, Some(MODEL))
            .await
            .unwrap(),
        Chosen::NotDrafting
    );

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling())
            .and_then(|p| p.profile.name.clone()),
        Some("fable".to_owned())
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation())
            .and_then(|p| p.profile.name),
        Some("fable".to_owned())
    );
}

/// The same Profile may fill both roles: they are roles a Profile is used in,
/// not kinds of Profile.
#[tokio::test]
async fn one_profile_can_be_both_of_a_conversations_choices() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let only = saved(&pool, "work").await;

    set_grilling_pairing(&pool, id, &only.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &only.id, Some(MODEL))
        .await
        .unwrap();

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling())
            .map(|p| p.profile.id.clone()),
        Some(only.id.clone())
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation())
            .map(|p| p.profile.id.clone()),
        Some(only.id.clone())
    );
}

/// A column naming a Profile that is not there would be a session that fails to
/// start later, so the choice is refused now.
#[tokio::test]
async fn a_profile_that_is_not_there_cannot_be_chosen() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert_eq!(
        set_grilling_pairing(&pool, id, "no-such-profile", Some(MODEL))
            .await
            .unwrap(),
        Chosen::NoSuchProfile
    );
    assert_eq!(
        set_implementation_pairing(&pool, id, "no-such-profile", Some(MODEL))
            .await
            .unwrap(),
        Chosen::NoSuchProfile
    );

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling()),
        None
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation()),
        None
    );
}

#[tokio::test]
async fn choosing_on_a_conversation_that_is_not_there_says_so() {
    let (_dir, pool) = fresh_pool().await;
    let profile = saved(&pool, "work").await;

    assert_eq!(
        set_grilling_pairing(&pool, 404, &profile.id, Some(MODEL))
            .await
            .unwrap(),
        Chosen::NoSuchConversation
    );
    assert_eq!(
        set_implementation_pairing(&pool, 404, &profile.id, Some(MODEL))
            .await
            .unwrap(),
        Chosen::NoSuchConversation
    );
}

/// A Conversation starts with neither, which is what makes it not ready to
/// grill: the human chooses both before the next stage will run anything.
#[tokio::test]
async fn a_started_conversation_has_chosen_neither_pairing() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling()),
        None
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation()),
        None
    );
}

/// The point of it being in SQLite rather than in a page's memory: the server is
/// a service that restarts, and what the human settled must be there afterwards.
#[tokio::test]
async fn profiles_and_the_choices_made_of_them_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("verkstead.db");

    let pool = open_database(&database).await.unwrap();
    let id = conversation(&pool).await;
    let fable = saved(&pool, "fable").await;
    let opus = saved(&pool, "opus").await;
    set_grilling_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &opus.id, Some(MODEL))
        .await
        .unwrap();
    pool.close().await;

    let pool = open_database(&database).await.unwrap();

    assert_eq!(profiles(&pool).await.unwrap().len(), 2);
    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling())
            .and_then(|p| p.profile.name.clone()),
        Some("fable".to_owned())
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation())
            .map(|p| (p.profile.models, p.model)),
        Some((
            vec!["claude-opus-5".to_owned()],
            Some("claude-opus-5".to_owned())
        ))
    );
}

#[tokio::test]
async fn nothing_saved_means_nothing_listed() {
    let (_dir, pool) = fresh_pool().await;

    assert!(profiles(&pool).await.unwrap().is_empty());
}

/// *No review* is a choice, stored apart from having chosen nothing.
///
/// Which is the whole of why it is not simply the absence of a Pairing: a
/// picker nobody has touched and a picker moved to the row that runs nothing
/// leave the same column empty, and only one of them lets the work start.
#[tokio::test]
async fn no_review_is_a_choice_rather_than_an_empty_picker() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert_eq!(
        load_conversation(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .of(&verkstead_store::Role::review()),
        Picked::Nothing,
        "nothing has been picked yet",
    );

    assert_eq!(skip_review(&pool, id).await.unwrap(), Chosen::Chosen);

    assert_eq!(
        load_conversation(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .of(&verkstead_store::Role::review()),
        Picked::Skipped,
        "and now something has",
    );
}

/// The two rows are rows of one list, so picking either unpicks the other.
#[tokio::test]
async fn picking_a_review_pairing_and_picking_none_replace_each_other() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let fable = saved(&pool, "fable").await;

    set_review_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();
    skip_review(&pool, id).await.unwrap();

    assert_eq!(
        load_conversation(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .of(&verkstead_store::Role::review()),
        Picked::Skipped,
        "the account it was going to be reviewed under is off it",
    );

    set_review_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();

    let picked = load_conversation(&pool, id)
        .await
        .unwrap()
        .unwrap()
        .pairings
        .of(&verkstead_store::Role::review());

    assert_eq!(
        picked.pairing().map(|pairing| pairing.profile.id.clone()),
        Some(fable.id),
        "and picking an account back takes the row that ran nothing away",
    );
}

/// And it is fixed when grilling starts, exactly as the Pairings beside it are.
#[tokio::test]
async fn no_review_cannot_be_picked_once_grilling_has_started() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;
    let fable = saved(&pool, "fable").await;

    set_grilling_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();
    set_review_pairing(&pool, id, &fable.id, Some(MODEL))
        .await
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    assert_eq!(skip_review(&pool, id).await.unwrap(), Chosen::NotDrafting);

    assert_eq!(
        load_conversation(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .of(&verkstead_store::Role::review())
            .pairing()
            .map(|pairing| pairing.profile.id.clone()),
        Some(fable.id),
        "and what it was grilled under is exactly where it was",
    );
}

/// A Profile saved here is minted a uuid of its own, and two are never alike.
#[tokio::test]
async fn a_profile_saved_here_is_named_by_a_uuid_of_its_own() {
    let (_dir, pool) = fresh_pool().await;
    let work = saved(&pool, "work").await;
    let personal = saved(&pool, "personal").await;

    for profile in [&work, &personal] {
        assert_eq!(profile.id.len(), 36, "a uuid: {}", profile.id);
        assert_eq!(profile.minted, None, "and never numbered anything else");
    }
    assert_ne!(work.id, personal.id);
    assert_eq!(load_profile(&pool, &work.id).await.unwrap(), Some(work));
}

/// The member the records below arrive from.
const HOME: &str = "ff11223344556677889900aabbccddee";

/// The uuid that member's Profile is a record under.
const AT_HOME: &str = "5a1e0c3d-7b2f-4e8a-9c6d-1f0e2d3c4b5a";

/// A member's Profile record arriving, written by [`HOME`] at `updated_at`:
/// named `name`, Claude, and where it was minted where that is said. Removed
/// where `removed` says so.
async fn arrived(
    pool: &SqlitePool,
    name: &str,
    minted: Option<i64>,
    updated_at: i64,
    removed: bool,
) {
    merge::<Profiles>(
        pool,
        &[Record {
            uuid: AT_HOME.to_owned(),
            updated_at,
            deleted_at: removed.then_some(updated_at),
            written_by: HOME.to_owned(),
            fields: ProfileRecord {
                name: Some(name.to_owned()),
                harness: "claude".to_owned(),
                models: vec![MODEL.to_owned()],
                memory: true,
                minted_on: minted.map(|_| HOME.to_owned()),
                minted_id: minted,
            },
        }],
    )
    .await
    .unwrap();
}

/// And that member's binding of it, its paths for `name`'s account.
async fn bound_at_home(pool: &SqlitePool, name: &str) {
    let account = claude(name);
    let [claude_dir, config_file] = account.paths().try_into().unwrap();

    merge::<Bindings>(
        pool,
        &[Record {
            uuid: binding_uuid(AT_HOME, HOME),
            updated_at: 1,
            deleted_at: None,
            written_by: HOME.to_owned(),
            fields: Binding {
                claude_dir: Some(claude_dir.to_string_lossy().into_owned()),
                config_file: Some(config_file.to_string_lossy().into_owned()),
                home: None,
                paths: Default::default(),
                login: true,
            },
        }],
    )
    .await
    .unwrap();
}

/// A Profile arriving from a member is listed and picked here like one saved
/// here, with no binding of this device's: bound on the member, and its paths
/// the member's.
#[tokio::test]
async fn a_members_profile_is_listed_with_no_binding_here() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    arrived(&pool, "theirs", None, 1, false).await;

    let listed = profiles(&pool).await.unwrap();
    assert_eq!(
        listed.len(),
        1,
        "listed before any binding of it has arrived"
    );
    assert_eq!(
        listed[0].unbound,
        Some(Unbound {
            bound_on: vec![],
            lending: vec![],
        }),
        "bound nowhere this device has heard of",
    );

    bound_at_home(&pool, "theirs").await;

    let held = load_profile(&pool, AT_HOME).await.unwrap().unwrap();
    assert_eq!(held.name.as_deref(), Some("theirs"));
    assert_eq!(
        held.unbound,
        Some(Unbound {
            bound_on: vec![HOME.to_owned()],
            lending: vec![HOME.to_owned()],
        }),
    );
    assert_eq!(held.account, claude("theirs"), "the member's paths");

    let id = conversation(&pool).await;
    assert_eq!(
        set_grilling_pairing(&pool, id, AT_HOME, Some(MODEL))
            .await
            .unwrap(),
        Chosen::Chosen,
        "and it is picked like any other",
    );
}

/// A member's Profile set up on this device is bound here from then on: its
/// account this device's paths, and the member's binding left as it was.
#[tokio::test]
async fn a_members_profile_bound_here_runs_as_this_devices_account() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    arrived(&pool, "theirs", None, 1, false).await;
    bound_at_home(&pool, "theirs").await;

    assert_eq!(
        bind_profile_here(&pool, AT_HOME, &claude("ours"), true)
            .await
            .unwrap(),
        Saving::Saved,
    );

    let held = load_profile(&pool, AT_HOME).await.unwrap().unwrap();
    assert_eq!(held.unbound, None, "bound here now");
    assert_eq!(held.account, claude("ours"), "at this device's paths");
    assert_eq!(held.name.as_deref(), Some("theirs"), "the record untouched");

    let bindings: Vec<_> = records::<Bindings>(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|binding| binding.uuid)
        .collect();
    assert!(
        bindings.contains(&binding_uuid(AT_HOME, HOME)),
        "and the member's binding is still the member's",
    );

    assert_eq!(
        bind_profile_here(&pool, "no-such-profile", &claude("ours"), true)
            .await
            .unwrap(),
        Saving::NoSuchProfile,
    );
}

/// A binding says whether the account at its paths holds a login, as the
/// device bound on it last looked: written over this device's own binding where
/// it moved, kept by a save that keeps the paths, and a member's binding that
/// holds none is no device to fetch the account from.
#[tokio::test]
async fn a_binding_says_whether_its_account_holds_a_login() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    let ours = saved(&pool, "ours").await;

    let login = |pool: SqlitePool, id: String| async move {
        records::<Bindings>(&pool)
            .await
            .unwrap()
            .into_iter()
            .find(|binding| binding.uuid == binding_uuid(&id, THIS_DEVICE))
            .expect("this device's binding")
            .fields
            .login
    };

    assert!(
        login(pool.clone(), ours.id.clone()).await,
        "taken to hold one until this device has looked",
    );

    let held = [(ours.id.clone(), false)];
    assert!(logins_held(&pool, &held).await.unwrap(), "moved");
    assert!(!logins_held(&pool, &held).await.unwrap(), "and said once");
    assert!(!login(pool.clone(), ours.id.clone()).await);

    update_profile(&pool, &ours.id, &facts_for("renamed", claude("ours")))
        .await
        .unwrap();
    assert!(
        !login(pool.clone(), ours.id.clone()).await,
        "a save over the same paths keeps what was looked",
    );

    // A member's, bound there with no login file.
    arrived(&pool, "theirs", None, 1, false).await;
    bound_at_home(&pool, "theirs").await;

    let mut binding = records::<Bindings>(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|binding| binding.uuid == binding_uuid(AT_HOME, HOME))
        .unwrap();
    binding.fields.login = false;
    binding.updated_at = 2;
    merge::<Bindings>(&pool, &[binding]).await.unwrap();

    assert!(
        !logins_held(&pool, &[(AT_HOME.to_owned(), true)])
            .await
            .unwrap(),
        "and nothing is said over another device's binding",
    );

    assert_eq!(
        load_profile(&pool, AT_HOME).await.unwrap().unwrap().unbound,
        Some(Unbound {
            bound_on: vec![HOME.to_owned()],
            lending: vec![],
        }),
        "bound there, and nothing to fetch from it",
    );
}

/// An OpenCode account needs no login file to run, so a member's binding of
/// one that holds none is still a device to fetch it from — and the binding
/// goes on saying the file is not there.
#[tokio::test]
async fn a_members_opencode_binding_with_no_login_is_still_a_source() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    merge::<Profiles>(
        &pool,
        &[Record {
            uuid: AT_HOME.to_owned(),
            updated_at: 1,
            deleted_at: None,
            written_by: HOME.to_owned(),
            fields: ProfileRecord {
                name: Some("theirs".to_owned()),
                harness: "opencode".to_owned(),
                models: vec!["opencode/big-pickle".to_owned()],
                memory: true,
                minted_on: None,
                minted_id: None,
            },
        }],
    )
    .await
    .unwrap();

    let account = opencode("theirs");
    let home = account.directory();

    merge::<Bindings>(
        &pool,
        &[Record {
            uuid: binding_uuid(AT_HOME, HOME),
            updated_at: 1,
            deleted_at: None,
            written_by: HOME.to_owned(),
            fields: Binding {
                claude_dir: None,
                config_file: None,
                home: Some(home.to_string_lossy().into_owned()),
                paths: Default::default(),
                login: false,
            },
        }],
    )
    .await
    .unwrap();

    assert_eq!(
        load_profile(&pool, AT_HOME).await.unwrap().unwrap().unbound,
        Some(Unbound {
            bound_on: vec![HOME.to_owned()],
            lending: vec![HOME.to_owned()],
        }),
        "bound there, and fetched from there with no login in it",
    );

    let binding = records::<Bindings>(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|binding| binding.uuid == binding_uuid(AT_HOME, HOME))
        .unwrap();
    assert!(!binding.fields.login, "and the binding still says no file");
}

/// A save that looked at the account says on its binding what it found, in the
/// write that makes the binding: nothing a member pulls in between can read a
/// fresh account as holding a login it has not got.
#[tokio::test]
async fn a_save_that_looked_says_the_login_it_found() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    let login = |pool: SqlitePool, id: String| async move {
        records::<Bindings>(&pool)
            .await
            .unwrap()
            .into_iter()
            .find(|binding| binding.uuid == binding_uuid(&id, THIS_DEVICE))
            .expect("this device's binding")
            .fields
            .login
    };

    let ours = create_profile_holding(&pool, &facts("ours"), false)
        .await
        .unwrap()
        .unwrap();

    assert!(
        !login(pool.clone(), ours.id.clone()).await,
        "none, from the first write of it",
    );

    update_profile_holding(&pool, &ours.id, &facts_for("renamed", claude("ours")), true)
        .await
        .unwrap();

    assert!(
        login(pool.clone(), ours.id.clone()).await,
        "and a save over the same paths says what it looked at since",
    );
}

/// A Profile this device holds no binding of is rewritten as a record alone:
/// its harness is kept and no binding of this device's is written, whatever
/// account the save carried.
#[tokio::test]
async fn editing_a_profile_not_bound_here_writes_the_record_alone() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    arrived(&pool, "theirs", None, 1, false).await;
    bound_at_home(&pool, "theirs").await;

    assert_eq!(
        update_profile(&pool, AT_HOME, &facts_for("renamed", codex("mine")))
            .await
            .unwrap(),
        Saving::Saved,
    );

    let held = load_profile(&pool, AT_HOME).await.unwrap().unwrap();
    assert_eq!(held.name.as_deref(), Some("renamed"));
    assert_eq!(held.agent_type(), AgentType::CLAUDE, "its harness kept");
    assert_eq!(held.account, claude("theirs"), "and the member's paths");
    assert!(held.unbound.is_some(), "and still no binding here");

    let bindings = records::<Bindings>(&pool).await.unwrap();
    assert_eq!(bindings.len(), 1, "the member's alone");

    let record = records::<Profiles>(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|record| record.uuid == AT_HOME)
        .unwrap();
    assert_eq!(
        record.written_by, THIS_DEVICE,
        "a write of this device's own"
    );
}

/// A record arriving removed nulls every Pairing on this device that named it,
/// as removing one here does, and the Profile is in no list after it.
#[tokio::test]
async fn a_record_arriving_removed_nulls_every_pairing_that_named_it() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    arrived(&pool, "theirs", None, 1, false).await;
    bound_at_home(&pool, "theirs").await;

    let id = conversation(&pool).await;
    set_grilling_pairing(&pool, id, AT_HOME, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(&pool, id, AT_HOME, Some(MODEL))
        .await
        .unwrap();

    arrived(&pool, "theirs", None, 2, true).await;

    let settled = settle(&pool).await.unwrap();
    assert_eq!(settled.removed, vec![AT_HOME.to_owned()]);

    for (table, column) in names_a_profile(&pool).await {
        assert_eq!(
            naming_rows(&pool, &table, &column, AT_HOME).await,
            0,
            "{table}.{column} still names the removed Profile",
        );
    }

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::grilling()),
        None
    );
    assert_eq!(
        conversation
            .pairings
            .under(&verkstead_store::Role::implementation()),
        None
    );
    assert!(profiles(&pool).await.unwrap().is_empty());
}

/// A mirror held from before the uuids: the member's Profile once numbered 7
/// there, under a provisional uuid of this device's minting — a row of the old
/// table, which is in no list.
///
/// Every Pairing is made against it while it is a record, which is the only
/// thing a Pairing can be made against now, and then the record is turned into
/// the row a database from before this release holds.
async fn provisional(pool: &SqlitePool, id: i64) -> String {
    let provisional = "0d0e0f10-1112-4314-9516-171819202122".to_owned();

    merge::<Profiles>(
        pool,
        &[Record {
            uuid: provisional.clone(),
            updated_at: 1,
            deleted_at: None,
            written_by: HOME.to_owned(),
            fields: ProfileRecord {
                name: Some("work".to_owned()),
                harness: "claude".to_owned(),
                models: vec![MODEL.to_owned()],
                memory: true,
                minted_on: None,
                minted_id: None,
            },
        }],
    )
    .await
    .unwrap();

    set_grilling_pairing(pool, id, &provisional, Some(MODEL))
        .await
        .unwrap();
    set_implementation_pairing(pool, id, &provisional, Some(MODEL))
        .await
        .unwrap();
    set_review_pairing(pool, id, &provisional, Some(MODEL))
        .await
        .unwrap();

    open_pending_steer(pool, id).await.unwrap();
    save_pending_steer(
        pool,
        id,
        &PendingForm {
            pairing: Some(PendingPairing {
                profile_id: provisional.clone(),
                model: MODEL.to_owned(),
            }),
            ..PendingForm::default()
        },
    )
    .await
    .unwrap();

    sqlx::query("DELETE FROM replicated WHERE uuid = ?")
        .bind(&provisional)
        .execute(pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO profiles
             (id, name, claude_dir, config_file, model, agent_type, memory, home_device, home_id)
         VALUES (?, 'work', '/theirs/.claude', '/theirs/.claude.json', ?, 'claude', 1, ?, 7)",
    )
    .bind(&provisional)
    .bind(MODEL)
    .bind(HOME)
    .execute(pool)
    .await
    .unwrap();

    provisional
}

/// A mirror from before the uuids is in no list while it is provisional, its
/// Pairings kept; and once its home's record arrives carrying where it was
/// minted, every row that named the provisional uuid names the record's, with
/// nothing nulled on the way, and the row is gone.
#[tokio::test]
async fn a_provisional_mirror_is_bridged_onto_the_record_its_home_published() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();
    let id = conversation(&pool).await;

    let provisional = provisional(&pool, id).await;

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/var/lib/verkstead/worktrees/verkstead-amber-kestrel"),
        &[],
    )
    .await
    .unwrap();

    // And the two columns that name one beyond the pickers: the Profile a
    // signed-out stop waits on, and a recorded steer's.
    sqlx::query("UPDATE conversations SET stopped_signed_out = ? WHERE id = ?")
        .bind(&provisional)
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    let mut naming = names_a_profile(&pool).await;
    naming.push(("conversations".to_owned(), "stopped_signed_out".to_owned()));

    for (table, column) in &naming {
        assert!(
            naming_rows(&pool, table, column, &provisional).await > 0,
            "nothing in {table}.{column} names the mirror, so its bridge is something \
             this test never sees",
        );
    }

    assert!(
        profiles(&pool).await.unwrap().is_empty(),
        "a provisional mirror is in no list",
    );
    assert_eq!(
        settle(&pool).await.unwrap(),
        Settled::default(),
        "and nothing bridges it before its home's record arrives",
    );

    arrived(&pool, "work", Some(7), 1, false).await;

    assert_eq!(
        settle(&pool).await.unwrap().bridged,
        vec![(provisional.clone(), AT_HOME.to_owned())],
    );

    for (table, column) in &naming {
        assert_eq!(
            naming_rows(&pool, table, column, &provisional).await,
            0,
            "{table}.{column} still names the provisional uuid",
        );
        assert!(
            naming_rows(&pool, table, column, AT_HOME).await > 0,
            "{table}.{column} lost the Profile rather than following it",
        );
    }

    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM profiles")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0, "no mirror row is left");

    assert_eq!(
        load_conversation(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .pairings
            .under(&verkstead_store::Role::grilling())
            .map(|pairing| pairing.profile.id),
        Some(AT_HOME.to_owned()),
        "the Pairing draws the record",
    );

    assert!(
        settle(&pool).await.unwrap().bridged.is_empty(),
        "and a second settling finds nothing left to bridge",
    );
}

/// What a member's other Profiles were numbered, and what another member's
/// were, bridge nothing.
#[tokio::test]
async fn a_pair_that_matches_no_mirror_bridges_nothing() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let provisional = provisional(&pool, id).await;

    arrived(&pool, "work", Some(8), 1, false).await;
    assert!(settle(&pool).await.unwrap().bridged.is_empty());

    assert_eq!(
        naming_rows(&pool, "conversation_pairings", "profile_id", &provisional).await,
        3,
        "all three of the Conversation's Pairings still name the mirror",
    );
}

/// What this device is called, as the serve says it: the name its unnamed
/// Profiles are named after.
const CALLED: &str = "the-workstation";

/// A member's device, and the uuid of a Profile it made.
const MEMBER_DEVICE: &str = "0011223344556677889900aabbccddee";
const MEMBER: &str = "7d3c1b2a-0f4e-4a5b-9c8d-1e2f3a4b5c6d";

/// A member, written down the way a link writes one.
async fn linked(pool: &SqlitePool, device: &str) {
    record_member(
        pool,
        &Linking {
            device: device.to_owned(),
            name: format!("{device}-machine"),
            os: "Linux".to_owned(),
            addresses: vec!["127.0.0.1:1".to_owned()],
            fingerprint: format!("{device}-fingerprint"),
            kept_by: None,
            version: None,
            install: None,
        },
    )
    .await
    .unwrap();
}

/// What every Profile here is called, by harness, in the order written down.
async fn called_here(pool: &SqlitePool) -> Vec<(String, Option<String>)> {
    records::<Profiles>(pool)
        .await
        .unwrap()
        .into_iter()
        .map(|record| (record.fields.harness, record.fields.name))
        .collect()
}

/// A device in no cluster leaves its unnamed Profiles unnamed: there is
/// nothing for them to be told apart from.
#[tokio::test]
async fn a_device_in_no_cluster_leaves_its_unnamed_profiles_unnamed() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    create_profile(&pool, &unnamed(claude("default")))
        .await
        .unwrap()
        .unwrap();

    assert!(this_device_called(&pool, CALLED).await.unwrap().is_empty());
    assert!(this_device_called(&pool, CALLED).await.unwrap().is_empty());

    assert_eq!(called_here(&pool).await, [("claude".to_owned(), None)]);
}

/// **At the switch, on a device that has members**: the serve saying what it
/// is called names each of its own unnamed Profiles after it, whatever the
/// harness — and never one a member made, which is bound there, nor one
/// already named, nor one removed.
#[tokio::test]
async fn at_the_switch_a_device_with_members_names_its_own_unnamed_profiles() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    let claude_one = create_profile(&pool, &unnamed(claude("default")))
        .await
        .unwrap()
        .unwrap();
    let codex_one = create_profile(&pool, &unnamed(codex("default")))
        .await
        .unwrap()
        .unwrap();
    saved(&pool, "work").await;

    // A Profile already called what this device is, which the naming is not
    // turned away by: the rules are the press's.
    saved(&pool, CALLED).await;

    profile_arrived(&pool, MEMBER, MEMBER_DEVICE, &unnamed(claude("theirs")))
        .await
        .unwrap();

    linked(&pool, MEMBER_DEVICE).await;

    assert_eq!(
        called_here(&pool)
            .await
            .iter()
            .filter(|(_, name)| name.is_none())
            .count(),
        3,
        "nothing is named while the serve has not said what this device is called",
    );

    let named = this_device_called(&pool, CALLED).await.unwrap();

    assert_eq!(named, [claude_one.id.clone(), codex_one.id.clone()]);
    assert_eq!(
        called_here(&pool).await,
        [
            ("claude".to_owned(), Some(CALLED.to_owned())),
            ("codex".to_owned(), Some(CALLED.to_owned())),
            ("claude".to_owned(), Some("work".to_owned())),
            ("claude".to_owned(), Some(CALLED.to_owned())),
            ("claude".to_owned(), None),
        ],
        "this device's own, two alike with the one already called so; the member's \
         left for it to name",
    );

    let written = records::<Profiles>(&pool).await.unwrap();
    assert_eq!(
        written[0].written_by, THIS_DEVICE,
        "an ordinary record write, which replicates",
    );
}

/// **When a device first links**: the write that records its first member
/// names its own unnamed Profiles, once — a name the human cleared afterwards
/// stays cleared across a restart and a later link.
#[tokio::test]
async fn a_device_first_linking_names_its_unnamed_profiles_once() {
    let (_dir, pool) = fresh_pool().await;
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();
    this_device_called(&pool, CALLED).await.unwrap();

    let default = create_profile(&pool, &unnamed(claude("default")))
        .await
        .unwrap()
        .unwrap();

    linked(&pool, MEMBER_DEVICE).await;

    assert_eq!(
        load_profile(&pool, &default.id)
            .await
            .unwrap()
            .unwrap()
            .name
            .as_deref(),
        Some(CALLED),
        "named in the write that linked it",
    );

    assert_eq!(
        update_profile(&pool, &default.id, &unnamed(claude("default")))
            .await
            .unwrap(),
        Saving::Saved,
        "and the human clears it",
    );

    // A restart, which says the name again, and a later link.
    assert!(this_device_called(&pool, CALLED).await.unwrap().is_empty());
    linked(&pool, "ff11223344556677889900aabbccddee").await;

    assert_eq!(
        load_profile(&pool, &default.id)
            .await
            .unwrap()
            .unwrap()
            .name,
        None,
        "the name cleared stays cleared",
    );
}

//! **The work settings as records** (ADR-0033): the settings that are about
//! the work rather than about the machine they were set on hold for the whole
//! cluster, each one a record of this kind rather than a key of each device's
//! `config.yaml`.
//!
//! **One kind, a record per setting**, and which setting a record is, is its
//! uuid: a fixed constant per key, the same on every device, the way the
//! Instructions' one record is — see [`THE_CONFLICT_RESOLUTION`], the first of
//! them. One record per setting rather than one for all of them, so that a
//! pick made on one device and a save made on another at the same moment lose
//! nothing of each other: the merge is per record, and two settings are two
//! records.
//!
//! **A record this release does not know is still readable.** The whole table
//! of a kind deserializes in one read, here and on the member being pulled, so
//! a setting a newer device wrote has to come out as *something* rather than
//! failing every other record of the kind with it — hence [`Fields`], which
//! keeps what it cannot place exactly as it arrived and hands it on unchanged.
//!
//! **Taken up out of `config.yaml` once, key by key.** Each key is read at the
//! serve, stamped older than any edit and dropped from the file, under a
//! marker of its own — the way one Plugin language is taken up apart from the
//! rest, see [`replicated::take_up_as_the_oldest_as`] — so one setting
//! becoming a record never disturbs the ones that already are. Three rules for
//! the move:
//!
//! - **Only a value somebody chose is taken up.** Every form of the settings
//!   page sends every setting on every save, so most devices' files hold the
//!   default written on their behalf rather than picked. A key holding the
//!   default is dropped and no record written for it, which leaves the Device
//!   Id's tie-break deciding only ever between two real choices.
//! - **A value taken up is stamped at the epoch**, older than any edit, so any
//!   edit made since an upgrade wins, and between two devices' taken-up values
//!   the Device Id decides.
//! - **An Annex takes nothing up.** Its `config.yaml` held only its Keeper's
//!   old copy, handed in at boot, so the key is dropped rather than taken up
//!   and the Annex is given the setting by its Keeper as a member, like any
//!   other.
//!
//! **Held in memory for the settings**, as the Instructions are and for their
//! reason: a session's git and a sandbox are composed on blocking threads from
//! the files alone, so every write here and every merge hands the value on to
//! [`Settings::holding_conflict_resolution`]. From then on nothing else has to
//! be taught: every reader of the setting goes through [`Settings::config`],
//! which lays the record over the file.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use verkstead_schema::Nudge;

use super::Replicating;
use crate::AppState;
use crate::relaying::Read;
use crate::settings::Settings;
use crate::store::ConflictResolution;
use crate::store::replicated::{self, Kind, Written};

/// The work settings, as a kind of record.
pub struct WorkSettings;

impl Kind for WorkSettings {
    const NAME: &'static str = "work_settings";
    type Fields = Fields;
}

impl Replicating for WorkSettings {
    const MOVED: Nudge = Nudge::WorkSettings;
    const READ: Read = Read::WorkSettings;

    /// The merged settings held for the files — taken up first, where a server
    /// stood up without a serve has not — and the pages told.
    async fn merged(state: &AppState) -> Result<()> {
        taken_up(&state.pool, &state.settings, &state.device).await?;
        held(&state.pool, &state.settings).await?;

        state.nudges.announce_here(Nudge::WorkSettings);

        Ok(())
    }
}

/// The uuid the conflict resolution is kept under, which is the same on every
/// device.
pub const THE_CONFLICT_RESOLUTION: &str = "b4f1c6a8-2d57-4e39-9c08-7a51e3b2d6f4";

/// What a record of this kind holds besides its own stamps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Fields {
    /// A setting this release knows, tagged by which.
    Known(Setting),

    /// And one a newer device wrote, kept as it arrived so a merge here
    /// neither drops it nor rewrites it.
    Unknown(serde_json::Value),
}

/// One work setting's value, tagged by which setting it is.
///
/// Tagged although the uuid says the same thing, because the tag is what tells
/// a value this release knows from one it does not: a body with no tag it
/// recognises is [`Fields::Unknown`], whatever shape it happens to have.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "setting", rename_all = "snake_case")]
pub enum Setting {
    /// How a conflicted pull request is resolved where its Repo says nothing
    /// of its own.
    ConflictResolution { resolution: ConflictResolution },
}

/// How a conflict is resolved as the record says it, or `None` where there is
/// no record — which is nobody of the cluster having picked, and so the merge
/// [`crate::settings::Config::conflict_resolution`] falls back to.
///
/// A record holding something this release cannot place is `None` too: it is
/// not a strategy this device can obey, and the safe half of the choice is
/// what a device that cannot read the pick does.
pub async fn conflict_resolution(pool: &SqlitePool) -> Result<Option<ConflictResolution>> {
    Ok(replicated::live_records::<WorkSettings>(pool)
        .await?
        .into_iter()
        .find(|record| record.uuid == THE_CONFLICT_RESOLUTION)
        .and_then(|record| match record.fields {
            Fields::Known(Setting::ConflictResolution { resolution }) => Some(resolution),
            Fields::Unknown(_) => None,
        }))
}

/// What the conflict resolution's take-up is marked as, apart from every other
/// setting of the kind — see [`replicated::take_up_as_the_oldest_as`].
const RESOLUTION_TAKEN_UP: &str = "work_settings.conflict_resolution";

/// Take the conflict resolution up out of `config.yaml` into the table, where
/// it has not been already, and hold the record's value for the settings
/// either way.
///
/// **Once**, the database first and the file second, as the Instructions are
/// — see [`super::instructions::taken_up`]. A file that will not parse is left
/// alone and nothing taken up until the human fixes it. After the move, a
/// `conflict_resolution:` key written into the file by hand is ignored, and
/// [`Settings::config`] says so in the log.
pub async fn taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    if settings.holds_conflict_resolution() {
        return Ok(());
    }

    if !replicated::taken_up_as(pool, RESOLUTION_TAKEN_UP).await? {
        let settings_ = settings.clone();
        let read =
            tokio::task::spawn_blocking(move || settings_.conflict_resolution_as_written()).await?;

        if let Some((written, annex)) = read {
            // Nothing taken up of a key nobody chose — the merge every form
            // writes on everybody's behalf — nor of an Annex's, which is its
            // Keeper's old copy.
            let kept = match written {
                Some(ConflictResolution::Rebase) if !annex => vec![(
                    THE_CONFLICT_RESOLUTION.to_owned(),
                    Fields::Known(Setting::ConflictResolution {
                        resolution: ConflictResolution::Rebase,
                    }),
                )],
                _ => Vec::new(),
            };

            replicated::take_up_as_the_oldest_as::<WorkSettings>(
                pool,
                device,
                RESOLUTION_TAKEN_UP,
                &kept,
            )
            .await
            .context("taking the conflict resolution up out of config.yaml")?;

            if !kept.is_empty() {
                tracing::info!(
                    "how a conflict is resolved is a record in the database now, out of \
                     config.yaml"
                );
            }

            let settings = settings.clone();
            tokio::task::spawn_blocking(move || settings.dropping_the_conflict_resolution())
                .await?
                .context("taking the `conflict_resolution:` key out of config.yaml")?;
        }
    }

    held(pool, settings).await
}

/// Hand the record's value on to the settings, which is what every reader of
/// the setting reads it out of.
pub async fn held(pool: &SqlitePool, settings: &Settings) -> Result<()> {
    settings.holding_conflict_resolution(conflict_resolution(pool).await?);

    Ok(())
}

/// Write `picked` as how a conflict is resolved, made here by `device` —
/// **only where it differs from the record's**: one request saves every
/// section of the settings page, and a save about something else is no write
/// of this record, nor any news to the cluster. `true` where it was written.
///
/// A pick that matches what the record already says is no write, and so is the
/// merge where there is no record at all — the state a Verkstead nobody has
/// configured is in, which the absence of a record is what says.
pub async fn saved(
    pool: &SqlitePool,
    settings: &Settings,
    device: &str,
    picked: ConflictResolution,
) -> Result<bool> {
    taken_up(pool, settings, device).await?;

    let standing = conflict_resolution(pool).await?;

    if standing == Some(picked) || (standing.is_none() && picked == ConflictResolution::Merge) {
        return Ok(false);
    }

    let written = replicated::write::<WorkSettings>(
        pool,
        device,
        THE_CONFLICT_RESOLUTION,
        &Fields::Known(Setting::ConflictResolution { resolution: picked }),
    )
    .await?;

    held(pool, settings).await?;

    Ok(written == Written::Written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::replicated::Record;

    /// A database and settings files in one fresh Data Directory.
    async fn fresh() -> (tempfile::TempDir, SqlitePool, Settings) {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::store::open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();
        let settings = Settings::in_data_dir(dir.path());

        (dir, pool, settings)
    }

    async fn stamp(pool: &SqlitePool) -> Option<(i64, String)> {
        replicated::records::<WorkSettings>(pool)
            .await
            .unwrap()
            .into_iter()
            .next()
            .map(|record| (record.updated_at, record.written_by))
    }

    /// An installation whose `config.yaml` named a strategy starts with that
    /// strategy out of the database, stamped older than any edit, and the key
    /// gone from the file; a hand-edited key added afterwards is ignored, at
    /// the next start too.
    #[tokio::test]
    async fn the_strategy_in_config_yaml_is_taken_up_and_a_later_key_ignored() {
        let (dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "conflict_resolution: rebase\nshare_on_done: true\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(
            conflict_resolution(&pool).await.unwrap(),
            Some(ConflictResolution::Rebase)
        );
        assert_eq!(stamp(&pool).await, Some((0, "this-device".to_owned())));
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("conflict_resolution"), "{written}");
        assert!(written.contains("share_on_done: true"), "{written}");

        std::fs::write(settings.config_path(), "conflict_resolution: merge\n").unwrap();
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );

        let restarted = Settings::in_data_dir(dir.path());
        restarted.forgetting_the_conflict_resolution();
        taken_up(&pool, &restarted, "this-device").await.unwrap();

        assert_eq!(
            restarted.config().conflict_resolution(),
            ConflictResolution::Rebase
        );
    }

    /// A file that never named a strategy takes nothing up, and neither does
    /// one holding the merge every form writes on everybody's behalf: there is
    /// no record at all, so nobody's pick is wiped — and the key is gone from
    /// the file either way.
    #[tokio::test]
    async fn only_a_strategy_somebody_picked_is_taken_up() {
        for file in ["", "share_on_done: true\n", "conflict_resolution: merge\n"] {
            let (_dir, pool, settings) = fresh().await;
            std::fs::write(settings.config_path(), file).unwrap();

            taken_up(&pool, &settings, "this-device").await.unwrap();

            assert_eq!(stamp(&pool).await, None, "{file:?}");
            assert!(
                replicated::taken_up_as(&pool, RESOLUTION_TAKEN_UP)
                    .await
                    .unwrap()
            );
            assert_eq!(
                settings.config().conflict_resolution(),
                ConflictResolution::Merge,
                "{file:?}"
            );

            let written = std::fs::read_to_string(settings.config_path()).unwrap();
            assert!(!written.contains("conflict_resolution"), "{written}");
        }
    }

    /// An Annex's `conflict_resolution:` key is its Keeper's old copy: dropped
    /// from the file and not taken up.
    #[tokio::test]
    async fn an_annex_takes_nothing_up() {
        let (_dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "conflict_resolution: rebase\nkept_by:\n  device: a\n  fingerprint: f\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(stamp(&pool).await, None);
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Merge
        );

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("conflict_resolution"), "{written}");
        assert!(written.contains("kept_by"), "{written}");
    }

    /// A save is a write only where the pick changed: the merge where there is
    /// no record, and the same word again, each leave the stamp as it was.
    #[tokio::test]
    async fn a_save_writes_only_a_changed_pick() {
        let (_dir, pool, settings) = fresh().await;

        assert!(
            !saved(&pool, &settings, "this-device", ConflictResolution::Merge)
                .await
                .unwrap()
        );
        assert_eq!(stamp(&pool).await, None, "no record made of the default");

        assert!(
            saved(&pool, &settings, "this-device", ConflictResolution::Rebase)
                .await
                .unwrap()
        );
        let first = stamp(&pool).await.unwrap();
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );

        assert!(
            !saved(&pool, &settings, "this-device", ConflictResolution::Rebase)
                .await
                .unwrap()
        );
        assert_eq!(stamp(&pool).await.unwrap(), first);

        // And back again, which is a write rather than the record's removal:
        // these records are edited and never removed.
        assert!(
            saved(&pool, &settings, "this-device", ConflictResolution::Merge)
                .await
                .unwrap()
        );
        let records = replicated::records::<WorkSettings>(&pool).await.unwrap();
        assert_eq!(records[0].deleted_at, None);
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Merge
        );
    }

    /// A member's pick merges in and wins by its stamp, and what this device
    /// then holds is what its next resolution session is told.
    #[tokio::test]
    async fn a_members_pick_wins_by_its_stamp_and_the_settings_follow() {
        let (_dir, pool, settings) = fresh().await;

        taken_up(&pool, &settings, "this-device").await.unwrap();

        let arriving = |updated_at, resolution| Record {
            uuid: THE_CONFLICT_RESOLUTION.to_owned(),
            updated_at,
            deleted_at: None,
            written_by: "far-device".to_owned(),
            fields: Fields::Known(Setting::ConflictResolution { resolution }),
        };

        assert!(
            replicated::merge::<WorkSettings>(&pool, &[arriving(10, ConflictResolution::Rebase)])
                .await
                .unwrap()
        );
        held(&pool, &settings).await.unwrap();
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );

        // An older write of the same record changes nothing, and the pull is
        // idempotent.
        assert!(
            !replicated::merge::<WorkSettings>(&pool, &[arriving(9, ConflictResolution::Merge)])
                .await
                .unwrap()
        );
        assert!(
            !replicated::merge::<WorkSettings>(&pool, &[arriving(10, ConflictResolution::Rebase)])
                .await
                .unwrap()
        );
        held(&pool, &settings).await.unwrap();
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );
    }

    /// A record a newer device wrote is kept exactly as it arrived rather than
    /// failing the kind, and it is handed back on unchanged — so the settings
    /// this release does know go on being read beside it.
    #[tokio::test]
    async fn a_setting_this_release_does_not_know_is_kept_as_it_arrived() {
        let (_dir, pool, settings) = fresh().await;

        let newer = serde_json::json!({ "setting": "whatever_comes_next", "on": true });

        replicated::merge::<WorkSettings>(
            &pool,
            &[
                Record {
                    uuid: "0f6a2c91-7b48-4d53-8e21-5c9b0a4f7d62".to_owned(),
                    updated_at: 10,
                    deleted_at: None,
                    written_by: "far-device".to_owned(),
                    fields: Fields::Unknown(newer.clone()),
                },
                Record {
                    uuid: THE_CONFLICT_RESOLUTION.to_owned(),
                    updated_at: 10,
                    deleted_at: None,
                    written_by: "far-device".to_owned(),
                    fields: Fields::Known(Setting::ConflictResolution {
                        resolution: ConflictResolution::Rebase,
                    }),
                },
            ],
        )
        .await
        .unwrap();

        let records = replicated::records::<WorkSettings>(&pool).await.unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].fields, Fields::Unknown(newer));

        held(&pool, &settings).await.unwrap();
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );
    }
}

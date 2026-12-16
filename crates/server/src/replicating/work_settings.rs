//! **The work settings as records** (ADR-0033): the settings that are about
//! the work rather than about the machine they were set on hold for the whole
//! cluster, each one a record of this kind rather than a key of each device's
//! `config.yaml`.
//!
//! **One kind, a record per setting**, and which setting a record is, is its
//! uuid: a fixed constant per key, the same on every device, the way the
//! Instructions' one record is — see [`THE_CONFLICT_RESOLUTION`], the first of
//! them, [`SHARING_ON_DONE`], [`THE_IGNORED_COMMENTS`], [`THE_CLEANUP`] and
//! [`STAGES_SIDE_BY_SIDE`]. One record per setting rather than one for all of
//! them, so that a pick made on one device and a save made on another at the
//! same moment lose nothing of each other: the merge is per record, and two
//! settings are two records.
//!
//! **A setting is not always a whole key of the file.** The side-by-side
//! switch is one key of the `at_once:` block, the two numbers beside it being
//! facts about the machine they were set on and staying in that machine's
//! file: so what is taken up and dropped here is that one key, and the block
//! stays for the numbers — see [`side_by_side_taken_up`].
//!
//! **A setting is what one pane saves**, which is why the Cleanup's two steps
//! are one record rather than two: they are one pane, one form and one save,
//! and a step's days mean nothing without whether that step is on.
//!
//! **And no record of this kind is ever removed.** Every one of these settings
//! is *edited*: a strategy picked back to the merge, a switch unticked and the
//! last rule taken off a list are each a value written again rather than a
//! record withdrawn — an empty rule list is an empty list and not an absence.
//! So nothing here writes a deletion stamp, and a removal that arrived from
//! somewhere else would say the cluster had never been configured at all.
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
//!   old copy, handed in at every boot while this was a key, so the key is
//!   dropped rather than taken up and the Annex is given the setting by the
//!   cluster as a member, like any other. A boot hands in the two at-once
//!   numbers and nothing else from then on — see
//!   [`crate::settings::Config::working_as`] — so the key stays dropped.
//!
//! **Held in memory for the settings**, as the Instructions are and for their
//! reason: a session's git and a sandbox are composed on blocking threads from
//! the files alone, so every write here and every merge hands the value on to
//! [`Settings::holding_conflict_resolution`] and the four beside it. From then
//! on nothing else has to be taught: every reader of a setting goes through
//! [`Settings::config`], which lays the records over the file.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use verkstead_schema::Nudge;

use super::Replicating;
use crate::AppState;
use crate::relaying::Read;
use crate::settings::{Cleanup, IgnoreRule, Settings};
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

/// And the one whether Done shares the record to the pull request is kept
/// under.
pub const SHARING_ON_DONE: &str = "3e8d0b27-6c94-4a1f-b5d2-9f30c7e84a16";

/// And the one the comments a review is never to address are kept under — the
/// whole list in one record, which is what makes a rule added on one device
/// and one added on another a merge the newer write settles rather than two
/// halves of a list.
pub const THE_IGNORED_COMMENTS: &str = "7a2b5f14-8e60-4d93-a1c7-0b46d9f2583e";

/// And the one what becomes of an archived Conversation is kept under — both
/// steps in the one record, which is what makes a sweep on every device work to
/// the same answer: they are one pane and one save, and a step's days mean
/// nothing without whether that step is on.
pub const THE_CLEANUP: &str = "5c9e4d83-1f27-42ab-b0e6-8d73a1c54b29";

/// And the one whether a roadmap's stages run side by side is kept under — the
/// switch alone, the two at-once numbers it is a switch over being each
/// machine's own and staying in each machine's `config.yaml` (ADR-0033).
pub const STAGES_SIDE_BY_SIDE: &str = "9d47b2e6-08c3-4f51-ae72-6b15d9c3e048";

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

    /// Whether a Conversation's record is shared to its pull request when the
    /// work settles to Done.
    ShareOnDone { on: bool },

    /// And the classes of comment a review is never to address, in the order
    /// they are read back in — the whole list, which is what one record of it
    /// means.
    IgnoredComments { rules: Vec<IgnoreRule> },

    /// And what becomes of an archived Conversation: the trim that takes its
    /// bulk and the delete that takes the whole of it, both steps together,
    /// which is what one record of it means.
    Cleanup { cleanup: Cleanup },

    /// And whether a roadmap's stages may run side by side at all. The switch
    /// alone: the two numbers it bounds are facts about the machine they were
    /// set on and are no part of this record.
    SideBySide { on: bool },
}

/// How a conflict is resolved as the record says it, or `None` where there is
/// no record — which is nobody of the cluster having picked, and so the merge
/// [`crate::settings::Config::conflict_resolution`] falls back to.
///
/// A record holding something this release cannot place is `None` too: it is
/// not a strategy this device can obey, and the safe half of the choice is
/// what a device that cannot read the pick does.
pub async fn conflict_resolution(pool: &SqlitePool) -> Result<Option<ConflictResolution>> {
    Ok(match setting_at(pool, THE_CONFLICT_RESOLUTION).await? {
        Some(Setting::ConflictResolution { resolution }) => Some(resolution),
        _ => None,
    })
}

/// Whether Done shares the record to the pull request as the record says it,
/// or `None` where there is no record — which is nobody of the cluster having
/// ticked, and so the off [`crate::settings::Config::share_on_done`] falls
/// back to.
///
/// A record this release cannot place is `None` for the reason the strategy's
/// is: the safe half of this choice is not publishing a gist under somebody's
/// own account on the word of a device that cannot be read.
pub async fn share_on_done(pool: &SqlitePool) -> Result<Option<bool>> {
    Ok(match setting_at(pool, SHARING_ON_DONE).await? {
        Some(Setting::ShareOnDone { on }) => Some(on),
        _ => None,
    })
}

/// And the comments a review is never to address as the record says them, or
/// `None` where there is no record — which is nobody of the cluster having
/// written a rule, and so no comment ignored.
///
/// `None` for a record this release cannot place too, and that is the safe
/// half here as well: a rule nothing can read is a comment addressed rather
/// than a pull request silenced.
///
/// **With a rule constraining nothing dropped**, the one refusal the reading
/// of `config.yaml` makes for itself — see
/// [`crate::settings::Config::ignored_comments`]. A rule giving neither field
/// matches *every* comment there is, so a record carrying one, however it came
/// to, would silence every pull request on this device: the same misread that
/// is refused in the file is refused here.
pub async fn ignored_comments(pool: &SqlitePool) -> Result<Option<Vec<IgnoreRule>>> {
    Ok(match setting_at(pool, THE_IGNORED_COMMENTS).await? {
        Some(Setting::IgnoredComments { rules }) => Some(
            rules
                .into_iter()
                .filter(|rule| rule.author().is_some() || rule.body().is_some())
                .collect(),
        ),
        _ => None,
    })
}

/// And what becomes of an archived Conversation as the record says it, or
/// `None` where there is no record — which is nobody of the cluster having
/// chosen either step, and so the trim at three days and no delete that
/// [`crate::settings::Cleanup`] falls back to.
///
/// A record this release cannot place is `None` too, and that is the safe half
/// here as well: a device that cannot read the block trims what nobody opens
/// twice and deletes nothing, rather than forgetting a Conversation on the word
/// of a record it cannot read.
pub async fn cleanup(pool: &SqlitePool) -> Result<Option<Cleanup>> {
    Ok(match setting_at(pool, THE_CLEANUP).await? {
        Some(Setting::Cleanup { cleanup }) => Some(cleanup),
        _ => None,
    })
}

/// And whether a roadmap's stages may run side by side as the record says it,
/// or `None` where there is no record — which is nobody of the cluster having
/// ticked, and so the one stage at a time
/// [`crate::settings::AtOnce::stages_side_by_side`] falls back to.
///
/// A record this release cannot place is `None` too, and that is the safe half
/// here as well: a device that cannot read the switch works one stage at a
/// time, which is the answer an unasked human gets (ADR-0031) and the one that
/// leaves a roadmap's branches in a single chain.
pub async fn side_by_side(pool: &SqlitePool) -> Result<Option<bool>> {
    Ok(match setting_at(pool, STAGES_SIDE_BY_SIDE).await? {
        Some(Setting::SideBySide { on }) => Some(on),
        _ => None,
    })
}

/// The setting the live record `uuid` holds, where there is one this release
/// can place.
async fn setting_at(pool: &SqlitePool, uuid: &str) -> Result<Option<Setting>> {
    Ok(replicated::live_records::<WorkSettings>(pool)
        .await?
        .into_iter()
        .find(|record| record.uuid == uuid)
        .and_then(|record| match record.fields {
            Fields::Known(setting) => Some(setting),
            Fields::Unknown(_) => None,
        }))
}

/// What the conflict resolution's take-up is marked as, apart from every other
/// setting of the kind — see [`replicated::take_up_as_the_oldest_as`].
const RESOLUTION_TAKEN_UP: &str = "work_settings.conflict_resolution";

/// And what the share-on-Done switch's is marked as.
const SHARING_TAKEN_UP: &str = "work_settings.share_on_done";

/// And the ignore rules'.
const RULES_TAKEN_UP: &str = "work_settings.ignored_comments";

/// And the Cleanup's.
const CLEANUP_TAKEN_UP: &str = "work_settings.cleanup";

/// And the side-by-side switch's — the one key of the `at_once:` block that
/// moves, under a marker naming that key rather than the block.
const SIDE_BY_SIDE_TAKEN_UP: &str = "work_settings.stages_side_by_side";

/// Take each of the work settings up out of `config.yaml` into the table,
/// where it has not been already, and hold the records' values for the
/// settings either way.
///
/// **Once each, and under a marker of its own**, so a setting that became a
/// record in an earlier release is not disturbed by one becoming a record in
/// this one. The database first and the file second, as the Instructions are
/// — see [`super::instructions::taken_up`]. A file that will not parse is left
/// alone and nothing taken up until the human fixes it. After the move, a key
/// written back into the file by hand is ignored, and [`Settings::config`]
/// says so in the log.
pub async fn taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    resolution_taken_up(pool, settings, device).await?;
    sharing_taken_up(pool, settings, device).await?;
    rules_taken_up(pool, settings, device).await?;
    cleanup_taken_up(pool, settings, device).await?;
    side_by_side_taken_up(pool, settings, device).await?;

    held(pool, settings).await
}

/// How a conflict is resolved, out of `conflict_resolution:` — see
/// [`taken_up`].
async fn resolution_taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    if settings.holds_conflict_resolution()
        || replicated::taken_up_as(pool, RESOLUTION_TAKEN_UP).await?
    {
        return Ok(());
    }

    let settings_ = settings.clone();
    let read =
        tokio::task::spawn_blocking(move || settings_.conflict_resolution_as_written()).await?;

    let Some((written, annex)) = read else {
        return Ok(());
    };

    // Nothing taken up of a key nobody chose — the merge every form writes on
    // everybody's behalf — nor of an Annex's, which is its Keeper's old copy.
    let kept = match written {
        Some(ConflictResolution::Rebase) if !annex => vec![(
            THE_CONFLICT_RESOLUTION.to_owned(),
            Fields::Known(Setting::ConflictResolution {
                resolution: ConflictResolution::Rebase,
            }),
        )],
        _ => Vec::new(),
    };

    replicated::take_up_as_the_oldest_as::<WorkSettings>(pool, device, RESOLUTION_TAKEN_UP, &kept)
        .await
        .context("taking the conflict resolution up out of config.yaml")?;

    if !kept.is_empty() {
        tracing::info!(
            "how a conflict is resolved is a record in the database now, out of config.yaml"
        );
    }

    let settings = settings.clone();
    tokio::task::spawn_blocking(move || settings.dropping_the_conflict_resolution())
        .await?
        .context("taking the `conflict_resolution:` key out of config.yaml")?;

    Ok(())
}

/// And whether Done shares the record, out of `share_on_done:`.
///
/// The default here is **off**, so the key nobody chose is the `false` every
/// form wrote on everybody's behalf: only a `true` is taken up, and a file
/// holding the other word leaves the cluster with no record at all.
async fn sharing_taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    if settings.holds_share_on_done() || replicated::taken_up_as(pool, SHARING_TAKEN_UP).await? {
        return Ok(());
    }

    let settings_ = settings.clone();
    let read = tokio::task::spawn_blocking(move || settings_.share_on_done_as_written()).await?;

    let Some((written, annex)) = read else {
        return Ok(());
    };

    let kept = match written {
        Some(true) if !annex => vec![(
            SHARING_ON_DONE.to_owned(),
            Fields::Known(Setting::ShareOnDone { on: true }),
        )],
        _ => Vec::new(),
    };

    replicated::take_up_as_the_oldest_as::<WorkSettings>(pool, device, SHARING_TAKEN_UP, &kept)
        .await
        .context("taking the share-on-Done switch up out of config.yaml")?;

    if !kept.is_empty() {
        tracing::info!(
            "whether Done shares the record is a record in the database now, out of config.yaml"
        );
    }

    let settings = settings.clone();
    tokio::task::spawn_blocking(move || settings.dropping_share_on_done())
        .await?
        .context("taking the `share_on_done:` key out of config.yaml")?;

    Ok(())
}

/// And the comments a review is never to address, out of `ignored_comments:`.
///
/// Every rule a file holds is one somebody wrote — no form has ever written a
/// rule on anybody's behalf — so what says a key was nobody's choice here is
/// its being empty, which is the same thing as the key never having been
/// there.
async fn rules_taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    if settings.holds_ignored_comments() || replicated::taken_up_as(pool, RULES_TAKEN_UP).await? {
        return Ok(());
    }

    let settings_ = settings.clone();
    let read = tokio::task::spawn_blocking(move || settings_.ignored_comments_as_written()).await?;

    let Some((written, annex)) = read else {
        return Ok(());
    };

    let kept = match annex {
        false if !written.is_empty() => vec![(
            THE_IGNORED_COMMENTS.to_owned(),
            Fields::Known(Setting::IgnoredComments { rules: written }),
        )],
        _ => Vec::new(),
    };

    replicated::take_up_as_the_oldest_as::<WorkSettings>(pool, device, RULES_TAKEN_UP, &kept)
        .await
        .context("taking the ignored comments up out of config.yaml")?;

    if !kept.is_empty() {
        tracing::info!(
            "the comments a review never addresses are a record in the database now, out of \
             config.yaml"
        );
    }

    let settings = settings.clone();
    tokio::task::spawn_blocking(move || settings.dropping_the_ignored_comments())
        .await?
        .context("taking the `ignored_comments:` key out of config.yaml")?;

    Ok(())
}

/// And what becomes of an archived Conversation, out of `cleanup:` — the whole
/// block, both steps together.
///
/// The pane writes both steps' switches on every save whether or not anybody
/// touched them, so what says a block was nobody's choice here is its saying
/// only what the defaults say: the trim on, the delete off and neither duration
/// typed — see [`Cleanup::says_only_the_defaults`]. The block is written down
/// with both switches spelled out, which is what makes two blocks that say the
/// same thing one value — see [`Cleanup::as_a_record_holds_it`].
async fn cleanup_taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    if settings.holds_cleanup() || replicated::taken_up_as(pool, CLEANUP_TAKEN_UP).await? {
        return Ok(());
    }

    let settings_ = settings.clone();
    let read = tokio::task::spawn_blocking(move || settings_.cleanup_as_written()).await?;

    let Some((written, annex)) = read else {
        return Ok(());
    };

    let kept = match annex {
        false if !written.says_only_the_defaults() => vec![(
            THE_CLEANUP.to_owned(),
            Fields::Known(Setting::Cleanup {
                cleanup: written.as_a_record_holds_it(),
            }),
        )],
        _ => Vec::new(),
    };

    replicated::take_up_as_the_oldest_as::<WorkSettings>(pool, device, CLEANUP_TAKEN_UP, &kept)
        .await
        .context("taking the Cleanup up out of config.yaml")?;

    if !kept.is_empty() {
        tracing::info!(
            "what becomes of an archived conversation is a record in the database now, out of \
             config.yaml"
        );
    }

    let settings = settings.clone();
    tokio::task::spawn_blocking(move || settings.dropping_the_cleanup())
        .await?
        .context("taking the `cleanup:` block out of config.yaml")?;

    Ok(())
}

/// And whether a roadmap's stages run side by side, out of
/// `at_once.stages_side_by_side` — **the one key of that block**, the two
/// numbers beside it staying where they are and the block staying for them.
///
/// The default here is **off** (ADR-0031), so the key nobody chose is the
/// `false` every form wrote on everybody's behalf: only a `true` is taken up,
/// and a block holding the other word leaves the cluster with no record at all.
async fn side_by_side_taken_up(pool: &SqlitePool, settings: &Settings, device: &str) -> Result<()> {
    if settings.holds_stages_side_by_side()
        || replicated::taken_up_as(pool, SIDE_BY_SIDE_TAKEN_UP).await?
    {
        return Ok(());
    }

    let settings_ = settings.clone();
    let read = tokio::task::spawn_blocking(move || settings_.side_by_side_as_written()).await?;

    let Some((written, annex)) = read else {
        return Ok(());
    };

    let kept = match written {
        Some(true) if !annex => vec![(
            STAGES_SIDE_BY_SIDE.to_owned(),
            Fields::Known(Setting::SideBySide { on: true }),
        )],
        _ => Vec::new(),
    };

    replicated::take_up_as_the_oldest_as::<WorkSettings>(
        pool,
        device,
        SIDE_BY_SIDE_TAKEN_UP,
        &kept,
    )
    .await
    .context("taking the side-by-side switch up out of config.yaml")?;

    if !kept.is_empty() {
        tracing::info!(
            "whether a roadmap's stages run side by side is a record in the database now, out of \
             config.yaml"
        );
    }

    let settings = settings.clone();
    tokio::task::spawn_blocking(move || settings.dropping_the_side_by_side_switch())
        .await?
        .context("taking the `stages_side_by_side:` key out of config.yaml")?;

    Ok(())
}

/// Hand each record's value on to the settings, which is what every reader of
/// a setting reads it out of.
pub async fn held(pool: &SqlitePool, settings: &Settings) -> Result<()> {
    settings.holding_conflict_resolution(conflict_resolution(pool).await?);
    settings.holding_share_on_done(share_on_done(pool).await?.unwrap_or(false));
    settings.holding_ignored_comments(ignored_comments(pool).await?.unwrap_or_default());
    settings.holding_cleanup(cleanup(pool).await?.unwrap_or_default());
    settings.holding_stages_side_by_side(side_by_side(pool).await?.unwrap_or(false));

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
pub async fn resolution_saved(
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

    written_as(
        pool,
        settings,
        device,
        THE_CONFLICT_RESOLUTION,
        Setting::ConflictResolution { resolution: picked },
    )
    .await
}

/// Write `on` as whether Done shares the record to the pull request, ticked
/// here by `device` — **only where it differs from the record's**, for the
/// reason [`resolution_saved`] writes only a changed pick. `true` where it was
/// written.
///
/// The off where there is no record at all is no write either: that absence is
/// what says nobody of the cluster has been to the settings page, and a `false`
/// written for them would be a record saying they had.
pub async fn sharing_saved(
    pool: &SqlitePool,
    settings: &Settings,
    device: &str,
    on: bool,
) -> Result<bool> {
    taken_up(pool, settings, device).await?;

    let standing = share_on_done(pool).await?;

    if standing == Some(on) || (standing.is_none() && !on) {
        return Ok(false);
    }

    written_as(
        pool,
        settings,
        device,
        SHARING_ON_DONE,
        Setting::ShareOnDone { on },
    )
    .await
}

/// And write `rules` as the comments a review is never to address, the whole
/// list as the pane drew it — **only where it differs from the record's**,
/// again for [`resolution_saved`]'s reason. `true` where it was written.
///
/// An empty list where there is no record is no write, for the reason an
/// unticked switch is none: no rules is what a Verkstead nobody has written one
/// on is in, and the record's absence is what says so. An empty list where
/// there *is* a record is the human having taken the last rule off, which is
/// the record written empty rather than removed.
pub async fn rules_saved(
    pool: &SqlitePool,
    settings: &Settings,
    device: &str,
    rules: &[IgnoreRule],
) -> Result<bool> {
    taken_up(pool, settings, device).await?;

    let standing = ignored_comments(pool).await?;

    if standing.as_deref() == Some(rules) || (standing.is_none() && rules.is_empty()) {
        return Ok(false);
    }

    written_as(
        pool,
        settings,
        device,
        THE_IGNORED_COMMENTS,
        Setting::IgnoredComments {
            rules: rules.to_vec(),
        },
    )
    .await
}

/// And write `set` as what becomes of an archived Conversation, the whole block
/// as the pane drew it — **only where it differs from the record's**, again for
/// [`resolution_saved`]'s reason. `true` where it was written.
///
/// A block saying only what the defaults say where there is no record is no
/// write, for the reason an unticked switch is none: the pane writes both
/// switches whether or not anybody touched them, so that block is what a
/// Verkstead nobody has set the Cleanup on looks like, and the record's absence
/// is what says so. The same block where there *is* a record is the human having
/// put both steps back, which is the record written again rather than removed.
pub async fn cleanup_saved(
    pool: &SqlitePool,
    settings: &Settings,
    device: &str,
    set: &Cleanup,
) -> Result<bool> {
    taken_up(pool, settings, device).await?;

    let set = set.as_a_record_holds_it();
    let standing = cleanup(pool).await?;

    if standing.as_ref() == Some(&set) || (standing.is_none() && set.says_only_the_defaults()) {
        return Ok(false);
    }

    written_as(
        pool,
        settings,
        device,
        THE_CLEANUP,
        Setting::Cleanup { cleanup: set },
    )
    .await
}

/// And write `on` as whether a roadmap's stages may run side by side, ticked
/// here by `device` — **only where it differs from the record's**, again for
/// [`resolution_saved`]'s reason. `true` where it was written.
///
/// The off where there is no record at all is no write, for the reason the
/// share-on-Done switch's is: that absence says nobody of the cluster has been
/// to the Scheduling pane, and a `false` written for them would be a record
/// saying they had. Unticking where there *is* a record is the record written
/// again rather than removed.
///
/// **Nothing of the two at-once numbers passes through here.** They are each
/// machine's own, written into that machine's `config.yaml` by the save that
/// carried them, so a tick on this pane moves no number anywhere.
pub async fn side_by_side_saved(
    pool: &SqlitePool,
    settings: &Settings,
    device: &str,
    on: bool,
) -> Result<bool> {
    taken_up(pool, settings, device).await?;

    let standing = side_by_side(pool).await?;

    if standing == Some(on) || (standing.is_none() && !on) {
        return Ok(false);
    }

    written_as(
        pool,
        settings,
        device,
        STAGES_SIDE_BY_SIDE,
        Setting::SideBySide { on },
    )
    .await
}

/// One setting written down under its own uuid, and held for the files after
/// it — never as a removal, whatever the value is: see this module's own
/// documentation.
async fn written_as(
    pool: &SqlitePool,
    settings: &Settings,
    device: &str,
    uuid: &str,
    setting: Setting,
) -> Result<bool> {
    let written =
        replicated::write::<WorkSettings>(pool, device, uuid, &Fields::Known(setting)).await?;

    held(pool, settings).await?;

    Ok(written == Written::Written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::CleanupStep;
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

    /// The stamp on the record `uuid`, where there is one — by uuid rather
    /// than by position, a kind with a record per setting having no first one
    /// worth naming.
    async fn stamp_of(pool: &SqlitePool, uuid: &str) -> Option<(i64, String)> {
        replicated::records::<WorkSettings>(pool)
            .await
            .unwrap()
            .into_iter()
            .find(|record| record.uuid == uuid)
            .map(|record| (record.updated_at, record.written_by))
    }

    /// And the strategy's, which most of these tests are about.
    async fn stamp(pool: &SqlitePool) -> Option<(i64, String)> {
        stamp_of(pool, THE_CONFLICT_RESOLUTION).await
    }

    /// How many records of the kind there are at all, for the tests that are
    /// about a setting taking nothing up.
    async fn records(pool: &SqlitePool) -> usize {
        replicated::records::<WorkSettings>(pool)
            .await
            .unwrap()
            .len()
    }

    /// A rule as the settings write one.
    fn rule(author: Option<&str>, body: Option<&str>) -> IgnoreRule {
        IgnoreRule::of(author.map(str::to_owned), body.map(str::to_owned))
    }

    /// And a Cleanup as the pane sends one: both switches written down, each
    /// duration as it was typed.
    fn cleanup_of(trim: (bool, &str), delete: (bool, &str)) -> Cleanup {
        Cleanup::of(
            CleanupStep::of(trim.0, Some(trim.1.to_owned())),
            CleanupStep::of(delete.0, Some(delete.1.to_owned())),
        )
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
            "conflict_resolution: rebase\nsession_memory_ceiling: 8G\n",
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
        assert!(written.contains("session_memory_ceiling: 8G"), "{written}");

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
        for file in [
            "",
            "session_memory_ceiling: 8G\n",
            "conflict_resolution: merge\n",
        ] {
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

    /// An Annex's work-setting keys are its Keeper's old copy: dropped from
    /// the file and not taken up, any of them.
    #[tokio::test]
    async fn an_annex_takes_nothing_up() {
        let (_dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "conflict_resolution: rebase\nshare_on_done: true\nignored_comments:\n  - author: \
             coderabbitai\ncleanup:\n  trim:\n    enabled: false\n  delete:\n    enabled: \
             true\n    days: 90\nat_once:\n  roadmap_stages: 5\n  stages_side_by_side: \
             true\nkept_by:\n  device: a\n  fingerprint: f\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(records(&pool).await, 0);
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Merge
        );
        assert!(!settings.config().share_on_done());
        assert!(settings.config().ignored_comments().is_empty());
        assert!(settings.config().cleanup().trims());
        assert!(!settings.config().cleanup().deletes());
        assert!(!settings.config().at_once().stages_side_by_side());

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("conflict_resolution"), "{written}");
        assert!(!written.contains("share_on_done"), "{written}");
        assert!(!written.contains("ignored_comments"), "{written}");
        assert!(!written.contains("cleanup"), "{written}");
        assert!(!written.contains("stages_side_by_side"), "{written}");
        assert!(written.contains("kept_by"), "{written}");

        // And the at-once numbers left standing: an Annex's are its Keeper's
        // copy too, but they are copied in as a machine's facts rather than
        // taken up as the cluster's — see [`crate::settings::Config::working_as`].
        assert!(written.contains("roadmap_stages: 5"), "{written}");
        assert_eq!(settings.config().at_once().roadmap_stages(), 5);
    }

    /// An installation whose `config.yaml` ticked the switch starts ticked out
    /// of the database, stamped older than any edit, and the key gone from the
    /// file; a hand-edited key added afterwards is ignored, at the next start
    /// too.
    #[tokio::test]
    async fn the_switch_in_config_yaml_is_taken_up_and_a_later_key_ignored() {
        let (dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "share_on_done: true\nsession_memory_ceiling: 8G\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(share_on_done(&pool).await.unwrap(), Some(true));
        assert_eq!(
            stamp_of(&pool, SHARING_ON_DONE).await,
            Some((0, "this-device".to_owned()))
        );
        assert!(settings.config().share_on_done());

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("share_on_done"), "{written}");
        assert!(written.contains("session_memory_ceiling: 8G"), "{written}");

        std::fs::write(settings.config_path(), "share_on_done: false\n").unwrap();
        assert!(settings.config().share_on_done());

        let restarted = Settings::in_data_dir(dir.path());
        restarted.forgetting_share_on_done();
        taken_up(&pool, &restarted, "this-device").await.unwrap();

        assert!(restarted.config().share_on_done());
    }

    /// A file that never ticked takes nothing up, and neither does one holding
    /// the off every form writes on everybody's behalf: there is no record at
    /// all, so nobody's tick is unticked — and the key is gone from the file
    /// either way.
    #[tokio::test]
    async fn only_a_tick_somebody_made_is_taken_up() {
        for file in ["", "session_memory_ceiling: 8G\n", "share_on_done: false\n"] {
            let (_dir, pool, settings) = fresh().await;
            std::fs::write(settings.config_path(), file).unwrap();

            taken_up(&pool, &settings, "this-device").await.unwrap();

            assert_eq!(stamp_of(&pool, SHARING_ON_DONE).await, None, "{file:?}");
            assert!(
                replicated::taken_up_as(&pool, SHARING_TAKEN_UP)
                    .await
                    .unwrap()
            );
            assert!(!settings.config().share_on_done(), "{file:?}");

            let written = std::fs::read_to_string(settings.config_path()).unwrap();
            assert!(!written.contains("share_on_done"), "{written}");
        }
    }

    /// And the rules the same way: an installation whose file held them starts
    /// with them out of the database, in the order it held them, and the key
    /// gone; one written back by hand afterwards is ignored.
    #[tokio::test]
    async fn the_rules_in_config_yaml_are_taken_up_and_a_later_key_ignored() {
        let (dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "ignored_comments:\n  - author: coderabbitai\n    body: billing\n  - body: '^nit:'\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(
            ignored_comments(&pool).await.unwrap(),
            Some(vec![
                rule(Some("coderabbitai"), Some("billing")),
                rule(None, Some("^nit:")),
            ])
        );
        assert_eq!(
            stamp_of(&pool, THE_IGNORED_COMMENTS).await,
            Some((0, "this-device".to_owned()))
        );
        assert_eq!(settings.config().ignored_comments().len(), 2);

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("ignored_comments"), "{written}");

        std::fs::write(
            settings.config_path(),
            "ignored_comments:\n  - author: dependabot\n",
        )
        .unwrap();
        assert_eq!(settings.config().ignored_comments().len(), 2);

        let restarted = Settings::in_data_dir(dir.path());
        restarted.forgetting_the_ignored_comments();
        taken_up(&pool, &restarted, "this-device").await.unwrap();

        assert_eq!(restarted.config().ignored_comments().len(), 2);
    }

    /// A file holding no rule takes nothing up — every rule a file holds is one
    /// somebody wrote, so the key being empty is the same thing as its never
    /// having been there.
    #[tokio::test]
    async fn a_file_with_no_rules_takes_nothing_up() {
        for file in ["", "ignored_comments: []\n", "ignored_comments:\n  -\n"] {
            let (_dir, pool, settings) = fresh().await;
            std::fs::write(settings.config_path(), file).unwrap();

            taken_up(&pool, &settings, "this-device").await.unwrap();

            assert_eq!(
                stamp_of(&pool, THE_IGNORED_COMMENTS).await,
                None,
                "{file:?}"
            );
            assert!(
                replicated::taken_up_as(&pool, RULES_TAKEN_UP)
                    .await
                    .unwrap()
            );
            assert!(settings.config().ignored_comments().is_empty(), "{file:?}");
        }
    }

    /// And the Cleanup the same way: an installation whose file held a block
    /// starts with both steps out of the database, the block gone from the
    /// file, and one written back by hand afterwards ignored.
    #[tokio::test]
    async fn the_cleanup_in_config_yaml_is_taken_up_and_a_later_block_ignored() {
        let (dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "cleanup:\n  trim:\n    enabled: false\n    days: 5\n  delete:\n    enabled: true\n    \
             days: 90\nsession_memory_ceiling: 8G\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(
            cleanup(&pool).await.unwrap(),
            Some(cleanup_of((false, "5"), (true, "90")))
        );
        assert_eq!(
            stamp_of(&pool, THE_CLEANUP).await,
            Some((0, "this-device".to_owned()))
        );
        assert!(!settings.config().cleanup().trims());
        assert_eq!(settings.config().cleanup().trim_after(), 5);
        assert!(settings.config().cleanup().deletes());
        assert_eq!(settings.config().cleanup().delete_after(), 90);

        // The block gone from the file rather than written back empty, which
        // the next start would read as a block still there.
        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("cleanup"), "{written}");
        assert!(written.contains("session_memory_ceiling: 8G"), "{written}");

        std::fs::write(
            settings.config_path(),
            "cleanup:\n  trim:\n    enabled: true\n    days: 1\n",
        )
        .unwrap();
        assert_eq!(settings.config().cleanup().trim_after(), 5);

        let restarted = Settings::in_data_dir(dir.path());
        restarted.forgetting_the_cleanup();
        taken_up(&pool, &restarted, "this-device").await.unwrap();

        assert_eq!(restarted.config().cleanup().trim_after(), 5);
        assert!(restarted.config().cleanup().deletes());
    }

    /// A file that never held the block takes nothing up, and neither does one
    /// saying only what the defaults say — the pane writes both switches on
    /// everybody's behalf, so that block is nobody's choice. Either way the key
    /// is gone from the file rather than left as an empty mapping.
    ///
    /// Bar a bare `cleanup:` line, which is the one shape nothing writes and
    /// nothing drops: a reader cannot tell it from no key at all, and it says
    /// exactly what no key says.
    #[tokio::test]
    async fn only_a_cleanup_somebody_set_is_taken_up() {
        for file in [
            "",
            "session_memory_ceiling: 8G\n",
            "cleanup:\n",
            "cleanup:\n  trim:\n    enabled: true\n  delete:\n    enabled: false\n",
        ] {
            let (_dir, pool, settings) = fresh().await;
            std::fs::write(settings.config_path(), file).unwrap();

            taken_up(&pool, &settings, "this-device").await.unwrap();

            assert_eq!(stamp_of(&pool, THE_CLEANUP).await, None, "{file:?}");
            assert!(
                replicated::taken_up_as(&pool, CLEANUP_TAKEN_UP)
                    .await
                    .unwrap()
            );
            assert!(settings.config().cleanup().trims(), "{file:?}");
            assert_eq!(settings.config().cleanup().trim_after(), 3, "{file:?}");
            assert!(!settings.config().cleanup().deletes(), "{file:?}");

            let written = std::fs::read_to_string(settings.config_path()).unwrap();
            assert!(
                !written.contains("cleanup") || written == "cleanup:\n",
                "{written}"
            );
        }
    }

    /// And the side-by-side switch the same way, with the one thing none of the
    /// four before it had to show: the key leaves the `at_once:` block and the
    /// two numbers beside it stay in the file, those being this machine's own.
    /// A key written back by hand afterwards is ignored, at the next start too.
    #[tokio::test]
    async fn the_side_by_side_switch_is_taken_up_and_a_later_key_ignored() {
        let (dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "at_once:\n  roadmap_stages: 5\n  conversations: 2\n  stages_side_by_side: true\n",
        )
        .unwrap();

        taken_up(&pool, &settings, "this-device").await.unwrap();

        assert_eq!(side_by_side(&pool).await.unwrap(), Some(true));
        assert_eq!(
            stamp_of(&pool, STAGES_SIDE_BY_SIDE).await,
            Some((0, "this-device".to_owned()))
        );
        assert!(settings.config().at_once().stages_side_by_side());

        // The one key gone, the block still holding the two numbers it is a
        // switch over — they are facts about this machine, not the cluster's.
        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("stages_side_by_side"), "{written}");
        assert!(written.contains("roadmap_stages: 5"), "{written}");
        assert!(written.contains("conversations: 2"), "{written}");
        assert_eq!(settings.config().at_once().roadmap_stages(), 5);
        assert_eq!(settings.config().at_once().conversations(), 2);

        std::fs::write(
            settings.config_path(),
            "at_once:\n  roadmap_stages: 5\n  stages_side_by_side: false\n",
        )
        .unwrap();
        assert!(settings.config().at_once().stages_side_by_side());

        let restarted = Settings::in_data_dir(dir.path());
        restarted.forgetting_stages_side_by_side();
        taken_up(&pool, &restarted, "this-device").await.unwrap();

        assert!(restarted.config().at_once().stages_side_by_side());
    }

    /// A block that never ticked takes nothing up, and neither does one holding
    /// the off every form wrote on everybody's behalf: there is no record at
    /// all, so nobody's tick is unticked — and the key is gone from the block
    /// either way, the numbers in it untouched.
    #[tokio::test]
    async fn only_a_side_by_side_tick_somebody_made_is_taken_up() {
        for file in [
            "",
            "at_once:\n",
            "at_once:\n  roadmap_stages: 2\n",
            "at_once:\n  roadmap_stages: 2\n  stages_side_by_side: false\n",
        ] {
            let (_dir, pool, settings) = fresh().await;
            std::fs::write(settings.config_path(), file).unwrap();

            taken_up(&pool, &settings, "this-device").await.unwrap();

            assert_eq!(stamp_of(&pool, STAGES_SIDE_BY_SIDE).await, None, "{file:?}");
            assert!(
                replicated::taken_up_as(&pool, SIDE_BY_SIDE_TAKEN_UP)
                    .await
                    .unwrap()
            );
            assert!(
                !settings.config().at_once().stages_side_by_side(),
                "{file:?}"
            );

            let written = std::fs::read_to_string(settings.config_path()).unwrap();
            assert!(!written.contains("stages_side_by_side"), "{written}");

            if file.contains("roadmap_stages") {
                assert!(written.contains("roadmap_stages: 2"), "{written}");
            }
        }
    }

    /// Each key is taken up under a marker of its own, so a device upgraded
    /// through the release that made the strategy a record takes the two
    /// settings after it up at the next start and leaves the strategy's record
    /// alone.
    #[tokio::test]
    async fn a_key_is_taken_up_without_disturbing_the_ones_before_it() {
        let (dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "conflict_resolution: rebase\nshare_on_done: true\ncleanup:\n  delete:\n    enabled: \
             true\n    days: 90\nat_once:\n  stages_side_by_side: true\n",
        )
        .unwrap();

        // The release that made the strategy a record, and nothing after it.
        resolution_taken_up(&pool, &settings, "this-device")
            .await
            .unwrap();

        assert_eq!(records(&pool).await, 1);
        assert!(
            !replicated::taken_up_as(&pool, SHARING_TAKEN_UP)
                .await
                .unwrap()
        );

        let stamped = stamp(&pool).await.unwrap();

        // And the one that made the switch and the rules records, at the next
        // start of the server on the same Data Directory — the Cleanup still
        // being a key of the file at that release.
        let restarted = Settings::in_data_dir(dir.path());
        restarted.forgetting_the_conflict_resolution();
        restarted.forgetting_share_on_done();
        restarted.forgetting_the_ignored_comments();
        sharing_taken_up(&pool, &restarted, "this-device")
            .await
            .unwrap();
        rules_taken_up(&pool, &restarted, "this-device")
            .await
            .unwrap();

        assert_eq!(stamp(&pool).await, Some(stamped.clone()));
        assert_eq!(share_on_done(&pool).await.unwrap(), Some(true));
        assert!(
            !replicated::taken_up_as(&pool, CLEANUP_TAKEN_UP)
                .await
                .unwrap()
        );

        let ticked = stamp_of(&pool, SHARING_ON_DONE).await.unwrap();

        // And the one that made the Cleanup a record, at the start after that:
        // the two records already written are left exactly where they are, and
        // the side-by-side switch is still a key of the file at that release.
        let again = Settings::in_data_dir(dir.path());
        again.forgetting_the_conflict_resolution();
        again.forgetting_share_on_done();
        again.forgetting_the_ignored_comments();
        again.forgetting_the_cleanup();
        cleanup_taken_up(&pool, &again, "this-device")
            .await
            .unwrap();

        assert_eq!(stamp(&pool).await, Some(stamped.clone()));
        assert_eq!(stamp_of(&pool, SHARING_ON_DONE).await, Some(ticked.clone()));
        assert!(
            !replicated::taken_up_as(&pool, SIDE_BY_SIDE_TAKEN_UP)
                .await
                .unwrap()
        );

        let swept = stamp_of(&pool, THE_CLEANUP).await.unwrap();

        // And this one, which made the switch the last of them, at the start
        // after that: the three records already written are left exactly where
        // they are.
        let last = Settings::in_data_dir(dir.path());
        last.forgetting_the_conflict_resolution();
        last.forgetting_share_on_done();
        last.forgetting_the_ignored_comments();
        last.forgetting_the_cleanup();
        last.forgetting_stages_side_by_side();
        taken_up(&pool, &last, "this-device").await.unwrap();

        assert_eq!(stamp(&pool).await, Some(stamped));
        assert_eq!(stamp_of(&pool, SHARING_ON_DONE).await, Some(ticked));
        assert_eq!(stamp_of(&pool, THE_CLEANUP).await, Some(swept));
        assert!(last.config().share_on_done());
        assert_eq!(
            last.config().conflict_resolution(),
            ConflictResolution::Rebase
        );
        assert!(last.config().cleanup().deletes());
        assert_eq!(last.config().cleanup().delete_after(), 90);
        assert!(last.config().at_once().stages_side_by_side());
    }

    /// A save of the switch is a write only where the tick changed: the off
    /// where there is no record, and the same answer again, each leave the
    /// stamp as it was — and unticking is a write rather than the record's
    /// removal.
    #[tokio::test]
    async fn a_save_writes_only_a_changed_tick() {
        let (_dir, pool, settings) = fresh().await;

        assert!(
            !sharing_saved(&pool, &settings, "this-device", false)
                .await
                .unwrap()
        );
        assert_eq!(records(&pool).await, 0, "no record made of the default");

        assert!(
            sharing_saved(&pool, &settings, "this-device", true)
                .await
                .unwrap()
        );
        let first = stamp_of(&pool, SHARING_ON_DONE).await.unwrap();
        assert!(settings.config().share_on_done());

        assert!(
            !sharing_saved(&pool, &settings, "this-device", true)
                .await
                .unwrap()
        );
        assert_eq!(stamp_of(&pool, SHARING_ON_DONE).await.unwrap(), first);

        assert!(
            sharing_saved(&pool, &settings, "this-device", false)
                .await
                .unwrap()
        );
        assert!(!settings.config().share_on_done());
        assert!(
            replicated::records::<WorkSettings>(&pool)
                .await
                .unwrap()
                .iter()
                .all(|record| record.deleted_at.is_none())
        );
    }

    /// And a save of the rules only where the list changed — the empty list
    /// where there is no record being no write, and the last rule taken off
    /// being the record written empty rather than removed.
    #[tokio::test]
    async fn a_save_writes_only_a_changed_list() {
        let (_dir, pool, settings) = fresh().await;

        assert!(
            !rules_saved(&pool, &settings, "this-device", &[])
                .await
                .unwrap()
        );
        assert_eq!(records(&pool).await, 0, "no record made of no rules");

        let written = [rule(Some("coderabbitai"), None)];
        assert!(
            rules_saved(&pool, &settings, "this-device", &written)
                .await
                .unwrap()
        );
        let first = stamp_of(&pool, THE_IGNORED_COMMENTS).await.unwrap();
        assert_eq!(settings.config().ignored_comments(), &written);

        assert!(
            !rules_saved(&pool, &settings, "this-device", &written)
                .await
                .unwrap()
        );
        assert_eq!(stamp_of(&pool, THE_IGNORED_COMMENTS).await.unwrap(), first);

        // The last rule taken off, which is an empty list and not an absence.
        assert!(
            rules_saved(&pool, &settings, "this-device", &[])
                .await
                .unwrap()
        );
        assert_eq!(ignored_comments(&pool).await.unwrap(), Some(Vec::new()));
        assert!(settings.config().ignored_comments().is_empty());
        assert!(
            replicated::records::<WorkSettings>(&pool)
                .await
                .unwrap()
                .iter()
                .all(|record| record.deleted_at.is_none())
        );
    }

    /// And a save of the Cleanup only where the block changed — the block
    /// saying only what the defaults say where there is no record being no
    /// write, and both steps put back being the record written again rather
    /// than removed.
    #[tokio::test]
    async fn a_save_writes_only_a_changed_cleanup() {
        let (_dir, pool, settings) = fresh().await;

        assert!(
            !cleanup_saved(
                &pool,
                &settings,
                "this-device",
                &cleanup_of((true, ""), (false, "")),
            )
            .await
            .unwrap()
        );
        assert_eq!(records(&pool).await, 0, "no record made of the defaults");

        let written = cleanup_of((false, "5"), (true, "90"));
        assert!(
            cleanup_saved(&pool, &settings, "this-device", &written)
                .await
                .unwrap()
        );
        let first = stamp_of(&pool, THE_CLEANUP).await.unwrap();
        assert!(!settings.config().cleanup().trims());
        assert_eq!(settings.config().cleanup().delete_after(), 90);

        assert!(
            !cleanup_saved(&pool, &settings, "this-device", &written)
                .await
                .unwrap()
        );
        assert_eq!(stamp_of(&pool, THE_CLEANUP).await.unwrap(), first);

        // Both steps put back where nothing said would have them, which is a
        // write rather than the record's removal.
        assert!(
            cleanup_saved(
                &pool,
                &settings,
                "this-device",
                &cleanup_of((true, ""), (false, "")),
            )
            .await
            .unwrap()
        );
        assert!(settings.config().cleanup().trims());
        assert_eq!(settings.config().cleanup().trim_after(), 3);
        assert!(!settings.config().cleanup().deletes());
        assert!(
            replicated::records::<WorkSettings>(&pool)
                .await
                .unwrap()
                .iter()
                .all(|record| record.deleted_at.is_none())
        );
    }

    /// A member's Cleanup merges in and wins by its stamp, and what this device
    /// then holds is what its next sweep works to.
    #[tokio::test]
    async fn a_members_cleanup_wins_by_its_stamp_and_the_sweep_follows() {
        let (_dir, pool, settings) = fresh().await;

        taken_up(&pool, &settings, "this-device").await.unwrap();

        let arriving = |updated_at, cleanup| Record {
            uuid: THE_CLEANUP.to_owned(),
            updated_at,
            deleted_at: None,
            written_by: "far-device".to_owned(),
            fields: Fields::Known(Setting::Cleanup { cleanup }),
        };

        assert!(
            replicated::merge::<WorkSettings>(
                &pool,
                &[arriving(10, cleanup_of((true, "7"), (true, "60")))],
            )
            .await
            .unwrap()
        );
        held(&pool, &settings).await.unwrap();

        assert_eq!(settings.config().cleanup().trim_after(), 7);
        assert!(settings.config().cleanup().deletes());
        assert_eq!(settings.config().cleanup().delete_after(), 60);

        // An older write changes nothing, and the pull is idempotent.
        assert!(
            !replicated::merge::<WorkSettings>(
                &pool,
                &[arriving(9, cleanup_of((false, "1"), (false, "")))],
            )
            .await
            .unwrap()
        );
        held(&pool, &settings).await.unwrap();

        assert_eq!(settings.config().cleanup().trim_after(), 7);
        assert!(settings.config().cleanup().deletes());
    }

    /// A save of the side-by-side switch is a write only where the tick
    /// changed, the way the share-on-Done switch's is — and it writes neither
    /// of the two at-once numbers it stands over, those never reaching this
    /// record at all.
    #[tokio::test]
    async fn a_save_writes_only_a_changed_side_by_side_tick() {
        let (_dir, pool, settings) = fresh().await;

        std::fs::write(
            settings.config_path(),
            "at_once:\n  roadmap_stages: 5\n  conversations: 2\n",
        )
        .unwrap();

        assert!(
            !side_by_side_saved(&pool, &settings, "this-device", false)
                .await
                .unwrap()
        );
        assert_eq!(records(&pool).await, 0, "no record made of the default");

        assert!(
            side_by_side_saved(&pool, &settings, "this-device", true)
                .await
                .unwrap()
        );
        let first = stamp_of(&pool, STAGES_SIDE_BY_SIDE).await.unwrap();
        assert!(settings.config().at_once().stages_side_by_side());

        // And the numbers exactly as this machine's file had them: the switch
        // is the cluster's and they are the machine's, so a tick moves neither.
        assert_eq!(settings.config().at_once().roadmap_stages(), 5);
        assert_eq!(settings.config().at_once().conversations(), 2);

        assert!(
            !side_by_side_saved(&pool, &settings, "this-device", true)
                .await
                .unwrap()
        );
        assert_eq!(stamp_of(&pool, STAGES_SIDE_BY_SIDE).await.unwrap(), first);

        // And unticking, which is the record written again rather than removed.
        assert!(
            side_by_side_saved(&pool, &settings, "this-device", false)
                .await
                .unwrap()
        );
        assert!(!settings.config().at_once().stages_side_by_side());
        assert!(
            replicated::records::<WorkSettings>(&pool)
                .await
                .unwrap()
                .iter()
                .all(|record| record.deleted_at.is_none())
        );
        assert_eq!(settings.config().at_once().roadmap_stages(), 5);
    }

    /// A member's tick merges in and wins by its stamp, and what this device
    /// then holds is what its next roadmap is driven by — its own two numbers
    /// untouched by the arrival.
    #[tokio::test]
    async fn a_members_side_by_side_tick_wins_by_its_stamp_and_a_roadmap_follows() {
        let (_dir, pool, settings) = fresh().await;

        std::fs::write(settings.config_path(), "at_once:\n  roadmap_stages: 5\n").unwrap();
        taken_up(&pool, &settings, "this-device").await.unwrap();

        let arriving = |updated_at, on| Record {
            uuid: STAGES_SIDE_BY_SIDE.to_owned(),
            updated_at,
            deleted_at: None,
            written_by: "far-device".to_owned(),
            fields: Fields::Known(Setting::SideBySide { on }),
        };

        assert!(
            replicated::merge::<WorkSettings>(&pool, &[arriving(10, true)])
                .await
                .unwrap()
        );
        held(&pool, &settings).await.unwrap();

        assert!(settings.config().at_once().stages_side_by_side());
        assert_eq!(settings.config().at_once().roadmap_stages(), 5);

        // An older write changes nothing, and the pull is idempotent.
        assert!(
            !replicated::merge::<WorkSettings>(&pool, &[arriving(9, false)])
                .await
                .unwrap()
        );
        assert!(
            !replicated::merge::<WorkSettings>(&pool, &[arriving(10, true)])
                .await
                .unwrap()
        );
        held(&pool, &settings).await.unwrap();

        assert!(settings.config().at_once().stages_side_by_side());
    }

    /// A rule constraining nothing is dropped as the record is read, however
    /// it got in: one matches every comment there is, and the device reading it
    /// would silence every pull request it has.
    #[tokio::test]
    async fn a_rule_constraining_nothing_is_not_read_off_the_record() {
        let (_dir, pool, settings) = fresh().await;

        replicated::merge::<WorkSettings>(
            &pool,
            &[Record {
                uuid: THE_IGNORED_COMMENTS.to_owned(),
                updated_at: 10,
                deleted_at: None,
                written_by: "far-device".to_owned(),
                fields: Fields::Known(Setting::IgnoredComments {
                    rules: vec![IgnoreRule::default(), rule(Some("dependabot"), None)],
                }),
            }],
        )
        .await
        .unwrap();

        held(&pool, &settings).await.unwrap();

        assert_eq!(
            settings.config().ignored_comments(),
            &[rule(Some("dependabot"), None)]
        );
    }

    /// A member's tick and a member's rules merge in and win by their stamps,
    /// and what this device then holds is what its next wrap-up and its next
    /// review read.
    #[tokio::test]
    async fn a_members_tick_and_rules_win_by_their_stamps() {
        let (_dir, pool, settings) = fresh().await;

        taken_up(&pool, &settings, "this-device").await.unwrap();

        let arriving = |uuid: &str, updated_at, setting| Record {
            uuid: uuid.to_owned(),
            updated_at,
            deleted_at: None,
            written_by: "far-device".to_owned(),
            fields: Fields::Known(setting),
        };

        let rules = vec![rule(None, Some("billing"))];

        assert!(
            replicated::merge::<WorkSettings>(
                &pool,
                &[
                    arriving(SHARING_ON_DONE, 10, Setting::ShareOnDone { on: true }),
                    arriving(
                        THE_IGNORED_COMMENTS,
                        10,
                        Setting::IgnoredComments {
                            rules: rules.clone(),
                        },
                    ),
                ],
            )
            .await
            .unwrap()
        );
        held(&pool, &settings).await.unwrap();

        assert!(settings.config().share_on_done());
        assert_eq!(settings.config().ignored_comments(), rules.as_slice());

        // An older write of either changes nothing, and the pull is
        // idempotent.
        assert!(
            !replicated::merge::<WorkSettings>(
                &pool,
                &[
                    arriving(SHARING_ON_DONE, 9, Setting::ShareOnDone { on: false }),
                    arriving(
                        THE_IGNORED_COMMENTS,
                        9,
                        Setting::IgnoredComments { rules: Vec::new() },
                    ),
                ],
            )
            .await
            .unwrap()
        );
        held(&pool, &settings).await.unwrap();

        assert!(settings.config().share_on_done());
        assert_eq!(settings.config().ignored_comments(), rules.as_slice());
    }

    /// A save is a write only where the pick changed: the merge where there is
    /// no record, and the same word again, each leave the stamp as it was.
    #[tokio::test]
    async fn a_save_writes_only_a_changed_pick() {
        let (_dir, pool, settings) = fresh().await;

        assert!(
            !resolution_saved(&pool, &settings, "this-device", ConflictResolution::Merge)
                .await
                .unwrap()
        );
        assert_eq!(stamp(&pool).await, None, "no record made of the default");

        assert!(
            resolution_saved(&pool, &settings, "this-device", ConflictResolution::Rebase)
                .await
                .unwrap()
        );
        let first = stamp(&pool).await.unwrap();
        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase
        );

        assert!(
            !resolution_saved(&pool, &settings, "this-device", ConflictResolution::Rebase)
                .await
                .unwrap()
        );
        assert_eq!(stamp(&pool).await.unwrap(), first);

        // And back again, which is a write rather than the record's removal:
        // these records are edited and never removed.
        assert!(
            resolution_saved(&pool, &settings, "this-device", ConflictResolution::Merge)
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

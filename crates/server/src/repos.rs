//! Registering a Repo: everything between a path the human typed and a row in
//! the store — making one where there was no repository to name, and taking one
//! off the registry again, which is the store's own and passes straight
//! through.
//!
//! Three things have to be true, and each of them is checked here rather than in
//! the browser: the path is absolute and something is there, it is the root of a
//! git repository, and that repository can say which branch it works from. A
//! form that checked any of them would be a courtesy — this endpoint is
//! reachable without one.
//!
//! Anywhere the server can read is somewhere a Repo can be registered from.
//! There was a fourth thing once — that the path was inside a Watched Path — and
//! it is asked nowhere now: what keeps a session to its own Conversation is the
//! Sandbox, composed from the Repo and the Profile that Conversation names.
//!
//! Git is shelled out to rather than linked, as it is in the CLI: the answers
//! are one-liners, and what git says about a repository on this machine is what
//! the sandboxed sessions will see later when they run it themselves. Making one
//! is git as well: a directory, `git init` onto `main`, and a `README.md`
//! committed as the Author picked, after which it is registered through the
//! very call a typed path goes through — see [`create`]. And, where it was asked
//! for, `gh` puts the same repository on GitHub and pushes to it, which is the
//! one thing here that can fail without the create failing.
//!
//! And the third way one arrives is a clone of a **Clonable Repo**: git, run as
//! this device with its own token, into a directory named off the origin, and
//! then that same registration — see [`clone`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use sqlx::SqlitePool;
use verkstead_render::{
    AuthorRemoved, AuthorThere, Cloned, Created, Creation, PointingRepo, Registered, RepoEntry,
    RepoRemoved, RepoView, Repointed, Repointing, UnrepointedRepo, Unrepointing,
};

use crate::device::Devices;
use crate::relaying::{self, Call, Streamed, as_json};
use crate::resolved::{Resolved, resolve};
use crate::settings::{Author, Config, Signature};
use crate::stages::RoadmapPlaces;
use crate::store;
use crate::unseen::Unseen;

/// Register the repository at `asked` as the Author with the uuid `author`, or
/// say why not.
///
/// The Author is settled first — see [`picked`] — because a refusal there is
/// about the form rather than the repository, and asks nothing of the disk.
///
/// The filesystem half runs off the runtime: resolving a path and asking git
/// about a repository are both blocking, and a registration is rare enough that
/// the thread it borrows costs nothing.
pub(crate) async fn register(
    pool: &SqlitePool,
    enabled: &[crate::forges::Enabled],
    config: &Config,
    asked: &str,
    author: Option<&str>,
) -> Result<Registered> {
    let author = match picked(config, author) {
        Ok(author) => author,
        Err(refusal) => return Ok(refusal.into()),
    };

    // And this is the one caller that answers with the repository's `origin` —
    // see [`Registration::reported`], which is where it is put in.
    Ok(registering(
        pool,
        enabled,
        config.authors(),
        author.map(Author::id),
        PathBuf::from(asked),
    )
    .await?
    .reported())
}

/// Which Author a Repo registered now is recorded as, out of the uuid the
/// registration named.
///
/// **A uuid named is that Author or a refusal**, whatever else is configured:
/// a form that named one the one list no longer holds was drawn over a list
/// that has since changed. An Author made on another device is one like any
/// other (ADR-0028). **None named is the one Author** where there is exactly
/// one — there is nobody else it could be (ADR-0025) — nobody where there is
/// none, and a refusal where there are several, there being no saying which.
fn picked<'a>(config: &'a Config, asked: Option<&str>) -> Result<Option<&'a Author>, Unpicked> {
    match (asked, config.authors()) {
        (Some(id), _) => config.author(id).map(Some).ok_or(Unpicked::NoSuchAuthor),
        (None, []) => Ok(None),
        (None, [only]) => Ok(Some(only)),
        (None, _) => Err(Unpicked::AuthorUnpicked),
    }
}

/// Why no Author could be settled on, which a registration and a create both
/// answer with a word of their own.
enum Unpicked {
    AuthorUnpicked,
    NoSuchAuthor,
}

impl From<Unpicked> for Registered {
    fn from(unpicked: Unpicked) -> Registered {
        match unpicked {
            Unpicked::AuthorUnpicked => Registered::AuthorUnpicked,
            Unpicked::NoSuchAuthor => Registered::NoSuchAuthor,
        }
    }
}

impl From<Unpicked> for Cloned {
    fn from(unpicked: Unpicked) -> Cloned {
        match unpicked {
            Unpicked::AuthorUnpicked => Cloned::AuthorUnpicked,
            Unpicked::NoSuchAuthor => Cloned::NoSuchAuthor,
        }
    }
}

impl From<Unpicked> for Created {
    fn from(unpicked: Unpicked) -> Created {
        match unpicked {
            Unpicked::AuthorUnpicked => Created::AuthorUnpicked,
            Unpicked::NoSuchAuthor => Created::NoSuchAuthor,
        }
    }
}

/// The same, over a path the server is holding rather than one it was sent.
///
/// What a create registers what it has just made through: the directory it
/// stands in is one it built, so there is nothing to parse and nothing to be
/// lost putting a path through a string on the way.
///
/// **The Repo is recorded as `author`**, already settled by [`picked`]. A Repo
/// revived keeps the Author it had — see [`store::register_repo_as`].
async fn registering(
    pool: &SqlitePool,
    enabled: &[crate::forges::Enabled],
    authors: &[Author],
    author: Option<&str>,
    asked: PathBuf,
) -> Result<Registration> {
    let facts = match tokio::task::spawn_blocking(move || inspect(&asked)).await? {
        Ok(facts) => facts,
        Err(refusal) => {
            return Ok(Registration {
                outcome: *refusal,
                origin: None,
            });
        }
    };

    // The Repo goes back either way, because both of these leave one registered
    // and whoever asked is usually about to work in it — see [`Registered`]. The
    // second read is the price of the insert deciding for itself whether the
    // path was taken: it is asked after the write rather than before it, so
    // nothing here looks first.
    let outcome = match store::register_repo_as(
        pool,
        &facts.path,
        &facts.name,
        &facts.default_branch,
        author,
    )
    .await?
    {
        Some(repo) => Registered::Added(forged(enabled, entry(repo, authors)).await),
        None => {
            let held = store::registered_repo_at(pool, &facts.path)
                .await?
                // The insert refused because a row that nobody has flagged
                // holds this path, and unregistering flags rather than
                // deletes — so the row is there. Nothing left to answer with
                // if it is not, which is a broken store rather than an
                // outcome to put in front of anybody.
                .with_context(|| {
                    format!(
                        "the Repo at {} is registered but could not be read back",
                        facts.path.display()
                    )
                })?;

            Registered::AlreadyRegistered(forged(enabled, entry(held, authors)).await)
        }
    };

    Ok(Registration {
        outcome,
        origin: facts.origin,
    })
}

/// What a registration came to, and the URL of the `origin` remote git named
/// while it was being asked about the repository.
///
/// **The origin travels beside the outcome rather than inside it**, because
/// [`registering`] is where a create and a clone register as well and neither of
/// those answers with an origin — only the registration endpoint does, for the
/// press that registers on the Keeper and clones on the Annex (see
/// [`RepoEntry::origin`]). So it is put into the Repo by the one caller that
/// reports it, and the other two take the outcome and leave it.
struct Registration {
    outcome: Registered,
    origin: Option<String>,
}

impl Registration {
    /// The outcome with that origin filled into the Repo it carries — both
    /// outcomes that carry one, a path registered already being the repository
    /// somebody named and the same clone to make.
    ///
    /// Off the reading [`inspect`] already made rather than a second
    /// `git remote get-url`: the registration has just been over this
    /// repository, and the origin is one more thing git was asked about while it
    /// was there.
    fn reported(self) -> Registered {
        let origin = self.origin;

        match self.outcome {
            Registered::Added(repo) => Registered::Added(RepoEntry { origin, ..repo }),
            Registered::AlreadyRegistered(repo) => {
                Registered::AlreadyRegistered(RepoEntry { origin, ..repo })
            }
            refused => refused,
        }
    }
}

/// A stored Repo as the viewer's list draws one.
///
/// Here rather than in the router, because the registration hands one back now
/// and the list is not the only place a Repo crosses the wire — two spellings of
/// the same row would be two things to keep in step.
///
/// `authors` is every Author configured, read by the caller at the moment of
/// the request: it is what says whether a Repo with none recorded has one
/// still to pick.
pub(crate) fn entry(repo: store::Repo, authors: &[Author]) -> RepoEntry {
    RepoEntry {
        id: repo.id,
        name: repo.name,
        // Stored as UTF-8 in the first place — a path that is not cannot be
        // registered — so nothing is lost putting it back on the wire.
        path: repo.path.to_string_lossy().into_owned(),
        default_branch: repo.default_branch,
        author_unpicked: unpicked(repo.author.as_deref(), authors),
        author: repo.author,
        github: None,
        origin: None,
        forge: None,
    }
}

/// And the same row with the GitHub repository its origin is filled in: what
/// the list of Repos draws, and nothing else.
///
/// One `git remote get-url` per Repo, which is the list's cost and no other
/// page's — see [`RepoEntry::github`].
///
/// And the Forge that origin is on, matched against `enabled` — the Forges
/// enabled as the list is read — which is what the row says *No forge for*
/// where none answers.
pub(crate) fn listed(
    repo: store::Repo,
    authors: &[Author],
    forge: &dyn crate::forges::Forge,
    enabled: &[crate::forges::Enabled],
) -> RepoEntry {
    let origin = origin(&repo.path);
    let github = origin
        .as_deref()
        .and_then(|origin| forge.repository_of(origin));
    let matched = crate::forges::matched(enabled, origin.as_deref());

    RepoEntry {
        github,
        forge: Some(matched.drawn()),
        ..entry(repo, authors)
    }
}

/// The same row with the Forge its origin is on read in — what the registry's
/// own pane is handed back after a press on it, so the row it redraws says
/// what the list does.
async fn forged(enabled: &[crate::forges::Enabled], entry: RepoEntry) -> RepoEntry {
    let forge = crate::forges::among(enabled, Path::new(&entry.path))
        .await
        .drawn();

    RepoEntry {
        forge: Some(forge),
        ..entry
    }
}

/// Whether a Repo recorded as `author` has an Author still to pick: none is
/// recorded, and there is more than one it could be.
fn unpicked(author: Option<&str>, authors: &[Author]) -> bool {
    author.is_none() && authors.len() > 1
}

/// Make a repository called `name` under `parent`, register it, and hand back
/// the Repo the registry's own pane is drawn from — or say why there is none.
///
/// A fresh repository is four things rather than one: the directory, `git init`
/// onto `main`, a `README.md` holding the name, and the commit that puts it
/// there. **The commit is why there is a README at all** — an empty repository
/// has a default branch and no commit, and a Conversation cannot take a base
/// from one, so a repository with nothing on `main` would be registered and
/// unusable. A README is what a fresh repository conventionally holds.
///
/// **It is committed as the Author picked, or not at all** — the one Author
/// where only one is configured, and [`picked`] otherwise. Said on the
/// command line rather than written into the new repository's config, the way
/// [`crate::publishing`] says it: it is the same fact either way and one of them
/// leaves a file behind. Where nobody is configured this refuses, which is where
/// publishing falls back instead — a share published as Verkstead is a share,
/// and a repository whose first commit is by nobody is that repository's history
/// from now on.
///
/// **And where `github` is asked for, a fifth thing: the same repository on
/// GitHub.** `gh repo create`, private, sourced from the directory it has just
/// made, with `origin` written and `main` pushed — see
/// [`crate::forges::Forge::create_repository`]. Run after the first commit, there being
/// nothing to push before it, and before the registration, so that what is read
/// back is a Repo with its remote on it.
///
/// **Only as an Author with a token.** Where the one it is made as has none, no
/// `gh` is run at all — it would fall back to the host's own login, a repository
/// in an account nobody picked — and the answer is the one below, saying so.
///
/// A GitHub failure there is **not** a failed create. The directory, the commit
/// and the registration all stand, and what is missing is a remote that can be
/// added afterwards — so the answer carries the Repo *and* what failed rather
/// than choosing between them: [`Created::MadeWithoutRemote`].
///
/// The filesystem half runs off the runtime the way the registration's does:
/// making a directory and shelling out to git are both blocking, and a create is
/// rare enough that the thread it borrows costs nothing.
pub(crate) async fn create(
    pool: &SqlitePool,
    enabled: &[crate::forges::Enabled],
    config: &Config,
    gh: &dyn crate::forges::Forge,
    creation: &Creation,
    places: RoadmapPlaces,
) -> Result<Created> {
    let authors = config.authors();

    let Creation {
        parent,
        name,
        github,
        author,
    } = creation;

    let picked = match picked(config, author.as_deref()) {
        Ok(picked) => picked,
        Err(refusal) => return Ok(refusal.into()),
    };

    // Both halves or neither, which is the one shape git will take an identity
    // in — see [`Signature`], the rule everything Verkstead commits on its own
    // account is made under.
    let Some(author) = picked.and_then(Author::configured) else {
        return Ok(Created::NoAuthor);
    };

    let parent = PathBuf::from(parent);
    // Trimmed, because a directory named with a space on the end is nobody's
    // intention and every later reading of the name would carry it.
    let name = name.trim().to_owned();

    let called = name.clone();
    let made = tokio::task::spawn_blocking(move || make(&parent, &called, &author)).await?;

    let path = match made {
        Ok(path) => path,
        Err(refusal) => return Ok(refusal.into()),
    };

    // GitHub, where it was asked for — after the commit, because there is
    // nothing to push before it, and before the registration, so that the Repo
    // read back at the end is one with its remote already on it.
    //
    // What comes back is the reason it did not happen rather than a failure to
    // return: a repository that is on somebody's disk is made, whatever GitHub
    // said about it, and taking the local one back over a token that has
    // expired would be the worse of the two mistakes.
    // The Forge it is made on is the first enabled, which is the one a Repo
    // with no remote is on: and one that declares no `create` makes nothing,
    // the repository being made here only and the answer saying so.
    let creating = enabled.first();

    let unpushed = match github {
        false => None,
        true if !creating.is_some_and(|forge| forge.has(crate::forges::Capability::Create)) => {
            Some(crate::forges::createless(
                creating.map(|forge| forge.name.as_str()),
            ))
        }
        true => {
            // As the Author it was committed as, whose Repo it is about to be.
            let gh = gh.as_author(picked.map(Author::id));

            let dir = path.clone();
            let called = name.clone();

            // And not at all where that Author has no token: `gh` would fall
            // back to the host's own login and make the repository in an
            // account nobody picked. Made here only, and said why — the shape a
            // GitHub that would not finish already has. An Author whose token's
            // copy has not arrived says that instead.
            let awaited = picked.is_some_and(|author| config.token_awaited(author.id()));

            if awaited {
                Some(crate::forges::awaited())
            } else if gh.tokened() {
                tokio::task::spawn_blocking(move || gh.create_repository(&dir, &called))
                    .await?
                    .err()
                    .map(|trouble| trouble.why())
            } else {
                Some(untokened(authors, picked))
            }
        }
    };

    // Registered through the very call the form's registration goes through:
    // what was just made is a repository like any other, and a second way of
    // taking one on would be a second chance for the two to come apart.
    //
    // The outcome alone: a repository made a moment ago has no remote yet, and a
    // create answers with the Repo rather than with what git would clone it from
    // — see [`Registration`].
    let registered = registering(pool, enabled, authors, picked.map(Author::id), path.clone())
        .await?
        .outcome;

    let (Registered::Added(repo) | Registered::AlreadyRegistered(repo)) = registered else {
        // A repository this call made a moment ago, with a commit on `main`,
        // that the registration will not have: a broken reading rather than
        // anything the human did. The directory stands — taking away a
        // repository that is now theirs would be the worse of the two mistakes —
        // and nothing is on the registry, which is what the answer says.
        tracing::error!(
            path = %path.display(),
            refusal = ?registered,
            "a repository that was made could not be registered",
        );

        return Ok(Created::Refused(
            "The repository was made but couldn't be registered.".to_owned(),
        ));
    };

    // The whole opened Repo rather than the row it was registered as — see
    // [`Created::Made`]. `None` is a Repo taken off the registry between the two
    // reads, which is nothing that happens to somebody making one.
    Ok(match opened(pool, authors, repo.id, places).await? {
        Some(repo) => match unpushed {
            Some(why) => Created::MadeWithoutRemote { repo, why },
            None => Created::Made(repo),
        },
        None => Created::Refused("The repo was registered but couldn't be read back.".to_owned()),
    })
}

/// Why a create asked onto GitHub was made here only, where the Author it was
/// made as has no token: named where there are several to tell apart, and not
/// where the one there is is the only one it could be.
fn untokened(authors: &[Author], picked: Option<&Author>) -> String {
    let named = picked
        .filter(|_| authors.len() > 1)
        .and_then(|author| author.display_name().or(author.name()));

    match named {
        Some(named) => format!("{named} has no GitHub token saved, so it wasn't made on GitHub."),
        None => "No GitHub token is saved, so it wasn't made on GitHub.".to_owned(),
    }
}

/// What the filesystem half can refuse with, which is every outcome of a create
/// but the two it never decides: the Repo that was made, and an author nobody
/// has configured.
///
/// Its own enum rather than the wire's, so that a call which can answer four of
/// the six is not written as one that could answer any of them — and so that the
/// whole opened Repo is not carried through a return that never holds one.
enum Unmade {
    ParentMissing,
    AlreadyThere,
    BadName,
    Refused(String),
}

impl From<Unmade> for Created {
    fn from(unmade: Unmade) -> Created {
        match unmade {
            Unmade::ParentMissing => Created::ParentMissing,
            Unmade::AlreadyThere => Created::AlreadyThere,
            Unmade::BadName => Created::BadName,
            Unmade::Refused(why) => Created::Refused(why),
        }
    }
}

/// The filesystem half: the directory, the repository in it, and the first
/// commit on `main` — or the refusal to put in front of the human.
///
/// Blocking from end to end. What comes back is the resolved path the directory
/// really has, which is what the registration is then asked about.
fn make(parent: &Path, name: &str, author: &Signature) -> Result<PathBuf, Unmade> {
    let parent = match resolve(parent) {
        Resolved::At(parent) => parent,
        // One sentence where a registration tells the two apart: either way
        // there is no directory to make this one in, and a create is answered by
        // browsing to a parent rather than by rewriting a path.
        Resolved::NotAbsolute | Resolved::Missing => return Err(Unmade::ParentMissing),
    };

    if !parent.is_dir() {
        return Err(Unmade::ParentMissing);
    }

    if !is_a_name(name) {
        return Err(Unmade::BadName);
    }

    let path = parent.join(name);

    // Making the directory is how it is asked whether one is there, rather than
    // a look followed by a write: nothing is registered under a path a create
    // has looked at, so a look would be an answer that could stop being true
    // before it was used.
    if let Err(error) = std::fs::create_dir(&path) {
        return Err(match error.kind() {
            ErrorKind::AlreadyExists => Unmade::AlreadyThere,
            // The parent went between being resolved and being written in.
            ErrorKind::NotFound => Unmade::ParentMissing,
            _ => Unmade::Refused(format!("The directory couldn't be made: {error}.")),
        });
    }

    match filled(&path, name, author) {
        Ok(()) => Ok(path),
        Err(why) => {
            // The directory outlives the failure otherwise, holding half a
            // repository and standing where the human asked for a whole one —
            // the reason [`crate::publishing`] takes back the gist it could not
            // fill. What is in it was put there in the last moment by the calls
            // above, and there was nothing at this path at all before them.
            if let Err(error) = std::fs::remove_dir_all(&path) {
                tracing::error!(
                    error = ?error,
                    path = %path.display(),
                    "taking back the directory of a repository that could not be made failed",
                );
            }

            Err(Unmade::Refused(why))
        }
    }
}

/// A repository inside `path`, with `name`'s README on its first commit.
fn filled(path: &Path, name: &str, author: &Signature) -> Result<(), String> {
    // `--initial-branch` rather than whatever this machine's `init.defaultBranch`
    // happens to say: what is registered is a repository working from `main`,
    // wherever it was made. It wants git 2.28, which is the floor the packaged
    // builds already assume.
    run(path, &["init", "--quiet", "--initial-branch", MAIN])?;

    // The name rather than a sentence about Verkstead: the human is about to
    // open this repository, and the first thing in it should be theirs.
    std::fs::write(path.join(README), format!("# {name}\n"))
        .map_err(|error| format!("The README.md couldn't be written: {error}."))?;

    run(path, &["add", "--", README])?;
    run(
        path,
        &[
            "-c",
            &format!("user.name={}", author.name()),
            "-c",
            &format!("user.email={}", author.email()),
            "commit",
            "--quiet",
            "--message",
            FIRST_COMMIT,
        ],
    )?;

    Ok(())
}

/// The branch a created repository works from, which is the one every packaged
/// build's git will take a `-b` for.
const MAIN: &str = "main";

/// What a fresh repository holds, and the reason it has a commit to be
/// registered on.
const README: &str = "README.md";

/// And what that commit is called. Git's own words for the thing it is, because
/// nothing about it is Verkstead's: what the human sees in their log is the
/// message any first commit carries.
const FIRST_COMMIT: &str = "Initial commit";

/// Whether `name` is a name a directory can have, rather than a path or nothing
/// at all.
///
/// A create joins this onto a parent, so anything that would climb out of that
/// parent or point somewhere else is refused before a directory is made: what
/// goes in a name field is a name, and a separator in it means the human meant
/// something the field cannot say. Both separators everywhere rather than the
/// platform's own — a backslash is legal in a Unix filename and is nobody's
/// intention in one.
fn is_a_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

/// Clone `origin` under `parent`, register it, and hand back the Repo — or say
/// why there is none (ADR-0024, *Clonable repos*).
///
/// **The directory is named off the origin**, the way the clonable row was
/// named — see [`crate::matching::clone_name`] — so what the human picked and
/// what lands are called the same thing.
///
/// **Nothing registers twice.** Where a Repo is registered at that path
/// already, it is the answer and nothing is cloned, the way **Open repo**
/// answers a registered path. A directory that is there and *not* registered is
/// git's to refuse, and it does, in its own words: the clone never adopts what
/// somebody else put there.
///
/// **It is the Author the member's Repo works as** — `cloning.author`, which
/// the clonable row carried — settled by [`picked`] the way a registration's
/// is: a uuid this device's one list holds, or the one Author where none was
/// said. The Repo is recorded as it, and git fetches as its token, read at the
/// moment of the call — see [`cloning`]. An Author whose token's copy has not
/// arrived refuses by name rather than leave the fetch to the host's login.
///
/// **And a clone that failed leaves nothing behind**: no registration, and no
/// directory where there was none before, git's own words being the answer.
/// One that cloned and would not register — an empty repository has no branch
/// to call its default — is taken back too, there being no Repo for it to be.
///
/// There is no deadline on any of it. A big repository takes as long as it
/// takes, and the relayed call that reaches here has none either — see
/// [`crate::peer::dialling`] — so what bounds the wait is the browser's own
/// patience, as it is for a local press.
pub(crate) async fn clone(
    pool: &SqlitePool,
    enabled: &[crate::forges::Enabled],
    config: &Config,
    gh: &dyn crate::forges::Forge,
    cloning: &verkstead_render::Cloning,
) -> Result<Cloned> {
    let authors = config.authors();

    let picked = match picked(config, cloning.author.as_deref()) {
        Ok(picked) => picked,
        Err(refusal) => return Ok(refusal.into()),
    };

    if picked.is_some_and(|author| config.token_awaited(author.id())) {
        return Ok(Cloned::Refused(crate::forges::awaited()));
    }

    let credential = gh.as_author(picked.map(Author::id)).credential();

    let parent = PathBuf::from(&cloning.parent);
    let origin = cloning.origin.trim().to_owned();
    let name = crate::matching::clone_name(&origin);

    let parent = match resolve(&parent) {
        Resolved::At(parent) if parent.is_dir() => parent,
        Resolved::At(_) | Resolved::NotAbsolute | Resolved::Missing => {
            return Ok(Cloned::ParentMissing);
        }
    };

    if !is_a_name(&name) {
        return Ok(Cloned::Refused(
            "That origin doesn't name a directory to clone into.".to_owned(),
        ));
    }

    let path = parent.join(&name);

    // Asked of the resolved path, which is how the store records one: a parent
    // reached through a symlink still finds the Repo under it.
    if let Resolved::At(there) = resolve(&path)
        && let Some(held) = store::registered_repo_at(pool, &there).await?
    {
        return Ok(Cloned::AlreadyRegistered(
            forged(enabled, entry(held, authors)).await,
        ));
    }

    let into = path.clone();
    let cloned = tokio::task::spawn_blocking(move || {
        // Looked at before git runs rather than after, because what is taken
        // back on a failure is only ever a directory this call made.
        let there_before = into.symlink_metadata().is_ok();
        let answered = cloned_by(&origin, &parent, &name, &credential).output();

        let why = match answered {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => crate::publishing::said(&String::from_utf8_lossy(&output.stderr)),
            Err(error) => format!("Git couldn't be run: {error}."),
        };

        if !there_before {
            taken_back(&into);
        }

        Err(why)
    })
    .await?;

    if let Err(why) = cloned {
        return Ok(Cloned::Refused(why));
    }

    Ok(
        // The origin is the registration endpoint's to report and not this
        // one's, so the outcome is taken and it is left — see [`Registration`].
        match registering(pool, enabled, authors, picked.map(Author::id), path.clone())
            .await?
            .outcome
        {
            Registered::Added(repo) => Cloned::Cloned(repo),
            Registered::AlreadyRegistered(repo) => Cloned::AlreadyRegistered(repo),
            refusal => {
                tracing::warn!(
                    path = %path.display(),
                    refusal = ?refusal,
                    "a repository that was cloned could not be registered",
                );

                let gone = path.clone();
                tokio::task::spawn_blocking(move || taken_back(&gone)).await?;

                Cloned::Refused(match refusal {
                    Registered::NoDefaultBranch => {
                        "That repository has no branch to work from yet.".to_owned()
                    }
                    _ => "The repository was cloned but couldn't be registered.".to_owned(),
                })
            }
        },
    )
}

/// The `git clone` a clone onto this device runs: `origin` into `name` under
/// `parent`, as `credential`.
///
/// **Run in the parent with the bare name as where it goes**, the way a create
/// runs git inside the directory it made: a resolved path on Windows is spelled
/// `\\?\C:\…`, which the process can stand in and git cannot be handed.
///
/// **Authenticated the way the rest of Verkstead's own git is** — see
/// [`crate::forges::Credential`]: the Author's token and no other, the host's
/// login where it holds none. And GitHub's SSH spellings rewritten to HTTPS, as
/// a session's are — see [`crate::sandbox::github_credentials`] — so an origin a
/// member cloned over SSH is fetched here with the token rather than with keys
/// this machine may not have. Only the rewrites of those: the helper there
/// answers out of `gh`'s own login where `GH_TOKEN` is missing, which is the
/// host's login a [`Credential`](crate::forges::Credential) exists to keep out.
/// Said as `-c` on the command line rather than in the environment, which may
/// be carrying counted pairs of its own.
///
/// And nothing is asked of anybody — no terminal prompt, and a null stdin — so a
/// missing credential is a refusal rather than a clone waiting for ever.
fn cloned_by(
    origin: &str,
    parent: &Path,
    name: &str,
    credential: &crate::forges::Credential,
) -> Command {
    let mut command = Command::new("git");

    reaching_as(&mut command, credential)
        .args(["clone", "--quiet", "--", origin, name])
        .current_dir(parent)
        .unseen()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    command
}

/// A git that reaches a remote, authenticated as `credential` with GitHub's
/// SSH spellings rewritten to HTTPS — see [`cloned_by`], whose reasons these
/// are. A plugin's clone and pull go the same way (ADR-0030).
pub(crate) fn reaching_as<'c>(
    command: &'c mut Command,
    credential: &crate::forges::Credential,
) -> &'c mut Command {
    for (key, value) in crate::sandbox::github_credentials() {
        if key.ends_with(".insteadOf") {
            command.arg("-c").arg(format!("{key}={value}"));
        }
    }

    credential.on(command)
}

/// Take back a directory a clone made, logging rather than failing where it
/// will not go: the refusal the human reads is the clone's, and this is
/// tidying after it.
fn taken_back(path: &Path) {
    if path.symlink_metadata().is_err() {
        return;
    }

    if let Err(error) = std::fs::remove_dir_all(path) {
        tracing::error!(
            error = ?error,
            path = %path.display(),
            "taking back the directory of a clone that did not land failed",
        );
    }
}

/// One git command in `dir`, or what it said about why not.
///
/// Its own runner rather than [`git`] above, which is for the reads: what a read
/// wants is the output or nothing at all, and what a *write* wants is the
/// reason, which git writes on stderr. Read as one line the way a publish reads
/// it — see [`crate::publishing::said`].
///
/// Which is why every git call Verkstead makes on its own account comes through
/// here rather than through [`git`]: a create's first commit, and the clearing
/// of an inherited task list in [`crate::tasks::clear`]. Both of them take the
/// whole press back when they fail, and a refusal with no reason in the log is
/// one nobody can do anything about.
pub(crate) fn run(dir: &Path, args: &[&str]) -> Result<(), String> {
    let output = Command::new("git")
        .args(args)
        .unseen()
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("Git couldn't be run: {error}."))?;

    if output.status.success() {
        return Ok(());
    }

    Err(crate::publishing::said(&String::from_utf8_lossy(
        &output.stderr,
    )))
}

/// What the store needs to record a Repo, read off the repository itself rather
/// than claimed by whoever registered it — and the one thing the answer carries
/// that the store does not keep.
struct Facts {
    path: PathBuf,
    name: String,
    default_branch: String,

    /// The `origin` remote's URL, where there is one: not recorded anywhere, and
    /// handed back on the registration's answer for the press that clones from
    /// it on another machine — see [`RepoEntry::origin`].
    origin: Option<String>,
}

/// Everything the filesystem and git have to say about a path someone wants
/// registered — or the reason it is not going to be.
fn inspect(asked: &Path) -> Result<Facts, Box<Registered>> {
    let path = match resolve(asked) {
        Resolved::At(path) => path,
        Resolved::NotAbsolute => return Err(Box::new(Registered::NotAbsolute)),
        Resolved::Missing => return Err(Box::new(Registered::Missing)),
    };

    if !is_repository_root(&path) {
        return Err(Box::new(Registered::NotARepository));
    }

    let Some(default_branch) = default_branch(&path) else {
        return Err(Box::new(Registered::NoDefaultBranch));
    };

    Ok(Facts {
        name: name(&path),
        default_branch,
        origin: origin(&path),
        path,
    })
}

/// Whether `path` is the top of a worktree rather than somewhere inside one.
///
/// The root and not merely "in a repository": a Conversation's worktree is added
/// from the repository, and registering `…/repo/src` would leave every path
/// Verkstead later builds hanging off a directory that is not the repository at
/// all. Both sides are resolved before they are compared, because git answers
/// with the path the filesystem means and the caller may not have.
fn is_repository_root(path: &Path) -> bool {
    git(path, &["rev-parse", "--show-toplevel"])
        .map(|top| PathBuf::from(top.trim()))
        .and_then(|top| top.canonicalize().ok())
        .is_some_and(|top| top == path)
}

/// Every branch of a registered Repo, for the dropdown a Conversation picks the
/// one it comes off out of.
///
/// `None` is a Repo that is not registered. The reading itself is git's — see
/// [`crate::worktrees::branches`] — and it runs off the runtime, because a
/// repository with a great many refs is not a quick call.
pub(crate) async fn branches(pool: &SqlitePool, id: i64) -> Result<Option<Vec<String>>> {
    let Some(repo) = store::load_repo(pool, id).await? else {
        return Ok(None);
    };

    Ok(Some(
        tokio::task::spawn_blocking(move || crate::worktrees::branches(&repo.path)).await?,
    ))
}

/// One registered Repo, whole: the row, and everything a reading of the
/// repository itself adds to it.
///
/// What a create answers with — see [`create`], which is the one caller there
/// is. The settings had a pane per Repo drawing all of this and it is gone: what
/// is drawn of a Repo there is its name, and each of these is read where it is
/// used instead — the branches on a composer, the roadmaps in the new
/// conversation dropdown.
///
/// `None` is a Repo that is not on the registry. Read through
/// [`store::registered_repo`] for that reason rather than through `load_repo`,
/// which goes on finding a Repo that was taken away because a Timeline still has
/// to name it.
///
/// The two filesystem reads go together in one blocking task rather than one
/// apiece: they are both git against the same directory. The counts are the
/// store's and are awaited beside them.
///
/// Nothing here is stored but the three facts the row already carries. The
/// branches move without Verkstead hearing about it and a roadmap somebody picks
/// up stops being abandoned the moment they do, so both are asked afresh — a
/// kept copy would be a second opinion that went wrong on somebody else's push.
async fn opened(
    pool: &SqlitePool,
    authors: &[Author],
    id: i64,
    places: RoadmapPlaces,
) -> Result<Option<RepoView>> {
    let Some(repo) = store::registered_repo(pool, id).await? else {
        return Ok(None);
    };

    let work = store::work_on_repo(pool, id).await?;

    // What Verkstead knows about this Repo's roadmap stages, which is half of what
    // says a stage is done — the boxes being the other half. Read here rather than
    // inside the reading below, which asks nothing of the database.
    let record = store::stage_standings(pool, id).await?;

    let read = repo.clone();
    let (branches, roadmaps) = tokio::task::spawn_blocking(move || {
        (
            crate::worktrees::branches(&read.path),
            crate::stages::waiting(&read, &record, places),
        )
    })
    .await?;

    Ok(Some(RepoView {
        id: repo.id,
        name: repo.name,
        // Stored as UTF-8 in the first place — a path that is not cannot be
        // registered — so nothing is lost putting it back on the wire.
        path: repo.path.to_string_lossy().into_owned(),
        default_branch: repo.default_branch,
        author_unpicked: unpicked(repo.author.as_deref(), authors),
        author: repo.author,
        branches,
        live: work.live,
        finished: work.finished,
        roadmaps,
    }))
}

/// Take a Repo off the registry, if nothing live is being worked in it.
///
/// An unregistering rather than a delete, and the whole of that is the store's —
/// see [`store::unregister_repo`]. Nothing here touches the repository itself:
/// what Verkstead is being told is that it may stop offering it, and the
/// directory is the human's either way.
pub(crate) async fn remove(pool: &SqlitePool, id: i64) -> Result<RepoRemoved> {
    Ok(match store::unregister_repo(pool, id).await? {
        store::Unregistering::Unregistered => RepoRemoved::Removed,
        store::Unregistering::NoSuchRepo => RepoRemoved::NoSuchRepo,
        store::Unregistering::InUse => RepoRemoved::InUse,
    })
}

/// Point a Repo at the Author with the uuid `author`, from its row on the Repos
/// pane, if nothing live has it in it.
///
/// **The uuid is one in the one list or a refusal**, read off `config` at the
/// moment of the press, for [`picked`]'s reason. The rest is the store's — see
/// [`store::repoint_repo`], which refuses under live work on the Repo and
/// beside it. Nothing is handed to a session already running: the sandbox
/// reads the Author at launch, so the next one is the new Author's.
pub(crate) async fn repoint(
    pool: &SqlitePool,
    enabled: &[crate::forges::Enabled],
    config: &Config,
    id: i64,
    author: &str,
) -> Result<Repointed> {
    if config.author(author).is_none() {
        return Ok(Repointed::NoSuchAuthor);
    }

    Ok(match store::repoint_repo(pool, id, author).await? {
        store::Repointing::Repointed(repo) => {
            Repointed::Repointed(forged(enabled, entry(repo, config.authors())).await)
        }
        store::Repointing::NoSuchRepo => Repointed::NoSuchRepo,
        store::Repointing::InUse { on, beside } => Repointed::InUse { on, beside },
    })
}

/// Remove the Author with the uuid `id` — a deletion stamp on its record —
/// from the Git section's switcher, if no registered Repo points at it, on
/// this device or on any member that answers (ADR-0028).
///
/// **Points at** as [`crate::settings::Config::author_of`] reads it, so a Repo
/// recording nothing is the only Author's and blocks removing it — and a
/// member's Repo as that member resolves it, see [`pointing_at`]. An
/// unregistered Repo keeps its association as history and blocks nothing: it
/// is not on [`store::registered_repos`].
///
/// **A member not answering is skipped and named**, rather than blocking the
/// removal: a Repo of its pointing at the Author refuses its next Start by
/// name, as a hand-edited one does. The look and the write are not one
/// transaction either — the Repos are read before the record is stamped — so
/// a Repo registered as this Author in the instant between is that same
/// vanished Author.
pub(crate) async fn remove_author(
    pool: &SqlitePool,
    settings: &crate::settings::Settings,
    device: &str,
    devices: Option<&Devices>,
    id: &str,
) -> Result<AuthorRemoved> {
    crate::replicating::authors::taken_up(pool, settings, device).await?;

    let config = settings.config();

    if config.author(id).is_none() {
        return Ok(AuthorRemoved::NoSuchAuthor);
    }

    let (pointing, unasked) = pointing_at(pool, &config, devices, id).await?;

    if !pointing.is_empty() {
        return Ok(AuthorRemoved::InUse {
            repos: pointing.into_iter().map(|one| one.repo).collect(),
            unasked,
        });
    }

    Ok(
        match crate::replicating::authors::removed(pool, settings, device, id).await? {
            true => AuthorRemoved::Removed { unasked },
            false => AuthorRemoved::NoSuchAuthor,
        },
    )
}

/// **Repoint them all to…**: point every Repo that points at the Author `id` —
/// this device's and every answering member's — at the Author `to`, and then
/// remove `id` as [`remove_author`] does.
///
/// **Each under the repoint's own rule**: this device's through [`repoint`],
/// and a member's by putting the same press to that member from here, which
/// answers it out of its own store. A Repo live work has in it refuses by
/// name, and so does one whose device does not hold `to` yet or did not take
/// the press; where any refused, the Author stays and what refused is said —
/// the rest stay repointed, each having been a repoint the human asked for.
/// A Repo unregistered in the meantime points at nothing and is let be.
///
/// The Repos are gathered again here rather than taken off the refusal the
/// page drew, so what is repointed is what points at the Author now.
pub(crate) async fn repoint_authors(
    pool: &SqlitePool,
    settings: &crate::settings::Settings,
    device: &str,
    devices: Option<&Devices>,
    id: &str,
    to: &str,
) -> Result<AuthorRemoved> {
    crate::replicating::authors::taken_up(pool, settings, device).await?;

    let config = settings.config();

    if id == to || config.author(id).is_none() || config.author(to).is_none() {
        return Ok(AuthorRemoved::NoSuchAuthor);
    }

    let (pointing, unasked) = pointing_at(pool, &config, devices, id).await?;
    let mut refused = Vec::new();

    for one in pointing {
        let why = match &one.on {
            None => match repoint(pool, &[], &config, one.id, to).await? {
                Repointed::Repointed(_) | Repointed::NoSuchRepo => None,
                Repointed::NoSuchAuthor => Some(Unrepointing::NoSuchAuthor),
                Repointed::InUse { on, beside } => Some(Unrepointing::InUse { on, beside }),
            },

            Some(member) => repointed_on(devices, member, one.id, to).await,
        };

        if let Some(why) = why {
            refused.push(UnrepointedRepo {
                repo: one.repo,
                why,
            });
        }
    }

    if !refused.is_empty() {
        return Ok(AuthorRemoved::Unrepointed {
            repos: refused,
            unasked,
        });
    }

    Ok(
        match crate::replicating::authors::removed(pool, settings, device, id).await? {
            true => AuthorRemoved::Removed { unasked },
            false => AuthorRemoved::NoSuchAuthor,
        },
    )
}

/// The most a member's answer to a repoint may be: one Repo's row, which is
/// some hundreds of bytes. The bound is for the machine that answers and then
/// writes without stopping.
const MOST_A_REPOINT_IS: usize = 64 * 1024;

/// Put a repoint of the Repo `id` at the Author `to` to `member`, the press its
/// own Repos pane makes — `None` where it was repointed, or is unregistered
/// there now, and why not otherwise.
async fn repointed_on(
    devices: Option<&Devices>,
    member: &str,
    id: i64,
    to: &str,
) -> Option<Unrepointing> {
    let call = Call {
        method: reqwest::Method::POST,
        onwards: format!("/api/ui/repos/{id}/author"),
        headers: as_json(),
        body: Streamed::saying(
            serde_json::to_vec(&Repointing {
                author: to.to_owned(),
            })
            .expect("a repoint is always JSON"),
        ),
    };

    match relaying::word_from::<Repointed>(devices, member, call, MOST_A_REPOINT_IS).await {
        Ok(Repointed::Repointed(_) | Repointed::NoSuchRepo) => None,
        Ok(Repointed::NoSuchAuthor) => Some(Unrepointing::NoSuchAuthor),
        Ok(Repointed::InUse { on, beside }) => Some(Unrepointing::InUse { on, beside }),
        Err(refusal) => Some(Unrepointing::Refused(refusal.saying)),
    }
}

/// A registered Repo found pointing at an Author: named with its device for
/// the page, and where and under which id it is to be repointed.
struct Pointing {
    repo: PointingRepo,

    /// The member it is registered on, by Device Id, or `None` for this device.
    on: Option<String>,

    /// Its id on that device.
    id: i64,
}

/// Every registered Repo pointing at the Author `id`: this device's first, as
/// [`store::registered_repos`] orders them, then each member's in the order the
/// membership lists them, alphabetically within each — and the names of the
/// members that were not answering, whose Repos are not looked at.
///
/// **A member's Repos as that member resolves them**, off the Author its own
/// reading of [`crate::peer::repos::REPOS`] says each works as: whether a Repo
/// recording nothing is the only Author's is a question only the device holding
/// it can answer. **Every member is asked at once** and given
/// [`crate::matching::MOST_A_MEMBER_IS_WAITED_ON`], the Repo dropdown's
/// patience, so a laptop with its lid shut is a short pause and a name in
/// `unasked` rather than a removal that never answers.
async fn pointing_at(
    pool: &SqlitePool,
    config: &Config,
    devices: Option<&Devices>,
    id: &str,
) -> Result<(Vec<Pointing>, Vec<String>)> {
    let mut pointing: Vec<Pointing> = store::registered_repos(pool)
        .await?
        .into_iter()
        .filter(|repo| config.author_of(repo.author.as_deref()).map(Author::id) == Some(id))
        .map(|repo| Pointing {
            repo: PointingRepo {
                name: repo.name,
                device: None,
            },
            on: None,
            id: repo.id,
        })
        .collect();

    let mut unasked = Vec::new();

    let Some(devices) = devices else {
        return Ok((pointing, unasked));
    };

    let members = devices
        .membership()
        .rows()
        .await
        .context("reading the devices this one is linked to")?;

    let mut asking = tokio::task::JoinSet::new();

    for (order, member) in members.into_iter().enumerate() {
        let devices = devices.clone();

        asking.spawn(async move {
            let read = tokio::time::timeout(
                crate::matching::MOST_A_MEMBER_IS_WAITED_ON,
                crate::matching::registry_of(&devices, &member.device),
            )
            .await;

            let read = match read {
                Ok(Ok(theirs)) => Some(theirs),

                Ok(Err(refusal)) => {
                    tracing::info!(
                        device = %member.device,
                        "a member's Repos could not be read for an Author's removal: {}",
                        refusal.saying,
                    );
                    None
                }

                Err(_) => {
                    tracing::info!(
                        device = %member.device,
                        "a member did not say what Repos it holds in time for an Author's removal",
                    );
                    None
                }
            };

            (order, member, read)
        });
    }

    let mut answered = asking.join_all().await;
    answered.sort_by_key(|(order, _, _)| *order);

    for (_, member, read) in answered {
        let Some(mut theirs) = read else {
            unasked.push(member.name);
            continue;
        };

        theirs.sort_by(|one, other| one.name.cmp(&other.name).then(one.id.cmp(&other.id)));

        pointing.extend(
            theirs
                .into_iter()
                .filter(
                    |there| matches!(&there.author, AuthorThere::As { id: as_, .. } if as_ == id),
                )
                .map(|there| Pointing {
                    repo: PointingRepo {
                        name: there.name,
                        device: Some(member.name.clone()),
                    },
                    on: Some(member.device.clone()),
                    id: there.id,
                }),
        );
    }

    Ok((pointing, unasked))
}

/// The branch a Conversation branches from unless it is told otherwise.
///
/// What the remote calls its default, where there is a remote to ask — that is
/// what "default branch" means to everyone who works on the repository, and it
/// does not move when somebody leaves another branch checked out. Failing that,
/// whatever is checked out here.
///
/// `None` on a detached HEAD with no remote to fall back on: there is no branch
/// to name, and naming one anyway would put work on a branch nobody chose.
fn default_branch(path: &Path) -> Option<String> {
    let remote = git(
        path,
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
    )
    .and_then(|head| Some(head.trim().strip_prefix("origin/")?.to_owned()));

    remote
        .or_else(|| {
            git(path, &["symbolic-ref", "--short", "HEAD"]).map(|head| head.trim().to_owned())
        })
        .filter(|branch| !branch.is_empty())
}

/// What to call the repository in a list: the directory's own name, which is
/// what the human calls it.
///
/// A directory with no name of its own is the filesystem root, which nobody is
/// registering; its whole path stands in rather than leaving a row blank.
fn name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// The URL of the repository's `origin` remote, where it has one.
///
/// **Asked of git rather than kept**, which is the stance every other reading of
/// a repository takes here — the branches, the default branch, the roadmaps. A
/// registration records a path, a name and a default branch and no origin at
/// all, and a remote is added, changed and taken away without Verkstead hearing
/// about it; a stored copy would be a second opinion about the one fact two
/// devices have to agree on when they are settling whether they hold the same
/// repository. See [`crate::matching`], which is what asks.
///
/// `None` where there is no `origin` — `git remote get-url` exits non-zero on
/// a remote that is not there — and where what it answered was blank, which a
/// remote configured with an empty URL is. A repository with no origin is
/// matched by name or not at all, and an empty string standing in for one would
/// be two such repositories reading as the same one.
pub(crate) fn origin(path: &Path) -> Option<String> {
    git(path, &["remote", "get-url", "origin"])
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
}

/// Run git in `dir` and take its stdout, or `None` if it failed.
///
/// Shared with [`crate::conversations`], which asks git the two questions a
/// Conversation raises — whether a name is one it would take for a branch, and
/// what commit something resolves to.
pub(crate) fn git(dir: &Path, args: &[&str]) -> Option<String> {
    accepting(dir, args, &[0])
}

/// The same run, accepting any of the `ok` exit codes rather than success alone.
///
/// There is one read here that is not a failure when it exits non-zero:
/// `git diff --no-index` exits 1 when the two files differ, which for the
/// untracked file [`crate::diffs`] asks it about is the ordinary case.
pub(crate) fn accepting(dir: &Path, args: &[&str], ok: &[i32]) -> Option<String> {
    // Paths and patches are whatever bytes the filesystem holds; a Set is UTF-8
    // either way, so anything else is replaced rather than refused.
    bytes(dir, args, ok).map(|stdout| String::from_utf8_lossy(&stdout).into_owned())
}

/// And the same run again with the bytes kept as bytes.
///
/// [`accepting`]'s own body, split out for the one reader that must not have
/// its answer replaced a character at a time: a **git bundle** is a pack file
/// on standard output, and every byte of it that did not read as UTF-8 would
/// come back as a replacement character and the bundle would not open — see
/// `crate::transfers::checkouts`.
///
/// Every other reader here is asking for text and takes [`accepting`], which is
/// this with the lossy read on the end.
pub(crate) fn bytes(dir: &Path, args: &[&str], ok: &[i32]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        // Reading a repository should never take a lock on it: an agent may well
        // be working in this one right now.
        .arg("--no-optional-locks")
        .args(args)
        .unseen()
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !ok.contains(&output.status.code()?) {
        return None;
    }

    Some(output.stdout)
}

/// And the same run again with something written to it, which is the one git
/// read here that has an input as well as an answer.
///
/// [`crate::files`] asks `check-ignore` which of a folder's entries a checkout
/// ignores, and the paths go in on standard input rather than on the command
/// line: a folder wide enough for the question to be worth asking in one run is
/// a folder wide enough to overrun an argument list.
///
/// **Written and read at the same time**, which is the whole of why this is not
/// [`accepting`] with one more argument. `check-ignore` answers as it reads —
/// every path it has decided is ignored goes back down its own pipe before it
/// has finished with the ones still coming — so a caller that wrote the input
/// whole before reading a byte of the answer would deadlock on exactly the
/// folder this exists for: once the answer fills a pipe, git blocks writing
/// while this side blocks writing, and neither moves again. Around eight
/// hundred ignored entries in one folder is enough. So the input goes down a
/// thread of its own while [`std::process::Child::wait_with_output`] drains the
/// answer, and the pipe is closed by that thread ending, which is the end
/// `--stdin` is waiting for.
///
/// Scoped rather than spawned loose, so the thread cannot outlive the borrow it
/// writes from and nothing is copied to give it one.
pub(crate) fn feeding(dir: &Path, args: &[&str], input: &str, ok: &[i32]) -> Option<String> {
    use std::io::Write;

    let mut child = Command::new("git")
        // Reading a repository should never take a lock on it — see
        // [`accepting`], which is where that is said and why.
        .arg("--no-optional-locks")
        .args(args)
        .unseen()
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    let output = std::thread::scope(|writers| {
        // A git that has already exited — the directory is no repository, say —
        // is a pipe with nobody at the other end, which is an error to swallow
        // rather than a reason to fail: what it exited with is read below like
        // any other answer. The same goes for one that stops reading partway.
        if let Some(mut writing) = child.stdin.take() {
            writers.spawn(move || {
                let _ = writing.write_all(input.as_bytes());
            });
        }

        child.wait_with_output()
    })
    .ok()?;

    if !ok.contains(&output.status.code()?) {
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    /// What one variable is set to on `command`, where it sets one.
    fn set<'a>(command: &'a Command, name: &str) -> Option<Option<&'a OsStr>> {
        command
            .get_envs()
            .find(|(key, _)| *key == OsStr::new(name))
            .map(|(_, value)| value)
    }

    /// The Author's token reaches a clone's git the way it reaches the rest of
    /// Verkstead's own: as `GH_TOKEN` under [`Credential`]'s helper, behind the
    /// SSH rewrites a session's sandbox configures, with nobody asked for
    /// anything — and never `gh`'s own helper, which would answer as the host.
    ///
    /// [`Credential`]: crate::forges::Credential
    #[test]
    fn a_clone_authenticates_as_its_author() {
        let command = cloned_by(
            "git@github.com:you/widgets.git",
            Path::new("/srv/repos"),
            "widgets",
            &crate::forges::Credential::token("ghp_thetoken"),
        );

        assert_eq!(
            set(&command, "GH_TOKEN"),
            Some(Some(OsStr::new("ghp_thetoken")))
        );
        assert_eq!(
            set(&command, "GIT_TERMINAL_PROMPT"),
            Some(Some(OsStr::new("0")))
        );

        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();

        assert!(
            args.contains(&"url.https://github.com/.insteadOf=git@github.com:".to_owned()),
            "its SSH spelling is fetched over HTTPS: {args:?}",
        );
        assert!(
            !args
                .iter()
                .any(|arg| arg.contains("gh auth git-credential")),
            "gh's own helper is left out: {args:?}",
        );
        assert!(
            args.contains(&"credential.helper=".to_owned()),
            "the host's helpers are cleared: {args:?}",
        );
        assert!(
            args.ends_with(&[
                "clone".to_owned(),
                "--quiet".to_owned(),
                "--".to_owned(),
                "git@github.com:you/widgets.git".to_owned(),
                "widgets".to_owned(),
            ]),
            "{args:?}",
        );
    }

    /// An Author with no token leaves git to the host's own credentials, and
    /// sets no `GH_TOKEN`: present and empty is a login `gh` fails on obscurely.
    #[test]
    fn no_token_sets_no_gh_token() {
        let command = cloned_by(
            "https://github.com/you/widgets",
            Path::new("/srv"),
            "w",
            &crate::forges::Credential::host(),
        );

        assert_eq!(set(&command, "GH_TOKEN"), None);
    }
}

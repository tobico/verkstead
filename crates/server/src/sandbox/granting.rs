//! What a session may reach, as an access-control entry on each real directory
//! the description names.
//!
//! The Windows half of a rendering, and the half that is the boundary. There is
//! nothing to mount and nothing to write a policy at: a session reaches what
//! its identity has been granted and nothing else, so a
//! [`Surface`](super::surface::Surface) becomes a list of entries written on the
//! human's own directories.
//!
//! **Whose identity is given rather than assumed.** A list worked out here
//! names no SID at all — [`writing::write`] is handed one — so what these
//! entries are for is the caller's to say. What it says today is the local
//! account of Verkstead's own that every session runs as (see
//! [`super::account`]), and the list did not change a word when it stopped
//! being an AppContainer profile's.

//!
//! **The list is worked out here and written next door.** What a description
//! comes to is a fact about the description rather than about Win32, so
//! [`entries`] is built and read on every platform and
//! [`writing`](self::writing) — which is compiled where there is an
//! access-control list to write — is the only part that touches the machine.
//! Which is what lets a test on a Linux box ask what a Windows session would be
//! granted, the way [`super::bwrap`]'s tests read flags nothing runs.
//!
//! **The vocabulary, as the probe found this platform answers it** (ADR-0014,
//! *What the probe answered*):
//!
//! - **`Own` and `Elsewhere`** are a grant at the Surface's reach on the real
//!   path — the *host* side of an `Elsewhere`, because a junction is followed
//!   and the grant is checked on its target, so what is granted is the account
//!   itself rather than the name a session finds it under.
//! - **`Empty` and `Temporary`** are a grant read-write: they are the session's
//!   own profile and the directory it throws things away in, which nobody else
//!   has any business in and which a session cannot do without.
//!
//! Read for the identity every session shares, they are what a Conversation's
//! boundary *is*: one account for the installation means the entries alone say
//! what one Conversation's session may reach that the next one's may not — see
//! [`super::entries`], which is what holds a Conversation's and takes them off
//! the machine when its work stops.

//! - **`ProcessTable` and `Devices`** are nothing at all here. There is no
//!   process table in the filesystem on this platform, and the devices a
//!   program opens by name are the machine's own.
//!
//! **And one thing that is in no description**: each `PATH` entry under the
//! human's own profile, read-only. Program Files, the system directory and
//! Windows PowerShell are all readable by an ordinary local account with no
//! entry at all — the probe ran `node`, `git` and PowerShell out of them — but a
//! per-user tool install is not, and an agent installed by npm is exactly that.
//! So the directories a session is told to look for a program in are granted
//! where they are the human's own, and nothing else of that profile is.

//!
//! **And a step through every directory on the way to a granted path** — see
//! [`Wanted::Stepped`], which is the one thing here that is about *resolving* a
//! path rather than about reaching one. *Reaching* a path deep under the
//! human's profile needs no entry above it: an ordinary account holds the
//! privilege that skips the traverse check, which is why a probe reached one
//! with nothing anywhere above it. But *resolving* a path walks its prefixes and
//! asks each for its attributes, and an agent resolves a path before it reads it
//! — so a session granted its Worktree and nothing on the way to it refuses its
//! own Worktree the moment it checks. One entry on each directory along the way
//! answers that, and says nothing whatever about what is inside: the human's
//! profile is walked through in the same breath as staying unlistable.
//!
//! **Except where the account can walk through already.** Most of the way to
//! most paths is public — the drive, `C:\Users`, `C:\ProgramData` — and lets
//! `Users` through, which the session account is one of. A step there says
//! what the list already says, and on the drive root saying it is Windows
//! walking the whole volume: see [`worth_writing`], which leaves those out.

#[cfg(windows)]
pub(crate) mod writing;

// And every record read and every entry in it taken off, which is what
// removing the account does before the account goes — see
// [`super::account::removing`], which is the counting of it.
#[cfg(windows)]
pub(crate) mod removing;

// And what was written down about what was written: the record under the Data
// Directory that lets a server which did not write an entry take it away all
// the same. Built everywhere, for this module's own reason — a record is a
// file, and only the taking-back of an entry is a Win32 call.
//
// Half of it is a Win32 machine's all the same: what *writes* a record is a
// Conversation's boundary being begun, which happens on one platform only, so a
// build for either of the others carries the writing of one for its tests and
// for the shape of the thing rather than for anything it does.

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) mod remembering;

// And a directory's list read as the bytes it is, for the one question a step
// asks of the machine before it is written. Built everywhere, for this module's
// own reason: the bytes are a fact about the list, and only fetching them off a
// directory is a Win32 call.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) mod lists;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::surface::{Access, Reach, Surface};

/// What one path is to be, once the entries are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// Reachable that far, and everything under it with it: a grant inherits
    /// down a tree, which is what makes one entry the answer for a Worktree
    /// rather than one per file in it.
    Granted(Reach),

    /// Stepped through on the way to somewhere else: its attributes readable
    /// and a walk through it allowed, and **not inherited**, so it says nothing
    /// whatever about what is inside.
    ///
    /// **What resolving a path needs and reaching one does not** — see this
    /// module's own documentation. Nothing here is a reach: a directory a
    /// session may only step through is one it cannot list, cannot read a file
    /// out of and cannot write to, and the entry stops at that directory rather
    /// than propagating to anything under it.
    Stepped,

    /// And refused, whatever a grant above it says — the account's own skills,
    /// which a session joined to the whole of a Claude account was to find
    /// nothing at.
    ///
    /// **No description says this any more.** A Claude session is given a root
    /// of its own with none of the account's skills in it — see
    /// [`super::root`]. It is kept because a record written by an older build
    /// still names a refusal, and taking that boundary back has to leave the
    /// directory as it was found — see [`writing::strip`].
    Refused,
}

/// One path and what it is to be.
///
/// Read by name rather than through accessors, because the one thing that reads
/// one is [`writing`], which is inside this module: an entry is a pair, and a
/// pair with two functions in front of it would be two functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// The real path on the host the entry goes on.
    path: PathBuf,

    /// And what it says.
    wanted: Wanted,
}

/// Everything `surface` says, as the entries that make it true — in the order
/// the description said it.
///
/// **The order is the description's**, for the reason [`Surface`] keeps one: a
/// path said twice is the second one.
///
/// **And the steps come last**, after every path the description names is in
/// the list, because what a step is wanted on is what nothing else has spoken
/// for — see [`stepping`]. Written last too, so that no earlier entry is
/// disturbed.
///
/// **A step is not cheap, whatever its inheritance says.** This used to say
/// that writing one costs nothing because it inherits to nowhere and so walks
/// no list below it. That is wrong, and measurably: Windows brings a
/// container's children up to date on *any* change to its list, so a step over
/// 66,000 files took 4.68s where a grant over the same tree took 4.47s. What
/// follows from it is that a step stands for the installation rather than for
/// one boundary — see [`written_down`], which is where that is done and why.
///
/// `profile` is the human's own — where the account running the server keeps
/// its things — and is what the `PATH` rule above is measured against. `None`
/// where the machine will not say, which costs a session the per-user tools on
/// its `PATH` and nothing else.
pub(crate) fn entries(surface: &Surface, profile: Option<&Path>) -> Vec<Entry> {
    let mut entries = Vec::new();

    // First, because these are the machine's floor rather than this session's:
    // a description that goes on to grant one of them at a wider reach is a
    // description whose word is the later one.
    for directory in on_the_path(surface, profile) {
        entries.push(granted(directory, Reach::ReadOnly));
    }

    for access in surface.reaches() {
        match access {
            Access::Own { path, reach } => entries.push(granted(path, *reach)),

            // The host's side of it, which is where the grant belongs: a
            // junction is followed and the grant is checked on its target, so
            // an entry on the name a session finds the account under would be
            // an entry on the junction rather than on the account.
            Access::Elsewhere { host, reach, .. } => entries.push(granted(host, *reach)),

            // The session's own profile and what it throws away, both of them
            // made by the rendering a moment before this — see
            // [`super::open::command`], which is what puts the directory there
            // for the entry to go on. And a profile or a root left as it is
            // because something of the Conversation is still running in it,
            // which is granted the same way for being the same directory —
            // see [`super::sharing`].
            Access::Empty(path) | Access::Temporary { path, .. } | Access::Kept(path) => {
                entries.push(granted(path, Reach::ReadWrite));
            }

            // Neither of which is a path on this platform — see this module's
            // own documentation. And a built directory is granted by what is
            // said after it rather than by being said, and a file written into
            // one by the entry on the directory it is in.
            Access::ProcessTable | Access::Devices | Access::Built(_) | Access::Written { .. } => {}
        }
    }

    // Last, and with every path the description names already in the list:
    // what a step is wanted on is what nothing else has spoken for — see
    // [`stepping`].
    let steps = stepping(&entries);
    entries.extend(steps);

    entries
}

/// One entry on every directory on the way to a granted path, so that the path
/// resolves at all.
///
/// **Outermost first**, which is the order a resolution walks a path in and so
/// the order the entries are for.
///
/// **Nothing is spoken for twice.** A directory that is on the way to two
/// granted paths takes one entry, and one the description already names takes
/// none at all: a step is the narrowest thing written here, and one landing on
/// a path that is already granted would be a session behind a boundary
/// narrower than its description. Which is why this is worked out over the
/// whole list rather than as each entry is made.
fn stepping(entries: &[Entry]) -> Vec<Entry> {
    let named: HashSet<String> = entries.iter().map(|entry| folded(&entry.path)).collect();

    let mut already = HashSet::new();
    let mut stepping = Vec::new();

    for entry in entries {
        for directory in ancestors(&entry.path) {
            let folded = folded(&directory);

            if named.contains(&folded) || !already.insert(folded) {
                continue;
            }

            stepping.push(Entry {
                path: directory,
                wanted: Wanted::Stepped,
            });
        }
    }

    stepping
}

/// Of `entries`, the ones worth writing: every one but a step the account can
/// make already — `account` being its SID as the bytes a list holds for it, and
/// `found` what the machine says a directory's list is.
///
/// **A step says again what a public directory's list already says**, and
/// saying it is not free: writing an entry makes Windows walk the tree beneath
/// the directory — see [`written_down`] for the measurement — and beneath the
/// drive root that tree is the whole volume. A server that is not elevated is
/// refused the write on `C:\`, counts it as an ancestor that will not take one
/// and loses nothing, which is why no machine a human runs noticed; the
/// `windows-2025` runner is elevated, the write went through, and it spent
/// minutes of every boundary bringing the volume up to date. So where the
/// account can walk through a directory and read its attributes already — see
/// [`lists::steps_through`], which is the reading — nothing is written there at
/// all.
///
/// **Everything else is as it was.** A grant and a refusal are handed on
/// whatever any list says; and a step on a directory the account cannot walk
/// through yet — the human's own profile, or one whose list would not read — is
/// written, or refused by the machine as an answer rather than a fault, exactly
/// as before.
///
/// A list is read for steps and for nothing else, a directory at a time.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn worth_writing(
    entries: &[Entry],
    account: &[u8],
    found: impl Fn(&Path) -> lists::Found,
) -> Vec<Entry> {
    entries
        .iter()
        .filter(|entry| {
            entry.wanted != Wanted::Stepped || !lists::steps_through(&found(&entry.path), account)
        })
        .cloned()
        .collect()
}

/// Every directory on the way to `path`, outermost first and `path` itself not
/// among them.
///
/// **Read off the string rather than off [`Path`]**, for the reason [`folded`]
/// is: this is worked out wherever the tests run, and `Path` on a Unix reads
/// `C:\Users\ada` as one component with nothing above it — so an ancestor walk
/// through it would answer about Windows paths only on Windows, which is the
/// one thing this module is arranged not to do.
///
/// A drive and a root are the directory *with* the separator on it: `C:\` is a
/// directory where `C:` is a drive-relative nothing, and `/` is the root where
/// the empty string is no path at all.
///
/// Nothing here is clever about the prefixes Windows has that are not drives —
/// a UNC share comes out as a step on `\` and a step on the share, and both are
/// paths the machine will simply refuse an entry on. Which is an answer rather
/// than a fault: see [`writing::write`], where an ancestor that will not take
/// an entry is counted and the session goes on.
fn ancestors(path: &Path) -> Vec<PathBuf> {
    let whole = path.to_string_lossy();
    let whole = whole.trim_end_matches(['\\', '/']);

    whole
        .match_indices(['\\', '/'])
        .map(|(at, _)| {
            let so_far = &whole[..at];

            if so_far.is_empty() || so_far.ends_with(':') {
                PathBuf::from(&whole[..=at])
            } else {
                PathBuf::from(so_far)
            }
        })
        .collect()
}

/// One path granted that far.
fn granted(path: impl Into<PathBuf>, reach: Reach) -> Entry {
    Entry {
        path: path.into(),
        wanted: Wanted::Granted(reach),
    }
}

/// The `PATH` directories under the human's own profile that `surface`
/// implies, which every description grants read-only — see this module's own
/// documentation for why a per-user tool install needs one and Program Files
/// does not.
///
/// **The installation's rather than a boundary's**, and the same three
/// sentences as the rest: it is one list for the machine, granted to the one
/// account, saying nothing whatever about which Conversation is running.
/// On a machine running a build of its own it is also the expensive one — the
/// binary a session asks with sits in a `target\debug` under somebody's source
/// tree, and an entry there walks the whole of it.
pub(crate) fn on_the_path(surface: &Surface, profile: Option<&Path>) -> Vec<PathBuf> {
    let Some(profile) = profile else {
        return Vec::new();
    };

    super::open::looked_in(surface)
        .filter(|directory| beneath(directory, profile))
        .map(Path::to_path_buf)
        .collect()
}

/// Everything about `surface` whose grant stands for the installation: what
/// the description said of itself — see [`Surface::standing`] — and the
/// `PATH` directories it implies, which no description says of itself because
/// nothing names them until [`entries`] reads them off the environment.
///
/// What a caller hands [`written_down`], and the reason it is one function
/// rather than two lines said in both places.
pub(crate) fn standing_of(surface: &Surface, profile: Option<&Path>) -> Vec<PathBuf> {
    let mut standing = surface.stands().to_vec();

    standing.extend(on_the_path(surface, profile));

    standing
}

/// Of `entries`, the ones that are written down with the boundary — which is
/// every one the installation does not already stand behind.
///
/// **The whole of what makes a standing grant standing.** Every entry here is
/// written the same way (see [`writing::write`]); what a record decides is
/// which of them is ever taken off again. A record is what the sweep reads and
/// what a Conversation's ending strips — see
/// [`super::entries::Entries::wrote`] and [`crate::boundaries`] — so an entry
/// left out of it is one nothing will take off, and the next boundary to name
/// that path finds the grant already there and propagates nothing.
///
/// **Which is what a boundary is for.** The entries that distinguish one
/// Conversation from the next are exactly the ones worth remembering: the
/// installation's three say the same thing for every session that ever runs,
/// so a record naming them would be every Conversation writing down the same
/// three lines and taking the same three trees apart on the way out.
///
/// **A record from an older build still names them**, and that is the right
/// way round: the sweep takes them off once, the next boundary writes them
/// back, and from then on no record mentions them again.
/// **And every step is one**, which is measured rather than reasoned: writing
/// an entry on a directory makes Windows walk the tree beneath it *whether or
/// not the entry inherits*. On a tree of 66,000 files, adding a step took
/// 4.68s and adding a grant 4.47s — the same walk, because what the walk is
/// for is bringing the children's inherited entries up to date and the system
/// does it on any change to a container's list. A step through
/// `C:\Users\ada\src` therefore costs the whole of somebody's source
/// directory, twice, for every boundary that comes and goes.
///
/// A step is also the same entry every boundary writes: a walk and an
/// attribute read on a directory that stays unlistable, said of an ancestor
/// because something under it is granted. It distinguishes no Conversation
/// from any other, so it stands with them.
/// Built on every platform and read on one, for this module's own reason: what
/// a description comes to is a fact about the description, and only the
/// writing of an entry is a call one platform has.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn written_down(entries: &[Entry], standing: &[PathBuf]) -> Vec<Entry> {
    entries
        .iter()
        .filter(|entry| !the_installations(entry, standing))
        .cloned()
        .collect()
}

/// And the other half: the ones that stand for the installation, which is what
/// the machine's own record holds so that removing the account can take them
/// off — see [`remembering::standing_wrote`], and
/// [`super::account::machine::remove`], which is the one thing that ever reads
/// it.
///
/// **The complement of [`written_down`] exactly**, off the same predicate, so
/// that no entry is in both records and none is in neither.
/// Built on every platform and read on one, for this module's own reason: what
/// a description comes to is a fact about the description, and only the
/// writing of an entry is a call one platform has.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn standing_among(entries: &[Entry], standing: &[PathBuf]) -> Vec<Entry> {
    entries
        .iter()
        .filter(|entry| the_installations(entry, standing))
        .cloned()
        .collect()
}

/// Whether one entry is the installation's — the one rule, read by both halves
/// of the split above.
/// Built on every platform and read on one, for this module's own reason: what
/// a description comes to is a fact about the description, and only the
/// writing of an entry is a call one platform has.
#[cfg_attr(not(windows), allow(dead_code))]
fn the_installations(entry: &Entry, standing: &[PathBuf]) -> bool {
    entry.wanted == Wanted::Stepped || stands(&entry.path, standing)
}

/// Whether the entry on `path` is the **installation's** rather than one
/// boundary's, `standing` being what the description said of it — see
/// [`Surface::standing`], which is where the three are named and why.
///
/// **Two ways to be one.** The granted directory itself, which is the whole
/// point; and any directory on the way to one, because a step through is what
/// makes the grant beneath it resolve at all. A step taken off when a session
/// ended would leave a standing grant on a path the account could no longer
/// walk to — a boundary reaching into the installation's, which is the one
/// thing the split is for.
///
/// This is the narrower of the two rules about steps and is kept for saying
/// what it says: [`written_down`] stands *every* step, on the measurement
/// there, so a step is already the installation's before this is asked. What
/// this adds is the grant itself.
///
/// Case-folded through [`folded`], for [`beneath`]'s reason: what a description
/// spells `C:\Users\Ada\.rustup` and what a record reads back as
/// `C:\users\ada\.rustup` are one directory.
/// Built on every platform and read on one, for this module's own reason: what
/// a description comes to is a fact about the description, and only the
/// writing of an entry is a call one platform has.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn stands(path: &Path, standing: &[PathBuf]) -> bool {
    standing
        .iter()
        .any(|one| folded(one) == folded(path) || beneath(one, path))
}

/// Whether `path` is somewhere under `directory`, as this platform reads two
/// paths.
///
/// Case-folded, because a Windows filesystem is: a `PATH` written
/// `C:\Users\Ada\AppData` and a profile read back as `C:\Users\ada` are one
/// directory, and a comparison that said otherwise would leave the tools a
/// session needs ungranted on half the machines there are.
///
/// **Strictly under**, which is the whole rule rather than a nicety: a `PATH`
/// entry that *is* the profile would otherwise grant the human's whole account
/// read-only, and the account is the one thing this platform's boundary is
/// about.
fn beneath(path: &Path, directory: &Path) -> bool {
    let (path, directory) = (folded(path), folded(directory));

    path.len() > directory.len()
        && path.starts_with(&directory)
        && matches!(path.as_bytes().get(directory.len()), Some(b'\\' | b'/'))
}

/// A path as the comparison above reads one: lower case, and with a trailing
/// separator dropped so that a `PATH` entry written with one and a profile
/// read back without are still one directory and one under it.
fn folded(path: &Path) -> String {
    path.to_string_lossy()
        .to_lowercase()
        .trim_end_matches(['\\', '/'])
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::ffi::OsString;

    /// A description with one of everything in it, in the order a session's own
    /// is built in — a Claude root included, with the login and one
    /// `projects/` entry joined into it.
    fn described(account: &Path, home: &Path) -> Surface {
        let mut surface = Surface::starting_in(PathBuf::from(r"C:\repo"));
        let root = under(home, ".claude");

        surface.made(Access::Empty(home.to_owned()));
        surface.made(Access::Temporary {
            path: home.join("Temp"),
            size: None,
        });
        surface.made(Access::ProcessTable);
        surface.made(Access::Devices);
        surface.made(Access::Built(root.clone()));
        surface
            .own(r"C:\repo", Reach::ReadWrite)
            .own(r"C:\repo\.git", Reach::ReadWrite)
            .own(r"C:\ProgramData\verkstead\skills", Reach::ReadOnly)
            .elsewhere(&root, &root, Reach::ReadWrite)
            .elsewhere(
                under(account, ".credentials.json"),
                under(&root, ".credentials.json"),
                Reach::ReadWrite,
            )
            .elsewhere(
                under(account, r"projects\C--repo"),
                under(&root, r"projects\C--repo"),
                Reach::ReadWrite,
            );

        surface
    }

    /// `name` under `directory`, written with the separator Windows writes
    /// whichever machine is joining the two.
    fn under(directory: &Path, name: &str) -> PathBuf {
        PathBuf::from(format!(r"{}\{name}", directory.display()))
    }

    /// Every part of the vocabulary, as the entry it comes to.
    ///
    /// The steps are left out here and asked for on their own below: they are
    /// about the way to a path rather than about the path, so a list of them
    /// mixed in would make this assertion about both at once.
    #[test]
    fn each_kind_of_access_is_the_entry_it_says() {
        let (account, home) = (Path::new(r"C:\Users\ada\.claude"), Path::new(r"D:\homes\7"));

        let entries = entries(&described(account, home), None);

        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.wanted != Wanted::Stepped)
                .map(|entry| (entry.path.clone(), entry.wanted))
                .collect::<Vec<_>>(),
            vec![
                (home.to_owned(), Wanted::Granted(Reach::ReadWrite)),
                (home.join("Temp"), Wanted::Granted(Reach::ReadWrite)),
                (PathBuf::from(r"C:\repo"), Wanted::Granted(Reach::ReadWrite)),
                (
                    PathBuf::from(r"C:\repo\.git"),
                    Wanted::Granted(Reach::ReadWrite)
                ),
                (
                    PathBuf::from(r"C:\ProgramData\verkstead\skills"),
                    Wanted::Granted(Reach::ReadOnly)
                ),
                // The root built for Claude, and what is joined into it as the
                // account's own paths rather than the names they are found
                // under — and never the account's directory itself.
                (under(home, ".claude"), Wanted::Granted(Reach::ReadWrite)),
                (
                    under(account, ".credentials.json"),
                    Wanted::Granted(Reach::ReadWrite)
                ),
                (
                    under(account, r"projects\C--repo"),
                    Wanted::Granted(Reach::ReadWrite)
                ),
            ],
            "the process table, the devices and a built directory are nothing \
             at all here, and everything else is one entry",
        );
    }

    /// And the way to every one of them, which is the whole of what a step is:
    /// one entry on each directory a granted path is resolved through, and
    /// none on a directory the description has already spoken for.
    ///
    /// **Asserted whole and in order**, because both are the point: a step
    /// written twice on one directory would be a second entry saying what the
    /// first says, and one written on a path that is *granted* would be a
    /// grant narrowed to a step.
    #[test]
    fn every_granted_path_is_stepped_through_and_nothing_else_is() {
        let (account, home) = (Path::new(r"C:\Users\ada\.claude"), Path::new(r"D:\homes\7"));

        let entries = entries(&described(account, home), None);

        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.wanted == Wanted::Stepped)
                .map(|entry| entry.path.clone())
                .collect::<Vec<_>>(),
            vec![
                // The way to the session's own profile, and to the temporary
                // directory inside it — which is under the profile and so
                // needs nothing of its own.
                PathBuf::from(r"D:\"),
                PathBuf::from(r"D:\homes"),
                // The way to the Worktree, which is the drive and nothing else
                // — its `.git` is under a directory already granted, so the
                // way to that is already here.
                PathBuf::from(r"C:\"),
                // And the way to the skills of Verkstead's own.
                PathBuf::from(r"C:\ProgramData"),
                PathBuf::from(r"C:\ProgramData\verkstead"),
                // And the way to the login and the `projects/` entry, which is
                // the human's own profile and account being walked through
                // without being given.
                PathBuf::from(r"C:\Users"),
                PathBuf::from(r"C:\Users\ada"),
                PathBuf::from(r"C:\Users\ada\.claude"),
                PathBuf::from(r"C:\Users\ada\.claude\projects"),
            ],
            "every directory on the way to a granted path is stepped through \
             once, outermost first, and a path the description already names \
             is not stepped through at all",
        );
    }

    /// What a boundary writes down, which is everything the installation does
    /// not already stand behind.
    ///
    /// The whole of the mechanism is here: the same list is written either way,
    /// and a record that does not name a path is a path nothing takes the grant
    /// off — see [`written_down`].
    #[test]
    fn the_installations_own_grants_are_written_but_not_written_down() {
        let rustup = PathBuf::from(r"C:\Users\ada\.rustup");
        let cache = PathBuf::from(r"D:\cache");

        let mut surface = Surface::starting_in(PathBuf::from(r"C:\repo"));

        surface
            .own(&rustup, Reach::ReadOnly)
            .standing(&rustup)
            .own(&cache, Reach::ReadWrite)
            .standing(&cache)
            .own(PathBuf::from(r"C:\repo"), Reach::ReadWrite)
            .own(PathBuf::from(r"E:\work\repo"), Reach::ReadWrite);

        let entries = entries(&surface, None);
        let written_down = written_down(&entries, surface.stands());

        assert!(
            entries.iter().any(|entry| entry.path == rustup),
            "a standing grant is written like any other: it is in the list the \
             boundary hands to the machine",
        );

        assert!(
            !written_down.iter().any(|entry| entry.path == rustup)
                && !written_down.iter().any(|entry| entry.path == cache),
            "and it is not in the record, which is what would take it off again",
        );

        assert!(
            written_down
                .iter()
                .any(|entry| entry.path == Path::new(r"C:\repo")),
            "while the Worktree — which is this Conversation's and nobody \
             else's — is written down as it always was",
        );

        assert!(
            !written_down
                .iter()
                .any(|entry| entry.path == Path::new(r"C:\Users\ada")),
            "and neither is the way to a standing grant: a step taken off when \
             a session ended would leave a grant on a path the account could no \
             longer walk to",
        );

        assert!(
            !written_down
                .iter()
                .any(|entry| entry.path == Path::new(r"C:\")),
            "a step that is on the way to a standing grant stays even where it \
             is on the way to one of this boundary's too — the grant beneath it \
             outlives the boundary, and what is left is a walk through a drive \
             that lists nothing",
        );

        assert!(
            !written_down
                .iter()
                .any(|entry| entry.path == Path::new(r"E:\work")),
            "and neither is a step on the way to nothing but this boundary's \
             own: writing one walks the tree beneath it exactly as a grant \
             does, so every step stands rather than being paid for twice per \
             boundary",
        );

        assert!(
            written_down
                .iter()
                .all(|entry| entry.wanted != Wanted::Stepped),
            "no step is written down at all",
        );
    }

    /// And the two ways a path is one the installation stands behind.
    #[test]
    fn a_standing_path_is_the_grant_itself_or_the_way_to_one() {
        let standing = vec![PathBuf::from(r"C:\Users\ada\.rustup")];

        assert!(
            stands(Path::new(r"C:\Users\ada\.rustup"), &standing),
            "the granted directory itself",
        );

        assert!(
            stands(Path::new(r"C:\Users\ADA"), &standing),
            "and a directory on the way to it, case-folded the way every other \
             path here is read",
        );

        assert!(
            !stands(Path::new(r"C:\Users\ada\.rustup\toolchains"), &standing),
            "but not something under it, which no entry of its own is ever \
             written on",
        );

        assert!(
            !stands(Path::new(r"C:\Users\ada\.cargo"), &standing),
            "and not a neighbour",
        );
    }

    /// And what a boundary under the drive root writes on the way to its
    /// paths, asked of a machine whose lists are the ones Windows ships: no
    /// step on the drive or on the public directories under it, and a step
    /// through the human's own profile as there always was.
    ///
    /// **The drive root is the point.** Writing an entry there makes Windows
    /// bring every list on the volume up to date, which an elevated server is
    /// allowed to ask for — and the `windows-2025` runner, being elevated, paid
    /// minutes of every boundary for it. See [`worth_writing`].
    #[test]
    fn a_step_is_written_only_where_the_account_cannot_already_walk_through() {
        use super::lists::Found;
        use super::lists::shipped::{
            SESSIONS, drive_root, handed_down, profile, program_data, users,
        };

        let worktree = PathBuf::from(r"C:\Users\ada\AppData\Roaming\Verkstead\worktrees\repo-main");

        let mut surface = Surface::starting_in(worktree.clone());
        surface
            .own(&worktree, Reach::ReadWrite)
            .own(r"C:\ProgramData\verkstead\skills", Reach::ReadOnly)
            .own(r"D:\cache", Reach::ReadWrite);

        let machine = |path: &Path| match path.to_string_lossy().as_ref() {
            r"C:\" => Found::Listed(drive_root()),
            r"C:\Users" => Found::Listed(users()),
            r"C:\ProgramData" => Found::Listed(program_data()),
            r"C:\ProgramData\verkstead" => Found::Listed(handed_down(&program_data())),
            r"C:\Users\ada" => Found::Listed(profile()),
            under if under.starts_with(r"C:\Users\ada\") => Found::Listed(handed_down(&profile())),
            // And a drive this machine will say nothing about, which is a step
            // written as it always was.
            _ => Found::Unread,
        };

        let entries = entries(&surface, None);
        let written = worth_writing(&entries, SESSIONS, machine);

        assert_eq!(
            written
                .iter()
                .filter(|entry| entry.wanted == Wanted::Stepped)
                .map(|entry| entry.path.clone())
                .collect::<Vec<_>>(),
            vec![
                PathBuf::from(r"C:\Users\ada"),
                PathBuf::from(r"C:\Users\ada\AppData"),
                PathBuf::from(r"C:\Users\ada\AppData\Roaming"),
                PathBuf::from(r"C:\Users\ada\AppData\Roaming\Verkstead"),
                PathBuf::from(r"C:\Users\ada\AppData\Roaming\Verkstead\worktrees"),
                PathBuf::from(r"D:\"),
            ],
            "a step goes through the human's own profile and everything under it on \
             the way to the Worktree, and through a drive nothing could be read of — \
             and not through `C:\\`, `C:\\Users`, `C:\\ProgramData` or what \
             `C:\\ProgramData` hands down, every one of which lets `Users` through \
             already",
        );

        assert!(
            !written.iter().any(|entry| entry.path == Path::new(r"C:\")),
            "no entry of any kind goes on the drive root",
        );

        assert_eq!(
            written
                .iter()
                .filter(|entry| entry.wanted != Wanted::Stepped)
                .collect::<Vec<_>>(),
            entries
                .iter()
                .filter(|entry| entry.wanted != Wanted::Stepped)
                .collect::<Vec<_>>(),
            "and every grant is handed on whatever any list says: what a list is read \
             for is whether a step says anything, and nothing else",
        );
    }

    /// The ancestor walk itself, which is read off the string so that it
    /// answers the same on every machine the tests run on.
    #[test]
    fn the_way_to_a_path_is_read_the_same_wherever_it_is_read() {
        assert_eq!(
            ancestors(Path::new(r"C:\Users\ada\AppData\Roaming\npm")),
            vec![
                PathBuf::from(r"C:\"),
                PathBuf::from(r"C:\Users"),
                PathBuf::from(r"C:\Users\ada"),
                PathBuf::from(r"C:\Users\ada\AppData"),
                PathBuf::from(r"C:\Users\ada\AppData\Roaming"),
            ],
            "a drive is the directory with the separator on it, and the path \
             itself is not on the way to itself",
        );

        assert_eq!(
            ancestors(Path::new(r"D:\repo\")),
            vec![PathBuf::from(r"D:\")],
            "and a trailing separator is not a directory of its own",
        );

        assert_eq!(
            ancestors(Path::new(r"C:\")),
            Vec::<PathBuf>::new(),
            "and a drive has nothing above it",
        );
    }

    /// And the `PATH` rule, which is in no description: what is under the
    /// human's own profile is granted read-only and what is not is left alone.
    #[test]
    fn only_the_path_entries_under_the_humans_profile_are_granted() {
        let (account, home) = (Path::new(r"C:\Users\ada\.claude"), Path::new(r"D:\homes\7"));
        let mut surface = described(account, home);

        surface.set(
            "Path",
            OsString::from(concat!(
                r"D:\verkstead\bin;",
                r"C:\Users\Ada\AppData\Roaming\npm;",
                r"C:\Program Files\Git\cmd;",
                r"C:\Users\ada",
            )),
        );

        let granted: Vec<_> = entries(&surface, Some(Path::new(r"C:\Users\ada")))
            .into_iter()
            .filter(|entry| entry.wanted == Wanted::Granted(Reach::ReadOnly))
            .map(|entry| entry.path.clone())
            .collect();

        assert!(
            granted.contains(&PathBuf::from(r"C:\Users\Ada\AppData\Roaming\npm")),
            "a per-user tool install is what this rule is for, whatever case \
             the machine wrote it in: {granted:?}"
        );
        assert!(
            !granted.contains(&PathBuf::from(r"C:\Program Files\Git\cmd")),
            "and Program Files needs no entry at all: {granted:?}"
        );
        assert!(
            !granted.contains(&PathBuf::from(r"D:\verkstead\bin")),
            "and Verkstead's own directory is granted by the description \
             rather than by this: {granted:?}"
        );
        assert!(
            !granted.contains(&PathBuf::from(r"C:\Users\ada")),
            "and a `PATH` entry that is the profile itself would be the whole \
             account read-only, which is the one thing this boundary is \
             about: {granted:?}"
        );
    }
}

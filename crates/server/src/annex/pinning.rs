//! The box pinned to a release and rebuilt onto it: what the wizard's install
//! run does once, and what the Keeper's start does again whenever the box is
//! pinned to anything but the Keeper's own release (ADR-0024, *The box on
//! Windows*).
//!
//! **The Annex runs its Keeper's release.** At every start the flake in the box
//! is compared with the one this Keeper would write — see [`stale`] — and one
//! that differs is a box made by another release: a Keeper updated since, most
//! often. The two `.nix` files are then written whole again, the lock moves the
//! Verkstead inputs and nothing else, and the box is rebuilt — see
//! [`repinned`]. `nixpkgs`, `nixpkgs-unstable` and `nixos-wsl` keep what the
//! lock holds: the first two move on Update, and the third moves when a
//! release's template names another tag, which relocks it by itself.
//!
//! **Compared as the whole flake rather than as its version**, so that a
//! release which changes the template without moving the tag a development
//! build reports, or one that goes from a development build's binary back to
//! the release's, is a box re-pinned too. Two flakes this module wrote for one
//! release are the same text.
//!
//! **A development build's binary is compared by its bytes**, because its
//! flake names the release before it and says nothing of the build — see
//! [`Binary::Copied`].
//!
//! **A re-pin that fails puts the old files back**, so the box's flake goes on
//! saying the release the box runs, and the next start finds it stale again and
//! tries again.

use anyhow::bail;

use super::flake::{self, Binary, System};
use super::{Backend, Inside};

/// How many of a rebuild's last lines a failed one says — what went wrong is
/// at the end of what it printed, and it is what anybody would look for.
///
/// Which of those lines is the reason is [`reason`]'s, and is not the last of
/// them.
pub const TAIL: usize = 12;

/// What every `nix` here is run with, because the configuration that turns
/// flakes on is the one being switched to: the image's own `nix` may not have
/// them on for the first rebuild.
const FLAKES: &str = "NIX_CONFIG=experimental-features = nix-command flakes";

/// What `nixos-rebuild` is run under: a shell that puts coreutils' own
/// directory first on the `PATH` and then becomes the rebuild, `$0` being
/// `nixos-rebuild` and the rest its arguments.
///
/// **Because the check it makes is the running system's.** Before it switches,
/// `nixos-rebuild` runs `test -f <built>/nixos-version` as a program found on
/// the `PATH`, and the `PATH` a command inside is given leads with
/// `/run/current-system/sw/bin` — the profile of the system the box is on
/// *now*, not the one being switched to. A profile where something else
/// installed a `test` — unstable's gh-stack 0.3.0 did — fails that check with
/// its own usage, and `nixos-rebuild` aborts, *your NixOS configuration path
/// seems to be missing essential files*. The configuration keeps that `test`
/// out of the box from then on; this is what lets a box that already has it
/// rebuild its way out.
///
/// Coreutils is found as the directory `ls` really is in, `ls` being one
/// program nothing on the box installs a second of.
///
/// **With no double quote in it**, because it crosses a Windows command line
/// to reach the box, where a quote inside an argument goes over escaped. Nothing
/// here needs one: an assignment's value is never split, a store path has no
/// space in it, and the words after it are the fixed ones [`rebuilt`] passes.
pub const COREUTILS_FIRST: &str =
    "PATH=$(dirname $(readlink -f /run/current-system/sw/bin/ls)):$PATH; exec $0 $@";

/// Whether the box is pinned to something other than `system`, running
/// `binary`: its flake says otherwise, or a development build's binary in it is
/// not the one this Keeper names.
///
/// **A flake that will not be read is stale**: writing it again is what a box
/// with no flake needs, and a box that cannot be written to says why there.
pub fn stale(annex: &dyn Backend, system: &System, binary: &Binary) -> bool {
    match annex.read(flake::IN_THE_BOX) {
        Ok(pinned) if pinned == system.flake.as_bytes() => {}
        _ => return true,
    }

    let Binary::Copied(copied) = binary else {
        return false;
    };

    let Ok(wanted) = super::image::digest_of(copied) else {
        return true;
    };

    match annex.run(Inside::Root, &["sha256sum", "--", flake::COPIED_IN_THE_BOX]) {
        Ok(ran) if ran.status.success() => {
            let said = String::from_utf8_lossy(&ran.stdout);
            said.split_whitespace().next() != Some(wanted.as_str())
        }
        _ => true,
    }
}

/// The flake and configuration of `system` written into the box as its root,
/// and `binary` beside them where it is a development build's.
pub fn put(annex: &dyn Backend, system: &System, binary: &Binary) -> anyhow::Result<()> {
    annex.write(flake::IN_THE_BOX, system.flake.as_bytes(), 0o644)?;
    annex.write(
        flake::CONFIGURATION_IN_THE_BOX,
        system.configuration.as_bytes(),
        0o644,
    )?;

    if let Binary::Copied(binary) = binary {
        let bytes = std::fs::read(binary).map_err(|error| {
            anyhow::anyhow!(
                "Verkstead couldn't read {}, which {} names: {error}",
                binary.display(),
                flake::ANNEX_BINARY,
            )
        })?;

        annex.write(flake::COPIED_IN_THE_BOX, &bytes, 0o755)?;
    }

    Ok(())
}

/// The lock moved for `inputs` and for nothing else: the Verkstead inputs at a
/// re-pin — see [`flake::verksteads`] — and all but `nixos-wsl` at an Update —
/// see [`flake::updated`].
///
/// One that fails is the last [`TAIL`] lines of its standard error, the way a
/// failed [`rebuilt`] is — see [`tail`].
pub fn relocked(annex: &dyn Backend, inputs: &[&str]) -> anyhow::Result<()> {
    let mut argv = vec![FLAKES, "nix", "flake", "update", "--flake", flake::NIXOS];
    argv.extend_from_slice(inputs);

    let ran = annex.run(Inside::Root, &argv)?;

    if !ran.status.success() {
        let said = tail(&String::from_utf8_lossy(&ran.stderr));

        match said.is_empty() {
            true => bail!("nix flake update failed and said nothing."),
            false => bail!("{said}"),
        }
    }

    Ok(())
}

/// Where the box really stands, asked of it and logged before each rebuild.
///
/// **A rebuild cannot stand under `/nix/store`.** `nix` reads the directory it
/// is run in, and a flake built from one there comes out as the store path of
/// that directory rather than as what was built — NixOS/nix#13367 — which
/// `nixos-rebuild` then refuses to activate, *your NixOS configuration path
/// seems to be missing essential files*. The backend asks for somewhere of the
/// box's own on every command inside, and this is the only thing that says it
/// was given: a `--cd` the box did not honour, or a directory that is a link
/// into the store, reads here as the directory it ended up in rather than days
/// later as an abort nobody can place.
///
/// **That abort has a second cause, and it is the one a box has been seen
/// with.** The refusal is a `test -f` that failed, and a `test` that is not
/// coreutils' fails it whatever was built — see [`COREUTILS_FIRST`]. The two
/// are told apart by the path the abort names: a `-source` directory is this
/// one, and a whole `nixos-system-…` is that one. A box that reads `/tmp` here
/// and aborts all the same is that one.
///
/// `-P` because it is the physical directory `nix` reads rather than the one
/// the box was asked for, and at `info` because the log is what reads this —
/// the rebuild's own lines are `debug`, and the default filter keeps neither
/// those nor what a box standing in the wrong place would have said.
///
/// **A box that will not answer is not a rebuild to stop.** Nothing is known
/// about the directory then, and that is what is said: the rebuild either
/// works or says why on its own account, and a `pwd` is no part of either.
fn stood(annex: &dyn Backend) {
    let said = annex
        .run(Inside::Root, &["pwd", "-P"])
        .ok()
        .filter(|ran| ran.status.success())
        .map(|ran| String::from_utf8_lossy(&ran.stdout).trim().to_owned())
        .filter(|said| !said.is_empty());

    tracing::info!(
        directory = said.as_deref().unwrap_or("unknown"),
        "the directory the Annex's rebuild runs in, inside the box",
    );
}

/// The last [`TAIL`] lines of `said` that are not empty, joined — the window a
/// failed rebuild keeps as it streams, kept the same way for what is read all
/// at once.
///
/// **Whole rather than reduced to one line here.** Which of them says why is
/// [`reason`]'s, and taking the last line instead would both name the wrong
/// one — a line of the detail `nix` indents under its `error:`, rather than
/// the `error:` itself — and throw the rest away before the log could keep it.
fn tail(said: &str) -> String {
    let lines: Vec<&str> = said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    lines[lines.len().saturating_sub(TAIL)..].join("\n")
}

/// The box rebuilt onto what is in `/etc/nixos`, each line it prints handed to
/// `line`, and the last [`TAIL`] of them the error where it failed.
///
/// The directory it runs in goes to the log first — see [`stood`], which is
/// the whole of what says the one thing a rebuild turns on.
pub fn rebuilt(annex: &dyn Backend, line: &mut dyn FnMut(&str)) -> anyhow::Result<()> {
    stood(annex);

    let flake = format!("{}#{}", flake::NIXOS, flake::CONFIGURATION);
    let mut tail = std::collections::VecDeque::with_capacity(TAIL);

    let status = annex.follow(
        Inside::Root,
        &[
            FLAKES,
            "sh",
            "-c",
            COREUTILS_FIRST,
            "nixos-rebuild",
            "switch",
            "--flake",
            &flake,
        ],
        &mut |said| {
            let said = said.trim();

            if said.is_empty() {
                return;
            }

            line(said);

            if tail.len() == TAIL {
                tail.pop_front();
            }
            tail.push_back(said.to_owned());
        },
    )?;

    if !status.success() {
        match tail.is_empty() {
            true => bail!("nixos-rebuild failed and said nothing."),
            false => bail!("{}", Vec::from(tail).join("\n")),
        }
    }

    Ok(())
}

/// What a failed rebuild `said`, reduced to the one line of it that says why:
/// the words the Annex's row carries.
///
/// **`nix` leads its diagnostic with `error:`** and puts the detail under it —
/// the derivation that failed, the last lines of its log, each line indented
/// beneath. So the reason is the last line that opens one, rather than the
/// last line there is, which is detail.
///
/// **What `nixos-rebuild` refuses on its own account carries the prefix on its
/// first line and on no other**, and ends in boilerplate. Its own abort over a
/// configuration path it will not activate runs nine lines and closes with
/// *Please open an issue if this is the case.*, which says nothing and is what
/// the row carried before this — so the last `error:` is the first line, which
/// is the reason, a message leading with its headline being the way round both
/// of these are written. The prefix is `NixOSRebuildError`'s own `__str__`
/// rather than anything the refusal raises; `ABORTED` in the suite is the whole
/// of what it prints.
///
/// **Where there is no `error:` at all the first line of what was kept is
/// taken, and that is a guess.** Nothing has been seen to fail that way, both
/// of the above leading with one — but a rebuild killed before either spoke
/// would, and then [`TAIL`] lines of a chatty build hold the progress and
/// nothing else, so the first of them is as likely to be a store path being
/// copied as it is to be a reason. The whole of what was kept goes to the log
/// either way, which is where a reason the row got wrong is read.
///
/// **`nix`'s own prefix and semicolon come off it.** The line reaches a card
/// through the sentence `booting` draws the row from, which only puts a full
/// stop after it, and screen copy carries no *Error:* prefix — `docs/copy.md`,
/// *Refusal and error*. A row reading *The annex couldn't be updated: error:
/// your NixOS configuration path…* says it twice, and `nix` closes a build
/// failure with a semicolon on top of that, which the full stop would double.
/// Taken off here rather than there, because the row's words are what this
/// says and the log keeps the line as it was printed either way.
///
/// A line that is nothing but the prefix comes off to nothing, and the row is
/// then the first sentence alone — which is what `nix` writing one means, the
/// message being the detail indented under it and in the log.
pub fn reason(said: &str) -> &str {
    let lines = || said.lines().map(str::trim).filter(|line| !line.is_empty());

    let line = lines()
        .rfind(|line| line.starts_with("error:"))
        .or_else(|| lines().next())
        .unwrap_or_default();

    line.strip_prefix("error:")
        .unwrap_or(line)
        .trim_start()
        .trim_end_matches(';')
        .trim_end()
}

/// The box pinned to `system`, running `binary`: written, relocked and
/// rebuilt, each line of the rebuild handed to `line`.
///
/// What failed is the error, and the flake, configuration and lock the box had
/// are put back first, so that what it says is what it runs. A development
/// build's binary is taken away rather than put back, which is what makes the
/// next start find the box stale.
pub fn repinned(
    annex: &dyn Backend,
    system: &System,
    binary: &Binary,
    line: &mut dyn FnMut(&str),
) -> anyhow::Result<()> {
    rebuilt_moving(annex, system, binary, flake::verksteads(binary), line)
}

/// The box **updated**: pinned to `system` as [`repinned`] pins it, with
/// every input of the lock moved but `nixos-wsl` rather than the Verkstead
/// inputs alone — see [`flake::updated`]. What failed is put back the same
/// way.
pub fn updated(
    annex: &dyn Backend,
    system: &System,
    binary: &Binary,
    line: &mut dyn FnMut(&str),
) -> anyhow::Result<()> {
    rebuilt_moving(annex, system, binary, flake::updated(binary), line)
}

/// The two above, which differ in the inputs they move and nothing else.
fn rebuilt_moving(
    annex: &dyn Backend,
    system: &System,
    binary: &Binary,
    inputs: &[&str],
    line: &mut dyn FnMut(&str),
) -> anyhow::Result<()> {
    let before: Vec<(&str, Vec<u8>)> = [
        flake::IN_THE_BOX,
        flake::CONFIGURATION_IN_THE_BOX,
        flake::LOCK_IN_THE_BOX,
    ]
    .into_iter()
    .filter_map(|path| Some((path, annex.read(path).ok()?)))
    .collect();

    let done = put(annex, system, binary)
        .and_then(|()| relocked(annex, inputs))
        .and_then(|()| rebuilt(annex, line));

    let Err(why) = done else {
        return Ok(());
    };

    for (path, bytes) in &before {
        if let Err(error) = annex.write(path, bytes, 0o644) {
            tracing::warn!(path, error = %format!("{error:#}"), "a file the re-pin wrote could not be put back");
        }
    }

    if let Binary::Copied(_) = binary {
        let _ = annex.run(Inside::Root, &["rm", "-f", "--", flake::COPIED_IN_THE_BOX]);
    }

    Err(why)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::annex::wsl::tests::{Stub, inside, stubbed};

    /// What the box is pinned to here: a flake of another release, which is
    /// what a Keeper updated since finds.
    const OLD_FLAKE: &str = "verkstead.url = \"github:tobico/verkstead/v0.9.1\";\n";
    const OLD_CONFIGURATION: &str = "{ networking.hostName = \"winvm\"; }\n";
    const OLD_LOCK: &str = "{ \"nodes\": { \"nixpkgs\": { \"locked\": { \"rev\": \"abc\" } } } }\n";

    fn system(binary: &Binary) -> System {
        flake::system("winvm", binary)
    }

    fn write(mode: &str, path: &str) -> Vec<String> {
        inside("root", &["install", "-D", "-m", mode, "/dev/stdin", path])
    }

    fn cat(path: &str) -> Vec<String> {
        inside("root", &["cat", "--", path])
    }

    fn relock(inputs: &[&str]) -> Vec<String> {
        let mut argv = vec![FLAKES, "nix", "flake", "update", "--flake", "/etc/nixos"];
        argv.extend_from_slice(inputs);
        inside("root", &argv)
    }

    /// The box asked where it stands, which every rebuild is preceded by —
    /// see [`super::stood`].
    fn stood() -> Vec<String> {
        inside("root", &["pwd", "-P"])
    }

    fn rebuild() -> Vec<String> {
        inside(
            "root",
            &[
                FLAKES,
                "sh",
                "-c",
                COREUTILS_FIRST,
                "nixos-rebuild",
                "switch",
                "--flake",
                "/etc/nixos#verkstead",
            ],
        )
    }

    /// A box whose flake is the one this Keeper writes is not stale, and one
    /// pinned to another release, or with no flake at all, is.
    #[test]
    fn a_box_is_stale_where_its_flake_is_not_this_keepers() {
        let system = system(&Binary::Released);

        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, &system.flake, 0)
            .answers(2, OLD_FLAKE, 0)
            .answers(3, "", 1);

        assert!(
            !stale(&backend, &system, &Binary::Released),
            "this release's"
        );
        assert!(
            stale(&backend, &system, &Binary::Released),
            "another release's"
        );
        assert!(stale(&backend, &system, &Binary::Released), "no flake");

        assert_eq!(wsl.calls(), vec![cat("/etc/nixos/flake.nix"); 3]);
    }

    /// A development build's box is stale where the binary in it is not the
    /// one named, and not where it is — the flake of the two being the same.
    #[test]
    fn a_development_builds_box_is_stale_where_its_binary_differs() {
        let named = Stub::new();
        let path = named.dir.path().join("verkstead");
        std::fs::write(&path, b"a Linux build").unwrap();
        let binary = Binary::Copied(path.clone());
        let system = system(&binary);

        let digest = crate::annex::image::digest_of(&path).unwrap();

        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, &system.flake, 0)
            .answers(2, format!("{digest}  /etc/nixos/verkstead\n"), 0)
            .answers(3, &system.flake, 0)
            .answers(4, format!("{}  /etc/nixos/verkstead\n", "0".repeat(64)), 0);

        assert!(!stale(&backend, &system, &binary), "the same bytes");
        assert!(stale(&backend, &system, &binary), "other bytes");

        let summed = inside("root", &["sha256sum", "--", "/etc/nixos/verkstead"]);
        assert_eq!(
            wsl.calls(),
            vec![
                cat("/etc/nixos/flake.nix"),
                summed.clone(),
                cat("/etc/nixos/flake.nix"),
                summed,
            ]
        );
    }

    /// A re-pin writes both `.nix` files again, moves the Verkstead inputs in
    /// the lock and no other, and rebuilds — the lines of the rebuild handed
    /// on as it prints them.
    #[test]
    fn a_repin_writes_relocks_only_verksteads_inputs_and_rebuilds() {
        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0)
            .answers(8, "building the system configuration...\nactivating\n", 0);

        let mut lines = Vec::new();
        repinned(
            &backend,
            &system(&Binary::Released),
            &Binary::Released,
            &mut |line| lines.push(line.to_owned()),
        )
        .unwrap();

        assert_eq!(
            wsl.calls(),
            vec![
                cat("/etc/nixos/flake.nix"),
                cat("/etc/nixos/configuration.nix"),
                cat("/etc/nixos/flake.lock"),
                write("644", "/etc/nixos/flake.nix"),
                write("644", "/etc/nixos/configuration.nix"),
                relock(&["verkstead", "verkstead-binary"]),
                stood(),
                rebuild(),
            ]
        );
        assert_eq!(
            lines,
            ["building the system configuration...", "activating"]
        );
    }

    /// An Update writes the same files and rebuilds the same way, moving both
    /// nixpkgs with the Verkstead inputs, and `nixos-wsl` not at all.
    #[test]
    fn an_update_relocks_every_input_but_nixos_wsl() {
        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0);

        updated(
            &backend,
            &system(&Binary::Released),
            &Binary::Released,
            &mut |_| {},
        )
        .unwrap();

        assert_eq!(
            wsl.calls()[3..],
            [
                write("644", "/etc/nixos/flake.nix"),
                write("644", "/etc/nixos/configuration.nix"),
                relock(&[
                    "nixpkgs",
                    "nixpkgs-unstable",
                    "verkstead",
                    "verkstead-binary"
                ]),
                stood(),
                rebuild(),
            ]
        );
    }

    /// A development build's re-pin copies its binary in beside the flake and
    /// moves the module's input alone, there being no binary input to move.
    #[test]
    fn a_development_builds_repin_copies_its_binary_in() {
        let named = Stub::new();
        let path = named.dir.path().join("verkstead");
        std::fs::write(&path, b"a Linux build").unwrap();
        let binary = Binary::Copied(path);

        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0);

        repinned(&backend, &system(&binary), &binary, &mut |_| {}).unwrap();

        assert_eq!(
            wsl.calls()[3..],
            [
                write("644", "/etc/nixos/flake.nix"),
                write("644", "/etc/nixos/configuration.nix"),
                write("755", "/etc/nixos/verkstead"),
                relock(&["verkstead"]),
                stood(),
                rebuild(),
            ]
        );
    }

    /// A rebuild that fails is the error in its last lines, and the three
    /// files the box had are put back, so its flake goes on saying the release
    /// it runs.
    #[test]
    fn a_failed_rebuild_puts_the_old_files_back() {
        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0)
            .answers(
                8,
                "building the system configuration...\n\
                 error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1\n",
                1,
            );

        let failed = repinned(
            &backend,
            &system(&Binary::Released),
            &Binary::Released,
            &mut |_| {},
        )
        .unwrap_err();

        assert_eq!(
            format!("{failed:#}"),
            "building the system configuration...\n\
             error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1"
        );
        assert_eq!(
            wsl.calls()[8..],
            [
                write("644", "/etc/nixos/flake.nix"),
                write("644", "/etc/nixos/configuration.nix"),
                write("644", "/etc/nixos/flake.lock"),
            ]
        );
    }

    /// The lines `nixos-rebuild` aborts with over a configuration path it will
    /// not activate, as it really prints them: the reason first, carrying
    /// `error:`, and eight lines of detail and boilerplate under it carrying
    /// none. The blank lines it carries are dropped on the way into the tail.
    ///
    /// **The prefix is the exception's own.** `nixos-rebuild` ends at
    /// `sys.exit(str(ex))`, which puts no prefix on anything — but the `str`
    /// is `NixOSRebuildError.__str__`, which is `f"error: {self.message}"`,
    /// and the message raised at the refusal carries none. So the first line
    /// has it and no other line does, which is how the Keeper's log quoted
    /// this abort when it was found.
    const ABORTED: &str = "\
        error: your NixOS configuration path seems to be missing essential files.\n\
        To avoid corrupting your current NixOS installation, the activation will abort.\n\
        This could be caused by Nix bug: https://github.com/NixOS/nix/issues/13367.\n\
        This is the evaluated NixOS configuration path: /nix/store/j0vn0lgqk7gvz0jpd3ninl9h0kmgkbw7-nixos-system-winvm-26.05.20261121.94c3211.\n\
        Change the directory to somewhere else (e.g., `cd $HOME`) before trying again.\n\
        If you think this is a mistake, you can set the environment variable\n\
        NIXOS_REBUILD_I_UNDERSTAND_THE_CONSEQUENCES_PLEASE_BREAK_MY_SYSTEM to 1\n\
        and re-run the command to continue.\n\
        Please open an issue if this is the case.";

    /// The reason a failed rebuild gives is `nix`'s own `error:`, and the
    /// detail indented under it is not — a row carrying the last line would
    /// carry a line of a build log. The prefix itself comes off, and so does
    /// the semicolon `nix` leads its log lines in with, the row putting a full
    /// stop where that was.
    #[test]
    fn the_reason_is_nixs_error_rather_than_the_detail_under_it() {
        let said = "\
            building '/nix/store/abc-verkstead.drv'...\n\
            error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1;\n\
                   last 10 log lines:\n\
                   > thread 'main' panicked at src/main.rs:1:1\n\
                   > note: run with `RUST_BACKTRACE=1`";

        assert_eq!(
            reason(said),
            "builder for '/nix/store/abc-verkstead.drv' failed with exit code 1"
        );
    }

    /// A line that is the prefix and nothing else leaves nothing to say, and
    /// the row is then *The annex couldn't be updated.* alone — `nix` writing
    /// one means the message is the detail indented under it, which is in the
    /// log rather than on a card.
    #[test]
    fn a_reason_that_is_the_prefix_alone_is_nothing_to_say() {
        let said = "\
            error:\n\
                   … while calling the 'head' function\n\
                   at /etc/nixos/flake.nix:1:1";

        assert_eq!(reason(said), "");
    }

    /// And the abort `nixos-rebuild` refuses on its own account is its first
    /// line, which is the one line of the nine that carries `error:` — rather
    /// than the boilerplate it closes with, which says nothing and is the line
    /// the row carried before [`reason`] was written.
    #[test]
    fn the_reason_of_an_abort_is_its_first_line_rather_than_its_boilerplate() {
        assert_eq!(
            reason(ABORTED),
            "your NixOS configuration path seems to be missing essential files."
        );

        let prefixed: Vec<&str> = ABORTED
            .lines()
            .filter(|line| line.trim().starts_with("error:"))
            .collect();
        assert_eq!(prefixed.len(), 1, "one line carries it: {prefixed:?}");

        let last = ABORTED.lines().next_back().unwrap();
        assert_eq!(last, "Please open an issue if this is the case.");
        assert_ne!(reason(ABORTED), last);

        assert_eq!(reason(""), "", "nothing said is nothing to say about it");
    }

    /// **The abort is found under `nix`'s progress too**, the prefix being
    /// what tells the two apart: the window holding a store path being copied
    /// above the refusal still reads as the refusal.
    #[test]
    fn an_abort_under_nixs_progress_is_still_the_abort() {
        let copying = "copying path '/nix/store/i9x1h0y-nixos-system-winvm-25.11' from 'https://cache.nixos.org'";
        let said = format!("{copying}\n{ABORTED}");

        assert_eq!(
            reason(&said),
            "your NixOS configuration path seems to be missing essential files."
        );
    }

    /// **The guess the fallback is.** Nothing has been seen to fail with no
    /// `error:` in it at all — `nix` leads with one and so does
    /// `nixos-rebuild`'s own refusal — but a rebuild killed before either
    /// spoke would, and then the first line of the window is as likely to be a
    /// store path being copied as it is to be a reason, and the row says so.
    /// The log keeps the whole of what was said, which is where that is
    /// answered. Written down rather than discovered later.
    #[test]
    fn a_failure_with_no_error_prefix_anywhere_is_read_as_its_first_line() {
        let copying = "copying path '/nix/store/i9x1h0y-nixos-system-winvm-25.11' from 'https://cache.nixos.org'";
        let said = format!("{copying}\nKilled");

        assert_eq!(reason(&said), copying);
    }

    /// **A box that will not say where it stands is rebuilt anyway** — see
    /// [`super::stood`]. Nothing is then known about the directory, which is
    /// what the log says; the rebuild is what a re-pin turns on rather than
    /// the `pwd` in front of it.
    #[test]
    fn a_box_that_will_not_say_where_it_stands_is_rebuilt_anyway() {
        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0)
            .complains(7, "pwd: couldn't find directory entry", 1)
            .answers(8, "activating\n", 0);

        repinned(
            &backend,
            &system(&Binary::Released),
            &Binary::Released,
            &mut |_| {},
        )
        .unwrap();

        assert_eq!(wsl.calls()[6..], [stood(), rebuild()]);
    }

    /// The window is [`TAIL`] lines wide, so a chatty `nix` keeps the end of
    /// what it said and not the start of it.
    #[test]
    fn the_window_keeps_the_last_tail_lines_and_no_more() {
        let said: String = (1..=TAIL + 5).map(|n| format!("line {n}\n")).collect();
        let kept = tail(&said);

        assert_eq!(kept.lines().count(), TAIL);
        assert_eq!(kept.lines().next().unwrap(), "line 6");
        assert_eq!(
            kept.lines().next_back().unwrap(),
            format!("line {}", TAIL + 5)
        );
    }

    /// A relock that fails having said nothing says so, and nothing is
    /// rebuilt.
    #[test]
    fn a_failed_relock_rebuilds_nothing() {
        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0)
            .answers(6, "", 1);

        let failed = repinned(
            &backend,
            &system(&Binary::Released),
            &Binary::Released,
            &mut |_| {},
        )
        .unwrap_err();

        assert_eq!(
            format!("{failed:#}"),
            "nix flake update failed and said nothing."
        );
        assert!(!wsl.calls().contains(&rebuild()));
    }

    /// **A relock that fails carries the whole window**, so that [`reason`]
    /// can find the line that says why and the log keeps the rest. Its last
    /// line is a line of the detail `nix` indents under its `error:`, which is
    /// what a re-pin dying here used to put on the Annex's row.
    #[test]
    fn a_failed_relock_carries_what_nix_said_rather_than_its_last_line() {
        let said = "\
            warning: updating lock file '/etc/nixos/flake.lock'\n\
            error: unable to download 'https://api.github.com/repos/tobico/verkstead/tarball/v0.3.4'\n\
            \n\
            response body\n\
            {\"message\":\"Not Found\"}";

        let (backend, wsl, _powershell) = stubbed();
        wsl.answers(1, OLD_FLAKE, 0)
            .answers(2, OLD_CONFIGURATION, 0)
            .answers(3, OLD_LOCK, 0)
            .complains(6, said, 1);

        let failed = repinned(
            &backend,
            &system(&Binary::Released),
            &Binary::Released,
            &mut |_| {},
        )
        .unwrap_err();
        let failed = format!("{failed:#}");

        assert_eq!(
            failed,
            "warning: updating lock file '/etc/nixos/flake.lock'\n\
             error: unable to download 'https://api.github.com/repos/tobico/verkstead/tarball/v0.3.4'\n\
             response body\n\
             {\"message\":\"Not Found\"}",
            "the blank line dropped and every other line kept",
        );
        assert_eq!(
            reason(&failed),
            "unable to download 'https://api.github.com/repos/tobico/verkstead/tarball/v0.3.4'",
        );
        assert!(!wsl.calls().contains(&rebuild()));
    }
}

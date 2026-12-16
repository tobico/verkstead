//! What the settings' details pane has open, and the path it stands at.
//!
//! The same arithmetic the workbench's `openings.ts` does for a Conversation,
//! asked under `/settings` instead: the pane shows one thing, and which thing
//! it is, is in the URL. One account of what is open rather than two — a
//! selection held beside the URL is lost the moment the page is navigated away
//! from and back, and a link to a pane is a link to nothing.
//!
//! Two shapes under the settings, because there are two kinds of thing the
//! pane draws:
//!
//! - `desktop`, `git`, `devices`, `instructions`, `mcp-servers`,
//!   `scheduling`, `cleanup`, `remote`, `components`, `repos` and `plugins` —
//!   what the desktop app does about its own window, everything git is told,
//!   the devices this workbench is one of and what each of them is configured
//!   as, the text every session is given, the
//!   MCP servers a Conversation may attach, how much Verkstead runs at once,
//!   what becomes of an archived Conversation, whether this machine can be
//!   reached from a phone, what it has installed beyond what the wizard checks,
//!   the Repos that are registered, and the Plugins installed, each named by a
//!   word. There is one of each of them, and a word says so.
//! - `profiles/:id` — an Agent Profile, which arrives with an id of its own,
//!   and `profiles/new` for the blank form that adds one.
//! - `plugins/:uuid` — one installed Plugin's settings pane, opened from its
//!   row on the Plugins pane and under that pane's own word, since it is a
//!   pane of that section.
//! - `devices/:device` — one device's tab of the Devices pane, under that
//!   pane's own word for the reason a Plugin's settings pane is under the
//!   Plugins': it is the same pane, asked about one of the things on it.
//!
//! `desktop` is a word here in every browser, while the section behind it is
//! drawn only inside the Electron app — see `bridge.ts` — and `components` is
//! one on every machine, while its section is drawn only on one that can have
//! an Annex. Which is not the
//! asymmetry it looks like: the words are what this page *can* open, and a path
//! naming a pane that draws nothing leaves the details bare, exactly as the
//! paragraph below says a path naming no pane at all does.
//!
//! The `profiles/` segment is what keeps the ids and the word-named panes
//! apart, as the workbench's `events/` does: a bare id segment would have read
//! the same as `git` the moment anything was named by a word, so the ids go
//! behind a segment of their own and can never collide with one.
//!
//! `new` stands where an id stands rather than beside it, because the blank
//! form and the filled one are one pane asked about a Profile that does not
//! exist yet — and no id the server issues is the word `new`, so the two cannot
//! be confused for each other.
//!
//! A Repo had a pane of its own under `repos/:id`, and the form that registered
//! another beside it at `repos/new`. Both are gone: every registered Repo is a
//! row of the one Repos pane now, and one is registered from the new
//! conversation page, so nothing under the settings is named by a Repo's id at
//! all.
//!
//! And `sandbox` was a word here, for the build caches and the binds under one
//! head. Gone the same way (ADR-0033): what a sandbox holds is a fact about one
//! machine, so every part of that pane is drawn on the tab of the machine it is
//! true of, under `devices/:device`, and there is no root section left to open.
//! So `/settings/sandbox` names no pane and answers as any unknown opening
//! does, which is what the slugs retired before it answer with.
//!
//! A path naming a pane this build does not have leaves the details bare, which
//! is what they are when nothing is open at all: the URL is a record of what was
//! picked rather than a promise that it is still there.

/// The openings named by a word rather than by an id: what the desktop app does
/// about its own window, everything git is told, which devices this one is in a
/// cluster with and what each of them is configured as,
/// the text every session is given, the MCP servers a Conversation may attach,
/// how much Verkstead runs at once, what becomes of an archived Conversation, how this
/// machine is reached from a phone, what it has installed beyond the wizard's
/// checks, which Repos are registered and which Plugins are installed — the
/// things
/// there is exactly one of on this page.
///
/// A list rather than a word written wherever one is needed, because three
/// separate things read it and all three have to agree: the [`Opening`] below is
/// made of it, [`openingAt`] turns a path into one, and the routes the app
/// declares under `/settings` decide whether that path reaches this page at all.
/// Written apart, a section can be added to the page, given a card and a pane
/// and a path, and answer that path with *No such page* — a nested route with
/// no matching child falls to the catch-all, and nothing about the section
/// itself is wrong. Which has happened here before.
///
/// So the app writes those routes from this — see `panes` in `SettingsPage.tsx`
/// — and a word added here arrives with the route that reaches it.
export const WORDS = [
  "desktop",
  "git",
  "devices",
  "instructions",
  "mcp-servers",
  "scheduling",
  "cleanup",
  "remote",
  "components",
  "repos",
  "plugins",
] as const;

/// What the details pane on the settings page is showing.
///
/// One channel, so that opening any closes the rest — a details pane shows one
/// thing. A string for the reason the workbench's is: what is open is compared
/// against what a card would open, and two of the same selection have to be the
/// same value.
export type Opening =
  | (typeof WORDS)[number]
  | "profile:new"
  | `profile:${string}`
  | `plugin:${string}`
  | `device:${string}`;

/// Whether a segment is one of the words above.
function worded(what: string | undefined): what is (typeof WORDS)[number] {
  return WORDS.some((word) => word === what);
}

/// What opens a Profile's form: its uuid, or `"new"` for the blank one.
export function opensProfile(which: string): Opening {
  return `profile:${which}`;
}

/// And which Profile an opening names — its uuid, `"new"` for the blank form,
/// or `null` where it names no Profile at all.
///
/// The one opening carrying an id of its own, now that a Repo's pane is gone:
/// what is left beside it is named by a word, and a word is compared rather
/// than read apart.
export function profileOpened(opening: Opening | null): string | null {
  const prefix = "profile:";
  if (opening === null || !opening.startsWith(prefix)) {
    return null;
  }

  return opening.slice(prefix.length);
}

/// What opens a Plugin's settings pane: its uuid.
export function opensPlugin(uuid: string): Opening {
  return `plugin:${uuid}`;
}

/// And which Plugin an opening names, or `null` where it names none.
export function pluginOpened(opening: Opening | null): string | null {
  const prefix = "plugin:";
  if (opening === null || !opening.startsWith(prefix)) {
    return null;
  }

  return opening.slice(prefix.length);
}

/// What opens one device's tab of the Devices pane: its device id.
export function opensDevice(device: string): Opening {
  return `device:${device}`;
}

/// And which device an opening names, or `null` where it names none.
///
/// The segment is not held against the membership here, for the reason the
/// Plugin's uuid is not held against what is installed: which tab a path names
/// is arithmetic over the path, and whether there is a device under that id is
/// the pane's own question — one that cannot be asked until the reading has
/// arrived.
export function deviceOpened(opening: Opening | null): string | null {
  const prefix = "device:";
  if (opening === null || !opening.startsWith(prefix)) {
    return null;
  }

  return opening.slice(prefix.length);
}

/// Where the settings stand, which every one of their details panes is nested
/// under.
export const SETTINGS = "/settings";

/// And where one of those panes stands.
export function pathTo(opening: Opening): string {
  const profile = profileOpened(opening);
  if (profile !== null) {
    return `${SETTINGS}/profiles/${profile}`;
  }

  const plugin = pluginOpened(opening);
  if (plugin !== null) {
    return `${SETTINGS}/plugins/${plugin}`;
  }

  const device = deviceOpened(opening);
  if (device !== null) {
    return `${SETTINGS}/devices/${device}`;
  }

  return `${SETTINGS}/${opening}`;
}

/// What a path says is open, or `null` where it names no details pane at all —
/// the settings' own path, or any other page.
export function openingAt(pathname: string): Opening | null {
  const segments = pathname.split("/").filter((segment) => segment !== "");
  if (segments[0] !== "settings") {
    return null;
  }

  // What stands under the settings, which is a segment and at most one thing
  // named by it. Anything longer is no path of ours, whatever it starts with.
  const [what, which, ...rest] = segments.slice(1);
  if (rest.length > 0) {
    return null;
  }

  if (worded(what) && which === undefined) {
    return what;
  }

  // Any segment at all is a Profile's uuid, or `new` for the blank form: a
  // uuid nothing is saved under names no Profile, which the pane answers.
  if (what === "profiles" && which !== undefined && which !== "") {
    return opensProfile(which);
  }

  // And under the Plugins' own word, a plugin's uuid: one nothing is
  // installed under names no Plugin, which the pane answers.
  if (what === "plugins" && which !== undefined && which !== "") {
    return opensPlugin(which);
  }

  // And under the Devices' own word, a device's id: the tab of the pane that
  // device stands on. An id this cluster holds no device under names no tab,
  // which the pane answers by showing this device's — the URL left as it was.
  if (what === "devices" && which !== undefined && which !== "") {
    return opensDevice(which);
  }

  return null;
}

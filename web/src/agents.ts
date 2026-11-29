//! The agent types a session can be run under, and the one way a session's
//! account, model and agent are read out together.
//!
//! Every place that says who runs a session used to say it its own way — the
//! pickers one way, the status button another, the record of a finished run not
//! at all. One reading serves every site that says it now, and this is where it
//! is composed: the backend's own name, the model's own name, and the Profile's
//! name after an em dash where the Profile is the half that tells two runs
//! apart.
//!
//! **The reading is composed rather than kept per Pairing.** A Profile carries
//! its agent type and a model id and nothing else; every word a human reads is
//! made out of those two here, so a Profile saved a year ago reads the way one
//! saved today does, and a model the build has only just learned the name of
//! needs nothing written down beside it.
//!
//! And what goes in is three plain fields rather than a Pairing, because half
//! the sites that draw it have no Pairing to hand: what a finished run wrote down
//! is a profile name, a model id and an agent type, and it is read exactly as a
//! Pairing is.
//!
//! Two shared vocabularies feed it: the names above, and the models in
//! [`./models.ts`](./models.ts), each of which now says whose model it is.

import type {
  AgentOutputEvent,
  ProfileAccount,
  ProfileEntry,
} from "./api/types";
import { known, prettify } from "./models";

/// Which agent a Profile runs, which is the discriminator its account is shaped
/// by.
///
/// Read off the account rather than spelled out again, and read off it here
/// rather than in whichever module happened to need it first: what a Profile
/// runs and what a finished session ran are one fact about one set of backends,
/// and the wire's own `AgentType` — which a Timeline Event carries, having no
/// account to be shaped by — is written in the same four words on purpose.
///
/// So a fifth backend arrives in this type by being added to the record, and
/// [`AGENT_NAME`] below is what will not compile until it has been given a name
/// to read as.
export type AgentType = ProfileAccount["agent_type"];

/// What each agent type is called wherever a human reads it.
///
/// The backend's own name rather than the discriminator, which is the word the
/// record is written in and not one anybody would recognise their account by.
export const AGENT_NAME: Record<AgentType, string> = {
  Claude: "Claude Code",
  Codex: "Codex",
  Grok: "Grok Build",
  OpenCode: "OpenCode",
  Agy: "Antigravity CLI",
};

/// Whether a session of each agent type needs a **login file** to run at all —
/// the server's `AgentType::needs_a_login`, said again here for the one thing
/// the viewer does with it: choosing which sentence a Profile with no device to
/// fetch from reads as. See `src/broken.ts`.
///
/// OpenCode alone runs without one, its free models answering with no
/// credentials, so any device bound on an OpenCode Profile is a source and
/// what can be missing is a device answering rather than a login.
export const NEEDS_A_LOGIN: Record<AgentType, boolean> = {
  Claude: true,
  Codex: true,
  Grok: true,
  OpenCode: false,
  Agy: true,
};

/// What one session was, or would be, run under: the recorded facts the reading
/// is made of.
///
/// Plain fields rather than a Pairing, because half the sites that draw this
/// have no Pairing to hand — a finished run holds the profile's *name* and the
/// model *id* it was launched with, the Profile itself being a thing that can
/// since have been renamed or removed. What is written down is what is read.
export type Said = {
  /// Which backend ran it. `null` for a record from before the agent was
  /// written down, which reads as the model and the profile alone rather than
  /// as a guess.
  agent: AgentType | null;
  /// The model id it ran on. `null` — or empty — is a Profile picked before a
  /// model was paired beside it, which is half a choice and reads as one.
  model: string | null;
  /// And the name of the Profile whose account it ran as.
  ///
  /// `null` is a Profile nobody named, which reads as [`DEFAULT_PROFILE`]
  /// wherever a name has to be said at all. The empty string is a *record* with
  /// no name in it — a run from before Verkstead wrote one down, and a run under
  /// an unnamed Profile alike — and reads as nothing: there is no account to
  /// point at, so there is nothing to call it.
  profile: string | null;
  /// And which release of the backend ran it: `2.3.0` for a session launched
  /// on opencode 2.3.0.
  ///
  /// `null` wherever there is nothing true to say, which is most of the time:
  /// a backend whose release Verkstead does not read, and a *pairing* rather
  /// than a record — nothing has run yet, so no release has. The reading drops
  /// it where it is absent rather than leaving a gap where a version would be.
  release?: string | null;
};

/// What an unnamed Profile is called where a name has to be shown.
///
/// A Profile may go unnamed, and most readings say nothing at all where the
/// backend's mark and the model already say the whole of what it is — see
/// [`tells`]. This is the word for the readings that cannot: a picker with two
/// accounts of one backend in it, where the name is the difference between the
/// rows. The settings card is not one of them — it draws the backend's mark and
/// the backend's name, and a Profile nobody named is that and nothing after it.
/// The server says the same word in the prose it writes about an account — see
/// `crates/server/src/profiles.rs`.
export const DEFAULT_PROFILE = "Default";

/// How one of them reads: the backend, the model, and the Profile's own name
/// where that is what tells two of them apart.
///
/// "Claude Code Fable 5 — Work", "Grok 4.6", "OpenCode 2.3.0 Minimax M2.1".
/// The model's name comes first in nobody's reading: what a human is choosing
/// between is accounts on backends, and the backend is the word that sorts
/// them.
///
/// **The release goes on the backend's word**, where a record names one: it is
/// the backend's version and nothing else's, and a number on its own at the
/// end of the line would be a number nobody could attribute. A pairing names
/// none, nothing has run yet.
///
/// `saved` is the Profiles as they stand, which decides one thing only — whether
/// the Profile's name is worth saying. A backend with one account needs no name
/// after its model, and a list that has not been read yet says the name, because
/// saying it is never wrong and dropping it can misattribute a run.
export function reading(said: Said, saved: ProfileEntry[] | undefined): string {
  const harness = said.agent === null ? null : AGENT_NAME[said.agent];
  const model = said.model ? prettify(said.model) : null;

  // Joined rather than appended, so that a record holding nothing but a profile
  // name reads as the name rather than as an em dash with a name after it.
  return [
    words(harness, said.model, model, said.release ?? null),
    named(said, saved),
  ]
    .filter((part) => part !== "")
    .join(" · ");
}

/// The reading's first half: the backend with its release, and the model, with
/// the backend dropped where the model's name has already said it.
///
/// Dropped on the model's *name* rather than on its id, which is why an id the
/// build does not know keeps the backend beside it: `claude-opus-9` under Claude
/// Code would collapse to itself, and a reading that quietly stopped naming the
/// backend on every model that shipped after the build would be the list going
/// stale in the one place it is not allowed to.
///
/// **And never dropped where there is a release to say**, which is the one
/// thing that holds the backend's word in place: the release hangs off it, and
/// dropping the word would take a recorded fact off the line with it.
function words(
  harness: string | null,
  id: string | null,
  model: string | null,
  release: string | null,
): string {
  if (harness === null) {
    // Nothing recorded at all is not this function's to invent a word for: what
    // is left is the model, and where there is no model either the caller's own
    // fallback stands in place of the whole reading.
    return model ?? "";
  }

  const backend = release === null ? harness : `${harness} ${release}`;

  if (model === null) {
    return backend;
  }

  return release === null && id !== null && known(id) && brands(harness, model)
    ? model
    : `${backend} ${model}`;
}

/// Whether a model's name already names its backend's brand: the first word of
/// the backend's name, as a whole word and in whatever case the model spells it.
///
/// The first word rather than the whole name, because the brand is what a model
/// is named after and the rest is the product — "Grok 4.6" is a Grok Build
/// model and says so, while "GPT-5.1 Codex" is an OpenCode one and does not.
/// A whole word rather than a substring, so that a "Codex" anywhere in a name
/// counts and a "codexed" would not.
function brands(harness: string, model: string): boolean {
  return new RegExp(`\\b${harness.split(" ")[0]!}\\b`, "i").test(model);
}

/// The Profile's half of the reading: its name where the name is what tells
/// this apart from another under the same backend, and nothing where it is not.
///
/// [`DEFAULT_PROFILE`] for a Profile nobody named — the name has to be said, and
/// that is what it is called. The empty string stays empty: a record with no
/// name in it is not an account to point at, so what it draws is the backend and
/// the model alone.
function named(said: Said, saved: ProfileEntry[] | undefined): string {
  if (!tells(said, saved)) {
    return "";
  }

  return said.profile === null ? DEFAULT_PROFILE : said.profile;
}

/// Whether the Profile's own name is what tells this reading apart from another
/// under the same backend.
///
/// It is not, and only, where the backend has exactly one saved Profile and this
/// is it. Everything else says the name:
///
/// - a backend with two accounts, where the name is the whole of the difference;
/// - a Pairing with no model, where the name is all there is to say;
/// - a run whose backend was never recorded, there being nothing to count;
/// - and a recorded name that no longer matches any saved Profile, where
///   dropping it would read as the account that happens to be left.
function tells(said: Said, saved: ProfileEntry[] | undefined): boolean {
  if (said.agent === null || !said.model) {
    return true;
  }

  const backend = (saved ?? []).filter(
    (profile) => profile.account.agent_type === said.agent,
  );

  return backend.length !== 1 || backend[0]!.name !== said.profile;
}

/// The same reading with the backend's name left off: "Fable 5 — Work".
///
/// For the one site that has already said which backend by other means — the
/// closed trigger in the composer's setup row, which draws the harness's mark
/// beside the words and has a quarter of the box to say the rest of it in. The
/// rows behind that trigger keep the whole reading: a list is read down rather
/// than glanced at, and the backend is the word that sorts it.
///
/// Everything else is [`reading`]'s own, the account's name above all — what
/// tells two runs apart is the same question whether the backend is said or not.
export function briefly(said: Said, saved: ProfileEntry[] | undefined): string {
  const model = said.model ? prettify(said.model) : null;

  return [
    // The backend where there is no model to say instead: a Profile picked
    // before a model was paired beside it has nothing else to be read by, and a
    // reading of the account's name alone would say less than the control it
    // replaced.
    model ?? (said.agent === null ? "" : AGENT_NAME[said.agent]),
    named(said, saved),
  ]
    .filter((part) => part !== "")
    .join(" · ");
}

/// What one finished or running session was launched under, off the record it
/// wrote as it started.
///
/// The recorded fields under other names, and one coercion: a record with no
/// name in it becomes the empty one, which the reading drops rather than drawing
/// an em dash with nothing after it. Two things arrive that way — a session from
/// before Verkstead wrote a Profile's name down, and one launched under a
/// Profile nobody named — and both are a run with no account to point at, so
/// both read as the backend and the model alone. A run recorded with none of the
/// three reads as nothing at all, which is each site's own fallback to say
/// instead.
export function ran(output: AgentOutputEvent): Said {
  return {
    agent: output.agent_type,
    model: output.model,
    profile: output.profile ?? "",
    release: output.release,
  };
}

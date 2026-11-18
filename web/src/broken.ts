//! Why a Profile cannot be run under as things stand, in words — and the one
//! place they are written.
//!
//! Three sites say it and none of them may say it differently: the card in the
//! Profiles section, the row in a pairing picker, and the refusal a press that
//! would have started a session comes back with. What the server sends is the
//! finding and the facts around it — see `Broken` and `ProfileTrouble` — and
//! what is here is the sentence.
//!
//! **Two of the findings are about a Profile not bound here**, whose account
//! is on other machines: no device it is bound on with a login to copy
//! answering — or, for a harness that needs no login, no device it is bound on
//! answering at all — and the harness it runs not being on *this* box. Each is
//! something to go and put right somewhere, and each device answers them for
//! itself.
//!
//! **And one is about an account bound here: it has signed out.** A press
//! found it with no login, and the card's Log in button is the fix.
//!
//! **And the harness one is the onboarding probe's own sentence**, because it
//! is the onboarding probe's own finding: the dependencies step says whether a
//! harness is on this machine, and a second vocabulary for one fact would be
//! two answers to it. See [`harnessAbsent`], which the wizard's accounts step
//! draws from as well.
//!
//! **And one is about a harness that is there and is too old**: an opencode
//! 1.x, where every OpenCode session is launched on the 2.x line. It reads as
//! the harness one's neighbour because it is the same thing to go and put
//! right in the same place — see [`tooOld`].

import type { AgentType } from "./agents";
import type { Broken, ProfileEntry, ProfileTrouble } from "./api/types";
import { harness, harnessName } from "./harnesses";

/// What the onboarding probe says of a harness that is not on this machine.
///
/// The wizard's accounts step puts its own *install it in the step above* after
/// this, having a step above to point at; a profile row and a refused start say
/// it and stop. The sentence itself is one sentence either way.
export function harnessAbsent(agent: AgentType): string {
  return harnessAbsentOn(agent, "this machine");
}

/// And the same finding about a machine that is not this one, named.
///
/// The transfer preflight's: what it reads is another device's own answer about
/// its own `PATH`, and a second wording for *that harness is not there* would be
/// two sentences for one fact — the only difference between them being which
/// machine is being talked about, which is the argument.
export function harnessAbsentOn(agent: AgentType, where: string): string {
  return `${harnessName(agent)} isn't on ${where}.`;
}

/// And what the same probe says of a harness that is on this machine and is a
/// release Verkstead no longer runs, which today is an opencode 1.x.
///
/// **It names no version**, because none travels: what the server sends is the
/// finding and the harness, the way it does for every other reading on a
/// profile row — and what the human does about it is the same whichever 1.x
/// they have. Setup is where an install is updated, so setup is the second
/// sentence.
export function tooOld(agent: AgentType): string {
  return `The ${harnessName(agent)} on this machine is an older release than Verkstead runs. Update it in setup.`;
}

/// And what a machine that has stopped answering is called, which is the word
/// the sidebar and the Devices section both wear for the same finding: one dial
/// worked down that machine's addresses and reached none of them.
export const UNREACHABLE = "unreachable";

/// What a row with no login file at home says where it is *not* broken — which
/// is on the device the account is on.
///
/// A login kept in the macOS Keychain, and an account nobody has logged in to
/// yet, are both perfectly runnable here: what they cannot do is be lent to
/// another machine, there being no file to mirror. So the row says that and
/// nothing stronger, and the same account read on a device it is not bound on
/// is broken there — see `Broken.NoBoundDevice`.
export const NOT_USABLE_AWAY =
  "This account has no login file, so it can't be used from another device. Log in here to give it one.";

/// What is wrong with one profile, said in full.
///
/// `null` is a row with nothing in the way of running a session under it, which
/// is the ordinary case.
export function brokenReading(profile: ProfileEntry): string | null {
  return profile.broken === null
    ? null
    : troubleReading({
        broken: profile.broken,
        agent_type: profile.account.agent_type,
      });
}

/// The same sentence out of what a refused press carries, which is the same
/// facts a row holds: the finding and the harness. No finding names a device.
export function troubleReading(said: ProfileTrouble): string {
  switch (said.broken) {
    case "DirMissing":
      return "Its claude directory is gone.";
    case "ConfigMissing":
      return "Its config file is gone.";
    case "HomeMissing":
      return "The home it kept its account under is gone.";
    case "NoBoundDevice":
      return (harness(said.agent_type)?.needs_a_login ?? true)
        ? "No device it's bound on with a login is reachable, so no session here can run under it."
        : "No device it's bound on is reachable, so no session here can run under it.";
    case "HarnessUnknown":
      return "Its harness isn't installed on this Verkstead.";
    case "HarnessDisabled":
      return "Its plugin is disabled. Tick it in Plugins to run sessions under this profile.";
    case "HarnessMissing":
      return harnessAbsent(said.agent_type);
    case "HarnessTooOld":
      return tooOld(said.agent_type);
    case "SignedOut":
      return `Its ${harnessName(said.agent_type)} account is signed out. Log in to run a session under it.`;
  }
}

/// And the same finding in as few words as a picker row has for it.
///
/// **Refused rather than hidden**: a row that cannot be run stays in every
/// picker, because a row saying why is something to go and put right and a row
/// quietly missing is a human looking for a Profile they know they saved. So
/// the row has to carry the why, and a picker has room for a word rather than
/// for the sentence above.
export function brokenBriefly(broken: Broken): string {
  switch (broken) {
    case "DirMissing":
    case "ConfigMissing":
    case "HomeMissing":
      return "account gone";
    case "NoBoundDevice":
      return "no bound device reachable";
    case "HarnessUnknown":
      return "harness not installed";
    case "HarnessDisabled":
      return "plugin disabled";
    case "HarnessMissing":
      return "not on this machine";
    case "HarnessTooOld":
      return "too old on this machine";
    case "SignedOut":
      return "signed out";
  }
}

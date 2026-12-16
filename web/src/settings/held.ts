//! The paths, the Cleanup and the limits a save carries when the form in front
//! of the human is not about them.
//!
//! One request writes the whole of `config.yaml`, so every section's save sends
//! every value in it — the author, the limits and the sandbox binds. A section
//! that left one out would be a section that emptied it: what is sent is what
//! the file holds afterwards. The work settings are not among them: the text
//! every session is given, how a conflict is resolved, whether Done shares the
//! record, the comments a review never addresses, what becomes of an archived
//! Conversation and whether a roadmap's stages run side by side are each a
//! record for the whole cluster rather than a key of the file, and every form
//! but the one that draws it sends `Keep`. That last is one field *inside* a
//! section whose other two are values, the two at-once numbers being each
//! machine's own — see [`heldAtOnce`].
//!
//! Only the settings' own go back. The installation's entries come back on every
//! read labelled as the unit's word, they were never in this file, and sending
//! one would be asking the server to write down a flag — so they are filtered
//! out here, once, rather than in each of the sections that has to ride them
//! along.
//!
//! A bind goes back as the path it names, which is the whole of what one is. An
//! entry the view dropped — a bind written for one Repo, in the grammar that is
//! gone — goes back nowhere: it is not on the list that was read, so a save
//! takes it out of the file.

import type {
  AtOnceEdit,
  Author,
  CleanupRows,
  CleanupStepEdit,
  CleanupStepView,
  SettingsView,
} from "../api/types";

/// The Author a form that is not about it sends back, as it stands: its uuid
/// with it, so that the save lands on the Author it was read from.
///
/// Blank fields under no uuid where the read has not landed or there is no
/// Author yet — which a save writes no Author for, there being nothing in it.
export function heldAuthor(told: SettingsView | undefined): Author {
  return told?.git_author ?? { id: null, display_name: "", name: "", email: "" };
}

/// Everything in `config.yaml` a form about the credentials is not about, as it
/// stands — ready to be spread into that form's save.
///
/// The whole file goes back in one request, so a save leaving one of these out
/// would be a save emptying it. Two forms send them: the settings page's own
/// credentials pane, and the onboarding wizard's git step, which asks for the
/// same three fields on a machine nobody has set up yet.
///
/// The defaults are what the server would write for a Verkstead nobody has told
/// anything, which is what the moment before the read has landed is.
export function heldConfig(told: SettingsView | undefined) {
  return {
    // What becomes of an archived Conversation, left where it is: both steps
    // are one record for the whole cluster, and a form that sent the rows it
    // last read could write them back over days typed on another device — see
    // [`CleanupEdit`]. Only the Cleanup pane's own two presses send rows.
    cleanup: "Keep" as const,
    // And how much Verkstead runs at once — see [`heldAtOnce`].
    at_once: heldAtOnce(told),
    // And how a conflicted pull request is resolved, left where it is: it is
    // one record for the whole cluster too, and a form that sent the word it
    // last read could write it back over a pick made on another device — see
    // [`ConflictResolutionEdit`]. Only the Git pane's select sends a word.
    conflict_resolution: "Keep" as const,
    // And whether Done shares the record to the pull request, for that reason
    // again: a form that sent the tick it last read could untick one made on
    // another device — see [`ShareOnDoneEdit`]. Only the Git pane's checkbox
    // sends an answer.
    share_on_done: "Keep" as const,
    // And the comments a review never addresses, for that reason and one of
    // their own: they are a record too, and a form that spoke for them could
    // have its own save turned down by a pattern it never showed anybody —
    // see [`IgnoredCommentsEdit`]. Only the Git pane's rows send a list.
    ignored_comments: "Keep" as const,
    // And the binds the settings hold, again for that reason — a list a form
    // left out would be a list it emptied. See [`heldPaths`].
    ...heldPaths(told),
    // And the ceiling one session is bounded at — see [`heldCeiling`].
    session_memory_ceiling: heldCeiling(told),
    // And the text every session is given, left where it is: it is one record
    // for the whole cluster, and a form that sent the text it last read could
    // write it back over a newer one saved on another device — see
    // [`InstructionsEdit`]. Only the Instructions' own form sends a text.
    instructions: "Keep" as const,
  };
}

/// And how much Verkstead runs at once, as it stands, ready to be sent by a
/// section that is not about it — both numbers, because both are in the one
/// section and a save writes the section whole.
///
/// A number nobody typed goes back as the empty string rather than as the default
/// it is being shown as — see [`heldCleanup`], which says the same about a
/// duration: the number that comes back is always there, and a section that
/// echoed it would be writing a choice into the file on behalf of somebody who
/// never made it.
///
/// And the tick the first of those numbers stands under left where it is: it
/// is one record for the whole cluster, where the two numbers are each
/// machine's own, so a section that sent the answer it last read could untick a
/// tick made on another device — see [`SideBySideEdit`]. Only the Scheduling
/// pane's own tick sends an answer.
///
/// How many places are *taken* goes back nowhere. It is a reading rather than a
/// setting, and there is nothing in the edit for it to be sent as.
export function heldAtOnce(told: SettingsView | undefined): AtOnceEdit {
  return {
    roadmap_stages: told?.at_once.roadmap_stages_configured
      ? String(told.at_once.roadmap_stages)
      : "",
    conversations: told?.at_once.conversations_configured
      ? String(told.at_once.conversations)
      : "",
    stages_side_by_side: "Keep",
  };
}

/// And the memory ceiling as it stands, ready to be sent by a section that is
/// not about it.
///
/// A figure nobody wrote goes back as the empty string rather than as the
/// default it is being shown as — see [`heldCleanup`], which says the same about
/// a duration: the figure that comes back is always there, and a section that
/// echoed it would be writing a choice into `config.yaml` on behalf of somebody
/// who never made one.
///
/// Empty where this platform bounds what a session *reaches* and not what it
/// takes, and empty where the read has not landed: there is no field on either
/// page, and the key a save then clears is one that reached no session on that
/// machine anyway.
export function heldCeiling(told: SettingsView | undefined): string {
  return told?.memory_ceiling?.size_configured ? told.memory_ceiling.size : "";
}

/// The binds as they stand, ready to be spread into a save.
///
/// An empty list where the read has not landed, which is the same thing the
/// server would write for a Verkstead nobody has told anything.
export function heldPaths(told: SettingsView | undefined): {
  sandbox_binds: string[];
} {
  return {
    sandbox_binds: (told?.paths?.binds ?? [])
      .filter((entry) => entry.source === "Settings")
      .map((entry) => entry.path),
  };
}

/// And the Cleanup as it stands, which is what the Cleanup pane's own tick
/// sends: a box ticked has to say something about both rows, and what it says
/// about the one it is not on is what the server last gave it.
///
/// No other section sends rows at all — both steps are one record for the whole
/// cluster, and `heldConfig` sends `Keep` for them.
///
/// A duration nobody typed goes back as the empty string rather than as the
/// default it is being shown as: the days that come back are always a number,
/// and a tick that echoed one would be writing a choice into the record on
/// behalf of somebody who never made it.
///
/// The switches where the read left them, and the trim on where it has not
/// landed — which is what a Verkstead nobody has told anything is in.
export function heldCleanup(told: SettingsView | undefined): CleanupRows {
  return {
    trim: heldStep(told?.cleanup.trim, true),
    delete: heldStep(told?.cleanup.delete, false),
  };
}

/// One of its two rows, given what to say where the read has not landed.
function heldStep(
  step: CleanupStepView | undefined,
  standing: boolean,
): CleanupStepEdit {
  return {
    enabled: step?.enabled ?? standing,
    days: step?.days_configured ? String(step.days) : "",
  };
}

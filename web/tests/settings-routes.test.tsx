//! Every details pane of the settings page can be reached at the path that
//! opens it.
//!
//! Two things have to agree for a card on that page to lead anywhere: `pathTo`
//! says where a pane stands, and the route table says whether that path reaches
//! the page at all. They were written apart, and the share viewer was added to
//! one and not the other — so pressing its card went to *No such page*, with
//! nothing about the section itself wrong. Every test the section had mounted
//! its card and its pane directly, which is how three of them passed over it.
//!
//! So this is the seam itself, and nothing else: the real route definitions
//! (`panes` in `src/settings/SettingsPage.tsx`) under the app's own catch-all,
//! walked over the real openings. What stands in the parent route is a stand-in
//! — what is being asked is which route matched, and the page's own drawing is
//! every other file in here.

import { Route, Router } from "@solidjs/router";
import { cleanup, render } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";

import { panes } from "../src/settings/SettingsPage";
import {
  SETTINGS,
  WORDS,
  opensDevice,
  opensPlugin,
  opensProfile,
  pathTo,
  type Opening,
} from "../src/settings/openings";

/// What stands where the settings page would, and what stands where the app's
/// catch-all does — two sentences, so that which of them was reached is the
/// whole of what a test here reads.
const SETTLED = "the settings page";
const MISSED = "no such page";

afterEach(cleanup);

/// Render the app's settings routes at `path`, and answer with what was drawn.
function at(path: string): string {
  window.history.pushState({}, "", path);

  render(() => (
    <Router>
      <Route path={SETTINGS} component={() => <p>{SETTLED}</p>}>
        {panes()}
      </Route>
      <Route path="*" component={() => <p>{MISSED}</p>} />
    </Router>
  ));

  return document.body.textContent ?? "";
}

describe("the settings page's own paths", () => {
  /// The page itself, which is where the middle pane stands with nothing open.
  it("opens the page with no pane on it", () => {
    expect(at(SETTINGS)).toBe(SETTLED);
  });

  /// And one per section named by a word. Walked over `WORDS` rather than
  /// written out, so a section added to that list is a case here whether or not
  /// anybody remembered to add one: which is the whole of what went wrong.
  for (const word of WORDS) {
    it(`opens the ${word} pane at the path its card leads to`, () => {
      expect(at(pathTo(word))).toBe(SETTLED);
    });
  }

  /// And the ones named by an id: a Profile, which takes the word `new` in
  /// the same segment, a Plugin's settings, under the Plugins' word, and one
  /// device's tab of the Devices pane, under that pane's word — a link
  /// somebody kept to a tab has to reach the page whether or not the cluster
  /// still holds that device, which is the pane's own question and not this
  /// seam's.
  for (const opening of [
    opensProfile("44444444-4444-4444-8444-444444444444"),
    opensProfile("new"),
    opensPlugin("0b6f6b7e-5c3a-4d0e-9a51-2f7d8c1e4a90"),
    opensDevice("aa00bb11cc22dd33ee44ff5566778899"),
  ] satisfies Opening[]) {
    it(`opens ${opening} at the path its card leads to`, () => {
      expect(at(pathTo(opening))).toBe(SETTLED);
    });
  }

  /// And a path naming no pane at all is still no such page, which is what says
  /// the routes above are a list rather than a wildcard.
  it("refuses a path that names no pane", () => {
    expect(at(`${SETTINGS}/nonsense`)).toBe(MISSED);
  });

  /// A slug a section used to stand at goes the same way. The build cache pane
  /// became Language support at `/settings/languages`; GitHub and git author
  /// became Git at `/settings/git` and took the Conflicts pane in, so both of
  /// the words those stood at are gone too; Paths became Sandbox binds at
  /// `/settings/sandbox-binds`; and Language support, renamed Build caches, and
  /// the Sandbox binds became the two parts of one Sandbox pane at
  /// `/settings/sandbox`, so both of their words are gone as well; and How much
  /// runs at once became Scheduling at `/settings/scheduling`. Each is no
  /// such page rather than a redirect, the way `/profiles` and `/repos` were
  /// retired when those pages folded into this one. A link somebody kept is a
  /// record of what was picked rather than a promise that it is still there.
  ///
  /// **And `sandbox` itself is one of them now** (ADR-0033): every part of that
  /// pane is a fact about one machine, so each is drawn on that machine's tab
  /// of the Devices section and there is no root section to open. A link kept
  /// to it reaches no page rather than an empty pane.
  for (const word of [
    "build-cache",
    "github",
    "conflicts",
    "paths",
    "languages",
    "sandbox-binds",
    "sandbox",
    "at-once",
  ]) {
    it(`refuses /${word}, which a section has moved off`, () => {
      expect(at(`${SETTINGS}/${word}`)).toBe(MISSED);
    });
  }

  /// And the paths a Repo's own pane and the registration stood at. The Repos
  /// are one card with one pane now, at the word above, and a repository is
  /// registered from the new conversation page — so nothing under the settings
  /// is named by a Repo's id, and the segment that carried one reaches no page.
  for (const gone of ["repos/2", "repos/new"]) {
    it(`refuses /${gone}, which no pane stands at`, () => {
      expect(at(`${SETTINGS}/${gone}`)).toBe(MISSED);
    });
  }
});

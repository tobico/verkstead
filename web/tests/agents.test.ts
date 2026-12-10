//! How one session's account, model and backend read out together — the one
//! reading every place that says who runs a session shares.
//!
//! Worth a test of its own because it is a composition rather than a field.
//! Three rules decide what a pairing reads as — the backend's name, whether the
//! model's own name has already said it, and whether the account's name is worth
//! saying at all — and each of them is a way of being quietly wrong: a backend
//! named twice, a backend dropped from a model nobody has heard of, an account's
//! name taken off a run it did not make. The pages' own tests say where the
//! words land; these say what the words are.

import { describe, expect, it } from "vitest";

import { briefly, reading } from "../src/agents";
import { pairings } from "../src/pairing";
import { harness, harnesses, harnessName, knowHarnesses } from "../src/harnesses";
import type { HarnessEntry, ProfileEntry } from "../src/api/types";
import listed from "./fixtures/harnesses.json" with { type: "json" };

/// One saved profile of a backend, which is all this cares about them: a name
/// and an agent type. `null` for the name is a profile nobody named.
const profile = (
  name: string | null,
  agent_type: ProfileEntry["account"]["agent_type"],
): ProfileEntry => ({
  id: "11111111-1111-4111-8111-111111111111",
  name,
  account:
    agent_type === "Claude"
      ? {
          agent_type,
          paths: { claude_dir: "/srv/dir", config_file: "/srv/file" },
        }
      : { agent_type, paths: { home: "/srv/home" } },
  models: [],
  memory: true,
  broken: null,
  login: true,
  devices: [],
  /// Bound on this device, which is every account on a Verkstead linked to
  /// nothing.
  bound: true,
});

/// A list with two Claude Code accounts on it, which is what makes the account's
/// own name worth saying.
const TWO = [profile("Work", "Claude"), profile("Home", "Claude")];

describe("the reading of who runs a session", () => {
  it("says the backend, the model and the account", () => {
    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: "Work" }, TWO),
    ).toBe("Claude Code Fable 5 · Work");
  });

  /// The backend goes where the model's own name has already said it: "Grok 4.6"
  /// is a Grok Build model and says so, and "Grok Build Grok 4.6" would be the
  /// brand twice.
  ///
  /// Both spellings, because a model does not always lead with the brand: the
  /// whole of its name is searched, so one named after its backend at either end
  /// reads once.
  it("drops the backend from a model that has already named it", () => {
    expect(
      reading({ agent: "Grok", model: "grok-4.6", profile: "Build" }, [
        profile("Build", "Grok"),
      ]),
    ).toBe("Grok 4.6");
    expect(
      reading({ agent: "Codex", model: "gpt-5-codex", profile: "Work" }, [
        profile("Work", "Codex"),
      ]),
    ).toBe("GPT-5 Codex");
  });

  /// And stays where the model's name is nobody's brand, which is most of them.
  it("keeps the backend beside a model named after nothing", () => {
    expect(
      reading(
        { agent: "OpenCode", model: "minimax/minimax-m2.1", profile: "Work" },
        [profile("Work", "OpenCode")],
      ),
    ).toBe("OpenCode Minimax M2.1");
  });

  /// A profile picked before a model was paired beside it is half a choice: the
  /// backend and the account are the half there is, and no model is invented for
  /// it. The name is said whatever the list holds — with no model there is
  /// nothing else to tell one account from another.
  it("says the backend and the account where there is no model", () => {
    expect(reading({ agent: "Claude", model: null, profile: "Work" }, [
      profile("Work", "Claude"),
    ])).toBe("Claude Code · Work");
  });

  /// An id this build has never heard of keeps the backend beside it, rather
  /// than collapsing on a brand word that happens to be in the id: the list goes
  /// stale the week another model ships, and a reading that quietly stopped
  /// naming the backend would be that staleness reaching the page.
  it("says the backend and the raw id of a model it does not know", () => {
    expect(
      reading({ agent: "Claude", model: "claude-opus-9", profile: "Work" }, TWO),
    ).toBe("Claude Code claude-opus-9 · Work");
  });

  /// The account's name is dropped where its backend has one account saved:
  /// there is nothing for the name to tell apart.
  it("drops the account's name where its backend has one", () => {
    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: "Work" }, [
        profile("Work", "Claude"),
      ]),
    ).toBe("Claude Code Fable 5");
  });

  /// Counted over the backend's own accounts rather than over the list: a second
  /// account on another backend tells nothing apart here.
  it("counts a backend's own accounts and no others", () => {
    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: "Work" }, [
        profile("Work", "Claude"),
        profile("Build", "Grok"),
      ]),
    ).toBe("Claude Code Fable 5");
  });

  /// A name that no longer matches any saved account keeps its own: dropping it
  /// would read as the account that happens to be left, which is a run
  /// attributed to somebody who did not make it.
  it("keeps a name the saved accounts no longer hold", () => {
    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: "Gone" }, [
        profile("Work", "Claude"),
      ]),
    ).toBe("Claude Code Fable 5 · Gone");
  });

  /// And so does a reading made before the list has been read at all. Saying the
  /// name is never wrong; dropping it can be.
  it("says the name while the saved accounts are still being read", () => {
    expect(
      reading(
        { agent: "Claude", model: "claude-fable-5", profile: "Work" },
        undefined,
      ),
    ).toBe("Claude Code Fable 5 · Work");
  });

  /// A record from before the backend was written down reads as the model and
  /// the account, with no backend guessed for it — and one with nothing but a
  /// name reads as the name rather than as an em dash with a name after it.
  it("leaves out a backend that was never recorded", () => {
    expect(
      reading({ agent: null, model: "claude-fable-5", profile: "Work" }, TWO),
    ).toBe("Fable 5 · Work");
    expect(reading({ agent: null, model: null, profile: "Work" }, TWO)).toBe(
      "Work",
    );
  });

  /// A profile nobody named is the one account on its backend in the ordinary
  /// case, and the backend's own name and the model say the whole of what it is:
  /// the same rule that drops a name drops this one, so nothing has to be
  /// invented for it.
  it("says nothing for a profile nobody named where nothing has to be said", () => {
    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: null }, [
        profile(null, "Claude"),
      ]),
    ).toBe("Claude Code Fable 5");
  });

  /// And *Default* where the name has to be said after all: a second account on
  /// the backend, where the name is the whole of the difference between the
  /// rows, and an em dash with nothing after it would be no difference at all.
  it("reads a profile nobody named as Default where the name has to be shown", () => {
    const both = [profile(null, "Claude"), profile("Work", "Claude")];

    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: null }, both),
    ).toBe("Claude Code Fable 5 · Default");
    expect(
      briefly({ agent: "Claude", model: "claude-fable-5", profile: null }, both),
    ).toBe("Fable 5 · Default");
  });

  /// A *record* with no name in it is not an account to point at — a run from
  /// before Verkstead wrote the name down, and a run under a profile nobody
  /// named, arrive the same way — so it reads as the backend and the model
  /// alone rather than as Default.
  it("draws a record with no name in it as the backend and the model", () => {
    expect(
      reading(
        { agent: "Claude", model: "claude-fable-5", profile: "" },
        [profile(null, "Claude"), profile("Work", "Claude")],
      ),
    ).toBe("Claude Code Fable 5");
  });

  /// A record that names the backend's release says it on the backend's own
  /// word, which is what the number is a version of: trailing it after the
  /// account's name would be a number nobody could attribute.
  it("says the backend's release on the backend's word", () => {
    expect(
      reading(
        {
          agent: "OpenCode",
          model: "minimax/minimax-m2.1",
          profile: "Work",
          release: "2.3.0",
        },
        [profile("Work", "OpenCode"), profile("Home", "OpenCode")],
      ),
    ).toBe("OpenCode 2.3.0 Minimax M2.1 · Work");
  });

  /// And a pairing, or a backend whose release Verkstead does not read, says
  /// nothing where the number would be rather than leaving a gap.
  it("says nothing where no release was recorded", () => {
    expect(
      reading({ agent: "Claude", model: "claude-fable-5", profile: "Work" }, TWO),
    ).toBe("Claude Code Fable 5 · Work");
    expect(
      reading(
        {
          agent: "Claude",
          model: "claude-fable-5",
          profile: "Work",
          release: null,
        },
        TWO,
      ),
    ).toBe("Claude Code Fable 5 · Work");
  });

  /// And the backend's word is never dropped where there is a release to say,
  /// whatever the model's own name has already said: the release hangs off that
  /// word, and dropping it would take a recorded fact off the line with it.
  it("keeps a backend a model would have collapsed when a release is recorded", () => {
    const saved = [profile("Build", "Grok"), profile("Spare", "Grok")];

    expect(
      reading({ agent: "Grok", model: "grok-4.6", profile: "Build" }, saved),
    ).toBe("Grok 4.6 · Build");
    expect(
      reading(
        { agent: "Grok", model: "grok-4.6", profile: "Build", release: "9.9.9" },
        saved,
      ),
    ).toBe("Grok Build 9.9.9 Grok 4.6 · Build");
  });
});

/// The shorter reading the setup row's closed trigger draws, where the harness's
/// mark beside the words is what still says Claude from Codex.
describe("the reading with the backend left off", () => {
  it("says the model and the account", () => {
    expect(
      briefly({ agent: "Claude", model: "claude-fable-5", profile: "Work" }, TWO),
    ).toBe("Fable 5 · Work");
  });

  /// The same question about the account's name, asked the same way: a backend
  /// with one saved account needs no name after its model.
  it("drops the account's name where its backend has one", () => {
    expect(
      briefly({ agent: "Claude", model: "claude-fable-5", profile: "Work" }, [
        profile("Work", "Claude"),
      ]),
    ).toBe("Fable 5");
  });

  /// And the backend is said after all where there is no model to say instead:
  /// a Profile picked before a model was paired beside it has nothing else to
  /// be read by.
  it("falls back to the backend where the pairing has no model", () => {
    expect(briefly({ agent: "Claude", model: null, profile: "Work" }, TWO)).toBe(
      "Claude Code · Work",
    );
  });

  /// An id the build cannot read is still the honest thing to show: it degrades
  /// to itself here exactly as it does in the whole reading.
  it("keeps the raw id of a model it does not know", () => {
    expect(
      briefly({ agent: "Claude", model: "claude-opus-9", profile: "Work" }, TWO),
    ).toBe("claude-opus-9 · Work");
  });
});

/// A Profile of a harness this server has not got — a plugin installed on the
/// device that saved it — reads as its id, and is the one broken row no picker
/// offers: there is nothing here to launch it with.
describe("a harness this server has not got", () => {
  const plugin = "3f0c7a52-9d14-4b8e-a6f1-2c5d8e9b7a40";

  it("reads as its id", () => {
    expect(
      reading({ agent: plugin, model: "gemini-code", profile: null }, []),
    ).toContain(plugin);
  });

  it("is offered on no picker", () => {
    const known = profile("work", "Claude");
    const unknown: ProfileEntry = {
      ...profile("plugged", plugin),
      id: "22222222-2222-4222-8222-222222222222",
      account: { agent_type: plugin, paths: { state: "/srv/plugged" } },
      models: ["gemini-code"],
      broken: "HarnessUnknown",
    };

    expect(
      pairings([{ ...known, models: ["claude-opus-5"] }, unknown]).map(
        (row) => row.profile.id,
      ),
    ).toEqual([known.id]);
  });

  /// Nor is one whose plugin is disabled (Set 1764, Q20): it stays on the
  /// settings page, broken, and no picker offers it.
  it("is offered on no picker while its plugin is disabled", () => {
    const known = profile("work", "Claude");
    const disabled: ProfileEntry = {
      ...profile("plugged", plugin),
      id: "33333333-3333-4333-8333-333333333333",
      account: { agent_type: plugin, paths: { state: "/srv/plugged" } },
      models: ["gemini-code"],
      broken: "HarnessDisabled",
    };

    expect(
      pairings([{ ...known, models: ["claude-opus-5"] }, disabled]).map(
        (row) => row.profile.id,
      ),
    ).toEqual([known.id]);
  });
});

/// A plugin's harness whose name is no word a pattern could be made of: its
/// name is its author's to choose, and it is read as it is spelled.
describe("a harness named with a pattern's characters", () => {
  const plugin = "5b1e2d7c-0a4f-4c3e-9d8b-7f6a5e4d3c21";
  const coder: HarnessEntry = {
    ...(listed as HarnessEntry[])[0]!,
    id: plugin,
    name: "C++ Coder",
    models: [
      { id: "cpp-large", name: "C++ Large" },
      { id: "coder-small", name: "Small" },
    ],
    aliases: [],
    login: null,
    install: null,
    offered: true,
  };

  it("drops the backend from a model named after it, and keeps it beside one that is not", () => {
    knowHarnesses([...(listed as HarnessEntry[]), coder]);
    const saved = [{ ...profile("Work", "Codex"), account: { agent_type: plugin, paths: {} } }];

    expect(reading({ agent: plugin, model: "cpp-large", profile: "Work" }, saved)).toBe(
      "C++ Large",
    );
    expect(reading({ agent: plugin, model: "coder-small", profile: "Work" }, saved)).toBe(
      "C++ Coder Small",
    );
  });
});

/// A disabled Agent plugin's harness, which the server lists not offered so that
/// the Profiles still standing on it are drawn under its name (Set 1764, Q20).
describe("a harness its plugin's disabling withholds", () => {
  const plugin = "3f0c7a52-9d14-4b8e-a6f1-2c5d8e9b7a40";
  const withheld: HarnessEntry = {
    ...(listed as HarnessEntry[])[0]!,
    id: plugin,
    name: "Stub Harness",
    login: null,
    install: null,
    offered: false,
  };

  it("is named by its name and drawn with its mark", () => {
    knowHarnesses([...(listed as HarnessEntry[]), withheld]);

    expect(harnessName(plugin)).toBe("Stub Harness");
    expect(harness(plugin)?.mark).toBe(withheld.mark);
  });

  it("is never a harness a new Profile is made of", () => {
    knowHarnesses([...(listed as HarnessEntry[]), withheld]);

    expect(harnesses().map((entry) => entry.id)).not.toContain(plugin);
  });
});

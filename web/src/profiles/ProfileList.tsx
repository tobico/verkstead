//! The Agent Profiles Verkstead can run a session under, as the cards that read
//! them and the pane that adds or rewrites one.
//!
//! The account's paths are written into the shared path field — see
//! [`../PathField.tsx`](../PathField.tsx) — which is the box they were always
//! typed into with a dropdown under it that browses the filesystem a directory
//! at a time. What the form is for has not moved: it names an account, and what
//! the server does about the paths is still the only thing that decides whether
//! it is taken. The browse reaches anywhere the server can read, an account
//! being allowed to sit anywhere — the human's own login under `~` above all.
//!
//! Two things about these fields are their own, and both come off what they are
//! for. They point at dotfiles — a `.claude` beside a `.claude.json` — so they
//! are the fields that show them, every other path field in the workbench
//! leaving them out. And one of them names a file rather than a directory, so
//! that one shows the files as well: [`AccountField`] says which, beside the
//! label and the example, because it is a fact about the field the same way
//! those are.
//!
//! One form does both saving and rewriting. A profile is a handful of fields
//! with nothing built from them yet, so editing one is filling the same form in
//! with what it already says — a second form for the same fields would be a
//! second opinion about what a profile is.
//!
//! And one form does both places a profile is written. The onboarding wizard's
//! accounts step has to let somebody with no profile at all make one before it
//! will let them past, so [`ProfileForm`] is its own component below and that
//! step draws it — see `../setup/Accounts.tsx`. What differs between the two is
//! where a save goes and what a save that was taken means, and both of those
//! are the caller's.
//!
//! Which fields those are comes off the profile's harness rather than being
//! written into the form: the server's harness list declares the paths an
//! account of each is made of — Claude's pair, every other built-in's one home,
//! whatever a plugin's manifest says — with the label, the note and the example
//! of each, and the form draws one field per declared path. See
//! [`../harnesses.ts`](../harnesses.ts).
//!
//! Two halves in two panes, which is what the settings page is now. Each saved
//! Profile is a [`CardButton`](../CardButton.tsx) in the middle pane and the
//! form is the details pane beside it, at `/settings/profiles/:id` — or at
//! `/settings/profiles/new`, which is the same pane about a Profile that does
//! not exist yet. The modal the form was drawn over the page in is gone, and so
//! are the rows it stood over: a card that is pressed to open the pane beside it
//! is what everything else on this page is.
//!
//! What is on the card is what a list is scanned for: one line reading as the
//! harness's mark, the harness, and the profile's own name after an em dash —
//! "Claude Code — Personal" — with a red mark after the name where the account
//! has gone. The mounted paths come off its line and into the pane, which has
//! room for them — the lines per device below are where a cluster says where
//! each is bound — and so do the models: a profile carries every model its account can
//! launch, and a card that listed them put a line of ids under every row. The
//! agent type stays on the card as the mark it is drawn by rather than as a
//! word, and is the form's own field in the pane, over the paths it decides.
//!
//! No machine is drawn on a card's own line: a profile is the cluster's, every
//! device holding the one record, so there is no home to mark — and two alike
//! that arrived by replication are drawn two alike.
//!
//! Under it, in a cluster, is **a line per device** — this one first, then the
//! members as the Devices section lists them — saying how that device runs it:
//! bound at the paths its binding holds, or from a copy. The only place a
//! device is named on a profile, and drawn off the bindings every device holds
//! of every other, so a member that is not answering keeps its line, dimmed,
//! from the last binding of it this device holds. A Verkstead in no cluster has
//! one place anything could be bound, and draws no line at all.
//!
//! The warning itself is the pane's. A card holding a broken profile is dimmed
//! and carries a red `circle-exclamation` after its name, read aloud as the
//! whole sentence; the sentence drawn out under the line was a red line through
//! a list somebody was only scanning. The one note a card had that is not a
//! refusal — an account with no login file cannot be lent out — is a grey
//! `circle-info` in the same place, being information rather than an error.
//! Both are said in full at the top of the pane the card opens, which is one
//! press away and has the room.
//!
//! Removing is in that pane too, under the form. It was a second control on
//! every row, which put a destructive press beside a list somebody was only
//! reading; under the form it is beside the Profile it is about, and its
//! refusals are said where the press was made.
//!
//! Both halves read the one query. They are two views of the same list, and a
//! read apiece would be two reads of it — the cache is what makes the second
//! caller free.
//!
//! The models are one of those fields, and a profile carries the whole list of
//! them: a profile reaches one account with one configuration, so what it can
//! launch is its own rather than a list every profile shares. They are picked
//! off the models *the picked agent type's harness declares* — a model belongs
//! to one backend, and a tick for another backend's would be an invitation to
//! save a profile that cannot launch — with a field beside the picks for an id
//! the harness does not declare: the list goes stale the week another model ships,
//! which is why it is the ordinary way in rather than the only one. The
//! line-a-piece textarea this replaces was the whole of it, and made every
//! profile a spelling test.
//!
//! The agent type is picked rather than said. It was said while there was one of
//! it — a select with a single option is theatre — and there is a second backend
//! now, so the picker has something to pick between. It sits over the account's
//! fields because it is what says which fields those are: changing it swaps them
//! for the picked type's own, blank, a path typed for one type's account meaning
//! nothing in another's.
//!
//! It is a segmented control of the harnesses, each under its own brand mark —
//! radios under one legend, drawn as one bar with the chosen segment raised —
//! and it stands first, over the name, as the setup wizard's boards draw the
//! form. The models under the paths are chips: a tick each, drawn in the ember
//! when picked. The form is drawn this one way for the wizard and the settings
//! page alike, it being one form. Everything else here is a text field.
//!
//! The picker offers the harnesses the server says it can run, which is what
//! keeps it from being a lie: a harness is on the list once there is something
//! here to launch it with. A saved profile of a harness that is not on it — a
//! plugin installed on the device that saved it and not here — reads as none of
//! them chosen, and is drawn broken.
//!
//! A section of the settings page rather than a page of its own: which accounts
//! a session may be run under is settled once and then left alone, which is the
//! same kind of thing as everything else on it.

import {
  faCircleExclamation,
  faCircleInfo,
  faPlus,
} from "@fortawesome/free-solid-svg-icons";
import { useMutation, useQueryClient } from "@tanstack/solid-query";
import {
  For,
  Match,
  Show,
  Switch,
  createSignal,
  createUniqueId,
  type JSX,
} from "solid-js";

import { CardButton } from "../CardButton";
import { Check } from "../Check";
import { HarnessMark } from "../HarnessMark";
import { Icon } from "../Icon";
import { IconButton } from "../IconButton";
import { PaneSticky } from "../Panes";
import { PathField } from "../PathField";
import {
  bindProfile,
  createProfile,
  deleteProfile,
  editProfile,
  listModels,
  listProfiles,
} from "../api/client";
import type { AgentType } from "../agents";
import { NOT_USABLE_AWAY, brokenReading } from "../broken";
import type {
  HarnessPath,
  ProfileAccount,
  ProfileDeleted,
  ProfileDevice,
  ProfileEdit,
  ProfileEntry,
  ProfileSaved,
} from "../api/types";
import { osIcon } from "../devices";
import { useReading } from "../freshness";
import { harness, harnessName, harnesses } from "../harnesses";
import { rowPress } from "../rows";
import { known, offeredFor, prettify } from "../models";
import { Empty, ErrorLine, Note } from "../notices";
import { PaneHead } from "../workbench/PaneHead";
import app from "../App.module.css";
import styles from "./ProfileList.module.css";
import { LoggingIn } from "./LoggingIn";

/// What each way of being refused a save says, once, wherever it is met — the
/// server's own sentence where it sends one, and these words for the rest.
export function profileRefusal(outcome: ProfileSaved): string {
  if (typeof outcome === "string") {
    return PROFILE_REFUSAL[outcome];
  }
  if ("MemberBehind" in outcome) {
    return outcome.MemberBehind;
  }

  // A plugin harness's path, named by the label its manifest gives the field
  // rather than in any built-in's words: which of the form's fields it is about
  // is the one thing the human needs from it.
  if ("PathNotAbsolute" in outcome) {
    return `Give the ${field(outcome.PathNotAbsolute)}'s absolute path, starting with a slash.`;
  }
  if ("PathMissing" in outcome) {
    return `There's nothing at the ${field(outcome.PathMissing)}'s path.`;
  }
  if ("PathNotADirectory" in outcome) {
    return `The ${field(outcome.PathNotADirectory)} has to be a directory, and that isn't one.`;
  }
  return `The ${field(outcome.PathNotAFile)} has to be a file, and that isn't one.`;
}

/// A field's label as a sentence names it, inside rather than at its start.
function field(label: string): string {
  return label.charAt(0).toLowerCase() + label.slice(1);
}

/// The refusals the server says in a word rather than a sentence.
///
/// `Saved` is here for completeness of the mapping and never drawn: nothing is
/// said about a save that worked, because the profile appearing on the list
/// behind the pane is what says it.
const PROFILE_REFUSAL: Record<Extract<ProfileSaved, string>, string> = {
  Saved: "",
  NoSuchProfile: "That profile is gone.",
  Modelless:
    "Give the profile at least one model. A session has to know what it runs on.",
  NameTaken: "Another profile is called that already.",
  DefaultTaken:
    "That agent already has a profile with no name. Name this one, so the two accounts can be told apart.",
  DirNotAbsolute:
    "Give the claude directory's absolute path, starting with a slash.",
  DirMissing:
    "There's nothing at the claude directory's path, or at the directory it would go in.",
  NotADirectory:
    "That isn't a directory. A session's ~/.claude is built from one.",
  ConfigNotAbsolute:
    "Give the config file's absolute path, starting with a slash.",
  ConfigMissing:
    "There's nothing at the config file's path, or at the directory it would go in.",
  NotAFile: "That isn't a file. A session's ~/.claude.json is copied from one.",
  HomeNotAbsolute: "Give the home's absolute path, starting with a slash.",
  HomeMissing: "There's nothing at the home's path.",
  HomeNotADirectory:
    "That isn't a directory. An account's home is mounted from one.",
  NoSuchHarness: "That agent isn't installed on this Verkstead.",
};

/// And what each way of being refused a removal says.
///
/// One row that says anything, because a removal is refused for one reason: the
/// profile is not there to remove. A conversation running under it is no longer
/// one — it loses the profile and is left with a picker to fill in again.
export const PROFILE_REMOVAL_REFUSAL: Record<ProfileDeleted, string> = {
  Removed: "",
  NoSuchProfile: "That profile is gone already.",
};

/// An account of `agent_type` with nothing typed into it: what picking that
/// harness leaves in the form.
///
/// Blank rather than carried across, because the paths are not the same paths:
/// what a Claude profile keeps in two is what a Codex one keeps in one, and a
/// directory typed for either means nothing under the other.
function blank(agent_type: AgentType): ProfileAccount {
  return {
    agent_type,
    paths: Object.fromEntries(
      (harness(agent_type)?.paths ?? []).map((declared) => [declared.key, ""]),
    ),
  };
}

/// An empty form: what "add a profile" starts from.
///
/// An account of the first harness the server lists, rather than of one this
/// file names: the fields drawn under it come off the harness it is of.
export function blankProfile(): ProfileEdit {
  return {
    name: null,
    account: blank(harnesses()[0]?.id ?? ""),
    models: [],
    // On, which is what every account has always been given: the switch is a
    // way to stop sharing memory rather than a way to start.
    memory: true,
  };
}

/// One of an account's paths, by the key its harness declares it under.
const path = (account: ProfileAccount, key: string): string =>
  account.paths[key] ?? "";

/// And the same account with one of those paths changed.
const written = (
  account: ProfileAccount,
  key: string,
  value: string,
): ProfileAccount => ({
  ...account,
  paths: { ...account.paths, [key]: value },
});

/// What a declared path is for, as the harness list says it: words, with what
/// is to be read as code between backticks.
function purpose(said: string): JSX.Element {
  return said
    .split("`")
    .map((part, at) => (at % 2 === 1 ? <code>{part}</code> : part));
}

/// The Profiles as they stand, read once for the two panes that draw them.
///
/// Read when the page opens, like the Repos beside them: nothing here changes on
/// its own, and what does change is this section's own doing.
///
/// Merged by the id each entry carries flat. The server asks the filesystem
/// about every pair on every read, so a profile whose directory has been moved
/// changes underneath a page nobody has touched — and the pane is open over the
/// Profile it is rewriting while that happens.
function useProfiles() {
  return useReading(() => ({
    queryKey: ["profiles"],
    // This device's own: the Profiles pane is the settings page's, and a member's
    // accounts are configured on the member.
    queryFn: () => listProfiles(null),
    freshness: { reconcile: "id" },
  }));
}

/// The saved Profiles, as the cards that open them.
export function ProfileList(props: {
  /// Which Profile's pane is open — its id, `"new"` while the blank form is, or
  /// `null` where the details pane is showing something else entirely.
  opening: string | null;
  /// Open one, which is what pressing a card does.
  open: (id: string) => void;
  /// And open the blank form, which is what the plus does.
  add: () => void;
}): JSX.Element {
  const profiles = useProfiles();

  return (
    <section class={styles.profiles}>
      {/* The heading, with the one thing there is to do to the list under it on
          the other end of its line. An `IconButton` rather than the quiet text
          button it was, for the reason the gear at the head of the conversations
          is one: it is another thing standing in this pane that is selected and
          opened into the pane beside it, so it is drawn as open while the blank
          form is what is being read. Where on that line it sits is the row's
          own doing: a heading row centres what stands at the end of it, so a
          mark with no words of its own is beside the heading rather than under
          it, and this section says nothing about it. */}
      <div class={app.sectionHead}>
        <h2>Agent Profiles</h2>
        <IconButton
          of={faPlus}
          label="Add a profile"
          open={props.opening === "new"}
          press={props.add}
        />
      </div>

      <Switch>
        <Match when={profiles.isPending}>
          <Empty>Reading the agent profiles…</Empty>
        </Match>
        <Match when={profiles.isError}>
          <ErrorLine>
            The agent profiles couldn't be read. {profiles.error?.message}
          </ErrorLine>
        </Match>
        <Match when={profiles.data?.length === 0}>
          <Empty>
            No agent profiles are saved yet. Add one with the <strong>+</strong>{" "}
            above.
          </Empty>
        </Match>
        <Match when={profiles.data}>
          {(saved) => (
            <ul class={styles.list}>
              <For each={saved()}>
                {(profile) => (
                  <ProfileCard
                    profile={profile}
                    open={props.opening === profile.id}
                    press={() => props.open(profile.id)}
                  />
                )}
              </For>
            </ul>
          )}
        </Match>
      </Switch>
    </section>
  );
}

/// How a saved profile reads on its card: the backend, and the profile's own
/// name after an em dash where it has one.
///
/// "Claude Code — Personal", and "Claude Code" for the profile nobody named.
/// This is the one reading in the app that draws nothing at all where a name is
/// missing rather than standing [`DEFAULT_PROFILE`](../agents.ts) in for it: a
/// name is what tells two accounts of one backend apart, the mark beside these
/// words has already said which backend this is, and a *Default* after the dash
/// would be a word invented to fill the space.
///
/// No model is in it. A profile carries every model its account can launch and
/// the pane is where they are picked; a card that listed them put a line of ids
/// under every row, which is what a list is scrolled past rather than scanned.
function summary(profile: ProfileEntry): string {
  const named = harnessName(profile.account.agent_type);

  return profile.name ? `${named} · ${profile.name}` : named;
}

/// One saved profile: what it runs, and what it is called.
///
/// Drawn as an `article`, the way every card holding more than a run of text is
/// — a button may not have paragraphs inside it, and `CardButton` puts the
/// press, the keyboard and the role that says what it is on the article instead.
function ProfileCard(props: {
  profile: ProfileEntry;
  /// Whether the pane beside this is the one that is open.
  open: boolean;
  /// What pressing it does, which is opening that pane.
  press: () => void;
}): JSX.Element {
  const [loggingIn, setLoggingIn] = createSignal(false);

  return (
    <li>
      <CardButton
        as="article"
        class={[
          styles.profile,
          props.profile.broken !== null ? styles.dimmed : undefined,
        ]
          .filter(Boolean)
          .join(" ")}
        open={props.open}
        press={props.press}
      >
        {/* One line, as every section card on the page is: the reading at the
            near end — cut rather than wrapped — and at the far one whether it
            is logged in. */}
        <div class={styles.line}>
          {/* The harness's mark and the reading beside it, drawn the way the
              picker rows draw the same pair: a list of accounts is sorted by
              backend, and the shape is what a reader finds it by before any of
              the words. */}
          <span class={styles.title}>
            <HarnessMark of={props.profile.account.agent_type} />
            <span class={styles.reading}>{summary(props.profile)}</span>
            {/* And what is wrong with it, or the one thing to know about it, as
                a mark after the name rather than a sentence under it: the
                sentence is the pane's, and the mark reads it aloud. The red one
                only where both are true — a refusal says more than a note. */}
            <Switch>
              <Match when={brokenReading(props.profile)}>
                {(why) => (
                  <Icon
                    of={faCircleExclamation}
                    label={why()}
                    class={styles.trouble}
                  />
                )}
              </Match>
              <Match when={notLendable(props.profile)}>
                <Icon
                  of={faCircleInfo}
                  label={NOT_USABLE_AWAY}
                  class={styles.aside}
                />
              </Match>
            </Switch>
          </span>
          <span class={styles.end}>
            {/* The login, which the server runs in the Profile's own sandbox —
                see `LoggingIn.tsx`. An account of a harness Verkstead logs in,
                bound here only: one bound elsewhere runs from a copy, and its login is
                made on a machine it is bound on. A press of its own inside the
                card, so it stands out of the card's press and the card's keys
                alike. */}
            <Show when={loggable(props.profile)}>
              <Show
                when={!loggedIn(props.profile)}
                fallback={
                  // The fact the press would only have made true again: an account
                  // logged in here already is not one to offer a login to.
                  <span class={styles.loggedIn}>Logged in</span>
                }
              >
                <button
                  type="button"
                  class={`${styles.logIn!} secondary`}
                  onClick={(event) => {
                    event.stopPropagation();
                    setLoggingIn(true);
                  }}
                  onKeyDown={(event) => event.stopPropagation()}
                >
                  Log in
                </button>
              </Show>
            </Show>
          </span>
        </div>

        {/* And how each device of the cluster runs it, a line apiece: none
            at all on a Verkstead in no cluster. */}
        <Show when={props.profile.devices.length > 0}>
          <ul class={styles.devices}>
            <For each={props.profile.devices}>
              {(line) => <DeviceLine line={line} />}
            </For>
          </ul>
        </Show>
      </CardButton>
      {/* Beside the card rather than inside it, so that nothing pressed in the
          modal is a press on the card. */}
      <Show when={loggingIn()}>
        <LoggingIn
          profile={props.profile.id}
          agentType={props.profile.account.agent_type}
          called={summary(props.profile)}
          close={() => setLoggingIn(false)}
        />
      </Show>
    </li>
  );
}

/// One device's line on a card: the device, drawn as the Devices section
/// draws it, and either the paths its binding holds or that it runs from a copy.
///
/// Read, never edited, from here: a binding is written only by the device it
/// names, and this device's own is what the form in the pane rewrites.
function DeviceLine(props: { line: ProfileDevice }): JSX.Element {
  const device = () => props.line.device;
  const os = () => device().os ?? "";

  return (
    <li
      class={[
        styles.device,
        device().reachable ? undefined : styles.unreachable,
      ]
        .filter(Boolean)
        .join(" ")}
    >
      <Icon of={osIcon(os())} label={os()} class={styles.os} />
      <span class={styles.deviceName}>
        {device().name}
        <Show when={device().id === null}>
          {" "}
          <span class={styles.here}>this device</span>
        </Show>
      </span>
      <Show
        when={props.line.bound}
        fallback={<span class={styles.how}>runs from a copy</span>}
      >
        {(account) => (
          <span class={styles.how} title={paths(account())}>
            bound at <code>{paths(account())}</code>
          </span>
        )}
      </Show>
    </li>
  );
}

/// The paths a binding holds, in the order its harness declares them: Claude's
/// pair, or the one home every built-in after it keeps — or as the binding
/// holds them, for a harness this server has not got.
function paths(account: ProfileAccount): string {
  const declared = harness(account.agent_type)?.paths.map(
    (declared) => declared.key,
  );

  return (declared ?? Object.keys(account.paths))
    .map((key) => path(account, key))
    .join(" and ");
}

/// Whether the account is one with no login file bound here, of a harness that
/// needs one: perfectly runnable, and not one that can be lent to another
/// device, there being nothing to copy. An OpenCode account needs none, so the
/// server never reads one this way. Not a refusal — read on a device it is not
/// bound on, it is broken and says so in its own words.
function notLendable(profile: ProfileEntry): boolean {
  return !profile.login && profile.bound;
}

/// Whether a card offers a login: a Profile bound on this device whose
/// harness's login Verkstead runs, which the harness list says — see ADR-0022.
function loggable(profile: ProfileEntry): boolean {
  return harness(profile.account.agent_type)?.login != null && profile.bound;
}

/// Whether the account is logged in here: it holds a login file, and the server
/// did not find it signed out — a login file left behind by a signed-out account
/// is the one case where having one is not being logged in.
function loggedIn(profile: ProfileEntry): boolean {
  return profile.login && profile.broken !== "SignedOut";
}

/// And the form that adds or rewrites one, which is the details pane a card —
/// or the plus above them — opens.
///
/// There is no Cancel: a details pane is left by opening something else or by
/// the way back a narrow window draws, and a button that said the same thing
/// again would be a second way out of a pane that has one.
export function ProfilePane(props: {
  /// Which Profile the form is about: its id, or `"new"` for one that does not
  /// exist yet.
  profile: string;
  /// The way back to the settings, which is a change of level rather than a
  /// navigation: what is open stays open, and the URL goes on saying so.
  back: () => void;
  /// And what a save or a removal that was taken does, which is a navigation:
  /// the pane is spent, and what says the work landed is the list of cards it
  /// goes back to.
  done: () => void;
}): JSX.Element {
  const queries = useQueryClient();
  const profiles = useProfiles();

  const adding = (): boolean => props.profile === "new";

  /// The Profile this pane is about, or `undefined` while the list is still
  /// being read — and for an id the list has not got, which is a path naming a
  /// Profile that is gone.
  const saved = (): ProfileEntry | undefined =>
    profiles.data?.find((profile) => profile.id === props.profile);

  const [loggingIn, setLoggingIn] = createSignal(false);

  const [refusedRemoval, setRefusedRemoval] =
    createSignal<ProfileDeleted | null>(null);

  /// What the fields start from: what this Profile says, or nothing at all for
  /// one that does not exist yet.
  ///
  /// The paths are the resolved ones the server recorded rather than whatever
  /// was typed to save them — those are what will be bind-mounted, and the point
  /// of showing them is that they can be checked.
  const initial = (): ProfileEdit => {
    const profile = saved();

    return profile === undefined
      ? blankProfile()
      : {
          name: profile.name,
          account: { ...profile.account },
          models: [...profile.models],
          memory: profile.memory,
        };
  };

  const remove = useMutation(() => ({
    mutationFn: (id: string) => deleteProfile(id),
    onSuccess: (outcome: ProfileDeleted) => {
      // A profile that was already gone is one this page's list is wrong about,
      // and reading it again is both the correction and the explanation.
      void queries.invalidateQueries({ queryKey: ["profiles"] });

      if (outcome !== "Removed") {
        setRefusedRemoval(outcome);
        return;
      }

      props.done();
    },
  }));

  return (
    <>
      <PaneSticky>
        <PaneHead
          back={{ to: "Settings", go: props.back }}
          title={adding() ? "Add a Profile" : "Edit Profile"}
        />
      </PaneSticky>

      {/* What the card marks, said in full: said here rather than left to be
          found out when a session will not start — the profile was checked when
          it was saved, and what has become of its pair since is the server's to
          report on every read. Each sentence led by the mark the card wears for
          it, so the two read as one fact; the refusal first, and the note after
          it where both are true. */}
      <Show when={saved()}>
        {(profile) => {
          // The card's own Log in, offered on the same accounts and beside the
          // sentence it is the fix for: the sign-out where a press found one,
          // and otherwise the note, which ends by saying to log in here.
          const offered = (): boolean =>
            loggable(profile()) && !loggedIn(profile());
          const logIn = (): JSX.Element => (
            <button
              type="button"
              class={`${styles.logIn!} secondary`}
              onClick={() => setLoggingIn(true)}
            >
              Log in
            </button>
          );

          return (
            <>
              <Show when={brokenReading(profile())}>
                {(why) => (
                  <div class={styles.finding}>
                    <ErrorLine>
                      <Icon of={faCircleExclamation} class={styles.trouble} />
                      {why()}
                    </ErrorLine>
                    <Show when={offered() && profile().broken === "SignedOut"}>
                      {logIn()}
                    </Show>
                  </div>
                )}
              </Show>
              <Show when={notLendable(profile())}>
                <div class={styles.finding}>
                  <Note>
                    <Icon of={faCircleInfo} class={styles.aside} />
                    {NOT_USABLE_AWAY}
                  </Note>
                  <Show when={offered() && profile().broken !== "SignedOut"}>
                    {logIn()}
                  </Show>
                </div>
              </Show>
              {/* Beside the sentences rather than inside them, as the card puts
                  its own beside the card. */}
              <Show when={loggingIn()}>
                <LoggingIn
                  profile={profile().id}
                  agentType={profile().account.agent_type}
                  called={summary(profile())}
                  close={() => setLoggingIn(false)}
                />
              </Show>
            </>
          );
        }}
      </Show>

      {/* And what a save over a Profile this device is not bound on leaves
          alone: its paths, which are another device's. The save and the
          removal are this device's own writes of the one record, which every
          device pulls (ADR-0028); the paths under it are not, which is the one
          thing about this form a reader cannot tell by looking at it. */}
      <Show when={saved()?.bound === false}>
        <p class={styles.athome}>
          This profile isn't bound on this device. Saving here changes it on
          every device. Its agent and the paths below are another device's, and
          can't be changed here.
        </p>
      </Show>

      {/* And the press that binds it here, which is how a profile whose
          devices are off or gone becomes this device's own account. Its own
          press rather than the save's, because the save is a write of the one
          record every device pulls and this is a write of this device's paths
          alone. */}
      <Show when={saved()?.bound === false ? saved() : undefined}>
        {(profile) => (
          <SetUpHere
            profile={profile()}
            done={() => {
              void queries.invalidateQueries({ queryKey: ["profiles"] });
              void queries.invalidateQueries({ queryKey: ["conversation"] });
            }}
          />
        )}
      </Show>

      {/* The blank form first, so that adding one never waits on a read it has
          no use for. Everything below it is about a Profile that is saved, and
          the fallback is what is left once the list has been read and has no
          such Profile in it. */}
      <Switch fallback={<Empty>That profile is gone.</Empty>}>
        <Match when={adding() || saved() !== undefined}>
          {/* The fields themselves, which are the same fields wherever a
              Profile is written: this pane sends them to the endpoint that
              belongs to the Profile it is about, and the onboarding wizard
              sends them to the create. */}
          <ProfileForm
            initial={initial}
            unbound={saved()?.bound === false}
            submit={adding() ? "Save" : "Save changes"}
            save={(profile) => {
              const which = props.profile;

              return which === "new"
                ? createProfile(profile)
                : editProfile(which, profile);
            }}
            saved={() => {
              void queries.invalidateQueries({ queryKey: ["profiles"] });
              // A rewritten profile is shown on whichever conversation chose
              // it, and whether one is ready to grill turns on what its
              // profiles are.
              void queries.invalidateQueries({ queryKey: ["conversation"] });
              props.done();
            }}
          />

          {/* The one press that is about a saved Profile rather than about what
              is typed into the form, and so belongs to no Profile that does not
              exist yet. The agent type used to be said here; it is picked in the
              form now, which is where a fact somebody can change belongs. */}
          <Show when={saved()}>
            {(profile) => (
              <section class={styles.standing}>
                <div class={styles.actions}>
                  <button
                    type="button"
                    class={styles.remove}
                    disabled={remove.isPending}
                    onClick={() => remove.mutate(profile().id)}
                  >
                    Remove
                  </button>
                </div>
                <Note>
                  Removes the profile from Verkstead. The account's files stay.
                </Note>

                {/* The one thing a removal can be refused for — a profile
                    another tab took away first — said here because here is
                    where the press was made. */}
                <Show when={refusedRemoval()}>
                  {(outcome) => (
                    <ErrorLine class={styles.failure}>
                      {PROFILE_REMOVAL_REFUSAL[outcome()]}
                    </ErrorLine>
                  )}
                </Show>
                <Show when={remove.isError}>
                  <ErrorLine class={styles.failure}>
                    The profile couldn't be removed. {remove.error?.message}
                  </ErrorLine>
                </Show>
              </section>
            )}
          </Show>
        </Match>

        <Match when={profiles.isPending}>
          <Empty>Reading the agent profiles…</Empty>
        </Match>
        <Match when={profiles.isError}>
          <ErrorLine>
            The agent profiles couldn't be read. {profiles.error?.message}
          </ErrorLine>
        </Match>
      </Switch>
    </>
  );
}

/// Setting a Profile that is bound only on other devices up on this one: the
/// paths its agent keeps an account at, on this machine, and the press that
/// binds them.
///
/// **Folded behind its button until it is wanted.** Most Profiles bound
/// elsewhere are run from a copy perfectly well, and a second set of path
/// fields open under the first would read as the form asking for them. The
/// press opens them, empty: the paths drawn above are another machine's, and
/// a directory on a Mac means nothing on a Windows box.
///
/// What a bind that was taken means is the caller's — the list read again, the
/// Profile now bound here, and this section gone with it.
function SetUpHere(props: {
  profile: ProfileEntry;
  done: () => void;
}): JSX.Element {
  const [open, setOpen] = createSignal(false);
  const [account, setAccount] = createSignal<ProfileAccount>(
    blank(props.profile.account.agent_type),
  );
  const [refused, setRefused] = createSignal<ProfileSaved | null>(null);

  const bind = useMutation(() => ({
    mutationFn: () => bindProfile(props.profile.id, account()),
    onSuccess: (outcome: ProfileSaved) => {
      if (outcome !== "Saved") {
        setRefused(outcome);
        return;
      }

      props.done();
    },
  }));

  /// The paths this profile's harness declares, which is what the form draws
  /// a field apiece for between the models and the buttons.
  const fields = (): HarnessPath[] =>
    harness(props.profile.account.agent_type)?.paths ?? [];

  return (
    <section class={styles.standing}>
      <Show
        when={open()}
        fallback={
          <>
            <div class={styles.actions}>
              <button
                type="button"
                class="secondary"
                onClick={() => setOpen(true)}
              >
                Set up on this device
              </button>
            </div>
            <Note>
              Use an account on this device for this profile, instead of a copy
              from another device.
            </Note>
          </>
        }
      >
        <form
          class={styles.form}
          onSubmit={(ev) => {
            ev.preventDefault();
            bind.mutate();
          }}
        >
          <For each={fields()}>
            {(field) => (
              <>
                <label for={`bind-${field.key}`}>{field.label}</label>
                <Note class={styles.fieldNote}>{purpose(field.purpose)}</Note>
                <PathField
                  id={`bind-${field.key}`}
                  dotfiles
                  files={field.file}
                  placeholder={field.placeholder}
                  value={path(account(), field.key)}
                  write={(value) => {
                    setAccount(written(account(), field.key, value));
                    setRefused(null);
                  }}
                />
              </>
            )}
          </For>

          <div class={styles.buttons}>
            <button type="submit" disabled={bind.isPending}>
              Set up on this device
            </button>
          </div>

          <Show when={refused()}>
            {(outcome) => (
              <ErrorLine class={styles.failure}>
                {profileRefusal(outcome())}
              </ErrorLine>
            )}
          </Show>
          <Show when={bind.isError}>
            <ErrorLine class={styles.failure}>
              The profile couldn't be set up on this device.{" "}
              {bind.error?.message}
            </ErrorLine>
          </Show>
        </form>
      </Show>
    </section>
  );
}

/// The fields a Profile is written in, wherever it is written.
///
/// Its own component because there are two places a Profile is made now: the
/// settings pane above, and the onboarding wizard's accounts step, where
/// somebody with no Profile at all has to be able to make one before the wizard
/// will let them past — see `setup/Accounts.tsx`. One form for both, because a
/// second set of fields would be a second opinion about what a Profile is, and
/// the refusals it draws are the server's either way.
///
/// What differs between the two is where a save goes and what a save that was
/// taken means, so both are the caller's: this holds what is typed, sends it,
/// and draws what came back.
export function ProfileForm(props: {
  /// What the fields start from, read on every render: the Profile being
  /// rewritten, or a blank one. Followed until somebody types, the way the
  /// credentials' fields follow theirs — it matters because a pane is built
  /// before the read that fills it lands.
  initial: () => ProfileEdit;

  /// What the button says, which is the one word that differs between adding
  /// one and rewriting one.
  submit: string;

  /// Where a save goes.
  save: (profile: ProfileEdit) => Promise<ProfileSaved>;

  /// And what a save that was taken means to whoever asked for it. A refusal
  /// never reaches here: it is about what is in the fields, and it is drawn
  /// under them.
  saved: () => void;

  /// Whether the Profile is one this device holds no binding of, whose agent
  /// and paths are therefore drawn read-only.
  ///
  /// A save over one writes the record alone and leaves its account as it
  /// was — the paths are another device's, and its harness is the shape every
  /// device's binding of it is in — so a field that took a change here would
  /// be a change the save then quietly drops.
  unbound?: boolean;
}): JSX.Element {
  // What has been typed, or `null` while nothing has.
  const [edited, setEdited] = createSignal<ProfileEdit | null>(null);
  const [refused, setRefused] = createSignal<ProfileSaved | null>(null);
  // What is in the field beside the picks: an id this build has not learned,
  // while it is being typed. Its own signal rather than one of the form's
  // fields, because it is not part of the profile until it is added.
  const [typing, setTyping] = createSignal("");
  // What the agent picker's radios are grouped under, so that two forms on one
  // page would be two groups rather than one.
  const id = createUniqueId();

  /// What is in the fields: what was typed, or what the caller started them
  /// with.
  const form = (): ProfileEdit => edited() ?? props.initial();

  /// The paths this profile's harness declares, which is what the form draws
  /// a field apiece for between the models and the buttons.
  const fields = (): HarnessPath[] =>
    harness(form().account.agent_type)?.paths ?? [];

  const save = useMutation(() => ({
    mutationFn: (profile: ProfileEdit) => props.save(profile),
    onSuccess: (outcome: ProfileSaved) => {
      if (outcome !== "Saved") {
        setRefused(outcome);
        return;
      }

      // The fields go back to whatever the caller starts them with, which is
      // what leaves a form that stays open — the wizard's — empty for the next
      // one rather than holding the Profile that has just been saved.
      setEdited(null);
      props.saved();
    },
  }));

  /// The name, typed into.
  ///
  /// An empty box is the null rather than the empty string: a profile may go
  /// unnamed, and *no name* is a thing to send rather than a name of no letters.
  const typedName = (value: string) => {
    setEdited({ ...form(), name: value === "" ? null : value });
    setRefused(null);
  };

  /// And one of the account's paths, whichever of them its type has.
  const typedPath = (key: string) => (value: string) => {
    setEdited({ ...form(), account: written(form().account, key, value) });
    setRefused(null);
  };

  /// And the agent type, which takes the account's paths with it: they are the
  /// old type's fields, and there is nothing in them the new type asked for.
  const pickedType = (agent_type: AgentType) => {
    if (props.unbound) {
      return;
    }

    setEdited({ ...form(), account: blank(agent_type) });
    setRefused(null);
  };

  /// What the harness lists for the account in the fields, where it is one
  /// with a listing — OpenCode — and an account this device holds: `opencode
  /// models`, run on this device against the home typed above. Which harnesses
  /// those are is the server's word, on the harness list — see
  /// `lists_its_models` on [`HarnessEntry`].
  ///
  /// Keyed by the account, so typing a home asks again and going back to one
  /// already asked about does not. Static, because nothing tells the page an
  /// account's models moved: a model newly pulled into a local server is there
  /// at the next page load.
  const listing = useReading(() => {
    const account = form().account;
    const its = harness(account.agent_type);

    return {
      queryKey: ["models", account],
      queryFn: () => listModels(account),
      freshness: "static" as const,
      enabled:
        !props.unbound &&
        (its?.lists_its_models ?? false) &&
        (its?.paths ?? []).every(
          (field) => path(account, field.key).trim() !== "",
        ),
    };
  });

  /// The ids the harness listed, or `undefined` where it listed nothing for
  /// the account in the fields — not asked, still asking, or refused.
  const listed = (): string[] | undefined => {
    const said = listing.data;

    return said && typeof said === "object" && "Listed" in said
      ? said.Listed
      : undefined;
  };

  /// The models the picked agent type can launch: the ticks the form offers of
  /// its own. What the harness listed, where it listed; otherwise the ones its
  /// harness declares.
  ///
  /// Filtered by the type the form is on rather than the whole list, because a
  /// model is one backend's — a Claude Code account cannot be launched on
  /// `grok-4.6`, and a tick for it would be an invitation to save a profile that
  /// cannot run. Picking another type therefore changes what is offered, the way
  /// it changes which account paths are asked for.
  const launchable = (): string[] =>
    listed() ?? offeredFor(form().account.agent_type).map((model) => model.id);

  /// What is said under the legend about the listing: that it is being asked
  /// for, why it could not be had, or that it came back empty. Nothing for a
  /// listing that came back with models, which the ticks already say.
  const listingNote = (): string | null => {
    const said = listing.data;
    const agent = harnessName(form().account.agent_type);

    if (listing.isFetching) {
      return `Asking ${agent} which models this account can run…`;
    }

    if (said && typeof said === "object" && "Refused" in said) {
      return said.Refused;
    }

    if (listed()?.length === 0) {
      return `${agent} lists no models for this account.`;
    }

    return null;
  };

  /// Every model the form draws a tick for: those, and any this profile carries
  /// that they do not cover — an id this build has never heard of, one saved
  /// while the field was free text, or one belonging to a backend this profile
  /// is no longer on.
  ///
  /// The profile's own after the offered ones rather than in the profile's own
  /// order, because the offered list stands in the same order on every profile
  /// and one that shuffled itself per profile would be a list nobody could scan.
  /// Drawn at all because a tick is how a model is taken *off* a profile: one
  /// the form hid would be one nobody could untick.
  const offered = (): string[] => [
    ...launchable(),
    ...form().models.filter((model) => !launchable().includes(model)),
  ];

  /// Whose model one of them is, where another harness declares it and the
  /// one the form is on does not.
  ///
  /// Which is the one thing a row of [`offered`] can be that nothing here put
  /// there. A profile carries the models it was saved with, so picking another
  /// backend leaves the models of the backend before it on the form — ticked,
  /// because unticking one is how it is taken off, and drawn for that reason
  /// rather than hidden. Nothing else on the form says a tick is not this
  /// account's, and what a tick like that saves is a pairing offered as
  /// runnable that the harness will refuse: `grok` started on `claude-fable-5`.
  ///
  /// `undefined` for every ordinary row and for an id no harness declares —
  /// the free-text way in is what that is, and a model nothing declares is not
  /// a model anything can say the backend of.
  const elsewhere = (model: string): AgentType | undefined =>
    launchable().includes(model)
      ? undefined
      : harnesses().find((entry) =>
          entry.models.some((declared) => declared.id === model),
        )?.id;

  /// A model ticked or unticked.
  ///
  /// A tick appends and nothing else moves, so a profile opened and saved with
  /// nothing touched sends back exactly the list it arrived with — order and
  /// all, whatever was typed into the field this replaces.
  const pick = (model: string, on: boolean) => {
    const models = form().models;
    setEdited({
      ...form(),
      models: on
        ? models.includes(model)
          ? models
          : [...models, model]
        : models.filter((listed) => listed !== model),
    });
    setRefused(null);
  };

  /// And an id typed into the field beside them, added as a pick of its own.
  ///
  /// Trimmed, this one being typed: a stray space would make an id no agent can
  /// be launched with. An empty field adds nothing.
  const add = () => {
    const model = typing().trim();
    if (model !== "") {
      pick(model, true);
      setTyping("");
    }
  };

  const submit = (ev: SubmitEvent) => {
    ev.preventDefault();
    save.mutate(form());
  };

  return (
    <form class={styles.form} onSubmit={submit}>
      {/* Which agent this account is for, first, over the fields it decides:
          picking another type is asking for that type's own paths, so what
          is under this changes with it and nothing typed for the old one
          is carried across.

          A segmented control of the harnesses rather than a dropdown,
          because they are few and each is known by its brand mark at a
          glance: radios under one legend, the mark and the name in each,
          the chosen one raised. A profile of a harness this server has not
          got reads as none of them chosen, which is the honest reading of
          a row that is not on offer. Its account is untouched by that:
          what the form sends is what was read back, until another harness
          is picked. */}
      <fieldset class={styles.agents} disabled={props.unbound}>
        <legend>Agent</legend>

        <div class={styles.segments}>
          <For each={harnesses().map((entry) => entry.id)}>
            {(agent_type) => (
              <label
                class={styles.segment}
                onClick={rowPress(() => {
                  // Pressing the chosen one again is not asking for its
                  // fields to be emptied.
                  if (form().account.agent_type !== agent_type) {
                    pickedType(agent_type);
                  }
                })}
              >
                <input
                  type="radio"
                  name={`${id}-agent_type`}
                  value={agent_type}
                  checked={form().account.agent_type === agent_type}
                  disabled={props.unbound}
                  onChange={() => pickedType(agent_type)}
                />
                <HarnessMark of={agent_type} class={styles.segmentMark} />
                {harnessName(agent_type)}
              </label>
            )}
          </For>
        </div>
      </fieldset>

      {/* Left empty where there is nothing to tell apart, which is the
          ordinary case: one account per agent, read by the agent's own
          mark and the model beside it. An agent takes one such profile,
          and the second of them is refused until it is named. */}
      <label for="profile-name">Name</label>
      <Note class={styles.fieldNote}>
        Only needed to tell two accounts of one agent apart.
      </Note>
      <input
        id="profile-name"
        type="text"
        autocapitalize="off"
        autocorrect="off"
        spellcheck={false}
        placeholder="work"
        value={form().name ?? ""}
        onInput={(ev) => typedName(ev.currentTarget.value)}
      />

      {/* The account, as the paths its harness declares: the fields come
          off the harness list rather than being written here, so a harness
          arriving brings its own. */}
      <For each={fields()}>
        {(field) => (
          <>
            <label for={`profile-${field.key}`}>{field.label}</label>
            <Note class={styles.fieldNote}>{purpose(field.purpose)}</Note>
            {/* Browsed or typed, which the form cannot tell apart and has
                no reason to: what Save sends is whatever the box holds,
                and the server's answer about it is unchanged. Anywhere
                the server can read, because an account may be anywhere —
                and showing the dotfiles these fields exist to point at,
                with the files as well where the field names one. */}
            <Show
              when={!props.unbound}
              fallback={
                <input
                  id={`profile-${field.key}`}
                  type="text"
                  readOnly
                  value={path(form().account, field.key)}
                />
              }
            >
              <PathField
                id={`profile-${field.key}`}
                dotfiles
                files={field.file}
                placeholder={field.placeholder}
                value={path(form().account, field.key)}
                write={typedPath(field.key)}
              />
            </Show>
          </>
        )}
      </For>

      {/* Picked rather than typed, and no default among them: the list
          says what this account can launch, and which of them a session
          runs is picked when the session is set up.

          A fieldset with a legend rather than a label, because this is one
          question with several answers and a `<label for>` names one
          control. Each answer is a chip — a checkbox inside a label, the
          box hidden and the chip drawn ticked in the ember instead — with
          the id it stands for as the chip's title, for whoever is
          checking what a session will be launched with. */}
      <fieldset class={styles.models}>
        <legend>Models</legend>
        <Show when={listingNote()}>
          {(said) => <Note class={styles.fieldNote}>{said()}</Note>}
        </Show>

        <ul class={styles.picks}>
          <For each={offered()}>
            {(model) => (
              <li>
                {/* Pressed as a chip — see `rowPress`, and the press a label
                    stops forwarding once a hand has slid. */}
                <label
                  class={styles.chip}
                  title={known(model) ? model : undefined}
                  onClick={rowPress(() =>
                    pick(model, !form().models.includes(model)),
                  )}
                >
                  <input
                    type="checkbox"
                    checked={form().models.includes(model)}
                    onChange={(ev) => pick(model, ev.currentTarget.checked)}
                  />
                  {prettify(model)}
                  {/* And whose it is, where it is not this account's:
                      inside the label, because it is about the tick — a
                      reader who cannot see the chip hears it as part of
                      what they are ticking. */}
                  <Show when={elsewhere(model)}>
                    {(agent) => (
                      <span class={styles.elsewhere}>
                        {harnessName(agent())}'s model, which this account can't
                        launch
                      </span>
                    )}
                  </Show>
                </label>
              </li>
            )}
          </For>
        </ul>

        {/* The way past the list. It goes stale the week another model
            ships, and a profile that could not be given the new one until
            Verkstead was rebuilt would be a form standing in front of the
            work. What is added here is a pick like any other: it joins the
            chips above, ticked, and unticking it takes it away again. */}
        <label for="profile-model">Another model id</label>
        <div class={styles.byHand}>
          <input
            id="profile-model"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck={false}
            placeholder="claude-opus-6"
            value={typing()}
            onInput={(ev) => setTyping(ev.currentTarget.value)}
            // Return adds the id rather than saving the profile, which is
            // what a return in a text field does to a form left alone.
            onKeyDown={(ev) => {
              if (ev.key === "Enter") {
                ev.preventDefault();
                add();
              }
            }}
          />
          <button type="button" disabled={typing().trim() === ""} onClick={add}>
            Add
          </button>
        </div>
      </fieldset>

      {/* The memory switch, for every agent type alike: whether a session is
          given the account's memory and transcripts, or starts with an empty
          store of its own. Drawn under the account because it is about what
          of the account a session is given. */}
      <div class={styles.memory}>
        <Check
          label="Enable agent memory"
          on={form().memory}
          flip={(memory) => {
            setEdited({ ...form(), memory });
            setRefused(null);
          }}
        />
      </div>

      <div class={styles.buttons}>
        <button type="submit" disabled={save.isPending}>
          {props.submit}
        </button>
      </div>

      <Show when={refused()}>
        {(outcome) => (
          <ErrorLine class={styles.failure}>
            {profileRefusal(outcome())}
          </ErrorLine>
        )}
      </Show>
      {/* A server that could not answer at all, which is the one thing
          here that is an error rather than an outcome. */}
      <Show when={save.isError}>
        <ErrorLine class={styles.failure}>
          The profile couldn't be saved. {save.error?.message}
        </ErrorLine>
      </Show>
    </form>
  );
}

//! Everything the human configures, on the same three panes the workbench
//! stands on: the conversations down the left, the settings themselves in the
//! middle, and whatever of them is being rewritten in the details pane beside
//! it.
//!
//! One page rather than three, because all of it is the same kind of thing —
//! settled once, and then left alone for weeks. Three pages meant three trips
//! out of the workbench to set a machine up, and a sidebar naming each of them;
//! folded together they are sections of one pane, read down in the order a
//! fresh install needs them: everything git is told first, because without the
//! token and the author nothing a session does with a Repo can be pushed, then
//! the devices this workbench is one of and what each of them is configured as,
//! then the one text every
//! session is given, then the MCP servers a Conversation may attach, then how
//! much of the machine Verkstead helps itself to, then what becomes of a
//! Conversation once it is archived, then whether this machine can be reached
//! from a phone, then what it has installed beyond the wizard's checks (on a
//! machine that can have anything there), and last the Agent Profiles, the
//! Repos a Conversation is settled against and the Plugins installed.
//!
//! **What a session's sandbox holds is no longer among them** (ADR-0033). It
//! was a section of its own between the devices and the instructions — the
//! build caches and the binds under one head, with the Memory Ceiling beside
//! them for a while — and every part of it is a fact about one machine, so each
//! is drawn on that machine's tab of the Devices section now. The section is
//! gone whole rather than left as a rump: there was nothing cluster-wide in it
//! to keep.
//!
//! **And one section above all of those that is not the server's at all**: what
//! the desktop app does about its own window, drawn only where the page is being
//! read inside that app and nothing whatever in a browser or on a phone. It
//! stands at the top because it is about the window in front of the human rather
//! than about anything Verkstead was told, which is the first thing somebody who
//! has just installed the app is looking for — see `Desktop.tsx`.
//!
//! The conversations pane rides along because it is the app's navigation rather
//! than the workbench's furniture: configuring a machine is something done
//! *while* work is going on, and a page that took the list away made the human
//! leave the settings to see whether anything had moved. It is the same
//! component the workbench draws, so the gear at its head, the way to start a
//! Conversation and the archived switch at its foot all come with it — and the
//! gear reads as open, this being the pane it opens.
//!
//! Which level a narrow window is showing is this page's, as it is the
//! workbench's: the walk is settings → detail, one pane at a time beside the
//! collapsed list, and the details pane's way back out is drawn by its own head
//! and hidden by the frame wherever the settings are already on screen. The
//! settings themselves have no way back: the conversations are beside them at
//! every width, and leaving the settings is pressing one of them.
//!
//! What the details pane is showing has a path of its own under `/settings`, the
//! way a Conversation's panes have one under the Conversation — see
//! `openings.ts`. Entering the settings pushes and changing which detail is open
//! replaces, so Back from a details pane leaves the settings rather than walking
//! back through every one of them that was looked at.
//!
//! The two switches that are about this device and this server rather than
//! about any one Conversation come with the Repos they were on — whether the
//! phone is told about a Question Set, and whether a newer Verkstead has been
//! released. Both belong here for the same reason everything else does, and
//! neither is a card: the switch is one control and the banner asks for nothing.

import { Route, useLocation, useNavigate } from "@solidjs/router";
import { Match, Switch, createMemo, createSignal, type JSX } from "solid-js";

import { Panes, PaneSticky, type Pane } from "../Panes";
import type { ComponentsView } from "../api/types";
import { ProfileList, ProfilePane } from "../profiles/ProfileList";
import { Notifications } from "../push/Notifications";
import { ReposCard, ReposPane } from "../repos/RepoList";
import { UpdateNotice } from "../update/UpdateNotice";
import { Conversations } from "../workbench/Conversations";
import { PaneHead } from "../workbench/PaneHead";
import { pathOf } from "../workbench/openings";
import { AtOnceCard, AtOncePane } from "./AtOnce";
import { CleanupCard, CleanupPane } from "./Cleanup";
import { ComponentsCard, ComponentsPane, useComponents } from "./Components";
import { DevicesCard, DevicesPane } from "./Devices";
import { PluginSettingsPane } from "./PluginSettings";
import { PluginsCard, PluginsPane } from "./Plugins";
import { DesktopCard, DesktopPane } from "./Desktop";
import { GitCard, GitPane } from "./Git";
import { InstructionsCard, InstructionsPane } from "./Instructions";
import { McpServersCard, McpServersPane } from "./McpServers";
import { RemoteCard, RemotePane } from "./Remote";
import { bridge } from "./bridge";
import {
  SETTINGS,
  WORDS,
  deviceOpened,
  openingAt,
  opensDevice,
  opensPlugin,
  opensProfile,
  pathTo,
  pluginOpened,
  profileOpened,
  type Opening,
} from "./openings";
import styles from "./SettingsPage.module.css";

/// Every details pane of this page, as the routes that reach one.
///
/// Declared here rather than in `App.tsx` because they are this page's own
/// arithmetic: what a pane is reached at is [`pathTo`]'s answer, and a route
/// table written somewhere else is a second opinion about it — one that agreed
/// with this page for as long as somebody remembered to keep the two in step,
/// and then quietly stopped. That is what happened to the share viewer: card,
/// pane and path all in hand, and *No such page* at the end of it, because a
/// nested route with no matching child falls to the app's catch-all.
///
/// So the ones named by a word are written from [`WORDS`], which is what
/// [`openingAt`] reads a path against — a section added there arrives with the
/// route that reaches it. The one named by an id keeps its own line: what
/// stands in that segment is an id or the word `new`, and no id the server
/// issues is `new`.
///
/// The leaves draw nothing. What they are is what the path says, and this page
/// reads that off the URL — they are here so the parent route matches, and so
/// that pressing a card does not take the middle pane down with it.
///
/// A plain function rather than a component: the router reads the routes out of
/// the JSX handed to it rather than out of anything a component renders, so this
/// is called where they are written.
export function panes(): JSX.Element {
  return (
    <>
      <Route path="/" />
      {WORDS.map((word) => (
        <Route path={`/${word}`} />
      ))}
      {/* The one pane named by an id, the Repos' having gone: the blank form
          rides in the same segment an id does, as `/settings/profiles/new`. */}
      <Route path="/profiles/:profile" />
      {/* And a Plugin's settings pane, under the Plugins pane's word. */}
      <Route path="/plugins/:plugin" />
      {/* And one device's tab of the Devices pane, under that pane's word for
          the same reason: it is the same pane, asked about one of the things
          on it. */}
      <Route path="/devices/:device" />
    </>
  );
}

/// What a path says is open, of the sections this page actually has.
///
/// Two of them are not always there: the Desktop section is drawn only where the
/// page is being read inside the desktop app, so `/settings/desktop` names
/// nothing in a browser — and the Components section only on a machine that can
/// have an Annex, so `/settings/components` names nothing anywhere else. A path
/// naming a pane this build does not have leaves the details bare, which is
/// what `openings.ts` says every one of them comes to. The URL is left alone:
/// it is a record of what was picked rather than a promise that it is still
/// there.
///
/// Read here rather than in `openings.ts`, because the two are different kinds
/// of question: where a pane stands is arithmetic over a path, and which
/// sections exist is a fact about the window the page is drawn in. And it is
/// read here rather than left to the section's own two halves drawing nothing,
/// because what a narrow window does on a cold load hangs off it: an opening
/// nothing draws would walk the human into a details pane with no way back out
/// of it, that way back being the pane's own head.
function drawn(
  opening: Opening | null,
  components: ComponentsView | undefined,
): Opening | null {
  if (opening === "desktop" && bridge() === null) {
    return null;
  }

  // And the Components section, which is drawn only on a machine the server
  // says can have one. Until it has said, the pane stands and reads the machine.
  if (opening === "components" && components?.annex === null) {
    return null;
  }

  return opening;
}

/// The settings page, whole.
export function SettingsPage(): JSX.Element {
  const navigate = useNavigate();
  const where = useLocation();

  /// What the details pane is showing, read off the path rather than held
  /// beside it, so there is one account of what is open.
  const components = useComponents();
  const opening = createMemo(() =>
    drawn(openingAt(where.pathname), components.data),
  );

  /// Which level a narrow window is showing. The settings themselves when the
  /// page is entered, and the details straight away where the path names one —
  /// which is a cold load of a details pane, a reload or a link somebody kept.
  ///
  /// Read once, at the moment the page is built, rather than followed: what
  /// moves it afterwards is the human pressing a card or a way back, and a page
  /// that recomputed it from the URL would carry them into the details pane
  /// every time one was opened on a wide window.
  const [pane, setPane] = createSignal<Pane>(
    opening() === null ? "middle" : "details",
  );

  /// Opening a details pane, which is a navigation to where that pane stands
  /// and a walk into it on a narrow window.
  ///
  /// It replaces rather than pushes: the details of the settings are places in a
  /// page rather than pages, so walking between them should not have to be
  /// walked back out of one at a time. What Back leaves is the settings.
  const select = (open: Opening) => {
    navigate(pathTo(open), { replace: true });
    setPane("details");
  };

  /// And a details pane spending itself, which is what a Profile saved or
  /// removed leaves behind: the pane was asked about something that is settled
  /// now, so the settings are what stands after it and the cards there are what
  /// say the work landed.
  ///
  /// Replacing for the reason opening one does, and over the entry opening one
  /// already wrote: the settings keep the single history entry they were entered
  /// on, whatever was opened and shut inside them.
  const shut = () => {
    navigate(SETTINGS, { replace: true });
    setPane("middle");
  };

  return (
    <Panes
      pane={pane()}
      middleLabel="Settings"
      conversations={
        <Conversations
          selected=""
          device={null}
          open={(id, whose) => navigate(pathOf(id, whose))}
        />
      }
      middle={
        <Settings opening={opening()} select={select} />
      }
      details={
        <Details
          opening={opening()}
          select={select}
          back={() => setPane("middle")}
          done={shut}
        />
      }
    />
  );
}

/// The middle pane: everything the human configures, in the order a fresh
/// install needs it.
function Settings(props: {
  /// What the details pane is showing, which is what says which card is open.
  opening: Opening | null;
  /// And how to change it.
  select: (opening: Opening) => void;
}): JSX.Element {
  return (
    <>
      {/* The switch on the head's line rather than in a section of its own:
          whether this device is told about a Question Set is one switch, and a
          switch is small enough to live in the space the title was leaving
          empty anyway. */}
      <PaneSticky>
        <PaneHead title="Settings">
          <Notifications />
        </PaneHead>
      </PaneSticky>

      <div class={styles.settings}>
        {/* Under the head and above everything else: it is about the server the
            whole page came from rather than about anything on it, and it asks
            for nothing — so it is read on the way past, once. Drawn only when
            there is a release waiting; this is nothing at all the rest of the
            time. */}
        <UpdateNotice />

        {/* At the top of the lot, and drawn only inside the desktop app: it is
            the one section here that is about the window the page is being read
            in rather than about anything Verkstead was told, so it is what
            somebody who has just opened the app is looking at. In a browser and
            on a phone it draws nothing at all — there is no bridge on the window
            to read it over — and the order below is what the page has always
            been. See `Desktop.tsx`. */}
        <DesktopCard
          open={props.opening === "desktop"}
          press={() => props.select("desktop")}
        />
        <GitCard
          open={props.opening === "git"}
          press={() => props.select("git")}
        />
        {/* And the devices this workbench is one of, which is the third thing
            read down this page: what Verkstead *is* before anything of what it
            was told — one machine, or one of a cluster — and where linking
            another is reached from. A section of its own rather than the third
            section of Remote Access (ADR-0033), because the list has grown and
            each device's own configuration is on its tab — what a session runs
            inside beyond its own worktree, which was a section of its own under
            this one until that pane moved here whole. So the warnings that card
            said are on this one's line, for this device alone. See
            `Devices.tsx`. */}
        <DevicesCard
          open={
            props.opening === "devices" || deviceOpened(props.opening) !== null
          }
          press={() => props.select("devices")}
        />
        {/* And under it, the other thing a session is handed before it has done
            anything: the one text every session is given, whatever agent its
            Profile runs. It reads beside the devices for the reason the sandbox
            read beside the git section — both are about what a session starts
            with rather than about what any Conversation is settled against —
            and above the Cleanup, because it is a setting somebody comes back
            to rather than one they read once. */}
        <InstructionsCard
          open={props.opening === "instructions"}
          press={() => props.select("instructions")}
        />
        {/* And what a session is handed beyond that, where its Conversation
            asked for it: the MCP servers declared for this installation. It
            reads under the instructions because both are about what a session
            starts with rather than about what a Conversation is settled
            against — and because what is declared here is what the Attach
            button on a Brief offers. */}
        <McpServersCard
          open={props.opening === "mcp-servers"}
          press={() => props.select("mcp-servers")}
        />
        {/* And whether a roadmap's stages are worked side by side or one after
            another. Under the four above because those are about what a session
            is given and this is about when one runs — and above the Cleanup,
            because it is a setting about the work rather than about what becomes
            of the record of it. The one switch of it now (ADR-0033): how many
            run at once is each device's own number, on its tab in the Devices
            section, and this pane carries the line that points there. */}
        <AtOnceCard
          open={props.opening === "scheduling"}
          press={() => props.select("scheduling")}
        />
        {/* And what becomes of a Conversation once the human has archived it:
            the trim that takes its bulk, and the delete that takes the whole of
            it. Under the two above because it is the setting nobody has to read
            — and the one section on this page about the record rather than
            about the machine it is kept on. */}
        <CleanupCard
          open={props.opening === "cleanup"}
          press={() => props.select("cleanup")}
        />
        {/* And whether a phone can reach the workbench at all, which is a
            reading of this machine rather than anything Verkstead was told —
            as the two sections beside it are. Under the settings and above the
            lists,
            because it belongs with what is true of the machine rather than with
            what a Conversation is settled against — and because this is where
            the banner on the first grilling sends somebody. */}
        <RemoteCard
          open={props.opening === "remote"}
          press={() => props.select("remote")}
        />
        {/* And what Verkstead has installed onto this machine beyond what the
            wizard checks: the Annex's row today, and the place a harness added
            later will live. Beside Remote access, because both are about what
            this machine is doing rather than what Verkstead was told — and drawn
            only on a machine that can have the row, so everywhere else the order
            is what it always was. See `Components.tsx`. */}
        <ComponentsCard
          open={props.opening === "components"}
          press={() => props.select("components")}
        />
        {/* Told which of its own things is open rather than the whole opening:
            where a Profile's pane stands is this page's arithmetic, and a
            section that knew the settings' paths would be a second opinion
            about them. */}
        <ProfileList
          opening={profileOpened(props.opening)}
          open={(id) => props.select(opensProfile(id))}
          add={() => props.select(opensProfile("new"))}
        />
        {/* And which repositories Verkstead may work in, as a count over the
            pane that lists them. A card like the settings above it rather than
            a list of cards: what there is to read about a Repo is its name, and
            what there is to do about one is take it off the registry. */}
        <ReposCard
          open={props.opening === "repos"}
          press={() => props.select("repos")}
        />
        {/* And at the foot, beside the Agent Profiles and the Repos, the other
            list of things Verkstead runs on: the Plugins installed, Installed
            above Built-in. See `Plugins.tsx`. */}
        <PluginsCard
          open={
            props.opening === "plugins" || pluginOpened(props.opening) !== null
          }
          press={() => props.select("plugins")}
        />
      </div>
    </>
  );
}

/// The details pane: whatever the settings have open, and bare paper where
/// nothing is.
function Details(props: {
  opening: Opening | null;
  /// Opening another details pane from inside this one, which is what the
  /// Annex's row on the Devices list does: the same navigation a card makes.
  select: (opening: Opening) => void;
  /// The way back out to the settings, which is a change of level rather than a
  /// navigation: what is open stays open, and the URL goes on saying so.
  back: () => void;
  /// And the way out of a pane that has spent itself, which is a navigation.
  done: () => void;
}): JSX.Element {
  /// Which Profile the pane is about, as something to key on: a new object each
  /// time it really changes, and the same one for as long as it does not.
  ///
  /// The pane stands inside a `keyed` Match over it, so opening another Profile
  /// tears the form down and builds it again from nothing. Without the key the
  /// component would be kept and only its prop changed, and whatever had been
  /// typed into the last Profile's form would go on standing in this one's.
  ///
  /// An object rather than the value itself, because an id of nothing but digits
  /// is no use as a condition: the first Profile the server ever issued would
  /// read as nothing being open at all.
  const profile = createMemo(() => {
    const one = profileOpened(props.opening);
    return one === null ? null : { which: one };
  });

  /// And which Plugin, keyed the same way, so opening another builds its form
  /// again from nothing.
  const plugin = createMemo(() => {
    const one = pluginOpened(props.opening);
    return one === null ? null : { uuid: one };
  });

  return (
    <Switch>
      <Match when={props.opening === "desktop"}>
        <DesktopPane back={props.back} />
      </Match>
      <Match when={props.opening === "git"}>
        <GitPane back={props.back} />
      </Match>
      <Match when={props.opening === "instructions"}>
        <InstructionsPane back={props.back} />
      </Match>
      <Match when={props.opening === "mcp-servers"}>
        <McpServersPane back={props.back} />
      </Match>
      <Match when={props.opening === "scheduling"}>
        {/* And the way through to where the numbers went, which is the same
            navigation a card makes: the pane says how many run at once is each
            device's own, and the word is what opens that section. */}
        <AtOncePane back={props.back} devices={() => props.select("devices")} />
      </Match>
      <Match when={props.opening === "cleanup"}>
        <CleanupPane back={props.back} />
      </Match>
      <Match when={props.opening === "remote"}>
        <RemotePane back={props.back} />
      </Match>
      {/* The word and a device's id are one pane: which tab is showing is read
          off the path, the way this page reads which pane is open off its own,
          and handed in rather than held beside it — so a link kept to a tab
          opens that tab, and nothing else has a say in which is showing. A
          segment naming no device of this cluster is the pane's own question,
          answered by showing this device's tab and leaving the URL as it was. */}
      <Match
        when={
          props.opening === "devices" || deviceOpened(props.opening) !== null
        }
      >
        <DevicesPane
          back={props.back}
          showing={deviceOpened(props.opening)}
          show={(device) => props.select(opensDevice(device))}
          components={() => props.select("components")}
        />
      </Match>
      <Match when={props.opening === "components"}>
        <ComponentsPane back={props.back} />
      </Match>
      <Match when={props.opening === "repos"}>
        <ReposPane back={props.back} />
      </Match>
      <Match when={props.opening === "plugins"}>
        <PluginsPane
          back={props.back}
          open={(uuid) => props.select(opensPlugin(uuid))}
        />
      </Match>
      <Match when={plugin()} keyed>
        {(open) => (
          <PluginSettingsPane
            plugin={open.uuid}
            back={() => props.select("plugins")}
          />
        )}
      </Match>
      <Match when={profile()} keyed>
        {(open) => (
          <ProfilePane
            profile={open.which}
            back={props.back}
            done={props.done}
          />
        )}
      </Match>
    </Switch>
  );
}

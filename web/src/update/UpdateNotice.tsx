//! The Update Notice: the banner above the Repo list, saying that a newer
//! Verkstead has been released than the one serving the page.
//!
//! It informs, and on a desktop install it also carries this device's Update
//! (CONTEXT.md, ADR-0027): the same press as the Devices row's, through the
//! same card asking *Update wolf?* first, so nothing is installed until that
//! card's Update. Everywhere else — the NixOS module, a checkout, a bare
//! binary, or a desktop install with an Update already going — the link to
//! the instructions is what it offers.
//!
//! And where a member's row offers Update, it carries **Update all** beside
//! either: every such member told at once, and this device last, through a
//! card naming them all — see [`useUpdateAll`]. Nor can it be dismissed: it
//! stands until the server is updated, at which point the server stops saying
//! there is anything to update to and the banner goes with it.
//!
//! Everything but a release waiting is drawn as nothing at all — a server that
//! is current, one that could not find out, and the moment before either has
//! been said. A page that cannot reach the endpoint is the Repo list exactly
//! as it was.

import type { JSX } from "solid-js";
import { Show } from "solid-js";

import { updateNotice } from "../api/client";
import { useDevices } from "../devices";
import { useReading } from "../freshness";
import { ErrorLine } from "../notices";
import { useThisUpdate, useUpdateAll } from "../settings/Devices";
import styles from "./UpdateNotice.module.css";

/// Where the human is told how to update: the README's own section, which is
/// the one place the instructions are kept current.
const UPDATING = "https://github.com/tobico/verkstead#updating";

/// How often the open page asks whether a release has appeared, in milliseconds.
///
/// Hourly, and on an interval where everything else on the page is read on
/// being told to: a release is the one thing here nothing announces, and it is
/// also the one thing nobody is waiting on. The server polls GitHub once a day
/// and holds the verdict, so asking oftener would only be reading the same
/// memory again.
const REFRESH = 60 * 60 * 1000;

/// The banner, when there is a release to name.
export function UpdateNotice(): JSX.Element {
  const notice = useReading(() => ({
    queryKey: ["update"],
    queryFn: updateNotice,
    refetchInterval: REFRESH,
    // Coming back to the Repo list from somewhere else is not new information
    // about what has been released, so a fresh mount reads what the last one
    // learned. Which is a staleness and not the freshness below: a Nudge
    // invalidates this either way, and an hour is what a *mount* is worth.
    staleTime: REFRESH,

    // Merged, and keyed by the version because that is the whole of what the
    // payload says: a server that has learned nothing new answers with the
    // same version, and the banner is then left exactly as it stands.
    freshness: { reconcile: "version" },
  }));

  // The version waiting, and `null` for every other answer there is — including
  // the ones that are not answers: a request in flight and one that failed.
  const version = (): string | null => {
    const said = notice.data;
    return said && said !== "Current" ? said.Available.version : null;
  };

  // This device's own Update, offered where its row offers it: an install
  // that updates itself, behind the release, with no Update already going.
  const devices = useDevices();
  const update = useThisUpdate(devices);

  // And Update all, where it has a member to update.
  const all = useUpdateAll(devices);

  return (
    <Show when={version()}>
      {(version) => (
        <aside class={styles.notice}>
          <span>Verkstead {version()} has been released.</span>
          <Show
            // Not beside an Update all going, which updates this device last
            // itself.
            when={update.offered() && !all.going()}
            fallback={
              // Out to the README rather than over the page: the human is in
              // the middle of settling what Verkstead may touch, and reading
              // how to update should not be leaving it.
              <a href={UPDATING} target="_blank" rel="noreferrer">
                How to update →
              </a>
            }
          >
            <button
              type="button"
              disabled={update.press.isPending}
              onClick={() => update.ask()}
            >
              Update
            </button>
          </Show>
          <Show when={all.offered()}>
            <button
              type="button"
              disabled={all.press.isPending}
              onClick={() => all.ask()}
            >
              Update all
            </button>
          </Show>
          <Show when={update.press.isError}>
            <ErrorLine class={styles.failure}>
              This device couldn't be updated. {update.press.error?.message}
            </ErrorLine>
          </Show>
          <Show when={all.press.isError}>
            <ErrorLine class={styles.failure}>
              The devices couldn't be updated. {all.press.error?.message}
            </ErrorLine>
          </Show>
          {update.card}
          {all.card}
        </aside>
      )}
    </Show>
  );
}

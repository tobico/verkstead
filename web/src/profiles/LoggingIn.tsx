//! A Profile's login, run by the server and drawn here (ADR-0022): the address
//! to log in at, and a box for the code that page hands back.
//!
//! **The server runs it, so any device can finish it.** `claude auth login`, or
//! the Antigravity CLI's own sign-in, runs in the Profile's own sandbox on the machine the account is at home on,
//! and what this modal does is show what it printed and hand it what was
//! pasted. The page that hands back the code can be opened on a phone while the
//! modal is open on a laptop, or the other way round.
//!
//! **One login per Profile.** A second device opening the modal joins the one
//! running and is shown the same address — see `crate::logins` on the server.
//! Each modal names itself as it opens, so that the server can tell which
//! device closed it: the login is killed when the last one does.
//!
//! **Which is why this card holds its backdrop.** Every other modal a press
//! opened closes on a press away from it, and this is the one where that press
//! is somebody coming back rather than leaving: they were sent to another
//! window for the code, and the click that returns to Verkstead to paste it
//! lands on the backdrop. Closing there would kill the login they had just
//! finished — so `hold` on [`Modal`] turns that one way out off, Escape still
//! takes the card back, and every state of this card carries a press of its
//! own.

import {
  Match,
  Show,
  Switch,
  createSignal,
  createUniqueId,
  onCleanup,
  onMount,
} from "solid-js";
import type { JSX } from "solid-js";

import { useMutation, useQueryClient } from "@tanstack/solid-query";

import { Copy } from "../Copy";
import { Modal } from "../Modal";
import {
  closeLogin,
  loadLogin,
  openLogin,
  sendLoginCode,
} from "../api/client";
import type { AgentType, LoginState } from "../api/types";
import { useReading } from "../freshness";
import { harness as harnessOf } from "../harnesses";
import { mintedUuid } from "../minted";
import styles from "./LoggingIn.module.css";

/// The way out of a state with nothing else to press.
///
/// The backdrop being held — see the module note — a state that drew no button
/// would be one the human could only leave by the Escape key, which is no way
/// out at all on the phone this is as likely to be read on. Cancel does what
/// the Waiting state's does: closes the card, and the login with it.
function Out(props: { close: () => void }): JSX.Element {
  return (
    <div class={styles.out}>
      <button type="button" class="secondary" onClick={() => props.close()}>
        Cancel
      </button>
    </div>
  );
}

/// The modal, open over `profile` for as long as it is mounted.
export function LoggingIn(props: {
  profile: string;
  /// What the Profile runs, which the modal names.
  agentType: AgentType;
  /// What the human asked to be called — the card's own reading.
  called: string;
  close: () => void;
}): JSX.Element {
  const queries = useQueryClient();
  const id = createUniqueId();

  // This modal's own name for itself — see the module note. Minted the way the
  // page mints every uuid of its own, which is not `crypto.randomUUID`: see
  // `minted.ts`, and the workbench a phone reaches over plain HTTP, where that
  // call is not there to make.
  const viewer = mintedUuid();
  const key = () => ["login", props.profile] as const;

  const settled = (state: LoginState) => queries.setQueryData(key(), state);

  const open = useMutation(() => ({
    mutationFn: () => openLogin(props.profile, viewer),
    onSuccess: settled,
  }));

  // Read only once this device's open has been answered: a read racing it
  // could bring back the last login's ending over the one just started.
  const login = useReading(() => ({
    queryKey: key(),
    queryFn: () => loadLogin(props.profile),
    freshness: { reconcile: "state" },
    enabled: open.isSuccess,
  }));

  const [code, setCode] = createSignal("");

  // The box is emptied once a code is handed over: one the harness refuses
  // comes back as a word above the box, and the next is pasted into an empty
  // one.
  const send = useMutation(() => ({
    mutationFn: (code: string) => sendLoginCode(props.profile, code),
    onSuccess: (state: LoginState) => {
      setCode("");
      settled(state);
    },
  }));

  onMount(() => open.mutate());

  // Whichever way the modal goes — a press, Escape, the page moving on — the
  // server is told this device is no longer looking.
  onCleanup(() => {
    void closeLogin(props.profile, viewer).catch(() => {});
  });

  // What the modal calls the harness it logs in: the short name the server's
  // own words about the login use too, which the harness list carries for the
  // harnesses whose login it runs.
  const harness = (): string =>
    harnessOf(props.agentType)?.login ?? "the agent";

  const state = (): LoginState | null =>
    login.data ?? open.data ?? null;

  const refusal = (): string | null =>
    (open.error ?? send.error)?.message ?? null;

  return (
    <Modal class={styles.login!} open hold close={props.close} labelledBy={id}>
      <p id={id} class={styles.title}>
        Log in to {harness()} for {props.called}
      </p>

      {/* The fallback is what shows before the server has answered the open,
          and what is left when that open fails and the refusal below is the
          whole of the news: both want a way out. Only the first of the two is
          a start, though — said over a refusal, *Starting* is the card
          claiming the very thing the sentence under it says never happened. */}
      <Switch
        fallback={
          <>
            <Show when={!open.isError}>
              <p class={styles.said}>Starting {harness()}…</p>
            </Show>
            <Out close={props.close} />
          </>
        }
      >
        <Match
          when={((s) => (s?.state === "Waiting" ? s : null))(state())}
        >
          {(waiting) => (
            <form
              class={styles.steps}
              onSubmit={(event) => {
                event.preventDefault();

                if (code().trim() !== "") {
                  send.mutate(code());
                }
              }}
            >
              <Show when={waiting().refused}>
                {(why) => <p class={styles.refused}>{why()}</p>}
              </Show>
              <p class={styles.said}>
                1. Open this page and log in. It gives you a code.
              </p>
              <p class={styles.address}>
                <a href={waiting().url} target="_blank" rel="noreferrer">
                  {waiting().url}
                </a>
              </p>
              <Copy of={waiting().url} class={styles.copy} />

              <label class={styles.said} for={`${id}-code`}>
                2. Paste the code here.
              </label>
              <input
                id={`${id}-code`}
                class={styles.code}
                autocomplete="off"
                spellcheck={false}
                value={code()}
                onInput={(event) => setCode(event.currentTarget.value)}
              />

              <div class={styles.out}>
                <button
                  type="button"
                  class="secondary"
                  onClick={() => props.close()}
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  disabled={send.isPending || code().trim() === ""}
                >
                  Log in
                </button>
              </div>
            </form>
          )}
        </Match>

        <Match when={state()?.state === "Checking"}>
          <p class={styles.said}>Checking the code…</p>
          <Out close={props.close} />
        </Match>

        <Match when={state()?.state === "LoggedIn"}>
          <p class={styles.said}>
            Logged in. Sessions under this profile use the new login.
          </p>
          <div class={styles.out}>
            <button type="button" onClick={() => props.close()}>
              Close
            </button>
          </div>
        </Match>

        <Match
          when={((s) => (s?.state === "Failed" ? s : null))(state())}
        >
          {(failed) => (
            <>
              <p class={styles.said}>{failed().reason}</p>
              <div class={styles.out}>
                <button
                  type="button"
                  class="secondary"
                  onClick={() => props.close()}
                >
                  Close
                </button>
                <button
                  type="button"
                  disabled={open.isPending}
                  onClick={() => {
                    setCode("");
                    open.mutate();
                  }}
                >
                  Try again
                </button>
              </div>
            </>
          )}
        </Match>
      </Switch>

      <Show when={refusal()}>
        {(why) => <p class={styles.refused}>{why()}</p>}
      </Show>
    </Modal>
  );
}

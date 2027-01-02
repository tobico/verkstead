//! The models an account can run, asked of its harness — see
//! [`verkstead_render::ModelsListed`].
//!
//! **OpenCode alone has a way to say.** `opencode models` prints every model
//! that account reaches, one `provider/model` id to a line: the free ones its
//! own provider serves, every provider the account holds a key for, and the
//! local servers — LM Studio, Ollama — it found running. None of that is
//! anything a list kept in the viewer could know, which is why the viewer's
//! list for OpenCode went stale the week it was written. Every other harness
//! has no such command, or one behind a login a listing would have to run, and
//! is [`ModelsListed::Unasked`]: its ticks are the viewer's own.
//!
//! **Run on the host, as the server's own process, not in a sandbox.** A listing
//! is no session: nothing in it is an agent's, it asks no model anything, and it
//! has to answer while the human is looking at a form — which a sandbox's root,
//! and on Windows a boundary written onto the account's directories, does not.
//! What it is given is the account's own XDG directories, the two the sandbox
//! would bind, so what it reads is that account's configuration and nobody
//! else's. Plugins the account's configuration names are loaded by it all the
//! same; that is the account's owner's code, run as them.
//!
//! **`--standalone` first.** opencode 2 talks to a background service of the
//! human's by default, which serves whichever account started it — so a listing
//! for another account asks for a private server of its own. opencode 1 has no
//! such flag, and a refused first try is asked again without it.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use verkstead_render::{ModelsListed, ProfileAccount};

use crate::AppState;
use crate::sandbox::{OPENCODE_CONFIG_INSIDE_HOME, OPENCODE_DATA_INSIDE_HOME};
use crate::unseen::Unseen;

/// How long one listing is waited on before it is given up: **thirty seconds**.
///
/// opencode 2.4.2 answers in about one, the free provider's list being read off
/// a cache it refreshes behind the answer. The bound is for the harness that
/// hangs — on a network that never answers, or on a prompt nobody will see —
/// and a form waiting on it longer than this is a form nobody is still at.
const LIMIT: Duration = Duration::from_secs(30);

/// What the account the form names can run, asked of its harness on this
/// device.
///
/// An account that would not save, a harness that has no listing, and a
/// harness that is not on this machine are all [`ModelsListed::Unasked`]: the
/// save says what is wrong with the paths, the dependencies step says what is
/// missing, and a form drawn over either offers its own list.
pub(crate) async fn listed(state: &AppState, account: &ProfileAccount) -> ModelsListed {
    let machine = state.onboarding.machine().clone();
    let account = account.clone();

    let asked = tokio::task::spawn_blocking(move || {
        let account = crate::profiles::inspect(&account).ok()?;
        let agent_type = account.agent_type();

        // Asked of the harness rather than named here: whether an account of it
        // can be asked at all is the harness's own word, and a plugged one
        // answers for itself — see [`crate::harness::Harness::lists_models`].
        let harness = crate::harness::of(agent_type)?;

        if !harness.lists_models() {
            return None;
        }

        Some((
            machine.found(harness.binary())?,
            account.directory().to_owned(),
        ))
    })
    .await
    .ok()
    .flatten();

    match asked {
        Some((program, home)) => opencode(&program, &home, LIMIT).await,
        None => ModelsListed::Unasked,
    }
}

/// What `opencode models` lists for the account kept under `home`, run as
/// `program` and waited on for `limit`.
async fn opencode(program: &Path, home: &Path, limit: Duration) -> ModelsListed {
    match asking(program, home, &["models", "--standalone"], limit).await {
        Asked::Said(said) => ModelsListed::Listed(ids(&said)),

        // opencode 1, which has no `--standalone`, or an opencode 2 that
        // failed for its own reasons — asked once more without it, and what
        // that one says is the answer.
        Asked::Refused(_) => match asking(program, home, &["models"], limit).await {
            Asked::Said(said) => ModelsListed::Listed(ids(&said)),
            Asked::Refused(why) | Asked::Unanswered(why) => ModelsListed::Refused(why),
        },

        Asked::Unanswered(why) => ModelsListed::Refused(why),
    }
}

/// What one run of the harness came to.
enum Asked {
    /// It exited well, having printed this.
    Said(String),

    /// It exited badly — the sentence saying so, worth asking again.
    Refused(String),

    /// It could not be run, or did not answer in time — the sentence saying
    /// so, and nothing asking again would change.
    Unanswered(String),
}

/// Run `program` with `words`, given the account under `home` as its own.
async fn asking(program: &Path, home: &Path, words: &[&str], limit: Duration) -> Asked {
    let mut command = tokio::process::Command::new(program);

    command
        .args(words)
        .env("XDG_CONFIG_HOME", base(home, OPENCODE_CONFIG_INSIDE_HOME))
        .env("XDG_DATA_HOME", base(home, OPENCODE_DATA_INSIDE_HOME))
        .current_dir(home)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .unseen();

    let output = match tokio::time::timeout(limit, command.output()).await {
        Ok(Ok(output)) => output,

        Ok(Err(why)) => {
            tracing::warn!(
                error = ?why,
                program = %program.display(),
                "opencode could not be run to list an account's models",
            );

            return Asked::Unanswered(format!("OpenCode couldn't be run: {why}."));
        }

        Err(_) => {
            return Asked::Unanswered(format!(
                "OpenCode didn't list its models within {} seconds.",
                limit.as_secs()
            ));
        }
    };

    if output.status.success() {
        return Asked::Said(String::from_utf8_lossy(&output.stdout).into_owned());
    }

    let complained = String::from_utf8_lossy(&output.stderr);
    let last = complained
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty());

    Asked::Refused(match last {
        Some(line) => format!(
            "OpenCode couldn't list its models: {}.",
            line.trim_end_matches('.')
        ),
        None => format!("OpenCode couldn't list its models ({}).", output.status),
    })
}

/// How long the model server one launch asks is waited on: **four seconds**.
///
/// Shorter than [`LIMIT`] by an order, because what is behind it is different.
/// That one bounds a harness that might think; this is one HTTP call to a
/// server on this machine or on the other side of its Keeper's NAT, which
/// answers in milliseconds or is not there. And a press is waiting on it: a
/// launch held up for half a minute to find out what it could not have run is
/// worse than the launch.
const LOCALLY: Duration = Duration::from_secs(4);

/// What a local model server said about the model a session is about to be
/// launched on.
pub(crate) enum Serving {
    /// It is serving it, or nothing here says otherwise — which is every
    /// session this question does not arise for.
    Yes,

    /// It is not, and this is the sentence saying so, written to be shown as
    /// it is.
    No(String),
}

/// Whether the local model server a session would reach is serving the model it
/// was told to run, asked of that server directly before anything is launched.
///
/// **Because opencode will not refuse such a session itself.** It drops a model
/// it cannot reach for the newest one it can and says nothing about having done
/// so, and `OPENCODE_DISABLE_FREE_MODELS` only takes its own provider out of
/// what it swaps in — driven against 2.3.0, a session named an absent LM Studio
/// model came up on a sibling of that model with nothing but the banner saying
/// so, and ran. See [`crate::sandbox::OPENCODE_NO_FREE_MODELS`], and ADR-0011,
/// where both halves are written down.
///
/// So the question is asked here, where a refusal can be said on the Timeline
/// in Verkstead's own words rather than left to a banner nobody is looking at.
/// It is asked of the server and not of opencode: what a session is about to run
/// is one model, and one HTTP call settles it inside a press's patience where a
/// whole `opencode models` does not.
///
/// [`Serving::Yes`] for everything the question does not arise for — a harness
/// that is not OpenCode, a Pairing naming no model, and a model whose provider
/// is not one opencode looks for on a loopback. Those last are named in full by
/// the account or not at all, and Verkstead has no way to ask after them.
///
/// **Nothing is read for a launch this does not arise for.** Which it is, is
/// decided off the agent type and the model id alone, and only then are the
/// account's configuration and this device's `config.yaml` read — on a blocking
/// thread, those being files — to work out where the session would look. Every
/// launch of every other backend pays one comparison for this.
///
/// `account` is the one the root will be written out of, which for a Profile
/// bound on another device is this device's mirror of it: where this looks has
/// to be where the session will look, and
/// [`crate::sandbox::root::opencode_local_origin`] is what makes the two one
/// answer.
pub(crate) async fn serving_locally(
    agent_type: crate::store::AgentType,
    model: Option<&str>,
    account: &crate::store::Account,
    settings: &crate::settings::Settings,
) -> Serving {
    if agent_type != crate::store::AgentType::OPENCODE {
        return Serving::Yes;
    }

    // A Pairing naming no model runs opencode's own pick, and an id with no
    // provider on it is nobody's — opencode takes one as `provider/model`, so a
    // bare word names no provider this could ask after.
    let Some((provider, named)) = model.and_then(|id| id.split_once('/')) else {
        return Serving::Yes;
    };

    if !crate::sandbox::root::opencode_looks_locally_for(provider) {
        return Serving::Yes;
    }

    let id = model.unwrap_or_default();

    let Ok(Some(origin)) = tokio::task::spawn_blocking({
        let directory = account.directory().to_owned();
        let settings = settings.clone();
        let provider = provider.to_owned();

        move || {
            crate::sandbox::root::opencode_local_origin(
                crate::sandbox::root::opencode_account_config(&directory),
                &provider,
                crate::sandbox::keeper_reached_at(&settings.config()).as_deref(),
            )
        }
    })
    .await
    else {
        // A thread that could not be joined is this process in trouble rather
        // than anything about the model, and a launch is not the place to say
        // so: the session goes on, and what it comes up on is what it always
        // was.
        return Serving::Yes;
    };

    match listed_by(&origin, provider).await {
        // Not a word about a server that answered with the model in hand, which
        // is the ordinary launch.
        Ok(listed) if listed.iter().any(|served| served == named) => Serving::Yes,

        Ok(_) => Serving::No(format!(
            "Verkstead didn't start a session. The model server at {origin} isn't serving \
             {id}, and opencode would have run a different model without saying so. Load \
             it there, or pick another model on the brief."
        )),

        Err(why) => Serving::No(format!(
            "Verkstead didn't start a session. {id} couldn't be reached: {why} Start the \
             model server at {origin}, or pick another model on the brief."
        )),
    }
}

/// The ids `provider` is serving at `origin`, asked of the endpoint opencode
/// discovers it by — or the sentence saying why it could not be asked, ready to
/// be read as the middle of a refusal.
///
/// **Read off opencode 2.3.0's own binary**, which is what makes this the same
/// question the session will ask: `opencode.provider.lmstudio` discovers by
/// `GET /api/v1/models` and takes each model's `key`, keeping the ones whose
/// `type` is `llm` or `decision`; `opencode.provider.ollama` discovers by
/// `GET /api/tags` and takes each model's `model`. A provider that is neither
/// never reaches here — see [`serving_locally`].
///
/// The origin is joined to bare, the way opencode joins its own: it is written
/// without a trailing path — see
/// [`crate::sandbox::root::opencode_local_origin`] — so the discovery path goes
/// straight on the end.
async fn listed_by(origin: &str, provider: &str) -> Result<Vec<String>, String> {
    let (path, key) = match provider {
        "lmstudio" => ("/api/v1/models", "key"),
        _ => ("/api/tags", "model"),
    };

    let asked = reqwest::Client::builder()
        .timeout(LOCALLY)
        .build()
        .map_err(|why| format!("no HTTP client could be made to ask it ({why})."))?
        .get(format!("{}{path}", origin.trim_end_matches('/')))
        .send()
        .await
        // The origin is already in the sentence around this, so what is said
        // here is what happened at it and not the address again: a reqwest
        // error's own text is a chain naming the URL twice over.
        .map_err(|why| match why.is_timeout() {
            true => format!("it didn't answer within {} seconds.", LOCALLY.as_secs()),
            false => "nothing answered there.".to_owned(),
        })?;

    if !asked.status().is_success() {
        return Err(format!("it answered {}.", asked.status()));
    }

    let said: serde_json::Value = asked
        .json()
        .await
        .map_err(|_| "what answered there isn't a model server.".to_owned())?;

    Ok(said["models"]
        .as_array()
        .map(|models| {
            models
                .iter()
                .filter_map(|model| model[key].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default())
}

/// The XDG base directory a path inside `home` sits under: `home/.config` for
/// `.config/opencode`.
fn base(home: &Path, inside: &str) -> PathBuf {
    let inside = Path::new(inside);

    home.join(inside.parent().unwrap_or(inside))
}

/// The ids in what `opencode models` printed, in its order, each once.
///
/// A line is an id where it is one word with a provider before a slash —
/// `opencode/big-pickle`, `ollama/qwen3-coder:30b`, `lmstudio/google/gemma` —
/// which is the whole of what the command prints. Anything else, a banner or a
/// warning a later release puts on standard output, is not a model.
fn ids(said: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();

    for line in said.lines().map(str::trim) {
        let one_word = !line.is_empty() && !line.contains(char::is_whitespace);
        let provided = line
            .split_once('/')
            .is_some_and(|(provider, model)| !provider.is_empty() && !model.is_empty());

        if one_word && provided && !ids.iter().any(|id| id == line) {
            ids.push(line.to_owned());
        }
    }

    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_opencode_2_4_2_prints_is_read_as_its_ids() {
        let said = "lmstudio/google/gemma-4-e4b\n\
                    ollama/qwen3-coder:30b\n\
                    opencode/big-pickle\n\
                    opencode/big-pickle\n";

        assert_eq!(
            ids(said),
            [
                "lmstudio/google/gemma-4-e4b",
                "ollama/qwen3-coder:30b",
                "opencode/big-pickle",
            ],
        );
    }

    #[test]
    fn a_line_that_is_not_an_id_is_not_a_model() {
        let said = "\nUpdate available: 2.5.0\n/leading\ntrailing/\nplain\nopencode/beam-free\n";

        assert_eq!(ids(said), ["opencode/beam-free"]);
    }

    /// One HTTP server answering `said` once, and the origin to reach it at.
    ///
    /// Written by hand rather than stood up out of the router, because what is
    /// under test is one `GET` against a model server that is nothing to do
    /// with Verkstead: a canned answer is the whole of the far end.
    async fn serving(said: &'static str) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};

            let (mut stream, _) = listener.accept().await.unwrap();
            let mut asked = [0_u8; 1024];

            // Enough of the request to know it arrived. What it asked for is
            // asserted by the answer being the one this hands back.
            let _ = stream.read(&mut asked).await;

            let answer = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{said}",
                said.len()
            );

            let _ = stream.write_all(answer.as_bytes()).await;
            let _ = stream.shutdown().await;
        });

        origin
    }

    /// What LM Studio serves is read off the key of each model it lists, which
    /// is the field opencode 2.3.0 takes a model's id from.
    #[tokio::test]
    async fn what_lm_studio_is_serving_is_read_off_its_own_listing() {
        let origin = serving(
            r#"{ "models": [
                { "type": "llm", "key": "qwen4-35b-a3b" },
                { "type": "llm", "key": "google/gemma-4-e4b" }
            ] }"#,
        )
        .await;

        assert_eq!(
            listed_by(&origin, "lmstudio").await,
            Ok(vec![
                "qwen4-35b-a3b".to_owned(),
                "google/gemma-4-e4b".to_owned(),
            ]),
            "a key with a slash in it is one id and not two, which is how LM \
             Studio names a published model"
        );
    }

    /// And Ollama's off `model` rather than `name`, which is the other field
    /// its listing carries and is not the id.
    #[tokio::test]
    async fn what_ollama_is_serving_is_read_off_the_field_opencode_reads() {
        let origin = serving(
            r#"{ "models": [
                { "model": "qwen3-coder:30b", "name": "Qwen3 Coder" }
            ] }"#,
        )
        .await;

        assert_eq!(
            listed_by(&origin, "ollama").await,
            Ok(vec!["qwen3-coder:30b".to_owned()]),
        );
    }

    /// Nothing answering where the model server would be is a session refused,
    /// with the origin it looked at in the sentence.
    #[tokio::test]
    async fn nothing_answering_where_the_model_server_would_be_refuses_the_session() {
        // A port bound and then dropped, so that nothing is listening on it and
        // the connection is refused rather than left hanging.
        let nowhere = {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

            listener.local_addr().unwrap()
        };

        // An account that says where its LM Studio is, so that what this looks
        // at is a port of the test's own rather than whatever is on this
        // machine's.
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("the-accounts-home");
        let config = home.join(OPENCODE_CONFIG_INSIDE_HOME);

        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("opencode.json"),
            format!(r#"{{ "provider": {{ "lmstudio": {{ "api": "http://{nowhere}" }} }} }}"#),
        )
        .unwrap();

        let said = match serving_locally(
            crate::store::AgentType::OPENCODE,
            Some("lmstudio/qwen4-35b-a3b"),
            &crate::store::Account::home(crate::store::AgentType::OPENCODE, &home),
            &crate::settings::Settings::in_data_dir(dir.path()),
        )
        .await
        {
            Serving::No(said) => said,
            Serving::Yes => panic!("nothing is serving that model"),
        };

        assert!(
            said.contains("lmstudio/qwen4-35b-a3b") && said.contains(&nowhere.to_string()),
            "the refusal names the model and where it was looked for: {said}"
        );
    }

    /// And the question does not arise for a session this cannot ask about.
    ///
    /// Every other backend names its own models, a Pairing may name none, and a
    /// provider opencode does not look for on a loopback is one named in full
    /// by the account or not at all — none of the three is something a launch
    /// may be held up to ask after.
    ///
    /// The account here is a directory that does not exist, which is the other
    /// half of what this says: nothing of it is read, so a launch the question
    /// does not arise for pays no file for it.
    #[tokio::test]
    async fn a_session_whose_model_is_nobodys_local_server_is_asked_nothing() {
        let nowhere = Path::new("/nowhere/no-such-account");
        let account = crate::store::Account::home(crate::store::AgentType::OPENCODE, nowhere);
        let settings = crate::settings::Settings::in_data_dir(nowhere);

        let asked = |agent_type, model| serving_locally(agent_type, model, &account, &settings);

        for (agent_type, model, what) in [
            (
                crate::store::AgentType::CLAUDE,
                Some("lmstudio/qwen4-35b-a3b"),
                "a backend that is not OpenCode",
            ),
            (
                crate::store::AgentType::OPENCODE,
                None,
                "a Pairing naming no model",
            ),
            (
                crate::store::AgentType::OPENCODE,
                Some("opencode/big-pickle"),
                "a model of opencode's own provider",
            ),
            (
                crate::store::AgentType::OPENCODE,
                Some("minimax/minimax-m2.1"),
                "and one reached with a key of the account's",
            ),
        ] {
            assert!(
                matches!(asked(agent_type, model).await, Serving::Yes),
                "{what} is asked nothing"
            );
        }
    }

    #[test]
    fn the_xdg_bases_are_the_parents_of_what_the_sandbox_binds() {
        let home = Path::new("/accounts/free");

        assert_eq!(
            base(home, OPENCODE_CONFIG_INSIDE_HOME),
            Path::new("/accounts/free/.config"),
        );
        assert_eq!(
            base(home, OPENCODE_DATA_INSIDE_HOME),
            Path::new("/accounts/free/.local/share"),
        );
    }
}

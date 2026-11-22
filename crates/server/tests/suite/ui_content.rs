//! What the viewer is handed of a Set's own material: the agent's markdown
//! rendered and sanitized, the Diff parsed and highlighted, and the facts about
//! the Set that decide how the page is drawn.
//!
//! These are the content assertions the server-rendered page tests made about
//! the HTML they produced, asked here of the JSON `/api/ui/sets/{id}` answers
//! with instead. That is where they belong: rendering agent-supplied content is
//! the server's job whatever draws the page, and the drawing is the viewer's own
//! tests' subject.
//!
//! The same tests leave the golden fixtures behind — see
//! [`the_viewers_own_tests_are_fed_from_here`]. The viewer's component tests read
//! those files rather than a hand-written mock, so a change to the wire shape
//! that nobody carried across shows up as a failing fixture rather than as a
//! viewer that draws the wrong thing.
//!
//! That fixture half is the one thing here that is not built everywhere: the
//! settings fixture wants a `gh` to answer, and the stand-in for one is a shell
//! script — see [`told_app`]. Everything the rest of this file asks is about
//! what the server made of an agent's markup, which is the same answer on any
//! machine. So the fixture test is left out on Windows and the long tail of
//! helpers only it uses goes unused there, which is what this says rather than
//! `cfg`-gating twenty of them one at a time.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use std::path::Path;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use tower::ServiceExt;
use verkstead_render::{Answered, FileReading, SetReading, SetView, Standing};
use verkstead_schema::{
    Answer, Liveness, Question, QuestionOption, QuestionSet, RepoDiff, Response, SetCreated,
    Subquestion,
};
#[cfg(unix)]
use verkstead_server::annex;
use verkstead_server::device::reading::Reading;
use verkstead_server::device::{Device, Devices};
use verkstead_server::discovery::{Browse, Found, Probe};
use verkstead_server::key::WorkbenchKey;
use verkstead_server::peer::Members;
use verkstead_server::peer::joining::Joins;
use verkstead_server::platform::Platform;
use verkstead_server::remote::Tailscale;
use verkstead_server::{
    Gh, open_database, router, router_answering_devices, router_asking_github, router_keeping,
    router_reading_tailscale, store,
};

/// The device every Conversation started here is ranked by, named the way a
/// cluster names one (ADR-0020, *Ranks*).
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// The Conversation every Set in this file is asked from.
///
/// Every Set is asked from one, so a test that wants a Set needs somewhere for it
/// to land. [`fresh_app`] makes it over a database with nothing in it, so it is
/// always the first Conversation there is — and what it is about matters to
/// nothing here, which is all about the rendering of a Set.
const ASKING_FROM: i64 = 1;

/// A router over a database with nothing in it at all, plus the pool and the
/// directory keeping it alive.
///
/// What the fixtures of the workbench are written over: a sidebar carrying the
/// Conversation [`fresh_app`] keeps for its own bookkeeping would be a list with
/// a stranger in it.
async fn empty_app() -> (tempfile::TempDir, SqlitePool, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    (dir, pool.clone(), router(pool))
}

/// The same, keeping its settings in that directory and with two MCP servers
/// declared in them.
///
/// What the workbench fixtures are written over. A Conversation's chips are
/// references *by name* to what the settings declare, and each comes back
/// saying whether anything still answers to it — so a router with no settings
/// file behind it would write a fixture where every chip says the server is
/// gone, which is the rarer of the two shapes and not the one the composer is
/// drawn against.
///
/// Two declarations, because the menu the chips come out of has to read as a
/// list: one the fixture's Conversation attaches, and one it leaves for the
/// menu to offer.
async fn declaring_app() -> (tempfile::TempDir, SqlitePool, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    std::fs::write(
        dir.path().join("config.yaml"),
        "mcp_servers:\n  \
         - name: docs\n    url: https://mcp.example.com/docs\n  \
         - name: tickets\n    url: https://mcp.example.com/tickets\n",
    )
    .unwrap();

    let app = router_keeping(pool.clone(), dir.path().to_owned());

    (dir, pool, app)
}

/// The same, with somewhere for a Set to be asked from — see [`ASKING_FROM`].
async fn fresh_app() -> (tempfile::TempDir, SqlitePool, Router) {
    let (dir, pool, app) = empty_app().await;

    let repo = store::register_repo(&pool, Path::new("/srv/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .expect("nothing is registered at that path yet");

    let conversation = store::start_conversation(&pool, repo.id, "solid-viewer", THIS_DEVICE, None)
        .await
        .unwrap()
        .expect("the Repo was just registered");
    assert_eq!(conversation, ASKING_FROM);

    (dir, pool, app)
}

/// Put a Set on [`ASKING_FROM`]'s Timeline, which is the one way there is to
/// store one.
async fn put(pool: &SqlitePool, set: &QuestionSet) -> anyhow::Result<SetCreated> {
    Ok(store::ask(pool, ASKING_FROM, set, store::Ask::Blocking)
        .await?
        .expect("the Conversation is there to ask from"))
}

/// A `proposal` block as one was written before `accepted_by` left the schema:
/// the two parts a Proposal still has, and the retired third.
///
/// The real thing rather than a made-up field. This is what four of the first
/// instance's Conversations could not be opened for — the block shrank when the
/// direction chooser moved onto the Set itself, and `deny_unknown_fields` means
/// every Set stored before that is a body this build will not take.
const RETIRED_PROPOSAL: &str = r#"{
  "direction": "task-list",
  "rationale": "Six changes, each independently testable.",
  "accepted_by": "Q1.1"
}"#;

/// Put a Set on [`ASKING_FROM`]'s Timeline and then age its stored body past
/// what this build's schema will take, which is what a retired field leaves
/// behind.
///
/// Stored the ordinary way first and rewritten in place after, rather than
/// inserted by hand: what is on the Timeline has to be a Set exactly as
/// [`store::ask`] writes one, Event and joining row and all. The one thing
/// different about it is the thing being tested.
async fn unreadable_set(pool: &SqlitePool, set: &QuestionSet) -> i64 {
    let stored = put(pool, set).await.unwrap();

    let mut body: serde_json::Value = serde_json::to_value(set).unwrap();
    body["proposal"] = serde_json::from_str(RETIRED_PROPOSAL).unwrap();

    sqlx::query("UPDATE question_sets SET body = ? WHERE id = ?")
        .bind(serde_json::to_string_pretty(&body).unwrap())
        .bind(stored.id)
        .execute(pool)
        .await
        .unwrap();

    stored.id
}

fn option(n: u32, text: &str, recommended: bool) -> QuestionOption {
    QuestionOption {
        n,
        text: text.to_owned(),
        recommended,
        cells: Vec::new(),
    }
}

fn subquestion(letter: &str, text: &str, options: Vec<QuestionOption>) -> Subquestion {
    Subquestion {
        letter: letter.to_owned(),
        text: text.to_owned(),
        columns: Vec::new(),
        options,
        subquestions: Vec::new(),
    }
}

/// A Set exercising every feature of the question grammar at once: Options
/// with and without a Recommendation, a mixed node carrying both its own
/// Options and Sub-questions, and questions offering no Options at all.
fn full_grammar_set() -> QuestionSet {
    QuestionSet {
        title: "Rate limiting for the public API".to_owned(),
        preface: Some(
            "`POST /v1/messages` has no rate limit.\n\n\
             - one client sent 40k requests in a minute\n\
             - the queue was backed up for twenty\n"
                .to_owned(),
        ),
        questions: vec![
            Question {
                label: "Q1".to_owned(),
                text: "Where should the request counter live?".to_owned(),
                columns: Vec::new(),
                options: vec![
                    option(1, "In-process, per instance.", false),
                    option(2, "In Redis, shared across instances.", true),
                ],
                subquestions: Vec::new(),
            },
            Question {
                label: "Q2".to_owned(),
                text: "How should a throttled client be told to back off?".to_owned(),
                columns: Vec::new(),
                options: vec![
                    option(1, "A bare 429.", false),
                    option(2, "A 429 plus RateLimit headers.", false),
                ],
                subquestions: vec![
                    subquestion(
                        "a",
                        "What should Retry-After say?",
                        vec![
                            option(1, "The exact number of seconds.", false),
                            option(2, "A rounded number.", false),
                        ],
                    ),
                    subquestion("b", "Anything else about the headers?", Vec::new()),
                ],
            },
            Question {
                label: "Q3".to_owned(),
                text: "Anything I should know before starting?".to_owned(),
                columns: Vec::new(),
                options: Vec::new(),
                subquestions: Vec::new(),
            },
        ],
        postscript: None,
        proposal: None,
        project: Some("verkstead".to_owned()),
        branch: Some("solid-viewer".to_owned()),
        diff: None,
        diffs: Vec::new(),
    }
}

/// The same Set written the way agents write it: Questions carrying a bulleted
/// list with a code span in it, a fenced code block, and a GFM table on a
/// Sub-question — and Options carrying markup of their own, one of them with a
/// block an Option has no room for.
///
/// The labels and the Option numbers are untouched, so a Response resolving
/// [`full_grammar_set`] resolves this too.
fn marked_up_set() -> QuestionSet {
    let mut set = full_grammar_set();

    set.questions[0].text = "Where should the request counter live?\n\n\
         - in-process, per instance\n\
         - in `redis`, shared across instances\n"
        .to_owned();
    set.questions[0].options[0].text =
        "In-process, per instance — see `Counter::local`.".to_owned();
    set.questions[0].options[1].text = "In **Redis**, shared across instances.".to_owned();
    set.questions[1].text = "How should a throttled client be told to back off?\n\n\
         ```rust\n\
         fn allowance() -> u32 { 600 }\n\
         ```\n"
        .to_owned();
    set.questions[1].options[0].text = "A bare 429.\n\n\
         - no headers\n\
         - no body\n"
        .to_owned();
    set.questions[1].subquestions[0].text = "What should Retry-After say?\n\n\
         | header | seconds |\n\
         | --- | --- |\n\
         | Retry-After | 30 |\n"
        .to_owned();

    set
}

/// The same Set with its Options declared as Answer Tables: axes on `Q1` and on
/// the Sub-question `Q2a`, a row on each of their Options, and markup in the
/// headers and the cells alike.
///
/// The labels and the Option numbers are untouched, so a Response resolving
/// [`full_grammar_set`] resolves this too.
fn tabulated_set() -> QuestionSet {
    let mut set = full_grammar_set();

    set.questions[0].columns = vec!["Latency".to_owned(), "`ops` cost".to_owned()];
    set.questions[0].options[0].text = "In-process, per instance.".to_owned();
    set.questions[0].options[0].cells = vec!["Sub-`ms`".to_owned(), "None".to_owned()];
    set.questions[0].options[1].cells = vec!["**A hop**".to_owned(), "A box to run".to_owned()];

    set.questions[1].subquestions[0].columns = vec!["Memory".to_owned()];
    set.questions[1].subquestions[0].options[0].text = "LRU".to_owned();
    set.questions[1].subquestions[0].options[0].cells = vec!["Bounded".to_owned()];
    set.questions[1].subquestions[0].options[1].cells = vec!["Unbounded".to_owned()];

    set
}

/// The same Set with a Diagram in its Preface: the structural half of what the
/// agent is saying, drawn rather than described.
fn diagrammed_set() -> QuestionSet {
    let mut set = full_grammar_set();

    set.preface = Some(
        concat!(
            "Where the counter would live:\n",
            "\n",
            "```mermaid\n",
            "graph LR;\n",
            "  client-->api;\n",
            "  api-->redis;\n",
            "```\n",
        )
        .to_owned(),
    );

    set
}

fn answer(label: &str, selected: Option<u32>, free_text: Option<&str>) -> Answer {
    Answer {
        label: label.to_owned(),
        selected,
        free_text: free_text.map(str::to_owned),
        unanswered: false,
        attachments: Vec::new(),
        added: Vec::new(),
    }
}

fn unanswered(label: &str) -> Answer {
    Answer {
        label: label.to_owned(),
        selected: None,
        free_text: None,
        unanswered: true,
        attachments: Vec::new(),
        added: Vec::new(),
    }
}

/// A Response resolving [`full_grammar_set`] every way a question can be
/// resolved: an Option chosen over the agent's Recommendation, an Option with
/// words beside it, words alone where there were no Options, and two questions
/// handed back open.
fn decided_every_way() -> Response {
    Response {
        answers: vec![
            answer("Q1", Some(1), None),
            answer("Q2", Some(2), Some("and document them in the changelog")),
            unanswered("Q2a"),
            answer("Q2b", None, Some("keep them short")),
            unanswered("Q3"),
        ],
        comment: Some("Do the in-process one first; we can move it later.".to_owned()),
        direction: None,
        nothing_else: false,
        added: Vec::new(),
        attachments: Vec::new(),
    }
}

/// A Diff as the CLI captures one: a tracked file edited, and an untracked file
/// diffed against the empty file.
fn modified_and_untracked_diff() -> String {
    concat!(
        "diff --git a/src/limits.rs b/src/limits.rs\n",
        "index 4cb29eadbe56cc67350049ed0f2b7f36d38d8073..ddc897fe19447f6329849e3832480775bb1b34e9 100644\n",
        "--- a/src/limits.rs\n",
        "+++ b/src/limits.rs\n",
        "@@ -1,4 +1,4 @@\n",
        " pub fn allowance() -> u32 {\n",
        "-    60\n",
        "+    600\n",
        " }\n",
        "diff --git a/notes.txt b/notes.txt\n",
        "new file mode 100644\n",
        "index 0000000000000000000000000000000000000000..cdd683536d35e837f4c17aae44c834f2d629ab13\n",
        "--- /dev/null\n",
        "+++ b/notes.txt\n",
        "@@ -0,0 +1,2 @@\n",
        "+the queue backed up at 40k/min\n",
        "+a shared counter needs redis\n",
    )
    .to_owned()
}

/// A companion repository's uncommitted work: one file, so that a Diff of two
/// blocks has a countable second one.
fn companion_diff() -> String {
    concat!(
        "diff --git a/src/set.rs b/src/set.rs\n",
        "index 4cb29eadbe56cc67350049ed0f2b7f36d38d8073..ddc897fe19447f6329849e3832480775bb1b34e9 100644\n",
        "--- a/src/set.rs\n",
        "+++ b/src/set.rs\n",
        "@@ -1,3 +1,3 @@\n",
        " pub struct QuestionSet {\n",
        "-    pub diff: Option<String>,\n",
        "+    pub diffs: Vec<RepoDiff>,\n",
        " }\n",
    )
    .to_owned()
}

/// The Conversation's own repository's block of a Diff — the one block that is
/// drawn without a name where it is the whole of the Diff.
fn own_block() -> RepoDiff {
    RepoDiff {
        repo: "verkstead".to_owned(),
        own: true,
        diff: modified_and_untracked_diff(),
    }
}

/// The Conversation's own block of a Diff with pictures in it: an SVG edited,
/// which is a pair, and a PNG added, which is git's one line about a binary
/// file. Whole ids on both, which is what `--full-index` leaves on every patch
/// and what the viewer fetches each side by.
fn pictured_block() -> RepoDiff {
    RepoDiff {
        repo: "verkstead".to_owned(),
        own: true,
        diff: concat!(
            "diff --git a/assets/mark.svg b/assets/mark.svg\n",
            "index 3b18e512dba79e4c8300dd08aeb37f8e728b8dad..a0423896973644771497bdc03eb99d5281615b51 100644\n",
            "--- a/assets/mark.svg\n",
            "+++ b/assets/mark.svg\n",
            "@@ -1,3 +1,3 @@\n",
            " <svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\">\n",
            "-  <rect width=\"16\" height=\"16\" fill=\"#a34b12\"/>\n",
            "+  <circle cx=\"8\" cy=\"8\" r=\"8\" fill=\"#a34b12\"/>\n",
            " </svg>\n",
            "diff --git a/assets/icon.png b/assets/icon.png\n",
            "new file mode 100644\n",
            "index 0000000000000000000000000000000000000000..e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\n",
            "Binary files /dev/null and b/assets/icon.png differ\n",
        )
        .to_owned(),
    }
}

/// And a read-write companion's, which is named wherever it is drawn: it is
/// somebody else's repository however little else is uncommitted.
fn companion_block() -> RepoDiff {
    RepoDiff {
        repo: "askance".to_owned(),
        own: false,
        diff: companion_diff(),
    }
}

/// Ask for a stored Set the way the viewer does, and read back both the JSON as
/// it went out and the Set it deserialises to.
///
/// The text is kept because most of what these tests assert is about rendered
/// HTML *not* reaching the viewer, and the cheapest honest way to say "nowhere in
/// this payload" is to look at the payload.
async fn set_json(app: &Router, pool: &SqlitePool, set: &QuestionSet) -> (SetView, String) {
    let stored = put(pool, set).await.unwrap();
    fetch_set(app, stored.id).await
}

async fn fetch_set(app: &Router, id: i64) -> (SetView, String) {
    match fetch_reading(app, id).await {
        (SetReading::Set(view), body) => (*view, body),
        (SetReading::Unreadable(unreadable), _) => panic!(
            "Set {id} came back unreadable, which nothing here stores: {}",
            unreadable.why
        ),
    }
}

/// The whole of what the endpoint answered: the Set where this build can read
/// the stored body, and the record itself where it cannot.
async fn fetch_reading(app: &Router, id: i64) -> (SetReading, String) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/ui/sets/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();

    assert_eq!(status, StatusCode::OK, "asking for Set {id}: {body}");

    let reading =
        serde_json::from_str(&body).unwrap_or_else(|err| panic!("reading {body:?}: {err}"));
    (reading, body)
}

/// A Set that has already been answered, and the time its Response landed.
///
/// The Response goes through validation on the way in, so a test cannot assert
/// on a Set drawn from Answers the server would never have stored.
async fn answered_set(
    app: &Router,
    pool: &SqlitePool,
    set: &QuestionSet,
    response: &Response,
) -> (SetView, String) {
    answered_set_holding(app, pool, set, response, &[]).await
}

/// The same, with files on its Answers: the label each was put under, the name
/// it stands on disk under and how large it is.
///
/// Put on before the Response lands, which is the only moment they can be put
/// on at all — the endpoints refuse both presses once a Set has settled, and
/// what a settled Set carries is what was attached while it waited.
async fn answered_set_holding(
    app: &Router,
    pool: &SqlitePool,
    set: &QuestionSet,
    response: &Response,
    files: &[(&str, &str, i64)],
) -> (SetView, String) {
    response
        .validate(set)
        .expect("the Response a test answers with has to resolve its Set");

    let stored = put(pool, set).await.unwrap();
    files_on(pool, ASKING_FROM, stored.id, files).await;
    store::insert_response(pool, stored.id, response)
        .await
        .unwrap()
        .expect("a freshly stored Set has no Response yet");

    fetch_set(app, stored.id).await
}

/// Files put on the Answers of a Set already stored.
///
/// The rows alone: nothing that reads these fixtures reads a file, and what a
/// page draws a pill from is the record. Both halves together are what the
/// endpoints write — see `tests/suite/attaching.rs`, which is where that is asked.
async fn files_on(pool: &SqlitePool, conversation: i64, set: i64, files: &[(&str, &str, i64)]) {
    for (label, name, bytes) in files {
        store::attach(
            pool,
            conversation,
            store::Origin::Answer {
                set,
                label: (*label).to_owned(),
            },
            name,
            *bytes,
        )
        .await
        .unwrap();
    }
}

/// A Set the human closed unanswered: the third standing, and the one with no
/// Response behind it.
async fn locked_set(app: &Router, pool: &SqlitePool, set: &QuestionSet) -> (SetView, String) {
    locked_set_holding(app, pool, set, &[]).await
}

/// The same, with files put on it before it was locked — which a locked Set
/// keeps: nobody answered it, and what was attached is on the record all the
/// same.
async fn locked_set_holding(
    app: &Router,
    pool: &SqlitePool,
    set: &QuestionSet,
    files: &[(&str, &str, i64)],
) -> (SetView, String) {
    let stored = put(pool, set).await.unwrap();
    files_on(pool, ASKING_FROM, stored.id, files).await;
    let locking = store::lock_set(pool, &store::Settlements::new(1), stored.id)
        .await
        .unwrap();
    assert!(
        matches!(locking, store::Locking::Locked(_)),
        "a freshly stored Set locks unanswered: {locking:?}"
    );

    fetch_set(app, stored.id).await
}

/// Every question and Sub-question of a Set, in the order the viewer draws them,
/// by the name a Response answers each of them by.
fn asked(set: &SetView) -> Vec<&str> {
    set.questions
        .iter()
        .flat_map(|question| {
            std::iter::once(question.ask.name.as_str())
                .chain(question.subquestions.iter().map(|sub| sub.name.as_str()))
        })
        .collect()
}

/// The Option of this Set carrying `needle` in its rendered text, wherever it
/// was offered.
fn option_with<'a>(set: &'a SetView, needle: &str) -> &'a verkstead_render::OptionView {
    set.questions
        .iter()
        .flat_map(|question| std::iter::once(&question.ask).chain(question.subquestions.iter()))
        .flat_map(|ask| ask.options.iter())
        .find(|option| option.text_html.contains(needle))
        .unwrap_or_else(|| panic!("expected an Option whose text holds {needle:?}"))
}

#[tokio::test]
async fn every_question_and_subquestion_arrives_in_order_under_the_name_it_answers_to() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, _) = set_json(&app, &pool, &full_grammar_set()).await;

    // A Sub-question's name is its parent's label and its letter, resolved on
    // the way out: the viewer never has to work one out.
    assert_eq!(asked(&set), ["Q1", "Q2", "Q2a", "Q2b", "Q3"]);
}

#[tokio::test]
async fn every_option_of_every_question_is_offered_by_the_number_a_response_answers_by() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, _) = set_json(&app, &pool, &full_grammar_set()).await;

    let offered: Vec<(&str, Vec<(u32, bool)>)> = set
        .questions
        .iter()
        .flat_map(|question| std::iter::once(&question.ask).chain(question.subquestions.iter()))
        .map(|ask| {
            (
                ask.name.as_str(),
                ask.options
                    .iter()
                    .map(|option| (option.n, option.recommended))
                    .collect(),
            )
        })
        .collect();

    assert_eq!(
        offered,
        [
            // The Recommendation is marked where the agent put it, and it is the
            // only one marked.
            ("Q1", vec![(1, false), (2, true)]),
            ("Q2", vec![(1, false), (2, false)]),
            ("Q2a", vec![(1, false), (2, false)]),
            // A question that offered nothing to select offers nothing here.
            ("Q2b", vec![]),
            ("Q3", vec![]),
        ]
    );

    for text in [
        "In-process, per instance.",
        "In Redis, shared across instances.",
        "A bare 429.",
        "A 429 plus RateLimit headers.",
        "The exact number of seconds.",
        "A rounded number.",
    ] {
        assert!(
            set.questions
                .iter()
                .flat_map(|question| {
                    std::iter::once(&question.ask).chain(question.subquestions.iter())
                })
                .flat_map(|ask| ask.options.iter())
                .any(|option| option.text_html.contains(text)),
            "expected Option {text:?}"
        );
    }
}

#[tokio::test]
async fn the_preface_is_rendered_from_markdown_by_the_server() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, _) = set_json(&app, &pool, &full_grammar_set()).await;
    let preface = set.preface_html.expect("this Set has a Preface");

    assert!(
        preface.contains("<code>POST /v1/messages</code>"),
        "expected the Preface's markdown rendered to HTML:\n{preface}"
    );
    assert!(
        preface.contains("<li>one client sent 40k requests in a minute</li>"),
        "expected the Preface's list rendered to HTML:\n{preface}"
    );
}

#[tokio::test]
async fn markdown_that_would_run_in_the_browser_does_not_reach_the_preface() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.preface = Some(
        "Careful now.\n\n<script>alert('pwned')</script>\n\n\
         <img src=x onerror=\"alert('pwned')\">\n\n\
         [click me](javascript:alert('pwned'))\n"
            .to_owned(),
    );

    let (view, json) = set_json(&app, &pool, &set).await;

    assert!(
        view.preface_html
            .as_deref()
            .is_some_and(|html| html.contains("Careful now.")),
        "expected the Preface's prose"
    );
    assert_sanitised(&json, "the Preface");
}

#[tokio::test]
async fn the_postscript_is_rendered_from_markdown_by_the_server() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.postscript = Some(
        "Worth taking up in the comment:\n\n\
         - whether `ops/export` gets an allowlist entry\n"
            .to_owned(),
    );

    let (view, _) = set_json(&app, &pool, &set).await;
    let postscript = view.postscript_html.expect("this Set has a Postscript");

    assert!(
        postscript.contains("<code>ops/export</code>"),
        "expected the Postscript's markdown rendered to HTML:\n{postscript}"
    );
    assert!(
        postscript.contains("<li>whether <code>ops/export</code> gets an allowlist entry</li>"),
        "expected the Postscript's list rendered to HTML:\n{postscript}"
    );
}

#[tokio::test]
async fn markdown_that_would_run_in_the_browser_does_not_reach_the_postscript() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.postscript = Some(
        "One last thing.\n\n<script>alert('pwned')</script>\n\n\
         <img src=x onerror=\"alert('pwned')\">\n\n\
         [click me](javascript:alert('pwned'))\n"
            .to_owned(),
    );

    let (view, json) = set_json(&app, &pool, &set).await;

    assert!(
        view.postscript_html
            .as_deref()
            .is_some_and(|html| html.contains("One last thing.")),
        "expected the Postscript's prose"
    );
    assert_sanitised(&json, "the Postscript");
}

#[tokio::test]
async fn a_set_with_no_postscript_carries_none() {
    let (_dir, pool, app) = fresh_app().await;
    let set = full_grammar_set();
    assert!(
        set.postscript.is_none(),
        "this Set is the one that closes with nothing"
    );

    let (view, _) = set_json(&app, &pool, &set).await;

    assert_eq!(
        view.postscript_html, None,
        "there is no section to draw above the comment box"
    );
}

#[tokio::test]
async fn a_questions_markdown_is_rendered_by_the_server() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, json) = set_json(&app, &pool, &marked_up_set()).await;

    assert!(
        set.questions[0]
            .ask
            .text_html
            .contains("<li>in-process, per instance</li>"),
        "expected the Question's list rendered to HTML:\n{}",
        set.questions[0].ask.text_html
    );
    assert!(
        set.questions[0]
            .ask
            .text_html
            .contains("<code>redis</code>"),
        "expected the Question's code span rendered to HTML:\n{}",
        set.questions[0].ask.text_html
    );
    // Rendered as a block and coloured token by token, which is why the code in
    // it cannot be found as one run of text: the highlighting is the server's
    // too, so a fenced `rust` block arrives as marked-up spans.
    let fenced = &set.questions[1].ask.text_html;
    assert!(
        fenced.contains("<pre><code>")
            && fenced.contains("allowance")
            && fenced.contains(r#"<span class="tok-storage">fn</span>"#),
        "expected the Question's fenced block rendered and highlighted:\n{fenced}"
    );
    let tabled = &set.questions[1].subquestions[0].text_html;
    assert!(
        tabled.contains("<table>") && tabled.contains("<td>Retry-After</td>"),
        "expected the Sub-question's table rendered to HTML:\n{tabled}"
    );
    assert!(
        !json.contains("| --- |"),
        "nothing may reach the viewer as raw markup:\n{json}"
    );
}

#[tokio::test]
async fn a_questions_words_travel_beside_its_markup_for_the_table_of_contents() {
    let (_dir, pool, app) = fresh_app().await;

    // A line of text in a narrow column cannot be the rendered markdown, and
    // taking the markup back out of it would mean a parser on the viewer's side
    // of the wire — the one thing rendering on the server is for. So the words
    // are rendered from the same markdown by the same pass and sent alongside.
    let (set, _) = set_json(&app, &pool, &marked_up_set()).await;

    // The words and nothing else: no markup, and no markdown either — the code
    // span's backticks were markup for a renderer, not something to read.
    assert_eq!(
        set.questions[0].nav_text,
        "Where should the request counter live? in-process, per instance in redis, \
         shared across instances",
    );
    assert!(
        !set.questions[0].nav_text.contains('<'),
        "the nav's line is words and no markup: {:?}",
        set.questions[0].nav_text
    );
}

#[tokio::test]
async fn markdown_that_would_run_in_the_browser_does_not_reach_a_question() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.questions[0].text = "Careful now.\n\n<script>alert('pwned')</script>\n\n\
         <img src=x onerror=\"alert('pwned')\">\n\n\
         [click me](javascript:alert('pwned'))\n"
        .to_owned();

    let (view, json) = set_json(&app, &pool, &set).await;

    assert!(
        view.questions[0].ask.text_html.contains("Careful now."),
        "expected the Question's prose"
    );
    assert_sanitised(&json, "the Question");
}

#[tokio::test]
async fn an_options_markdown_is_rendered_inline_by_the_server() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, _) = set_json(&app, &pool, &marked_up_set()).await;

    assert!(
        option_with(&set, "Counter::local")
            .text_html
            .contains("<code>Counter::local</code>"),
        "expected the Option's code span rendered to HTML"
    );
    assert!(
        option_with(&set, "Redis")
            .text_html
            .contains("<strong>Redis</strong>"),
        "expected the Option's emphasis rendered to HTML"
    );
}

#[tokio::test]
async fn block_markdown_in_an_option_is_flattened_rather_than_dropped() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, json) = set_json(&app, &pool, &marked_up_set()).await;

    // An Option is one line beside a radio, so a list inside its label would
    // break the row apart — and the whole row is what the human taps.
    assert!(
        !json.contains("<li>no headers</li>"),
        "an Option's list may not be drawn as one:\n{json}"
    );

    let flattened = &option_with(&set, "A bare 429.").text_html;
    assert!(
        flattened.contains("no headers") && flattened.contains("no body"),
        "flattened, not dropped: every word the agent wrote is still there:\n{flattened}"
    );
}

#[tokio::test]
async fn a_question_declaring_columns_hands_the_viewer_the_table_it_declared() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, _) = set_json(&app, &pool, &tabulated_set()).await;

    // The axes in the order the agent declared them, and each Option's row
    // beside them in the same order — the viewer draws the table from these two
    // and never parses one out of anything.
    assert_eq!(
        set.questions[0].ask.columns,
        ["Latency", "<code>ops</code> cost"]
    );
    assert_eq!(
        option_with(&set, "In-process").cells,
        ["Sub-<code>ms</code>", "None"]
    );
    assert_eq!(
        option_with(&set, "In Redis").cells,
        ["<strong>A hop</strong>", "A box to run"]
    );

    // A Sub-question declares its own table exactly as a Question does.
    assert_eq!(set.questions[1].subquestions[0].columns, ["Memory"]);
    assert_eq!(option_with(&set, "LRU").cells, ["Bounded"]);
}

#[tokio::test]
async fn a_question_declaring_no_columns_is_the_list_it_always_was() {
    let (_dir, pool, app) = fresh_app().await;

    let (set, _) = set_json(&app, &pool, &marked_up_set()).await;

    for ask in set
        .questions
        .iter()
        .flat_map(|question| std::iter::once(&question.ask).chain(&question.subquestions))
    {
        assert!(
            ask.columns.is_empty(),
            "{} declared no axes, so it is no Answer Table",
            ask.name
        );
        for option in &ask.options {
            assert!(option.cells.is_empty(), "and no Option of it has a row");
        }
    }
}

#[tokio::test]
async fn a_header_and_a_cell_are_rendered_inline_like_an_options_own_text() {
    let (_dir, pool, app) = fresh_app().await;
    let mut asking = tabulated_set();
    asking.questions[0].columns[0] = "Latency\n\n- and jitter\n".to_owned();
    asking.questions[0].options[0].cells[0] = "Sub-ms\n\n- on a warm cache\n".to_owned();

    let (set, json) = set_json(&app, &pool, &asking).await;

    // A cell is a cell: a block inside one would break the row that is the tap
    // target, exactly as it would inside an Option's own label.
    assert!(
        !json.contains("<li>and jitter</li>") && !json.contains("<li>on a warm cache</li>"),
        "a header or a cell may not carry a block:\n{json}"
    );
    assert!(
        set.questions[0].ask.columns[0].contains("and jitter"),
        "flattened, not dropped: {:?}",
        set.questions[0].ask.columns[0]
    );
    assert!(
        option_with(&set, "In-process").cells[0].contains("on a warm cache"),
        "flattened, not dropped"
    );
}

#[tokio::test]
async fn markdown_that_would_run_in_the_browser_does_not_reach_a_header_or_a_cell() {
    let (_dir, pool, app) = fresh_app().await;
    let running = "Careful now. <script>alert('pwned')</script> \
         <img src=\"x\" onerror=\"alert('pwned')\"> \
         [click me](javascript:alert('pwned'))";
    let mut asking = tabulated_set();
    asking.questions[0].columns[0] = running.to_owned();
    asking.questions[0].options[0].cells[0] = running.to_owned();

    let (view, json) = set_json(&app, &pool, &asking).await;

    assert!(view.questions[0].ask.columns[0].contains("Careful now."));
    assert!(option_with(&view, "In-process").cells[0].contains("Careful now."));
    assert_sanitised(&json, "the Answer Table");
}

#[tokio::test]
async fn markdown_that_would_run_in_the_browser_does_not_reach_an_option() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.questions[0].options[0].text = "Careful now. <script>alert('pwned')</script> \
         <img src=\"x\" onerror=\"alert('pwned')\"> \
         [click me](javascript:alert('pwned'))"
        .to_owned();

    let (view, json) = set_json(&app, &pool, &set).await;

    let text = &view.questions[0].ask.options[0].text_html;
    assert!(text.contains("Careful now."), "expected the Option's words");
    assert!(
        text.contains("click me"),
        "expected the link's words, which are all that is left of it:\n{text}"
    );
    assert_sanitised(&json, "the Option");
}

#[tokio::test]
async fn a_settled_sets_material_is_rendered_the_way_a_waiting_ones_is() {
    let (_dir, pool, app) = fresh_app().await;

    let (answered, _) = answered_set(&app, &pool, &marked_up_set(), &decided_every_way()).await;
    let (locked, _) = locked_set(&app, &pool, &marked_up_set()).await;

    // A settled Set is read for what was asked as well as for what was decided,
    // so nothing about the rendering turns on where it stands.
    for set in [&answered, &locked] {
        assert!(
            set.questions[0]
                .ask
                .text_html
                .contains("<code>redis</code>")
                && set.questions[1].subquestions[0]
                    .text_html
                    .contains("<td>Retry-After</td>")
                && option_with(set, "Counter::local")
                    .text_html
                    .contains("<code>Counter::local</code>"),
            "a settled Set's markdown is rendered too"
        );
    }
}

#[tokio::test]
async fn where_the_ask_came_from_travels_with_it_and_nothing_does_when_there_is_nowhere() {
    let (_dir, pool, app) = fresh_app().await;

    let (from_a_repo, _) = set_json(&app, &pool, &full_grammar_set()).await;
    assert_eq!(from_a_repo.title, "Rate limiting for the public API");
    assert_eq!(from_a_repo.project.as_deref(), Some("verkstead"));
    assert_eq!(from_a_repo.branch.as_deref(), Some("solid-viewer"));

    let mut outside = full_grammar_set();
    outside.project = None;
    outside.branch = None;
    let (from_nowhere, _) = set_json(&app, &pool, &outside).await;
    assert_eq!(from_nowhere.project, None);
    assert_eq!(from_nowhere.branch, None);
}

/// The Nothing-else option is drawn from where the Conversation stands rather
/// than from anything in the Set, so what the payload has to carry is that
/// standing — and which ending the mark would bring about with it, the two
/// states whose rounds carry the box ending differently.
#[tokio::test]
async fn only_a_follow_ups_and_an_investigations_sets_carry_the_option() {
    for state in [
        store::State::draft(),
        store::State::named("grilling"),
        store::State::named("implementing"),
        store::State::named("wrapping"),
        store::State::done(),
        store::State::closed(),
    ] {
        let (_dir, pool, app) = fresh_app().await;
        store::set_state(&pool, ASKING_FROM, state.clone())
            .await
            .unwrap();

        let (view, _) = set_json(&app, &pool, &full_grammar_set()).await;
        assert_eq!(
            view.ending, None,
            "a Set asked from a Conversation in {state:?} carries no option"
        );
    }

    for (state, ending) in [
        (
            store::State::named("follow-up"),
            verkstead_render::Ending::FollowUp,
        ),
        (
            store::State::named("investigating"),
            verkstead_render::Ending::Investigation,
        ),
    ] {
        let (_dir, pool, app) = fresh_app().await;
        store::set_state(&pool, ASKING_FROM, state.clone())
            .await
            .unwrap();

        let (view, _) = set_json(&app, &pool, &full_grammar_set()).await;
        assert_eq!(
            view.ending,
            Some(ending),
            "a round of {state:?} carries the option, worded for what it ends"
        );
    }
}

/// What the option is drawn from is the Conversation, so a Set stored before any
/// of this — or asked earlier in the same Conversation — is untouched by it: the
/// stored body is the agent's words and nothing about the ending is written into
/// it.
#[tokio::test]
async fn nothing_about_the_option_reaches_the_stored_set() {
    let (_dir, pool, app) = fresh_app().await;
    store::set_state(&pool, ASKING_FROM, store::State::named("follow-up"))
        .await
        .unwrap();

    let asked = full_grammar_set();
    let stored = put(&pool, &asked).await.unwrap();
    let (view, _) = fetch_set(&app, stored.id).await;
    assert_eq!(view.ending, Some(verkstead_render::Ending::FollowUp));

    let body: (String,) = sqlx::query_as("SELECT body FROM question_sets WHERE id = ?")
        .bind(stored.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let read: QuestionSet = serde_json::from_str(&body.0).unwrap();

    assert_eq!(
        read, asked,
        "the Set is stored exactly as the agent sent it"
    );
}

#[tokio::test]
async fn a_preface_of_nothing_but_whitespace_is_the_same_as_none() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.preface = Some("   \n".to_owned());

    let (view, _) = set_json(&app, &pool, &set).await;

    assert_eq!(
        view.preface_html, None,
        "there is no section to draw for an empty Preface"
    );
}

#[tokio::test]
async fn a_postscript_of_nothing_but_whitespace_is_the_same_as_none() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.postscript = Some("   \n".to_owned());

    let (view, _) = set_json(&app, &pool, &set).await;

    assert_eq!(
        view.postscript_html, None,
        "an empty Postscript is the same as none, exactly as the Preface is"
    );
}

#[tokio::test]
async fn the_attached_diff_is_rendered_per_file_and_highlighted_by_the_server() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.diffs = vec![own_block()];

    let (view, _) = set_json(&app, &pool, &set).await;
    let [block] = &view.diff[..] else {
        panic!(
            "one repository's changes are one block, got {:?}",
            view.diff
        );
    };

    // The paths travel beside the HTML and in Diff order, because the viewer's
    // table of contents is built from both: `paths[0]` is what `#diff-1` shows.
    assert_eq!(block.diff.paths, ["src/limits.rs", "notes.txt"]);
    assert_eq!(
        block.diff.html.matches(r#"class="diffFile""#).count(),
        2,
        "expected one section per file, whatever git knew of it:\n{}",
        block.diff.html
    );

    // The colouring comes from the server: the viewer gets no diff parser.
    assert!(
        block.diff.html.contains("diffLine add"),
        "{}",
        block.diff.html
    );
    assert!(
        block.diff.html.contains("diffLine del"),
        "{}",
        block.diff.html
    );
    assert!(
        block.diff.html.contains(r#"<span class="tok-"#),
        "expected the Rust file highlighted server-side:\n{}",
        block.diff.html
    );
}

#[tokio::test]
async fn the_conversations_own_repository_drawn_alone_is_drawn_without_a_label() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.diffs = vec![own_block()];

    let (view, _) = set_json(&app, &pool, &set).await;

    assert_eq!(
        view.diff.first().and_then(|block| block.repo.clone()),
        None,
        "an unlabeled block means the work's own repo, so naming it would be naming it twice"
    );
}

/// And the other way round, which is the whole reason the block says which
/// repository is the Conversation's own: a companion's block is the whole of the
/// Diff whenever the work's own Worktree is clean and the companion's is not.
/// Unlabeled it would read as the work's own repository's, which is what an
/// unlabeled block means.
#[tokio::test]
async fn a_companions_block_is_labeled_even_as_the_whole_of_the_diff() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.diffs = vec![companion_block()];

    let (view, _) = set_json(&app, &pool, &set).await;

    assert_eq!(
        view.diff.first().and_then(|block| block.repo.clone()),
        Some("askance".to_owned()),
        "it is somebody else's repository however little else is uncommitted"
    );
}

#[tokio::test]
async fn every_repositorys_block_is_labeled_once_more_than_one_is_drawn() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.diffs = vec![own_block(), companion_block()];

    let (view, _) = set_json(&app, &pool, &set).await;

    assert_eq!(
        view.diff
            .iter()
            .map(|block| block.repo.as_deref())
            .collect::<Vec<_>>(),
        [Some("verkstead"), Some("askance")],
        "the blocks are labeled and in the order they were composed"
    );

    // The anchors are ids on one page, so the second block's files carry on from
    // where the first left off rather than restarting at `diff-1`.
    assert_eq!(view.diff[1].diff.paths, ["src/set.rs"]);
    assert!(
        view.diff[1].diff.html.contains(r#"id="diff-3""#),
        "the second block's file is the Diff's third:\n{}",
        view.diff[1].diff.html
    );
}

#[tokio::test]
async fn a_set_with_no_diff_carries_none() {
    let (_dir, pool, app) = fresh_app().await;
    let set = full_grammar_set();
    assert!(
        set.diff.is_none() && set.diffs.is_empty(),
        "this Set is the one without a Diff"
    );

    let (view, _) = set_json(&app, &pool, &set).await;

    assert!(view.diff.is_empty(), "there is no Diff section to draw");
}

#[tokio::test]
async fn a_set_stored_before_the_diff_was_a_list_is_drawn_from_the_one_it_has() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();

    // What every Set carried until the Diff became a block per repository: one
    // patch, no repository named. Nothing writes one again, and the ones already
    // stored go on being read.
    set.diff = Some(modified_and_untracked_diff());

    let (view, _) = set_json(&app, &pool, &set).await;
    let [block] = &view.diff[..] else {
        panic!("the one patch is the one block, got {:?}", view.diff);
    };

    assert_eq!(block.repo, None, "there is no repository to name it by");
    assert_eq!(block.diff.paths, ["src/limits.rs", "notes.txt"]);
    assert!(
        block.diff.html.contains(r#"id="diff-1""#),
        "anchored from one, exactly as it always was:\n{}",
        block.diff.html
    );
}

#[tokio::test]
async fn a_set_carrying_a_diagram_says_so_and_hands_over_the_block_to_draw_it_from() {
    let (_dir, pool, app) = fresh_app().await;

    let (view, _) = set_json(&app, &pool, &diagrammed_set()).await;

    // Answered by the server, from the HTML it has just rendered: it decides
    // whether the page loads the renderer at all, and three and a half megabytes
    // of mermaid is not something to fetch on the chance that it is wanted.
    assert!(view.diagrams, "a Diagram in the Preface is a Diagram");
    assert!(
        view.preface_html
            .as_deref()
            .is_some_and(|html| html.contains(r#"<pre class="mermaid">"#)),
        "expected the block the renderer draws from"
    );
}

#[tokio::test]
async fn a_diagram_in_a_question_says_so_just_the_same() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.questions[1].subquestions[0].text =
        "Which way round?\n\n```mermaid\ngraph TD;\n  a-->b;\n```\n".to_owned();

    let (view, _) = set_json(&app, &pool, &set).await;

    assert!(
        view.diagrams,
        "a Diagram is a Diagram wherever the agent wrote it"
    );
    assert!(
        view.questions[1].subquestions[0]
            .text_html
            .contains(r#"<pre class="mermaid">"#)
    );
}

#[tokio::test]
async fn a_diagram_in_the_postscript_says_so_just_the_same() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.preface = Some("`POST /v1/messages` has no rate limit.\n".to_owned());
    set.postscript = Some(
        concat!(
            "Where the counter would live:\n",
            "\n",
            "```mermaid\n",
            "graph LR;\n",
            "  client-->api;\n",
            "  api-->redis;\n",
            "```\n",
        )
        .to_owned(),
    );

    let (view, _) = set_json(&app, &pool, &set).await;

    assert!(
        view.diagrams,
        "a Diagram is a Diagram wherever the agent wrote it, the Postscript included"
    );
    assert!(
        view.postscript_html
            .as_deref()
            .is_some_and(|html| html.contains(r#"<pre class="mermaid">"#)),
        "expected the block the renderer draws from"
    );
}

#[tokio::test]
async fn a_set_with_no_diagram_says_so_however_much_other_markup_it_has() {
    let (_dir, pool, app) = fresh_app().await;

    // Fences and tables and code spans throughout, and not one Diagram: this is
    // what almost every Set looks like, and none of them should pay for the
    // renderer.
    let (view, json) = set_json(&app, &pool, &marked_up_set()).await;

    assert!(!view.diagrams);
    assert!(
        !json.contains("mermaid"),
        "a Set with no Diagram should not mention mermaid at all:\n{json}"
    );
}

#[tokio::test]
async fn a_diagram_the_renderer_cannot_draw_still_arrives_as_its_source() {
    let (_dir, pool, app) = fresh_app().await;
    let mut set = full_grammar_set();
    set.preface = Some("```mermaid\nnot a diagram at all\n```\n".to_owned());

    let (view, json) = set_json(&app, &pool, &set).await;

    // The server does not parse mermaid, and neither does it complain: whether
    // this draws is decided in the browser, and a diagram that will not draw is
    // left as the block a human can read. What must not be carried is any word
    // about it — the fallback is silent.
    assert!(
        view.preface_html
            .as_deref()
            .is_some_and(|html| html.contains(r#"<pre class="mermaid">not a diagram at all"#)),
        "expected the source exactly as the agent wrote it"
    );
    for complaint in ["Syntax error", "error in text", "mermaid-error"] {
        assert!(
            !json.contains(complaint),
            "the fallback says nothing, and this carried `{complaint}`:\n{json}"
        );
    }
}

#[tokio::test]
async fn a_set_says_where_it_stands_in_each_of_the_three_ways_it_can() {
    let (_dir, pool, app) = fresh_app().await;

    let (waiting, _) = set_json(&app, &pool, &full_grammar_set()).await;
    assert_eq!(waiting.standing, Standing::Waiting(Liveness::Waiting));

    let (answered, _) = answered_set(&app, &pool, &full_grammar_set(), &decided_every_way()).await;
    let Standing::Answered(Answered {
        submitted_at,
        response,
    }) = answered.standing
    else {
        panic!("expected an answered Set, got {:?}", answered.standing);
    };
    // What the human decided, whole: the Option taken beside the one the agent
    // recommended, whatever was written, the questions that went back open, and
    // the word about the Set as a whole.
    assert_eq!(response, decided_every_way());
    assert!(!submitted_at.is_empty(), "expected when it was answered");

    let (locked, _) = locked_set(&app, &pool, &full_grammar_set()).await;
    let Standing::LockedUnanswered(locked_at) = locked.standing else {
        panic!(
            "expected a Set closed unanswered, got {:?}",
            locked.standing
        );
    };
    assert!(!locked_at.is_empty(), "expected when it was closed");
}

#[tokio::test]
async fn a_set_this_build_cannot_read_gives_an_account_of_itself_rather_than_failing() {
    let (_dir, pool, app) = fresh_app().await;
    let id = unreadable_set(&pool, &full_grammar_set()).await;

    let (reading, json) = fetch_reading(&app, id).await;

    let SetReading::Unreadable(unreadable) = reading else {
        panic!("expected an unreadable Set, got {json}");
    };

    assert_eq!(unreadable.id, id);
    assert_eq!(
        unreadable.conversation, ASKING_FROM,
        "the way back is the Conversation it was asked from, as it is for a Set \
         that reads"
    );
    assert!(
        unreadable.why.contains("accepted_by"),
        "the reason should name the field the schema has retired, got {:?}",
        unreadable.why
    );
    assert!(
        unreadable.body.contains("accepted_by")
            && unreadable
                .body
                .contains("Six changes, each independently testable."),
        "the stored body should come back as it was written, got {:?}",
        unreadable.body
    );
}

#[tokio::test]
async fn what_was_asked_is_never_rewritten_to_make_it_readable() {
    let (_dir, pool, app) = fresh_app().await;
    let id = unreadable_set(&pool, &full_grammar_set()).await;

    // Read it the two ways there are to read one — its own page, and the
    // Timeline it is on — because either quietly repairing the record would be
    // the same loss.
    fetch_reading(&app, id).await;
    get(&app, &format!("/api/ui/conversations/{ASKING_FROM}")).await;

    let stored: String = sqlx::query_scalar("SELECT body FROM question_sets WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert!(
        stored.contains("accepted_by"),
        "the stored body is the record of what was asked and stays as it was, \
         got {stored:?}"
    );
}

#[tokio::test]
async fn an_unreadable_set_costs_its_own_row_and_nothing_else_on_the_timeline() {
    let (_dir, pool, app) = fresh_app().await;

    // A Timeline with one of each around it, so that what is being asked is
    // whether the rest of it survives rather than whether one row draws.
    store::save_brief(&pool, ASKING_FROM, "# What the queue does with a failure\n")
        .await
        .unwrap();
    let readable = put(&pool, &full_grammar_set()).await.unwrap();
    let unreadable = unreadable_set(&pool, &full_grammar_set()).await;
    store::note(&pool, ASKING_FROM, "Started stage 02.")
        .await
        .unwrap();

    let json = get(&app, &format!("/api/ui/conversations/{ASKING_FROM}")).await;
    let view: verkstead_render::ConversationView = serde_json::from_str(&json).unwrap();

    let drawn: Vec<&str> = view
        .timeline
        .iter()
        .map(|event| match event {
            verkstead_render::TimelineEvent::Brief(_) => "brief",
            verkstead_render::TimelineEvent::QuestionSet(_) => "question-set",
            verkstead_render::TimelineEvent::UnreadableSet(_) => "unreadable-set",
            verkstead_render::TimelineEvent::Notice(_) => "notice",
            other => panic!("nothing here writes {other:?}"),
        })
        .collect();

    assert_eq!(
        drawn,
        ["brief", "question-set", "unreadable-set", "notice"],
        "everything readable is drawn as usual, and the unreadable Set is a row \
         of its own rather than an omission:\n{json}"
    );

    let verkstead_render::TimelineEvent::UnreadableSet(row) = &view.timeline[2] else {
        unreachable!("just asserted");
    };

    assert_eq!(row.set_id, unreadable);
    assert!(
        row.why.contains("accepted_by"),
        "the row says why it cannot be read, got {:?}",
        row.why
    );

    let verkstead_render::TimelineEvent::QuestionSet(read) = &view.timeline[1] else {
        unreachable!("just asserted");
    };

    assert_eq!(
        read.set_id, readable.id,
        "and the Set beside it is drawn with its table as it always was"
    );
    assert!(!read.rows.is_empty());
}

#[tokio::test]
async fn an_unreadable_set_cannot_be_answered_by_anything() {
    let (_dir, pool, app) = fresh_app().await;
    let id = unreadable_set(&pool, &full_grammar_set()).await;

    // Not offered on the page — the reading carries no standing to draw the
    // sheet from — and refused underneath it too, which is what makes that an
    // account of the Set rather than a courtesy of the viewer. A Response is
    // checked against the Questions it resolves, and there are none to be had.
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/ui/sets/{id}/response"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_string(&decided_every_way()).unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let answered: Option<store::StoredResponse> = store::load_response(&pool, id).await.unwrap();
    assert!(
        answered.is_none(),
        "nothing was stored against a Set nobody could check a Response against"
    );
}

/// Nothing that would run in a browser survived the rendering, wherever in the
/// payload it was written.
///
/// Asked of the whole payload rather than of the one field, because the point is
/// that there is nowhere for it to have gone.
fn assert_sanitised(json: &str, wrote_it: &str) {
    assert!(
        !json.contains("alert('pwned')"),
        "{wrote_it}'s script should have been sanitised away:\n{json}"
    );
    assert!(
        !json.contains("onerror"),
        "{wrote_it}'s event handler should have been sanitised away:\n{json}"
    );
    assert!(
        !json.contains("javascript:"),
        "{wrote_it}'s script link should have been sanitised away:\n{json}"
    );
}

/// The grilling's closing move: whatever is still worth asking, and the
/// `proposal` block that puts the direction chooser on the page.
///
/// The rationale is markdown, because the chooser renders it — which is the
/// whole reason it travels as a rationale rather than as a word.
fn wrap_up_proposal() -> QuestionSet {
    QuestionSet {
        title: "Ready to build the usage-limit pause".to_owned(),
        preface: Some("We settled all four questions. Here is what I think we build.\n".to_owned()),
        questions: vec![Question {
            label: "Q9".to_owned(),
            text: "Anything above you want changed before we build it?".to_owned(),
            columns: Vec::new(),
            options: Vec::new(),
            subquestions: Vec::new(),
        }],
        postscript: None,
        proposal: Some(verkstead_schema::Proposal {
            direction: verkstead_schema::Direction::TaskList,
            rationale: "Five changes that barely touch each other: the detector, the \
                        pause, the notification, the resume and the window arithmetic.\n\n\
                        - **Inline** would be one session holding all five at once\n\
                        - **A roadmap** is more ceremony than two days of work needs\n"
                .to_owned(),
            wants: Vec::new(),
            offers: Vec::new(),
        }),
        project: Some("verkstead".to_owned()),
        branch: Some("usage-limits".to_owned()),
        diff: None,
        diffs: Vec::new(),
    }
}

/// The closing proposal again, wanting Windows for a part of the work that can
/// be verified nowhere else.
fn wanting_windows() -> QuestionSet {
    let mut set = wrap_up_proposal();
    set.proposal
        .as_mut()
        .expect("the wrap-up carries a proposal")
        .wants
        .push(verkstead_schema::Want {
            platform: verkstead_schema::WantedPlatform::Windows,
            reason: "the ConPTY stage and its `cfg(windows)` tests".to_owned(),
        });
    set
}

/// The human accepting it, which is picking a direction on the chooser — and
/// picking one the agent did not recommend, because that is as much an
/// acceptance as agreeing with it.
/// Settle a Conversation's Pairings: a Profile apiece, in the order the roles
/// are read in, each with the first model it lists.
///
/// All of them while the Conversation is still drafting, which is the only state
/// any of them can be recorded in — every fixture below chooses before it
/// advances.
async fn pairings(pool: &SqlitePool, conversation: i64, profiles: &[store::Profile]) {
    store::set_grilling_pairing(pool, conversation, &profiles[0].id, profiles[0].model())
        .await
        .unwrap();
    store::set_implementation_pairing(pool, conversation, &profiles[1].id, profiles[1].model())
        .await
        .unwrap();
    store::set_review_pairing(pool, conversation, &profiles[2].id, profiles[2].model())
        .await
        .unwrap();
}

/// One round of a follow-up: an ordinary Set, closed with a Postscript.
///
/// Nothing on it says it is a follow-up's — that is where the Conversation
/// stands, which is the whole point of the arrangement. What makes its fixture
/// different from any other waiting Set's is the state it was asked from.
fn follow_up_round() -> QuestionSet {
    QuestionSet {
        title: "The reset header, and what the window should be".to_owned(),
        preface: Some(
            "The header is in and pushed. Two things I could not settle from the code.\n"
                .to_owned(),
        ),
        questions: vec![
            Question {
                label: "Q1".to_owned(),
                text: "Should `Retry-After` be seconds or a timestamp?".to_owned(),
                columns: Vec::new(),
                options: vec![
                    option(1, "Seconds, which is what the spec's examples use", true),
                    option(2, "An HTTP-date, which is easier to read in a log", false),
                ],
                subquestions: Vec::new(),
            },
            Question {
                label: "Q2".to_owned(),
                text: "The window is a minute. Was that deliberate?".to_owned(),
                columns: Vec::new(),
                options: Vec::new(),
                subquestions: Vec::new(),
            },
        ],
        postscript: Some(
            "Both are pushed as separate commits, so the second can go on its own.\n".to_owned(),
        ),
        proposal: None,
        project: Some("verkstead".to_owned()),
        branch: Some("rate-limiting".to_owned()),
        diff: None,
        diffs: Vec::new(),
    }
}

fn accepting_the_proposal() -> Response {
    Response {
        answers: vec![Answer {
            label: "Q9".to_owned(),
            selected: None,
            free_text: None,
            unanswered: true,
            attachments: Vec::new(),
            added: Vec::new(),
        }],
        comment: None,
        direction: Some(verkstead_schema::Direction::Inline),
        nothing_else: false,
        added: Vec::new(),
        attachments: Vec::new(),
    }
}

/// Where the golden fixtures are written, relative to this crate.
const FIXTURES: &str = "../../web/tests/fixtures";

/// Leave the viewer's component tests a payload of each shape, exactly as this
/// server writes one.
///
/// Committed, and rewritten by every run of this test: the diff is the review.
/// A viewer test fed by a hand-written mock proves only that the mock and the
/// component agree — these files are what the endpoint actually said.
///
/// Everything a clock would otherwise decide is pinned, so that a run today and
/// a run next week write the same bytes: every settling stamp is overwritten
/// with a stated minute after the fact, and it is the viewer that words one.
///
/// Written where the `gh` it needs can be a shell script — see [`told_app`] —
/// which is both Unixes. The files are committed and the viewer's own job reads
/// them, so what a Windows run would add is a second machine writing the same
/// bytes.
#[cfg(unix)]
#[tokio::test]
async fn the_viewers_own_tests_are_fed_from_here() {
    // A Set to answer: every feature of the question grammar, the agent's markup
    // throughout, and a Diff attached — one repository's, which is the Diff a
    // Conversation with no companions has and the one every page drew until
    // there could be more than one.
    let (_dir, pool, app) = fresh_app().await;
    let mut answering = marked_up_set();
    answering.diffs = vec![own_block()];
    let (_, json) = set_json(&app, &pool, &answering).await;
    write("set-answering.json", &json);

    // And the same Set asked with a read-write companion beside the work, which
    // is the Diff of more than one repository: a labeled block each, in the
    // order they were composed.
    let (_dir, pool, app) = fresh_app().await;
    let mut alongside = marked_up_set();
    alongside.diffs = vec![own_block(), companion_block()];
    let (_, json) = set_json(&app, &pool, &alongside).await;
    write("set-alongside.json", &json);

    // And a Set whose Diff holds pictures, which draws each as a picture rather
    // than as code: the placeholders the viewer fetches into are the renderer's.
    let (_dir, pool, app) = fresh_app().await;
    let mut pictured = marked_up_set();
    pictured.diffs = vec![pictured_block()];
    let (_, json) = set_json(&app, &pool, &pictured).await;
    write("set-pictured.json", &json);

    // The same Set answered, which is the same page read rather than filled in
    // — with a file on two of its Answers, because a settled Set carries what
    // was put on it and the record draws each Answer's own row of pills.
    let (_dir, pool, app) = fresh_app().await;
    let (_, json) = answered_set_holding(
        &app,
        &pool,
        &marked_up_set(),
        &decided_every_way(),
        &[
            ("Q1", "the-counter-we-have.rs", 2_184),
            ("Q2b", "429-as-we-send-it.json", 618),
        ],
    )
    .await;
    write("set-answered.json", &pinned(&json));

    // And closed unanswered, which is the one standing with no Response behind
    // it — and which keeps what was attached before it was locked: nobody
    // answered it, and the files are on the record all the same.
    let (_dir, pool, app) = fresh_app().await;
    let (_, json) = locked_set_holding(
        &app,
        &pool,
        &marked_up_set(),
        &[("Q1", "the-window-that-stalled.log", 128_411)],
    )
    .await;
    write("set-locked.json", &pinned(&json));

    // And the one that is no standing at all: a stored body this build cannot
    // read, which is the record drawn as itself with nothing to press.
    let (_dir, pool, app) = fresh_app().await;
    let id = unreadable_set(&pool, &marked_up_set()).await;
    let (_, json) = fetch_reading(&app, id).await;
    write("set-unreadable.json", &json);

    // A Set with a Diagram in it, which is the only kind whose page loads the
    // renderer.
    let (_dir, pool, app) = fresh_app().await;
    let (_, json) = set_json(&app, &pool, &diagrammed_set()).await;
    write("set-diagram.json", &json);

    // The grilling's closing Set, which is the one kind whose page carries the
    // direction chooser: the recommendation to mark and the rationale to draw
    // beside the three choices.
    let (_dir, pool, app) = fresh_app().await;
    let (_, json) = set_json(&app, &pool, &wrap_up_proposal()).await;
    write("set-proposing.json", &json);

    // And the same one answered with a direction picked on it, which is the
    // record of the choice — there is no Event of its own for one.
    let (_dir, pool, app) = fresh_app().await;
    let (_, json) = answered_set(&app, &pool, &wrap_up_proposal(), &accepting_the_proposal()).await;
    write("set-proposed.json", &pinned(&json));

    // The same closing Set wanting a platform, which is what puts the line
    // saying so under the three directions.
    let (_dir, pool, app) = fresh_app().await;
    let (_, json) = set_json(&app, &pool, &wanting_windows()).await;
    write("set-wanting.json", &json);

    // A round of a follow-up, which is one of the two kinds whose closing
    // section carries the Nothing-else option. An ordinary Set in every other
    // respect: what puts the option there is the Conversation being in Follow-up
    // while it is answered, which is why this one is asked from a steered
    // Conversation rather than built differently.
    let (_dir, pool, app) = fresh_app().await;
    store::set_state(&pool, ASKING_FROM, store::State::named("follow-up"))
        .await
        .unwrap();
    let (_, json) = set_json(&app, &pool, &follow_up_round()).await;
    write("set-following-up.json", &json);

    // And a round of an investigation, which is the other: the same box over the
    // other ending, so the page has both wordings to draw from the payload rather
    // than one of them and a guess.
    let (_dir, pool, app) = fresh_app().await;
    store::set_state(&pool, ASKING_FROM, store::State::named("investigating"))
        .await
        .unwrap();
    let (_, json) = set_json(&app, &pool, &follow_up_round()).await;
    write("set-investigating.json", &json);

    // The Repo list: two registrations, put in through the store rather than
    // through the endpoint, because what is being written here is the shape of a
    // row — and going in the front way would mean building a git repository on
    // disk, which is `repos.rs`'s subject and not this one's.
    let (_dir, pool, app) = empty_app().await;
    for (path, name, branch) in [
        ("/srv/repos/verkstead", "verkstead", "main"),
        ("/srv/repos/askance", "askance", "trunk"),
    ] {
        store::register_repo(&pool, std::path::Path::new(path), name, branch)
            .await
            .unwrap()
            .unwrap();
    }
    write(
        "repos.json",
        &pin_origins(&get(&app, "/api/ui/repos").await),
    );

    // The abandoned roadmaps: what a registered Repo holds that nothing is
    // driving, drawn as a notice under the new-conversation box.
    //
    // This one has to be a real *repository*, and one with real commits on its
    // default branch: the whole reading is `ls-tree` and `show` against a Repo's
    // own git directory, and there is no worktree anywhere in it. Nothing in the
    // payload is a path, so there is nothing here to pin afterwards.
    let (_dir, pool, app) = empty_app().await;

    let repo = _dir.path().join("repos/verkstead");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "--initial-branch", "main"]);
    git(&repo, &["config", "user.email", "test@verkstead.invalid"]);
    git(&repo, &["config", "user.name", "Verkstead Test"]);

    // Two roadmaps written by something that was not this Verkstead — which is
    // what adoption is for — each with a stage left and a brief to start it
    // from. And a third that finished, which is not abandoned and says nothing.
    for (name, index, briefs) in [
        (
            "mvp",
            "# MVP roadmap\n\n\
             Turns the clone into the platform it was designed as.\n\n\
             ## Stages\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md)\n\
             - [x] 02: Grilling — [brief](02-grilling.md)\n\
             - [x] 03: Implementation — [brief](03-implementation.md)\n\
             - [ ] 04: Wrap-up — [brief](04-wrap-up.md)\n",
            "04-wrap-up.md",
        ),
        (
            "public-release",
            "# Public release roadmap\n\n\
             What has to be true before anybody else installs this.\n\n\
             ## Stages\n\n\
             - [ ] 01: Packaging — [brief](01-packaging.md)\n\
             - [ ] 02: Documentation — [brief](02-documentation.md)\n",
            "01-packaging.md",
        ),
        (
            "askance-parity",
            "# Askance parity roadmap\n\n\
             Everything the clone was taken for, and all of it done.\n\n\
             ## Stages\n\n\
             - [x] 01: The asking half — [brief](01-asking.md)\n",
            "01-asking.md",
        ),
    ] {
        let directory = repo.join("docs/roadmaps").join(name);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("ROADMAP.md"), index).unwrap();
        std::fs::write(directory.join(briefs), "# a stage brief\n").unwrap();
    }

    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-m", "docs: the roadmaps as they stand"]);

    // And a fourth on a branch of its own that the default branch has not
    // swallowed, which is the ordinary shape of a roadmap staged in Verkstead
    // and not merged yet: invisible at the default tip, and the effort most
    // likely to be the one somebody wants carried on. Its row names the branch,
    // because that is the base adopting it fixes the Conversation to.
    git(&repo, &["checkout", "-q", "-b", "tobi/steer"]);

    let steer = repo.join("docs/roadmaps/steer");
    std::fs::create_dir_all(&steer).unwrap();
    std::fs::write(
        steer.join("ROADMAP.md"),
        "# Steer roadmap\n\n\
         Taking a run somewhere else, mid-flight.\n\n\
         ## Stages\n\n\
         - [ ] 01: One stop and steer — [brief](01-stop-and-steer.md)\n",
    )
    .unwrap();
    std::fs::write(steer.join("01-stop-and-steer.md"), "# a stage brief\n").unwrap();

    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-m", "docs: stage the steer roadmap"]);
    git(&repo, &["checkout", "-q", "main"]);

    let registered = store::register_repo(&pool, &repo, "verkstead", "main")
        .await
        .unwrap()
        .unwrap();

    // And a second registration with no repository behind it, which is what a
    // Repo with nothing to say looks like: no notice at all rather than an empty
    // one.
    store::register_repo(
        &pool,
        std::path::Path::new("/srv/repos/askance"),
        "askance",
        "trunk",
    )
    .await
    .unwrap()
    .unwrap();

    write(
        "abandoned-roadmaps.json",
        &get(&app, "/api/ui/abandoned-roadmaps").await,
    );

    // And what clicking one of those roadmaps makes: a Conversation in Draft
    // adopting `mvp`, which is the adoption-shaped page. Put in through the
    // store for the reason everything else here is, and because the branch name
    // the server invents is a random one a fixture could not hold still — it is
    // discarded at the press anyway, a stage being worked on its own slug.
    //
    // Nothing is chosen on it. Both Profiles are the human's to fix before
    // adopting and nothing at the Repo level supplies them, so unchosen is the
    // state this page opens in. The Repo's path is the one thing here the
    // filesystem decided, and it is pinned like every other.
    let adopting = store::start_adoption(
        &pool,
        registered.id,
        "spring-otter",
        "mvp",
        THIS_DEVICE,
        None,
    )
    .await
    .unwrap()
    .unwrap();

    write(
        "conversation-adopting.json",
        &pin_repo(
            &pin_health(&pin_timeline(
                &get(&app, &format!("/api/ui/conversations/{adopting}")).await,
            )),
            "/srv/repos/verkstead",
        ),
    );

    // And a **Draft** from before there were Processes: one started off the
    // retired *Wrap up a pull request* level, which reads as a Review pointed at
    // the pull request it was made for. Put in through the store for the reason
    // the adoption above is, and because that level's own start is gone — what it
    // left behind is the adoption row, and this is it.
    //
    // Its Brief is the human's, as every Review's is: nothing about the pull
    // request is read into it.
    let wrapping_up =
        store::start_unnamed_conversation(&pool, registered.id, "quiet-heron", THIS_DEVICE, None)
            .await
            .unwrap()
            .unwrap();

    store::hold_pull_request(
        &pool,
        wrapping_up,
        &store::AdoptedPullRequest {
            number: 41,
            title: "Rate limiting for the public API".to_owned(),
            url: "https://github.com/tobico/verkstead/pull/41".to_owned(),
            head: "rate-limiting".to_owned(),
            base: "main".to_owned(),
        },
    )
    .await
    .unwrap();

    store::save_brief(
        &pool,
        wrapping_up,
        "# Rate limiting for the public API\n\n\
         Counts every request against a window shared between the instances.\n",
    )
    .await
    .unwrap();

    write(
        "conversation-pull-request.json",
        &pin_repo(
            &pin_health(&pin_timeline(
                &get(&app, &format!("/api/ui/conversations/{wrapping_up}")).await,
            )),
            "/srv/repos/verkstead",
        ),
    );

    // The workbench: the sidebar, and one Conversation opened — a Brief written,
    // a branch named, and the base commit overridden, which is the whole of what
    // a drafting Conversation carries. Put in through the store for the reason
    // the Repos are: going in the front way means a git repository on disk,
    // which is `conversations.rs`'s subject and not this one's.
    //
    // Over a settings file rather than over nowhere, which is the one thing
    // these fixtures need that the Sets above do not: a Conversation's chips
    // are references by name to the MCP servers declared there, and each one
    // comes back saying whether it still points at anything. So the
    // declarations are written first, and a Conversation is then given one that
    // is there and one that is not.
    let (_dir, pool, app) = declaring_app().await;
    let mut repos = Vec::new();
    for (path, name, branch) in [
        ("/srv/repos/verkstead", "verkstead", "main"),
        ("/srv/repos/askance", "askance", "trunk"),
    ] {
        repos.push(
            store::register_repo(&pool, std::path::Path::new(path), name, branch)
                .await
                .unwrap()
                .unwrap(),
        );
    }

    // One Agent Profile per role, so the pickers are a choice rather than a row
    // — and so the three roles can hold different ones, which is the ordinary
    // arrangement: grill on fable, implement on opus, review on sonnet. Their
    // pairs are paths nothing is at, which is exactly what the broken reading is
    // for: this app watches nothing, so every Profile it reads back is broken,
    // and these fixtures are what the viewer's tests draw that state from.
    //
    // One of them lists more than one model, because a Profile carries the whole
    // list of what its account can launch and the viewer draws every entry.
    let mut profiles = Vec::new();
    for (name, home, models) in [
        ("fable", "/srv/accounts/fable", &["claude-fable-5"][..]),
        (
            "opus",
            "/srv/accounts/opus",
            &["claude-opus-5", "claude-haiku-4-5-20251001"][..],
        ),
        ("sonnet", "/srv/accounts/sonnet", &["claude-sonnet-5"][..]),
    ] {
        profiles.push(
            store::create_profile(
                &pool,
                &store::ProfileFacts {
                    name: Some(name.to_owned()),
                    account: store::Account::claude(
                        std::path::PathBuf::from(format!("{home}/.claude")),
                        std::path::PathBuf::from(format!("{home}/.claude.json")),
                    ),
                    models: models.iter().map(|model| (*model).to_owned()).collect(),
                    memory: true,
                },
            )
            .await
            .unwrap()
            .unwrap(),
        );
    }
    let profiles = numbered(&pool, profiles).await;
    write(
        "profiles.json",
        &pin_health(&get(&app, "/api/ui/profiles").await),
    );

    // And the harnesses the server can run, which every name, mark and path
    // field the viewer draws is read off.
    write("harnesses.json", &get(&app, "/api/ui/harnesses").await);

    let drafting =
        store::start_conversation(&pool, repos[0].id, "rate-limiting", THIS_DEVICE, None)
            .await
            .unwrap()
            .unwrap();
    pairings(&pool, drafting, &profiles).await;
    store::save_brief(
        &pool,
        drafting,
        "# Rate limiting for the public API\n\n\
         `POST /v1/messages` has no rate limit. One client sent 40k requests in a\n\
         minute and the queue was backed up for twenty.\n\n\
         - decide where the counter lives\n\
         - decide what a refused request is told\n",
    )
    .await
    .unwrap();

    // Pinned to a branch rather than left on the rule, so the fixture carries
    // the shape a picked base has: a name, resolved when grilling starts. What
    // it resolves to is only ever a commit once the work is on it, which the
    // grilling one below shows.
    store::set_base_commit(&pool, drafting, Some("release-1.4"))
        .await
        .unwrap();

    // And two files put on it, which is what the row of pills under the Brief
    // is drawn from. Put in through the store for the reason everything else
    // here is: what is being written is the shape of a row, and going in the
    // front way would mean bytes on a disk this fixture has no use for.
    //
    // Two of them because the row has to read as a row, and one of each shape
    // the pill draws: a short name, and one long enough that the viewer has to
    // truncate it.
    for (name, bytes) in [
        ("burst-2026-08-02.csv", 48_112_i64),
        ("the-queue-backed-up-for-twenty-minutes.png", 1_284_907_i64),
    ] {
        store::attach(&pool, drafting, store::Origin::Brief, name, bytes)
            .await
            .unwrap();
    }

    // And two MCP servers on it, which is what the chips beside those pills are
    // drawn from — one of each shape a chip has. `docs` is declared in the
    // settings above and points at something; `archive` is not, which is the
    // reference whose declaration has since been deleted, and the one thing a
    // chip says about itself. Which leaves `tickets` declared and unattached,
    // so the menu the chips come out of has a row to offer.
    for name in ["docs", "archive"] {
        assert!(
            store::attach_mcp_server(&pool, drafting, name)
                .await
                .unwrap()
        );
    }

    // And the other Repo added to work alongside it, which is what a companion
    // row on the setup card is drawn from — with the defaults an added one
    // carries, because that is the shape every companion starts in.
    assert_eq!(
        store::add_companion(&pool, drafting, repos[1].id)
            .await
            .unwrap(),
        store::Adding::Added,
    );

    // A second one, so the sidebar is a list rather than a row — and against the
    // other Repo, because what a row names beside the branch is which repository
    // the work is in.
    //
    // Started the way the New conversation button starts one, on a name nobody
    // has settled on: the row the viewer draws from this one is the Draft, which
    // is what a Conversation whose branch name is still Verkstead's own reads as.
    store::start_unnamed_conversation(&pool, repos[1].id, "amber-kestrel", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    // And a third that has been started, which is the other shape the middle
    // pane draws: a Brief that is frozen, a move on the Timeline, and a worktree
    // to say where the work is being done. Recorded through the store rather than
    // by pressing the button, for the reason the Repos are registered this way —
    // going in the front way means a real repository to make a real worktree in,
    // which is `conversations.rs`'s subject and not this one's.
    let grilling =
        store::start_conversation(&pool, repos[0].id, "outbound-retries", THIS_DEVICE, None)
            .await
            .unwrap()
            .unwrap();
    pairings(&pool, grilling, &profiles).await;
    store::save_brief(
        &pool,
        grilling,
        "# Retry policy for the outbound queue\n\n\
         Failed deliveries are retried forever, so one dead endpoint holds up\n\
         everything behind it.\n",
    )
    .await
    .unwrap();
    // And a file put on it before the work started, which is what the Brief
    // pane draws its row from: the drafting Conversation above shows the row a
    // composer draws, and this one shows the same files once nothing can be
    // done to them.
    store::attach(
        &pool,
        grilling,
        store::Origin::Brief,
        "delivery-failures.csv",
        20_418,
    )
    .await
    .unwrap();

    // And a server attached before it started, for the same reason: the frozen
    // Brief pane draws the chips the composer drew, with nothing left to press
    // on one.
    store::attach_mcp_server(&pool, grilling, "docs")
        .await
        .unwrap();

    store::start_in(
        &pool,
        grilling,
        &store::State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        std::path::Path::new("/var/lib/verkstead/worktrees/verkstead-outbound-retries"),
        &[],
    )
    .await
    .unwrap();

    // And what the session running against it has printed so far, which is the
    // other shape the Timeline draws. Written through the store rather than by
    // running an agent, for the reason the worktree is recorded rather than
    // made: what a session's output does to a Timeline is this file's subject,
    // and whether a session runs at all is `tests/suite/sessions.rs`'s.
    //
    // It reads as a session that has stopped: the fixture is a payload rather
    // than a moment, and a running one would be a page drawing a spinner over
    // something that has not moved since 2026.
    let capture = store::start_capture(&pool, grilling, None, None, None)
        .await
        .unwrap();
    store::append_capture(
        &pool,
        capture,
        "\u{1b}[2mReading the brief.\u{1b}[0m\r\n\
         Looking at how the queue is drained.\r\n\
         What should happen to a delivery that has failed forty times?\r\n",
        &store::Summary {
            lines: 3,
            // The turns of the Transcript written just below, which is what the
            // relay would have counted as it followed the log: everything there
            // but the two lines of the backend's own bookkeeping.
            turns: Some(6),
            latest: "What should happen to a delivery that has failed forty times?".to_owned(),
        },
    )
    .await
    .unwrap();

    // And the session's own record of what it was saying while it printed that,
    // which is what the pane draws instead of the bytes wherever there is one.
    // The lines are the shape a backend writes them in, because that is what the
    // renderer reads — and one of everything, because what the pane has to draw
    // is one of everything: the two lines it folds away, the known kind and the
    // one nobody here has heard of, and the block inside a turn that it does
    // not know and shows where it was said.
    store::append_transcript(
        &pool,
        capture,
        &[
            r#"{"type":"user","message":{"role":"user","content":"What should the queue do with a delivery that keeps failing?"}}"#.to_owned(),
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"thinking","thinking":"Forty attempts is not a retry policy, it is a loop.","signature":"..."}]}}"#.to_owned(),
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Looking at how the queue is **drained**."}]}}"#.to_owned(),
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_01","name":"Bash","input":{"command":"rg -n 'retry' crates/server/src","description":"Find where a delivery is retried"}}]}}"#.to_owned(),
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"toolu_01","is_error":false,"content":"crates/server/src/queue.rs:118:    retry(delivery).await;"}]}}"#.to_owned(),
            r#"{"type":"attachment","attachment":{"type":"todos","content":"three things still to do"}}"#.to_owned(),
            r#"{"type":"atis-latch","latched":"a kind from a version nobody here has met"}"#.to_owned(),
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"divination","omen":"a block from a version nobody here has met"}]}}"#.to_owned(),
        ],
    )
    .await
    .unwrap();

    // And the two Question Sets that session put to the human: one answered and
    // one still waiting, which are the two ways a Set reads on a Timeline. Both
    // are needed, because what the row draws turns on which — the answered one
    // has an answer against every question and the waiting one has none, and it
    // is the waiting one the human is offered a sheet for.
    let mut asked = full_grammar_set();
    asked.title = "Retry policy for the outbound queue".to_owned();
    asked.branch = Some("outbound-retries".to_owned());
    let answered = store::ask(&pool, grilling, &asked, store::Ask::Blocking)
        .await
        .unwrap()
        .unwrap();
    store::insert_response(&pool, answered.id, &decided_every_way())
        .await
        .unwrap()
        .unwrap();
    stamp(
        &pool,
        "UPDATE responses SET submitted_at = ? WHERE set_id = ?",
        "2026-08-03T09:07:11.000Z",
        answered.id,
    )
    .await;

    let mut waiting = full_grammar_set();
    waiting.title = "What a delivery that has failed forty times becomes".to_owned();
    waiting.branch = Some("outbound-retries".to_owned());
    store::ask(&pool, grilling, &waiting, store::Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    // And one waiting that nothing is waiting on: a Deferred Ask, which is the
    // fourth way a Set reads on a Timeline. It draws as something to answer like
    // the one above it — because it is — and says which kind of ask it was,
    // where the blocking one says who is on the other end.
    let mut deferred = full_grammar_set();
    deferred.title = "The wording of the give-up notice".to_owned();
    deferred.branch = Some("outbound-retries".to_owned());
    store::ask(&pool, grilling, &deferred, store::Ask::Deferred)
        .await
        .unwrap()
        .unwrap();

    // And a third, whose stored body this build cannot read: the third way a Set
    // reads on a Timeline, and the one no amount of asking would produce — it is
    // what a field leaving the schema leaves behind. Aged in place after being
    // stored the ordinary way, so what is on the Timeline is a Set exactly as
    // `ask` writes one.
    let mut aged = full_grammar_set();
    aged.title = "How long a dead endpoint holds the queue".to_owned();
    aged.branch = Some("outbound-retries".to_owned());
    let unreadable = store::ask(&pool, grilling, &aged, store::Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    let mut body: serde_json::Value = serde_json::to_value(&aged).unwrap();
    body["proposal"] = serde_json::from_str(RETIRED_PROPOSAL).unwrap();
    sqlx::query("UPDATE question_sets SET body = ? WHERE id = ?")
        .bind(serde_json::to_string_pretty(&body).unwrap())
        .bind(unreadable.id)
        .execute(&pool)
        .await
        .unwrap();

    // And a fourth that the grilling has handed over: its closing proposal
    // answered with an inline direction picked on it, and the handoff that pick
    // asked for written, so it is out of Grilling and being built. The answered
    // Set on its Timeline is the record of the pick.
    //
    // Answered through `submit_response`, which is the one path a Response takes
    // — pressing the pick into the store by hand would write a fixture no Answer
    // could ever produce. What moves the Conversation is the tail landing, below.
    let directing =
        store::start_conversation(&pool, repos[0].id, "usage-limits", THIS_DEVICE, None)
            .await
            .unwrap()
            .unwrap();
    pairings(&pool, directing, &profiles).await;
    store::save_brief(
        &pool,
        directing,
        "# Pausing when an account runs out of window\n\n\
         A session that hits its usage limit mid-run fails silently and the\n\
         conversation looks stalled.\n",
    )
    .await
    .unwrap();
    // And the other Repo alongside it, in the mode a session may commit in: this
    // is the Conversation whose Timeline carries commits, and a commit out of a
    // companion is the one with a repository to name.
    store::add_companion(&pool, directing, repos[1].id)
        .await
        .unwrap();
    store::configure_companion(
        &pool,
        directing,
        repos[1].id,
        store::Change::Mode(store::CompanionMode::ReadWrite),
    )
    .await
    .unwrap();

    // And two files handed over with its Brief. This is the Conversation the
    // share below is taken of, so these rows are what says a share carries the
    // names and the sizes of what was attached and never a byte of any of it.
    for (name, bytes) in [
        ("window-resets.json", 3_902_i64),
        ("the-run-that-stalled.log", 512_774_i64),
    ] {
        store::attach(&pool, directing, store::Origin::Brief, name, bytes)
            .await
            .unwrap();
    }

    store::start_in(
        &pool,
        directing,
        &store::State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        std::path::Path::new("/var/lib/verkstead/worktrees/verkstead-usage-limits"),
        &[store::CompanionWorktree {
            repo_id: repos[1].id,
            path: std::path::PathBuf::from("/var/lib/verkstead/worktrees/askance-usage-limits"),
            base_commit: Some("1f0b6d2e94a7c3518d0f2b6a4e9c7d31b5a08f4e".to_owned()),
        }],
    )
    .await
    .unwrap();

    let proposing = wrap_up_proposal();
    let proposed = store::ask(&pool, directing, &proposing, store::Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    // And a file handed over with the answer to its one Question, put on while
    // the Set was still waiting — which is the only moment one can be. This is
    // the Set the share below carries, so this row is what says a Share draws
    // an Answer's files as the same pills and carries a byte of none of them.
    files_on(
        &pool,
        directing,
        proposed.id,
        &[("Q9", "the-five-changes.md", 1_902)],
    )
    .await;

    store::submit_response(
        &pool,
        &verkstead_store::Settlements::new(4),
        proposed.id,
        &accepting_the_proposal(),
    )
    .await
    .unwrap();
    stamp(
        &pool,
        "UPDATE responses SET submitted_at = ? WHERE set_id = ?",
        "2026-08-03T11:42:03.000Z",
        proposed.id,
    )
    .await;

    // And what the pick asked for: an inline grilling's tail is the handoff, and
    // Verkstead takes it onto the Timeline as that session ends. Recorded here
    // for the reason the worktree is recorded rather than made — where the file
    // came from is `tests/suite/conversations.rs`'s subject, and what the Timeline does
    // with it is this one's.
    //
    // The move follows it, in that order, because that is the order the far side
    // of an inline pick happens in: a Conversation that says it is being built
    // has the document the grilling left beside it.
    store::record_handoff(
        &pool,
        directing,
        "# Pausing on a usage limit\n\n\
         The detector reads the account's own error rather than guessing from a\n\
         failure, because every other failure looks the same from outside.\n\n\
         ## Left open\n\n\
         Whether a resumed session starts over or carries on — decide it when the\n\
         resume path is written.\n",
    )
    .await
    .unwrap();
    store::transition(
        &pool,
        directing,
        &store::State::named("grilling"),
        &store::State::named("implementing"),
    )
    .await
    .unwrap();

    // And the commits on its branch, which is what a session leaves behind
    // besides its output. Recorded here rather than made, exactly as the
    // worktree and the handoff are: what a commit does to a Timeline is this
    // file's subject, and whether watching a branch notices one is
    // `tests/suite/sessions.rs`'s.
    //
    // Several of them, because a Timeline row has to read as one of several
    // rather than as a lone event — and on the Conversation that has been
    // through a grilling, because that is where a branch first has anything on
    // it. One of each kind the card is drawn differently for: the bookkeeping
    // commit that says only what it was, the one that delivered work and wrote a
    // Commit Summary about it, the one out of the companion repo, and the merge
    // a resolution session left behind. Every label the card can carry is worth
    // drawing only where a Timeline holds both kinds, and these are what tells
    // them apart.
    for (repo, commit) in [
        (
            repos[0].id,
            store::Commit {
                sha: "3f9c1d7a5b2e08c46d1f9a3b7c5e2d840f6a1b93".to_owned(),
                subject: "chore: plan the usage-limit pause".to_owned(),
                files: 2,
                insertions: 74,
                deletions: 3,
                summary: None,
                repo: None,
                merge: false,
            },
        ),
        (
            repos[0].id,
            store::Commit {
                sha: "b81e4a06c92d5f37a4b0c8e1d6f2937a5c0b4e8d".to_owned(),
                subject: "feat: read the account's own limit error".to_owned(),
                files: 5,
                insertions: 213,
                deletions: 41,
                summary: Some(
                    "```mermaid\nflowchart LR\n  stderr --> reader --> pause\n```\n\n\
                     The relay reads the account's own limit error off stderr and \
                     hands the session's runner a time to wake at, instead of the \
                     fixed backoff it used to guess."
                        .to_owned(),
                ),
                repo: None,
                merge: false,
            },
        ),
        (
            repos[1].id,
            store::Commit {
                sha: "7d3a1c58e0b94f26a8d5c13f7b204e69a1c8d35f".to_owned(),
                subject: "feat: say which account a limit error was about".to_owned(),
                files: 3,
                insertions: 46,
                deletions: 12,
                summary: None,
                repo: None,
                merge: false,
            },
        ),
        (
            repos[0].id,
            store::Commit {
                sha: "e2b7c4d90a15f836b4e0c7a2d9f31846b5c0e7a4".to_owned(),
                subject: "Merge branch 'main' into usage-limit-pause".to_owned(),
                // The counts a merge carries are the hunks the agent resolved,
                // which is what makes it read as an ordinary small commit — and
                // what the label on the card is for.
                files: 1,
                insertions: 4,
                deletions: 4,
                summary: None,
                repo: None,
                merge: true,
            },
        ),
    ] {
        store::record_commit(&pool, directing, repo, &commit)
            .await
            .unwrap()
            .unwrap();
    }

    // And the session that worked a task on it, with the Memos it left for the
    // sessions after it: one still standing, one a later session has taken
    // back, and one from before titles. The second is retired straight in rather than through
    // `retire_memo`, so its moment is a fixed one and the fixture does not move
    // with the clock.
    let session = store::start_capture(&pool, directing, Some("task-02"), None, None)
        .await
        .unwrap();
    store::leave_memo(
        &pool,
        directing,
        Some("The sessions suite flakes under parallelism"),
        "The sessions suite flakes under parallelism: run it with\n\
         `--test-threads=4` before blaming the change.\n",
        "the session that worked task 02",
        session,
    )
    .await
    .unwrap()
    .unwrap();
    let retired = store::leave_memo(
        &pool,
        directing,
        Some("Where the limit reader lives"),
        "The limit reader lives in `crates/server/src/limits.rs`, not in the\n\
         relay the task file names.\n",
        "the session that worked task 02",
        session,
    )
    .await
    .unwrap()
    .unwrap();
    stamp(
        &pool,
        "UPDATE memos SET retired_at = ?, retired_by = 'the session that worked task 03',
                          reason = 'moved back into the relay'
         WHERE event_id = ?",
        "2026-08-03T09:07:11.000Z",
        retired,
    )
    .await;
    // And one left before memos had titles, whose card shows its body's first
    // line in the title's place.
    store::leave_memo(
        &pool,
        directing,
        None,
        "Leave the relay's buffer alone.\n\n\
         Its size is what the limit reader was tuned against.\n",
        "the session that worked task 02",
        session,
    )
    .await
    .unwrap()
    .unwrap();

    // And a fifth, whose direction was a task list: the breaking-down session
    // has written `.tasks/` into its worktree, and Verkstead reads it back as
    // the pinned Event.
    //
    // Its worktree is the one in these fixtures that has to be a real
    // directory, because a task list's *content* is not in the store at all —
    // the record fixes where the backlog landed and the Worktree says what it
    // holds, read every time the Conversation is. So the backlog is written into
    // a temporary directory and the path is pinned afterwards, the way every
    // other filesystem reading here is.
    let tasked = store::start_conversation(&pool, repos[0].id, "task-runner", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    pairings(&pool, tasked, &profiles).await;
    store::save_brief(
        &pool,
        tasked,
        "# One session per task\n\n\
         The backlog is worked one task at a time, each in a session of its\n\
         own.\n",
    )
    .await
    .unwrap();

    let worktree = _dir.path().join("worktrees/verkstead-task-runner");
    let backlog = worktree.join(".tasks");
    std::fs::create_dir_all(&backlog).unwrap();
    std::fs::write(
        backlog.join("TODO.md"),
        "# Task runner\n\n\
         Working a backlog one task at a time, unattended.\n\n\
         ## Tasks\n\n\
         - [x] 01: Pick the next task — [details](01-next-task.md)\n\
         - [x] 02: Run it in a session of its own — [details](02-one-session.md)\n\
         - [ ] 03: Notice when it is finished — [details](03-done-signal.md)\n\
         - [ ] 04: Move on to the next one — [details](04-advancing.md)\n",
    )
    .unwrap();
    for still_to_do in ["03-done-signal.md", "04-advancing.md"] {
        std::fs::write(backlog.join(still_to_do), "# a task\n").unwrap();
    }

    store::start_in(
        &pool,
        tasked,
        &store::State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        &worktree,
        &[],
    )
    .await
    .unwrap();

    // Through the states it went through, because that is what a Conversation
    // with a backlog *is*: a grilling the human picked a task list on, which
    // broke the work down itself and committed the plan, and the work being
    // built off it. In that order, because the plan commit is what ends the
    // grilling.
    store::pick_direction(&pool, tasked, verkstead_schema::Direction::TaskList)
        .await
        .unwrap();

    store::record_commit(
        &pool,
        tasked,
        repos[0].id,
        &store::Commit {
            sha: "5c2a9e14b7f36d80a1c4e9b2f7d53081a6e4c9b2".to_owned(),
            subject: "chore: plan the task-runner tasks".to_owned(),
            files: 5,
            insertions: 132,
            deletions: 0,
            summary: None,
            repo: None,
            merge: false,
        },
    )
    .await
    .unwrap()
    .unwrap();

    // And the row that fixes where the backlog landed, written where the runner
    // sees the landing: before the move it is made on the strength of. The row
    // carries nothing — what is drawn at it is the reading of `.tasks/` above,
    // handed over a second time.
    store::record_backlog(&pool, tasked).await.unwrap();

    store::transition(
        &pool,
        tasked,
        &store::State::named("grilling"),
        &store::State::named("implementing"),
    )
    .await
    .unwrap();

    write(
        "conversations.json",
        &get(&app, "/api/ui/conversations").await,
    );
    write(
        "conversation.json",
        &pin_health(&pin_timeline(
            &get(&app, &format!("/api/ui/conversations/{drafting}")).await,
        )),
    );
    write(
        "conversation-grilling.json",
        &pin_health(&pin_timeline(
            &get(&app, &format!("/api/ui/conversations/{grilling}")).await,
        )),
    );
    write(
        "conversation-building.json",
        &pin_health(&pin_timeline(
            &get(&app, &format!("/api/ui/conversations/{directing}")).await,
        )),
    );

    // And the same Conversation as a share carries it, which is what the shared
    // file boots from. This one because it is the richest record here: a brief,
    // the moves, an answered Set, three commits with a companion's among them —
    // and, on the way out, the handoff and the session output a share leaves
    // behind. What the payload holds is `crates/server/tests/suite/sharing.rs`'s
    // subject; this is the file the viewer's own share is drawn from.
    //
    // Its commits carry their Summaries and no diffs, and that is the fixture
    // being honest rather than a gap: the Repos here are paths nothing is at,
    // so git has nothing to say about any of those hashes, and what a share
    // does with a commit it cannot read is exactly what this record shows —
    // the pane, with the flag beside it saying where the diff went. What a
    // read diff draws is the viewer's own tests' to say, from a pane of their
    // own.
    write(
        "share.json",
        &pin_share(
            &get(
                &app,
                &format!("/api/ui/conversations/{directing}/share.json"),
            )
            .await,
        ),
    );

    write(
        "conversation-tasks.json",
        &pin_worktree(
            &pin_health(&pin_timeline(
                &get(&app, &format!("/api/ui/conversations/{tasked}")).await,
            )),
            "/var/lib/verkstead/worktrees/verkstead-task-runner",
        ),
    );

    // And the same Conversation stopped, which is the one shape a viewer test
    // cannot reach any other way: a stop is written by a session dying, and there
    // are no sessions here. Recorded after the fixture above is written, so the
    // two are the same backlog before and after it went wrong.
    //
    // The Notice is written here rather than by the server's own `stopping`,
    // which is what composes one from the evidence it gathers — this is an
    // integration test, and what it needs is a Timeline of the right shape.
    store::stop(
        &pool,
        tasked,
        // Verkstead's own brake: a session exited 1 and nobody pressed anything,
        // which is the stop the accent badge is for.
        store::Decision::Verkstead,
        "**The task in .tasks/03-commit-events.md** stopped.\n\n\
         The session exited with status 1.\n\n\
         ### The worktree\n\n\
         \x20   ## task-runner\n    \x20M crates/store/src/commits.rs\n    ?? crates/store/src/sweep.rs\n\n\
         ### What the last session said\n\n\
         \x20   error[E0432]: unresolved import `crate::sweep`\n    \x20 --> crates/store/src/commits.rs:9:5\n\
         \x20   error: could not compile `verkstead-store` (lib) due to 1 previous error\n",
        None,
    )
    .await
    .unwrap()
    .unwrap();

    write(
        "conversation-stopped.json",
        &pin_worktree(
            &pin_health(&pin_timeline(
                &get(&app, &format!("/api/ui/conversations/{tasked}")).await,
            )),
            "/var/lib/verkstead/worktrees/verkstead-task-runner",
        ),
    );

    // And the same backlog stopped because an account ran out of window, which is
    // the other shape a viewer test cannot reach any other way. Recorded on a
    // Conversation of its own rather than on the one above, because that one is
    // stopped already and there is one stop per Conversation.
    //
    // It carries a Pause Event as well, written by hand the way a Verkstead of
    // before wrote one: those are the record of what happened, nothing rewrites
    // them, and a Timeline holding one still has to draw.
    let waiting = store::start_conversation(&pool, repos[0].id, "deferred-asks", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    store::set_grilling_pairing(&pool, waiting, &profiles[0].id, None)
        .await
        .unwrap();
    store::set_implementation_pairing(&pool, waiting, &profiles[1].id, None)
        .await
        .unwrap();
    store::save_brief(
        &pool,
        waiting,
        "# Deferred asks\n\n\
         An ask that never idles the session that sends it.\n",
    )
    .await
    .unwrap();
    // A real directory, so the page reads back a Worktree that is there — the
    // same arrangement the backlog above has, without a `.tasks/` in it: what
    // this fixture is about is the run having stopped, and an empty Worktree is
    // what an inline run is working in.
    let worktree = _dir.path().join("worktrees/verkstead-deferred-asks");
    std::fs::create_dir_all(&worktree).unwrap();

    store::start_in(
        &pool,
        waiting,
        &store::State::named("grilling"),
        "9e6cb584eeb157fd49f0c36e00bf87783fa2bfab",
        &worktree,
        &[],
    )
    .await
    .unwrap();
    store::transition(
        &pool,
        waiting,
        &store::State::named("grilling"),
        &store::State::named("implementing"),
    )
    .await
    .unwrap();

    let printed = "Usage limit reached · continuing automatically at 3pm · esc to cancel";

    let (paused,): (i64,) = sqlx::query_as(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-03T02:41:07.000Z', 'pause', '')
         RETURNING id",
    )
    .bind(waiting)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO pauses (event_id, conversation_id, profile, said, resets_at)
         VALUES (?, ?, ?, ?, '2026-08-03T05:00:00.000Z')",
    )
    .bind(paused)
    .bind(waiting)
    .bind(&profiles[1].name)
    .bind(printed)
    .execute(&pool)
    .await
    .unwrap();

    store::stop(
        &pool,
        waiting,
        store::Decision::Verkstead,
        &format!(
            "**Implementing the work** stopped.\n\n\
             The **{}** account is out of window. The session said: {printed}.\n\n\
             ### The worktree\n\n\
             Git had nothing pending, or the repository would not answer.\n\n\
             ### What the last session said\n\n\
             It said nothing at all.\n",
            profiles[1].name.as_deref().unwrap(),
        ),
        // The words the display drew, which is what a stop carries: `3pm` stays
        // `3pm`, and the page draws it beside Resume rather than counting down
        // to it.
        Some("3pm"),
    )
    .await
    .unwrap()
    .unwrap();

    write(
        "conversation-paused.json",
        &pin_worktree(
            &pin_health(&pin_timeline(
                &get(&app, &format!("/api/ui/conversations/{waiting}")).await,
            )),
            "/var/lib/verkstead/worktrees/verkstead-deferred-asks",
        ),
    );

    // And a sixth, whose backlog is worked through: the finish step pushed and
    // opened a pull request, Verkstead found it through the host's `gh`, and the
    // Conversation moved into Wrapping on the strength of it. The PR is pinned
    // where the task list was — its worktree has no `.tasks/` left, because the
    // finish commit took it away.
    //
    // Recorded rather than found, exactly as the commits above are recorded
    // rather than watched for: what a pull request does to a Conversation is
    // this file's subject, and whether `gh` can find one is `src/github.rs`'s.
    let wrapping =
        store::start_conversation(&pool, repos[0].id, "rate-limiting", THIS_DEVICE, None)
            .await
            .unwrap()
            .unwrap();
    pairings(&pool, wrapping, &profiles).await;
    store::save_brief(
        &pool,
        wrapping,
        "# Rate limiting\n\n\
         The API has none, so one account can exhaust it for everybody.\n",
    )
    .await
    .unwrap();
    store::start_in(
        &pool,
        wrapping,
        &store::State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        std::path::Path::new("/var/lib/verkstead/worktrees/verkstead-rate-limiting"),
        &[],
    )
    .await
    .unwrap();
    store::pick_direction(&pool, wrapping, verkstead_schema::Direction::TaskList)
        .await
        .unwrap();
    store::transition(
        &pool,
        wrapping,
        &store::State::named("grilling"),
        &store::State::named("implementing"),
    )
    .await
    .unwrap();

    store::record_commit(
        &pool,
        wrapping,
        repos[0].id,
        &store::Commit {
            sha: "d41f8a3b6c2e91750f4a8c3d5b7e2f10a9c6d4b8".to_owned(),
            subject: "chore: finish rate-limiting".to_owned(),
            files: 1,
            insertions: 0,
            deletions: 24,
            summary: None,
            repo: None,
            merge: false,
        },
    )
    .await
    .unwrap()
    .unwrap();

    store::record_pull_request(
        &pool,
        wrapping,
        repos[0].id,
        &store::PullRequest {
            number: 41,
            title: "Rate limiting".to_owned(),
            url: "https://github.com/tobico/verkstead/pull/41".to_owned(),
            head: Some("rate-limiting".to_owned()),
            base: None,
            repo: None,
        },
        &store::State::named("wrapping"),
    )
    .await
    .unwrap();

    // And a Manual Task on the end of it: what a Verkstead of before asked for
    // by hand once the pull request was up. Nothing writes another — a steer
    // into Implementing carries the instruction now — so the row goes in as a
    // database from before holds one, which is what the viewer has to keep
    // drawing.
    sqlx::query(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-03T09:07:11.000Z', 'manual-task', ?)",
    )
    .bind(wrapping)
    .bind(
        "Rebase this onto `main` and force-push — the conflict is in \
         `src/limits.rs` alone.",
    )
    .execute(&pool)
    .await
    .unwrap();

    // And how its checks are getting on, which the checks watcher writes down on
    // every poll — recorded here rather than watched for, as the pull request
    // above is. Still running, which is the ordinary state of a wrap-up: the
    // suite is what it is waiting on.
    store::record_check_rollup(&pool, wrapping, repos[0].id, 41, store::Rollup::Running)
        .await
        .unwrap();

    // And whether it merges, which the same poll writes down beside it. Cleanly,
    // which is what a wrap-up waiting on its suite looks like: the branch is
    // fine and GitHub is still thinking about the tests. A conflict is the
    // reading the viewer's own tests compose over this one — what is being
    // carried here is the field.
    store::record_merging(&pool, wrapping, repos[0].id, 41, store::Merging::Cleanly)
        .await
        .unwrap();

    write(
        "conversation-wrapping.json",
        &pin_health(&pin_timeline(
            &get(&app, &format!("/api/ui/conversations/{wrapping}")).await,
        )),
    );

    // And the same Conversation steered into a second round, which is the one
    // shape a viewer test cannot reach any other way: the human sends work
    // Verkstead has finished with back into grilling, and finishing one is a
    // wrap-up settling everything it waits on. Walked there rather than written,
    // because what a round boundary looks like is exactly what this fixture is
    // for — the first round's Brief above it, the round steered into below.
    let waiting_on = verkstead_store::WAITED_ON.into_iter().chain([
        verkstead_store::WaitingOn::Checks {
            repo_id: repos[0].id,
            number: 41,
        },
        verkstead_store::WaitingOn::Comments {
            repo_id: repos[0].id,
            number: 41,
        },
        verkstead_store::WaitingOn::Mergeable {
            repo_id: repos[0].id,
            number: 41,
        },
    ]);

    for waiting_on in waiting_on {
        store::settle_wrap_up(&pool, wrapping, waiting_on)
            .await
            .unwrap();
    }
    store::finish_wrap_up(&pool, wrapping, &store::State::named("wrapping"))
        .await
        .unwrap();

    // The suite went green on the way, which is what settling the checks above
    // means: the last thing the watcher wrote down before it stopped watching,
    // and what the card on a finished Conversation goes on showing.
    store::record_check_rollup(&pool, wrapping, repos[0].id, 41, store::Rollup::Passed)
        .await
        .unwrap();

    store::steer_conversation(
        &pool,
        wrapping,
        verkstead_store::Steer {
            target: store::State::named("grilling"),
            opens_a_round: false,
            wraps_up: false,
            pairings: &[],
            brief: Some("# Rate limiting, per account\n\n"),
            instruction: None,
            direction: None,
            worktree: Some(std::path::Path::new(
                "/var/lib/verkstead/worktrees/verkstead-rate-limiting",
            )),
            base: None,
            companions: &[],
            opened: &[],
            checkouts: &[],
            said: None,
            recorded: verkstead_store::Recorded::default(),
            scratch: &[],
        },
    )
    .await
    .unwrap();

    write(
        "conversation-second-round.json",
        &pin_health(&pin_timeline(
            &get(&app, &format!("/api/ui/conversations/{wrapping}")).await,
        )),
    );

    // And a seventh, whose direction was a staged roadmap: the staging session
    // has written `docs/roadmaps/` into its worktree, and Verkstead reads it
    // back as the pinned stage-list Event.
    //
    // Its worktree has to be a real *repository* rather than merely a real
    // directory, which is where this differs from the backlog above. Which
    // roadmap is a Conversation's is asked of git against the base commit the
    // branch came off — a repository keeps its finished roadmaps, and a
    // Conversation is about the one its branch wrote — so there is a real
    // commit here and a real roadmap written over it. Both are pinned
    // afterwards, the way every other filesystem reading here is.
    let staged = store::start_conversation(&pool, repos[0].id, "mvp-roadmap", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    pairings(&pool, staged, &profiles).await;
    store::save_brief(
        &pool,
        staged,
        "# A staged roadmap\n\n\
         Too much for one feature, so it is cut into stages and each becomes a\n\
         feature of its own.\n",
    )
    .await
    .unwrap();

    let worktree = _dir.path().join("worktrees/verkstead-mvp-roadmap");
    std::fs::create_dir_all(&worktree).unwrap();
    git(&worktree, &["init", "--initial-branch", "main"]);
    git(
        &worktree,
        &["config", "user.email", "test@verkstead.invalid"],
    );
    git(&worktree, &["config", "user.name", "Verkstead Test"]);

    // What was here before the staging session, so that the roadmap it goes on
    // to write is one the branch wrote rather than one it inherited.
    std::fs::write(worktree.join("README.md"), "# a repository\n").unwrap();
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-m", "chore: what was here already"]);

    let base = git(&worktree, &["rev-parse", "HEAD"]).trim().to_owned();

    let roadmap = worktree.join("docs/roadmaps/mvp");
    std::fs::create_dir_all(&roadmap).unwrap();
    std::fs::write(
        roadmap.join("ROADMAP.md"),
        "# MVP roadmap\n\n\
         Turns the clone into the platform it was designed as.\n\n\
         ## Stages\n\n\
         - [x] 01: Workbench — [brief](01-workbench.md)\n\
         - [x] 02: Grilling — [brief](02-grilling.md)\n\
         - [ ] 03: Implementation — [brief](03-implementation.md)\n\
         - [ ] 04: Wrap-up — [brief](04-wrap-up.md)\n",
    )
    .unwrap();
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-m", "docs: stage the mvp roadmap"]);

    // A roadmap pick records the direction and moves nothing: the grilling
    // session writes the roadmap itself, so the Conversation says it is grilling
    // until the pull request that follows the roadmap is recorded.
    store::start_in(
        &pool,
        staged,
        &store::State::named("grilling"),
        &base,
        &worktree,
        &[],
    )
    .await
    .unwrap();
    store::pick_direction(&pool, staged, verkstead_schema::Direction::Roadmap)
        .await
        .unwrap();

    // And the row that fixes where the roadmap landed, as the backlog above has
    // one: the branch carries a roadmap from here, and the stage list is drawn
    // at that row as well as pinned.
    store::record_roadmap(&pool, staged, None).await.unwrap();

    // And what Verkstead did on its own account: the roadmap's first stage
    // started as a Conversation of its own, said on the Timeline of the
    // Conversation that started it. Written here rather than driven, because
    // what starts a stage is a wrap-up settling and there is none of that in a
    // file about wire shapes — the wording is `continuing.rs`'s, which
    // `tests/suite/sessions.rs` is what checks.
    store::note(
        &pool,
        staged,
        "Stage 01 of the `mvp` roadmap, *Workbench*, has started as a conversation of its own \
         on `workbench`.",
    )
    .await
    .unwrap();

    write(
        "conversation-roadmap.json",
        &pin_base(
            &pin_worktree(
                &pin_health(&pin_timeline(
                    &get(&app, &format!("/api/ui/conversations/{staged}")).await,
                )),
                "/var/lib/verkstead/worktrees/verkstead-mvp-roadmap",
            ),
            "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        ),
    );

    // What the details pane fetches when that Conversation's output Event is
    // opened. Nothing to pin: a Capture is bytes a session printed.
    write(
        "capture.json",
        &get(
            &app,
            &format!("/api/ui/conversations/{grilling}/capture/{capture}"),
        )
        .await,
    );

    // And what that pane draws instead wherever the session left a record of its
    // own conversation, which is the same Event read the other way.
    let said = get(
        &app,
        &format!("/api/ui/conversations/{grilling}/transcript/{capture}"),
    )
    .await;
    write("transcript.json", &said);

    // And the same record read again by a pane that already has that much of it:
    // the session said two more things, and what crosses the wire is the two
    // (ADR 0009). Written from the cursor the reading above ended at, because
    // that is the whole of what a reader does with one — the shape of it is the
    // server's, and a fixture that spelled one out would be the viewer having an
    // opinion about it.
    let cursor = serde_json::from_str::<serde_json::Value>(&said).unwrap()["cursor"]
        .as_str()
        .expect("a reading of a Transcript says where it got to")
        .to_owned();

    store::append_transcript(
        &pool,
        capture,
        &[
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Forty attempts is a *loop*, not a policy."}]}}"#.to_owned(),
            r#"{"type":"attachment","attachment":{"type":"todos","content":"one thing still to do"}}"#.to_owned(),
        ],
    )
    .await
    .unwrap();

    write(
        "transcript-more.json",
        &get(
            &app,
            &format!("/api/ui/conversations/{grilling}/transcript/{capture}?after={cursor}"),
        )
        .await,
    );

    // And how it looked while it printed that: the grid those bytes leave on a
    // terminal, as the escape sequences that would paint it. Nothing to pin
    // here either — a repaint is what a Capture leaves on a terminal, and this
    // one is that Capture's.
    write(
        "screen.json",
        &get(
            &app,
            &format!("/api/ui/conversations/{grilling}/screen/{capture}"),
        )
        .await,
    );

    // The settings of a Verkstead nobody has told anything: no token at all, and
    // an author of two empty strings. What the page's warnings are drawn over,
    // and the state a fresh install opens in.
    let (told_dir, app) = told_app().await;
    write("settings-unset.json", &get(&app, "/api/ui/settings").await);

    // And a language an installer wrote a descriptor for, hand-edited into the
    // file the way one really is — there being no editor for it here. It is a
    // Language plugin of its own on the Plugins page, its size taken up into
    // that plugin's record; the settings still list it beside the built-ins,
    // which is what the Sandbox card's sccache line reads.
    std::fs::write(
        told_dir.path().join("config.yaml"),
        "languages:\n  gleam:\n    label: Gleam\n    size: 8G\n    detect:\n      \
         - gleam.toml\n    env:\n      GLEAM_CACHE: \"{cache}/gleam\"\n\
         authors:\n  - id: 3f2c9a4e-8d1b-4c7a-9e2f-5b6d7c8e9f01\n",
    )
    .unwrap();

    // And Rust's size, which is its plugin's `size` setting, saved on the Rust
    // & C/C++ pane: a store an sccache bounds with a size somebody typed. The
    // save holds the plugins' records too, so the read below is of them
    // whenever the router's own load of them lands.
    post(
        &app,
        "/api/ui/plugins/795515ae-96cd-4d7c-8071-e6753b3f4624/settings",
        &serde_json::json!({ "fields": [
            { "key": "size", "value": { "kind": "Size", "value": "50G" } },
        ] }),
    )
    .await;

    // And of one that has been told both — about the one Author, which is
    // there already so that its uuid is pinned rather than minted. The token goes in through the endpoint
    // rather than into the file, because writing it is what stamps `secrets.yaml`
    // — and the stamp is a clock's answer, so it is pinned like every other.
    let saved = post(
        &app,
        "/api/ui/settings",
        &serde_json::json!({
            "git_author": {
                "id": "3f2c9a4e-8d1b-4c7a-9e2f-5b6d7c8e9f01",
                "display_name": "",
                "name": "Ada Lovelace",
                "email": "ada@example.com",
            },
            "tokens": [{
                "forge": verkstead_server::plugins::built_in::GITHUB,
                "token": { "Set": { "token": "ghp_0123456789abcdef" } },
            }],
            // And a Cleanup somebody has been through: both durations typed and
            // the delete turned on, for the reason the size above is typed —
            // this is the fixture of a Verkstead that has been told everything,
            // and `settings-unset.json` is the one holding the defaults the page
            // draws as placeholders.
            "cleanup": {
                "trim": { "enabled": true, "days": "5" },
                "delete": { "enabled": true, "days": "90" },
            },
            // And both limits somebody typed, for the reason the size above is
            // typed: this is the fixture of a Verkstead that has been told
            // everything, and `settings-unset.json` is the one holding the
            // defaults the page draws as placeholders. One roadmap stage rather
            // than two, because one is the number with something to say — a
            // declared roadmap run in order — and two Conversations across the
            // server, so that the two numbers on the card are told apart.
            //
            // And the tick on, for that reason again: off is the answer nobody
            // has given and what `settings-unset.json` already carries, so the
            // fixture of a Verkstead that has been told everything is the one
            // whose roadmaps may run their stages side by side.
            "at_once": {
                "roadmap_stages": "1",
                "conversations": "2",
                "stages_side_by_side": true,
            },
            // And a rebase configured, for the reason the size above is typed:
            // the fixture of a Verkstead that has been told everything carries
            // the answer somebody chose, and `settings-unset.json` is the one
            // nobody has chosen anything in.
            "conflict_resolution": "Rebase",

            // And the switch on, for that reason again — this is the
            // fixture of a Verkstead that has been told everything, and off is
            // what `settings-unset.json` already carries.
            "share_on_done": true,

            // And the binds this Verkstead was told about, which come back
            // labelled as the settings' own — the router behind this fixture was
            // started with none of its own, the way a standalone install is.
            //
            // Neither is on the machine writing the fixture, so each comes back
            // unresolved, which is the row the page has the most to draw: an
            // entry that is saved, is in the file, and does nothing until the
            // directory is there. Fixed paths rather than a temporary
            // directory's, because a fixture that changed with the machine that
            // wrote it would be a diff on every run.
            "sandbox_binds": ["/var/cache/verkstead-node", "/var/cache/verkstead-cargo"],

            // And a memory ceiling somebody typed, for the reason the size above is
            // typed: this is the fixture of a Verkstead that has been told
            // everything, and `settings-unset.json` is the one carrying the
            // device's own default for the field to draw as its placeholder. 20 GB
            // rather than 8, so the figure in the box and the figure in the
            // placeholder are told apart.
            //
            // It comes back as `null` on a machine whose sandboxes bound what a
            // session reaches and not what it takes, the way `app_control` comes
            // back as something only on Windows: these fixtures are the Linux
            // leg's, which is the leg that checks its own tree is still clean.
            "session_memory_ceiling": "20G",

            // And one comment nobody wants addressed, for the reason the size
            // above is typed: this is the fixture of a Verkstead that has been
            // told everything, and `settings-unset.json` is the one that has
            // been told nothing. The rules are the one setting sent as an
            // action rather than a value — every other section sends `Keep`,
            // and this is the section that owns them.
            "ignored_comments": {
                "Set": { "rules": [{ "author": "coderabbitai", "body": "billing" }] }
            },

            // And two MCP servers declared, for that reason again: the
            // declarations are the other setting sent as an action rather than a
            // value, and this is the section that owns them.
            //
            // The same two the workbench fixtures are written over — see
            // [`declaring_app`] — because the viewer reads both at once: the
            // composer's Attach menu offers what is declared here minus what the
            // Conversation there already has, and two fixtures that disagreed
            // would be a menu with nothing in it.
            // The first of them carries headers and the second carries none,
            // because both are shapes the pane draws. And of its two, one has a
            // value kept for it and one is a name with nothing behind it yet:
            // that is the whole of what comes back about a header, the value
            // itself going where the token goes and never coming back.
            "mcp_servers": {
                "Set": { "servers": [
                    {
                        "name": "docs",
                        "url": "https://mcp.example.com/docs",
                        "headers": [
                            {
                                "name": "Authorization",
                                "value": { "Set": { "value": "Bearer sk-averysecretkey" } },
                            },
                            { "name": "X-Tenant", "value": "Keep" },
                        ],
                    },
                    {
                        "name": "tickets",
                        "url": "https://mcp.example.com/tickets",
                        "headers": [],
                    },
                ] }
            },

            // And a text for every session, for the reason the size above is
            // typed. Two paragraphs rather than a line, because what the pane
            // has to draw is prose with its line breaks in it, and a fixture
            // holding one line would prove nothing about the box that holds it.
            "instructions": { "Set": { "text": "Prefer the smallest change that does the job.\n\nSay what you could not finish rather than finishing something else.\n" } },
        }),
    )
    .await;

    // The answer to the save, which is the other shape this page reads: the
    // settings as they now stand, and the account GitHub said the token is.
    write(
        "settings-saved.json",
        &pin_tried(&pin_written_at(&saved, "settings")),
    );
    write(
        "settings.json",
        &pin_written_at(&get(&app, "/api/ui/settings").await, ""),
    );

    // And the whole Repo a create answers with, which is the one payload left
    // carrying more than a row: the three facts the list has, plus what git says
    // about the repository and what the store says about the work in it.
    //
    // Made through the endpoint, over the app above, because that is the only
    // way this shape is answered now — a Repo's own pane went, and the endpoint
    // behind it with it. The author the first commit is made as is the one saved
    // a moment ago, which is what a create needs; GitHub is not asked, a
    // repository being made here whatever a token could do. The directory is a
    // temporary one and the path is pinned like every other.
    let src = tempfile::tempdir().unwrap();
    let created = post(
        &app,
        "/api/ui/repos/new",
        &serde_json::json!({
            "parent": src.path().to_str().unwrap(),
            "name": "verkstead",
            "github": false,
        }),
    )
    .await;

    write(
        "repo.json",
        &pin_path(&made_repo(&created), "/srv/repos/verkstead"),
    );

    // And what a path field's browse dropdown is filled from: one directory of
    // the filesystem, with one entry of each kind in it.
    //
    // A real directory, made fresh on every run, because a listing is read off
    // the filesystem and nothing else — there is no store behind this endpoint
    // at all. It is made under a temporary directory and put back to
    // `/home/ada/src` afterwards, so that the fixture reads as the home the
    // settings fixtures above belong to rather than as a path off this machine.
    //
    // Only the one, and none for the field standing empty: what that opens on
    // is the server's own home, which is a different directory on every machine
    // that runs this and nothing a fixture could be pinned to.
    let made = tempfile::tempdir().unwrap();
    let root = made.path().join("src");
    std::fs::create_dir_all(root.join("assets")).unwrap();
    std::fs::create_dir_all(root.join("verkstead/.git")).unwrap();
    std::fs::create_dir_all(root.join(".config")).unwrap();
    std::fs::write(root.join("README.md"), "# a directory\n").unwrap();

    let (_dir, app) = browsing_app().await;

    write(
        "directories.json",
        &pin_under(
            &get(
                &app,
                &format!("/api/ui/directories?path={}", root.display()),
            )
            .await,
            made.path(),
            "/home/ada",
        ),
    );

    // And what the Code pane's tree is drawn from: the roots a Conversation's
    // Worktrees come to, and one folder of one of them.
    //
    // A Conversation of its own, with two real checkouts behind it — its own and
    // a read-only companion's, which is the pair the tree has to draw
    // differently — because both of these are readings of the disk and neither
    // is in the store at all. Made under a temporary directory and pinned back
    // to `/var/lib/verkstead/worktrees`, where every other fixture's Worktree is.
    //
    // Real repositories rather than bare directories, because the listing is
    // what git says is not ignored: the fixture carries a checkout holding a
    // `target/` that is nowhere in the answer, which is the one thing about a
    // folder listing a hand-written mock would have got wrong.
    let (_code_dir, code_pool, code_app) = empty_app().await;
    let code_root = _code_dir.path().canonicalize().unwrap();
    let coding = coded(&code_pool, &code_root).await;

    write(
        "code-roots.json",
        &pin_under(
            &get(
                &code_app,
                &format!("/api/ui/conversations/{coding}/files/roots"),
            )
            .await,
            &code_root,
            "/var/lib/verkstead",
        ),
    );

    write(
        "code-folder.json",
        &pin_under(
            &get(
                &code_app,
                &format!(
                    "/api/ui/conversations/{coding}/files/folder?path={}",
                    code_root.join("worktrees/verkstead-code-pane").display()
                ),
            )
            .await,
            &code_root,
            "/var/lib/verkstead",
        ),
    );

    // And what the quick-open palette matches over: every root of that same
    // Conversation, with git's own list of what each holds under it.
    //
    // The same two checkouts, read the same way — a real `git ls-files` rather
    // than a made-up list, because what this fixture is pinning is which files
    // are in the answer: the tracked and the untracked-not-ignored, and nothing
    // out of the `target/` the checkout has been building in.
    write(
        "code-files.json",
        &pin_under(
            &get(
                &code_app,
                &format!("/api/ui/conversations/{coding}/files/list"),
            )
            .await,
            &code_root,
            "/var/lib/verkstead",
        ),
    );

    // And what a file pressed in that tree opens as: the two kinds that carry
    // content — text, which is what the editor draws, and a picture, which is
    // previewed in its tab.
    //
    // Real files in that checkout rather than made-up answers, for the folder
    // listing's reason and one of its own: the version a read carries is a hash
    // of the bytes, so a hand-written one would be a number nothing on either
    // side could have arrived at.
    //
    // No fixture for the other two kinds or for the refusals — each of those is
    // a word and a sentence the viewer draws from it, which is a test about the
    // wording rather than a payload to be pinned.
    write(
        "code-file.json",
        &pin_under(
            &get(
                &code_app,
                &format!(
                    "/api/ui/conversations/{coding}/files/file?path={}",
                    code_root
                        .join("worktrees/verkstead-code-pane/Cargo.toml")
                        .display()
                ),
            )
            .await,
            &code_root,
            "/var/lib/verkstead",
        ),
    );

    write(
        "code-image.json",
        &pin_under(
            &get(
                &code_app,
                &format!(
                    "/api/ui/conversations/{coding}/files/file?path={}",
                    code_root
                        .join("worktrees/verkstead-code-pane/icon.png")
                        .display()
                ),
            )
            .await,
            &code_root,
            "/var/lib/verkstead",
        ),
    );

    // And what Ctrl+S in that tab is answered with: the version the file now
    // has, which the tab saves over next.
    //
    // Made by really writing the checkout, over the version the read above
    // really handed back, because the version is the whole subject: it is a
    // hash of what went onto the disk, and a hand-written one would be a number
    // nothing on either side could have arrived at. Last of the Code fixtures
    // for that reason — it moves the file the two before it were read from.
    //
    // No fixture for a refused save. Every one of those is a word, and what the
    // viewer makes of each is a sentence or the Reload / Keep mine bar — which
    // is a test about the wording and the presses rather than a payload to pin.
    let saving = code_root.join("worktrees/verkstead-code-pane/Cargo.toml");
    let version = match serde_json::from_str::<FileReading>(
        &get(
            &code_app,
            &format!(
                "/api/ui/conversations/{coding}/files/file?path={}",
                saving.display()
            ),
        )
        .await,
    )
    .unwrap()
    {
        FileReading::Text { version, .. } => version,
        other => panic!("expected text, got {other:?}"),
    };

    write(
        "code-written.json",
        &post(
            &code_app,
            &format!("/api/ui/conversations/{coding}/files/file"),
            &serde_json::json!({
                "path": saving.to_str().unwrap(),
                "version": version,
                "text": "[workspace]\nmembers = [\"crates/*\"]\n",
            }),
        )
        .await,
    );

    // And what the tree draws its marks from: what git says about every root of
    // that Conversation, folded so that a folder wears the strongest mark of
    // anything under it (ADR 0019, *The tree*).
    //
    // Last of the Code fixtures, because it is the one that reads what the ones
    // before it *did*: the save above really wrote `Cargo.toml`, and the
    // untracked files of that checkout are really untracked. A tracked file is
    // edited here first so that the fixture carries one of each mark — the whole
    // of what a tree tells apart — which no hand-written payload could have
    // arrived at, git's own account of a checkout being the entire subject.
    std::fs::write(
        code_root.join("worktrees/verkstead-code-pane/README.md"),
        "# verkstead\n\nEdited beside the tree.\n",
    )
    .unwrap();

    write(
        "code-status.json",
        &pin_under(
            &get(
                &code_app,
                &format!("/api/ui/conversations/{coding}/files/status"),
            )
            .await,
            &code_root,
            "/var/lib/verkstead",
        ),
    );

    // And no fixture for a file or a folder made out of a row's menu, for the
    // refused save's reason and one of its own: what a making answers with is
    // the path it was asked at, so the payload is a path the test that drives
    // the tree has already typed — a pinned one would be a second answer about
    // where the checkout of *this* machine's fixtures is, and the refusals are
    // each a word and the sentence the field draws from it.

    // And what the Remote access section reads: what this machine's Tailscale
    // is doing. One fixture per state the pane draws differently, because each
    // of them is a different sentence in front of the human — a machine with
    // nothing installed, one whose daemon is not answering, one that is up and
    // serving the workbench, and one that is up and serving nothing.
    //
    // Read through a `tailscale` that is a shell script, for the reason the
    // settings above go through a `gh` that is one: what the real command would
    // say here is a fact about the machine writing the fixture, and the pane has
    // four machines to describe. See `tests/suite/remote.rs`, whose subject these
    // shapes are.
    let (_dir, absent) = tailscale_app(NO_TAILSCALE).await;
    write("remote-absent.json", &get(&absent, "/api/ui/remote").await);

    let (_dir, down) = tailscale_app(NO_DAEMON).await;
    write("remote-down.json", &get(&down, "/api/ui/remote").await);

    let (_dir, serving) = tailscale_app(SERVING).await;
    write(
        "remote-serving.json",
        &get(&serving, "/api/ui/remote").await,
    );

    let (_dir, off) = tailscale_app(NOT_SERVING).await;
    write("remote-off.json", &get(&off, "/api/ui/remote").await);

    // And one whose serve state could not be read at all, which is the machine
    // the switch is not drawn over: *cannot tell* under a control offering to
    // turn *off* on would be the one sentence this section must never say.
    let (_dir, strange) = tailscale_app(UNREADABLE_SERVE).await;
    write(
        "remote-serve-unreadable.json",
        &get(&strange, "/api/ui/remote").await,
    );

    // And what a press of the serve switch comes back with. Two of them,
    // because the pane draws two different things: the machine read again,
    // which is where the switch settles, and the operator grant, which is a
    // line for somebody to run in a terminal before pressing again.
    //
    // The serving machine above takes the press without complaint — its script
    // answers every `serve` alike — so what it writes is the whole of a press
    // that worked, reading and all.
    let (_dir, took) = tailscale_app(SERVING).await;
    write(
        "serve-done.json",
        &post(
            &took,
            "/api/ui/remote/serve",
            &serde_json::json!({ "on": true }),
        )
        .await,
    );

    // The refusal on a Mac whose `tailscale` is the one inside the app, which
    // is what the grant line has to name — the word alone is on no PATH there —
    // and pinned to where the app really is, so the fixture is the line a Mac
    // shows rather than a temporary directory's.
    let (dir, denied) = tailscale_app_in_the_app(REFUSES_SERVE).await;
    write(
        "serve-ungranted.json",
        &pin_under(
            &post(
                &denied,
                "/api/ui/remote/serve",
                &serde_json::json!({ "on": true }),
            )
            .await,
            dir.path(),
            "",
        ),
    );

    // And that Mac's app not logged in, which the pane tells to open the app
    // rather than to run `tailscale up`.
    let (_dir, logged_out) = tailscale_app_in_the_app(NOT_LOGGED_IN).await;
    write(
        "remote-down-mac-app.json",
        &get(&logged_out, "/api/ui/remote").await,
    );

    // And what the third section of that same pane reads: this device, and how
    // many others are linked to it. Two of them, because the row is drawn two
    // ways — an ordinary machine, and a WSL, which is the one case the OS word
    // exists for and the one the whole of cluster mode was written for.
    //
    // The machine is stated rather than read, for the reason the four above go
    // through a shell script: what platform the box writing these happens to be
    // is a fact about that box, and a fixture the viewer's tests are drawn over
    // has to read the same wherever it was written.
    let (_dir, ordinary) = devices_app(Platform::Linux, None).await;
    write(
        "devices.json",
        &a_stated_machine(&get(&ordinary, "/api/ui/devices").await),
    );

    let (_dir, wsl) = devices_app(Platform::Linux, Some(WSL_KERNEL)).await;
    write(
        "devices-wsl.json",
        &a_stated_machine(&get(&wsl, "/api/ui/devices").await),
    );

    // And a third, with two devices written down as members of this one's
    // cluster: the list draws a row apiece and the card's count comes off
    // them, so a fixture with nothing linked could only ever draw the one row
    // the two above hold. The members are a fixture, the join being a later
    // task's — what is being fed to the viewer is the shape a linked Verkstead
    // answers with.
    let (_dir, linked) = a_linked_devices_app().await;
    write(
        "devices-linked.json",
        &a_stated_machine(&get(&linked, "/api/ui/devices").await),
    );

    // And the three ways an **Annex** stands on the list (ADR-0024): on its
    // Keeper, reading *annex of this device*; on another member, reading
    // *annex of* the Keeper's name; and on the Annex itself, where its own row
    // says whose it is and its Keeper's row offers no Unlink. Written straight
    // into the table, the way the members above are — the Keeper's Join is
    // `tests/suite/joining.rs`'s subject, and what is fed to the viewer here is the
    // shape each of the three answers with.
    let (_dir, keeping) = an_annexed_devices_app(
        &[
            (A_MEMBER, "laptop", "macOS", None),
            (ANOTHER_MEMBER, "workbench", "Linux", Some(A_DEVICE)),
        ],
        false,
    )
    .await;
    write(
        "devices-keeping.json",
        &a_stated_machine(&get(&keeping, "/api/ui/devices").await),
    );

    let (_dir, beside) = an_annexed_devices_app(
        &[
            (A_MEMBER, "laptop", "Windows", None),
            (ANOTHER_MEMBER, "workbench", "Linux", Some(A_MEMBER)),
        ],
        false,
    )
    .await;
    write(
        "devices-beside-an-annex.json",
        &a_stated_machine(&get(&beside, "/api/ui/devices").await),
    );

    let (_dir, kept) = an_annexed_devices_app(
        &[
            (A_MEMBER, "laptop", "Windows", None),
            (ANOTHER_MEMBER, "studio", "macOS", None),
        ],
        true,
    )
    .await;
    write(
        "devices-kept.json",
        &a_stated_machine(&get(&kept, "/api/ui/devices").await),
    );

    // And the Components section, which is three answers (ADR-0024): a machine
    // that cannot have an Annex, which draws no card; a Keeper with no box,
    // which reads *not installed*; and one whose box was booted at this start,
    // which reads the release its flake pins and the disk it takes — and here,
    // the link having found nobody, the line its Devices row carries too.
    let (_dir, ordinary) = devices_app(Platform::Linux, None).await;
    write(
        "components-absent.json",
        &get(&ordinary, "/api/ui/components").await,
    );

    let (_dir, nothing) = a_components_app(StatedBox::probing(annex::Probed::NoWsl)).await;
    write(
        "components-not-installed.json",
        &get(&nothing, "/api/ui/components").await,
    );

    let (_dir, booted) =
        a_components_app(StatedBox::probing(annex::Probed::Present { running: true })).await;
    write(
        "components-booted.json",
        &get(&booted, "/api/ui/components").await,
    );

    // And a fourth, with three joins asked for and none of them a link: the
    // section draws a pending row apiece under the members, and the three ways
    // such a row is drawn — still waiting, run out, and refused by the far end
    // — are three rows on one reading.
    //
    // Written straight into the table, the way the members above are: what is
    // being fed to the viewer is the shape a Verkstead answers with while
    // somebody at another machine has yet to press anything.
    let (_dir, asking) = a_waiting_devices_app().await;
    write(
        "devices-waiting.json",
        &a_stated_machine(&get(&asking, "/api/ui/devices").await),
    );

    // And the Agent Profiles of a device that is in a cluster, which is the
    // other list a membership changes the shape of: every device lists every
    // Profile of the cluster, each card with a line per device saying whether
    // that device is bound on it or runs it from a copy (ADR-0028).
    //
    // An app of its own rather than a member added to the one the Profiles above
    // are written from, because a membership is not local to one reading: a
    // member on that router would put a device on every sidebar row it answers
    // as well.
    let (_dir, shared) = a_shared_profiles_app().await;
    write(
        "profiles-shared.json",
        &pin_health(&get(&shared, "/api/ui/profiles").await),
    );

    // And the list under those rows, which is the other reading that section
    // makes: the devices nobody has typed an address for. Two of them, because
    // that is what the list is for — a machine somebody is about to link, and a
    // WSL beside it, the mark being the one thing that would tell it from the
    // Windows it shares a hostname with.
    //
    // Stated rather than heard, for the reason the machine above is stated:
    // whatever is advertising itself on the LAN of the box writing these is a
    // fact about that LAN, and a fixture drawn from one could not be committed.
    let (_dir, found) = a_discovering_devices_app().await;
    write(
        "devices-discovered.json",
        &get(&found, "/api/ui/devices/discovered").await,
    );

    // And the other side of a join, which is not on that pane at all: the
    // device asking to be let into *this* one's cluster, as the modal every
    // open workbench raises is drawn from. Nothing of this machine is in it —
    // it is the whole of what the far end said about itself — so it needs none
    // of the stating above.
    let (_dir, asked) = an_asked_devices_app().await;
    write(
        "joins-asking.json",
        &get(&asked, "/api/ui/devices/asking").await,
    );
}

/// What a WSL kernel calls itself, which is the one thing that tells one apart
/// from the Linux it is in every other way.
#[cfg(unix)]
const WSL_KERNEL: &str = "5.15.167.4-microsoft-standard-WSL2";

/// The id the device in those two fixtures is stated as, and the fingerprint
/// and hostname written over the ones this run really had — see
/// [`a_stated_machine`].
#[cfg(unix)]
const A_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";
#[cfg(unix)]
const A_FINGERPRINT: &str = "3A:7B:1F:04:C8:92:6D:5E:AA:11:B0:47:9C:3D:2E:88:F5:60:71:1C:D4:09:B6:3F:82:5A:0E:97:44:CB:2D:16";
#[cfg(unix)]
const A_MACHINE_NAME: &str = "workbench";
#[cfg(unix)]
const A_RELEASE: &str = "0.2.2";

/// A router answering for a device on a stated machine, and the directory
/// holding that device's files alive.
///
/// No Tailscale — `verkstead-no-such-tailscale` is a program that is not there
/// — so the addresses are the stated LAN alone: what the tailnet half would add
/// is the Remote access reading's own subject, and a device is reachable on
/// what it can say it is reachable on.
///
/// Off Windows with its one caller, which writes the committed fixtures out of
/// a `/bin/sh` script and is where the port below is named — see
/// [`the_viewers_own_tests_are_fed_from_here`]. The files are committed and the
/// viewer's own job reads them, so what a Windows run would add is a second
/// machine writing the same bytes.
#[cfg(unix)]
async fn devices_app(platform: Platform, kernel: Option<&str>) -> (tempfile::TempDir, Router) {
    let (dir, _pool, app) = devices_app_over_a_store(
        platform,
        kernel,
        Browse::heard_nothing(),
        Probe::asked_nothing(),
    )
    .await;

    (dir, app)
}

/// The same, with the pool its membership is read out of handed back — what the
/// linked fixture writes its members into — and what it has heard on the LAN and
/// been answered over the tailnet, which are the two halves of the Discovered
/// list.
#[cfg(unix)]
async fn devices_app_over_a_store(
    platform: Platform,
    kernel: Option<&str>,
    browse: Browse,
    probe: Probe,
) -> (tempfile::TempDir, sqlx::SqlitePool, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let reading = Reading::stated(
        Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], WORKBENCH),
        platform,
        kernel.map(str::to_owned),
        vec!["192.168.1.24".parse().unwrap(), "10.0.0.7".parse().unwrap()],
    );

    let device = Device::stated(dir.path(), A_DEVICE).unwrap();
    let devices = Devices::of(
        device,
        reading,
        Members::recorded(pool.clone()),
        Joins::recorded(pool.clone()),
    )
    .browsing(browse)
    .probing(probe);

    (dir, pool.clone(), router_answering_devices(pool, devices))
}

/// The same router with two devices written down as members of this one's
/// cluster: a Mac on a tailnet, and a WSL on the LAN that is answering nothing.
///
/// A WSL among them deliberately — a Windows machine and the WSL on it share a
/// hostname, and the OS word beside the name is the only thing that tells two
/// such rows apart, which is the case the whole of cluster mode was written
/// for. Written straight into the table, the join being a later task's.
///
/// And one of the two unreachable, because that is the second way the pane draws
/// a member: dimmed, reading *unreachable*, with everything about it still on the
/// row. A fixture where both were answering could only ever draw the one of them.
#[cfg(unix)]
async fn a_linked_devices_app() -> (tempfile::TempDir, Router) {
    let (dir, pool, app) = devices_app_over_a_store(
        Platform::Linux,
        None,
        Browse::heard_nothing(),
        Probe::asked_nothing(),
    )
    .await;

    // A release behind this device on the one, and none at all on the other:
    // a Verkstead from before the release was said, which is the row the
    // viewer draws with no version line.
    for (device, name, os, addresses, version) in [
        (
            A_MEMBER,
            "laptop",
            "macOS",
            vec!["laptop.tailnet-name.ts.net", "100.64.0.2"],
            Some("0.2.0"),
        ),
        (
            ANOTHER_MEMBER,
            "workbench",
            "Linux (WSL)",
            vec!["172.29.0.14"],
            None,
        ),
    ] {
        verkstead_store::record_member(
            &pool,
            &verkstead_store::Linking {
                device: device.to_owned(),
                name: name.to_owned(),
                os: os.to_owned(),
                addresses: addresses.into_iter().map(str::to_owned).collect(),
                fingerprint: format!("AA:BB:CC:DD:{device}"),
                kept_by: None,
                version: version.map(str::to_owned),
                install: None,
            },
        )
        .await
        .unwrap();
    }

    verkstead_store::member_unreachable(&pool, ANOTHER_MEMBER)
        .await
        .unwrap();

    (dir, app)
}

/// A router whose members are `members` — each an id, a name, an OS word and
/// whose Annex it is — and which, where `kept` says so, is itself the Annex of
/// the first of them, told so by its own `config.yaml` (ADR-0024).
#[cfg(unix)]
async fn an_annexed_devices_app(
    members: &[(&str, &str, &str, Option<&str>)],
    kept: bool,
) -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let settings = verkstead_server::settings::Settings::in_data_dir(dir.path());

    if kept {
        settings
            .keep_by(&verkstead_server::settings::KeptBy::of(
                members[0].0,
                &format!("AA:BB:CC:DD:{}", members[0].0),
            ))
            .unwrap();
    }

    let reading = Reading::stated(
        Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], WORKBENCH),
        Platform::Linux,
        None,
        vec!["192.168.1.24".parse().unwrap(), "10.0.0.7".parse().unwrap()],
    )
    .told_by(settings);

    let device = Device::stated(dir.path(), A_DEVICE).unwrap();
    let devices = Devices::of(
        device,
        reading,
        Members::recorded(pool.clone()),
        Joins::recorded(pool.clone()),
    )
    .browsing(Browse::heard_nothing())
    .probing(Probe::asked_nothing());

    for (device, name, os, kept_by) in members {
        verkstead_store::record_member(
            &pool,
            &verkstead_store::Linking {
                device: (*device).to_owned(),
                name: (*name).to_owned(),
                os: (*os).to_owned(),
                addresses: vec!["192.168.1.31".to_owned()],
                fingerprint: format!("AA:BB:CC:DD:{device}"),
                kept_by: kept_by.map(str::to_owned),
                version: None,
                install: None,
            },
        )
        .await
        .unwrap();
    }

    (dir, router_answering_devices(pool, devices))
}

/// A Windows Keeper's devices router, keeping an Annex whose box is `boxed` —
/// booted and linked at this start where it probes as made, the way a Keeper's
/// start does, so the reading holds what that boot read off it.
///
/// The link finds nobody, `boxed` having no Data Directory in it, so a booted
/// box leaves the line its Devices row carries: the shape the row is drawn from
/// with every field filled in.
#[cfg(unix)]
async fn a_components_app(boxed: StatedBox) -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let reading = Reading::stated(
        Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], WORKBENCH),
        Platform::Windows,
        None,
        vec!["192.168.1.24".parse().unwrap()],
    );

    let annexed = std::sync::Arc::new(
        annex::booting::Annexed::of(
            std::sync::Arc::new(boxed),
            verkstead_server::settings::Settings::in_data_dir(dir.path()),
        )
        .waiting(std::time::Duration::from_millis(10)),
    );

    let device = Device::stated(dir.path(), A_DEVICE).unwrap();
    let devices = Devices::of(
        device,
        reading,
        Members::recorded(pool.clone()),
        Joins::recorded(pool.clone()),
    )
    .browsing(Browse::heard_nothing())
    .probing(Probe::asked_nothing())
    .keeping_an_annex(annexed.clone());

    annexed.started(&devices).await;

    (dir, router_answering_devices(pool, devices))
}

/// An Annex's box that says what it is told: its probe, a disk image of twelve
/// gigabytes, and a flake pinning a release that is not this build's. Nothing
/// else is in it, so a link reads no Data Directory and its service is failed.
#[cfg(unix)]
#[derive(Debug)]
struct StatedBox(annex::Probed);

#[cfg(unix)]
impl StatedBox {
    fn probing(probed: annex::Probed) -> StatedBox {
        StatedBox(probed)
    }
}

#[cfg(unix)]
impl annex::Backend for StatedBox {
    fn probe(&self) -> annex::Probed {
        self.0
    }

    fn turning_on(&self) -> &'static [annex::Step] {
        &[]
    }

    fn image(&self) -> annex::Image {
        unreachable!("a stated box is never made")
    }

    fn disk(&self) -> &Path {
        Path::new("nowhere")
    }

    fn taken(&self) -> Option<u64> {
        matches!(self.0, annex::Probed::Present { .. }).then_some(12_884_901_888)
    }

    fn make(&self, _: &Path) -> anyhow::Result<()> {
        unreachable!("a stated box is never made")
    }

    fn made(&self) -> anyhow::Result<()> {
        unreachable!("a stated box is never made")
    }

    fn opening(&self, _: u16) -> Option<String> {
        None
    }

    fn boot(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn terminate(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn networking(&self) -> annex::Networking {
        annex::Networking::Nat
    }

    fn run(&self, _: annex::Inside, argv: &[&str]) -> anyhow::Result<std::process::Output> {
        #[cfg(unix)]
        let status = std::os::unix::process::ExitStatusExt::from_raw(0);
        #[cfg(windows)]
        let status = std::os::windows::process::ExitStatusExt::from_raw(0);

        let said: &str = match argv[0] {
            "systemctl" => "failed",
            _ => "",
        };

        Ok(std::process::Output {
            status,
            stdout: said.as_bytes().to_vec(),
            stderr: Vec::new(),
        })
    }

    fn follow(
        &self,
        _: annex::Inside,
        _: &[&str],
        _: &mut dyn FnMut(&str),
    ) -> anyhow::Result<std::process::ExitStatus> {
        unreachable!("nothing is followed in a stated box")
    }

    fn write(&self, _: &str, _: &[u8], _: u32) -> anyhow::Result<()> {
        anyhow::bail!("nothing is written in a stated box")
    }

    fn read(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        if path == annex::flake::IN_THE_BOX {
            return Ok(b"verkstead.url = \"github:tobico/verkstead/v0.9.1\";\n".to_vec());
        }

        anyhow::bail!("there is no {path} in a stated box")
    }

    fn addresses(&self, _: annex::Networking, _: u16) -> anyhow::Result<annex::Addresses> {
        anyhow::bail!("a stated box has no addresses")
    }
}

/// And the ids those two are written down under, for the reason this device's
/// own is stated: a fixture committed to the tree names its rows by strings
/// somebody chose.
#[cfg(unix)]
const A_MEMBER: &str = "0011223344556677889900aabbccddee";
#[cfg(unix)]
const ANOTHER_MEMBER: &str = "ffeeddccbbaa00998877665544332211";

/// And a third, for the pending row that was refused rather than being made a
/// member: a device that asked and was told no is a device nothing links to.
#[cfg(unix)]
const A_THIRD_DEVICE: &str = "99887766554433221100aabbccddeeff";

/// A router whose Profiles are a cluster's: two bound on this device, and one
/// of a member's bound there alone, which is a record every device in a
/// cluster holds (ADR-0028).
///
/// **Answering for a device**, so that every card carries its line per device:
/// this machine bound at its paths or running from a copy, and the member
/// beside it. The member's name and the word its mark comes off are this
/// device's own reading of its membership rather than anything the far end
/// sent with the Profile, so the fixture holds both, which is what a linked
/// Verkstead holds.
///
/// The member's account paths are its own — `/home/you/…` on a Mac, which is
/// nowhere on the box writing this — and that is the point of them: what a
/// session here is given is the account fetched from there.
#[cfg(unix)]
async fn a_shared_profiles_app() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let reading = Reading::stated(
        Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], WORKBENCH),
        Platform::Linux,
        None,
        vec!["192.168.1.24".parse().unwrap()],
    )
    .calling_itself(A_MACHINE_NAME, "Linux");

    let devices = Devices::of(
        Device::stated(dir.path(), A_DEVICE).unwrap(),
        reading,
        Members::recorded(pool.clone()),
        Joins::recorded(pool.clone()),
    );
    let app = router_answering_devices(pool.clone(), devices);

    let mut profiles = Vec::new();
    for (name, home, models) in [
        ("fable", "/srv/accounts/fable", &["claude-fable-5"][..]),
        ("opus", "/srv/accounts/opus", &["claude-opus-5"][..]),
    ] {
        profiles.push(
            store::create_profile(
                &pool,
                &store::ProfileFacts {
                    name: Some(name.to_owned()),
                    account: store::Account::claude(
                        std::path::PathBuf::from(format!("{home}/.claude")),
                        std::path::PathBuf::from(format!("{home}/.claude.json")),
                    ),
                    models: models.iter().map(|model| (*model).to_owned()).collect(),
                    memory: true,
                },
            )
            .await
            .unwrap()
            .unwrap(),
        );
    }
    numbered(&pool, profiles).await;

    verkstead_store::record_member(
        &pool,
        &verkstead_store::Linking {
            device: A_MEMBER.to_owned(),
            name: "laptop".to_owned(),
            os: "macOS".to_owned(),
            addresses: vec!["100.64.0.2".to_owned()],
            fingerprint: format!("AA:BB:CC:DD:{A_MEMBER}"),
            kept_by: None,
            version: None,
            install: None,
        },
    )
    .await
    .unwrap();

    // Held under the uuid the member knows it by, which is what everything
    // here names it by too: one Profile is one uuid on every device holding it.
    // The third of the stated ones, after this device's own two.
    verkstead_store::profile_arrived(
        &pool,
        &stated_uuid(3),
        A_MEMBER,
        &store::ProfileFacts {
            name: Some("personal".to_owned()),
            account: store::Account::claude(
                std::path::PathBuf::from("/home/you/accounts/personal/.claude"),
                std::path::PathBuf::from("/home/you/accounts/personal/.claude.json"),
            ),
            models: vec!["claude-opus-5".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap();

    (dir, app)
}

/// The same router with three joins asked for and none of them a link: one
/// still inside its ten minutes, one whose ten minutes ran out, and one the far
/// end came back and refused.
///
/// All three, because those are the three ways a pending row is drawn and a
/// fixture holding one could only ever draw that one. None is a member —
/// nothing has been agreed until somebody at the far end presses Allow — so
/// this device's list is itself and three rows that are not devices.
///
/// The moments are far enough either side of any run to stay what they are in a
/// committed file: a fixture whose *waiting* row expired the week after it was
/// written would be a test that passed once. And the refused one is asked a
/// couple of minutes later than the other two, so that the order the rows are
/// drawn in is the order they were pressed in rather than an accident of the
/// names the far ends invented.
#[cfg(unix)]
async fn a_waiting_devices_app() -> (tempfile::TempDir, Router) {
    let (dir, pool, app) = devices_app_over_a_store(
        Platform::Linux,
        None,
        Browse::heard_nothing(),
        Probe::asked_nothing(),
    )
    .await;

    for (request, address, device, name, asked_at, expires_at, refused) in [
        (
            "1122334455667788",
            "laptop.tailnet-name.ts.net",
            A_MEMBER,
            "laptop",
            "2026-09-25T10:00:00Z",
            "2099-01-01T00:00:00Z",
            false,
        ),
        (
            "8877665544332211",
            "192.168.1.31",
            ANOTHER_MEMBER,
            "desk",
            "2026-09-25T10:00:00Z",
            "2020-01-01T00:00:00Z",
            false,
        ),
        (
            "5566778811223344",
            "100.64.0.9",
            A_THIRD_DEVICE,
            "studio",
            "2026-09-25T10:02:00Z",
            "2099-01-01T00:00:00Z",
            true,
        ),
    ] {
        verkstead_store::ask_join(
            &pool,
            &verkstead_store::AskedJoin {
                request: request.to_owned(),
                address: address.to_owned(),
                device: device.to_owned(),
                name: name.to_owned(),
                fingerprint: format!("AA:BB:CC:DD:{device}"),
                asked_at: asked_at.to_owned(),
                expires_at: expires_at.to_owned(),
                refused,
            },
        )
        .await
        .unwrap();
    }

    (dir, app)
}

/// The same router with one device asking to be let into this one's cluster.
///
/// One rather than two, because the modal raises one at a time: a second device
/// asking is the card the first one's answer puts up, out of the same read, and
/// a fixture of two would be feeding the viewer a state it never draws whole.
///
/// A WSL, which is the case the OS word exists for and the one the whole of
/// cluster mode was written for — the mark beside the name is the only thing
/// that would tell it from the Windows it shares a hostname with, and this is
/// the card where somebody is deciding which machine they are looking at.
///
/// The moment it runs out at is far enough ahead of any run to stay ahead of
/// one in a committed file: a fixture whose question expired the week after it
/// was written would be an empty list.
#[cfg(unix)]
async fn an_asked_devices_app() -> (tempfile::TempDir, Router) {
    let (dir, pool, app) = devices_app_over_a_store(
        Platform::Linux,
        None,
        Browse::heard_nothing(),
        Probe::asked_nothing(),
    )
    .await;

    verkstead_store::hold_join(
        &pool,
        &verkstead_store::HeldJoin {
            request: "5566778899aabbcc".to_owned(),
            device: A_MEMBER.to_owned(),
            name: "laptop".to_owned(),
            os: "Linux (WSL)".to_owned(),
            addresses: vec![
                "laptop.tailnet-name.ts.net".to_owned(),
                "192.168.1.31".to_owned(),
            ],
            fingerprint: format!("AA:BB:CC:DD:{A_MEMBER}"),
            asked_at: "2026-09-25T10:00:00Z".to_owned(),
            expires_at: "2099-01-01T00:00:00Z".to_owned(),
            version: None,
        },
    )
    .await
    .unwrap();

    (dir, app)
}

/// The same router with three devices found and none of them linked, which is
/// what the Discovered list under those rows is drawn from.
///
/// **Stated rather than browsed or probed**, for the reason the machine is
/// stated: what is advertising itself on the LAN of the box writing these, and
/// what tailnet that box is on, are facts about that box — and a committed fixture
/// cannot be written off either. What is being fed to the viewer is the shape the
/// endpoint answers with.
///
/// **One found each way and one found both**, because those are the three things
/// the word beside a name can say: *LAN*, *Tailscale*, and both where both halves
/// found the one machine. The middle one is a WSL, the mark beside its name being
/// the only thing that would tell it from the Windows it shares a hostname with —
/// which is the case the whole of cluster mode was written for and the reason the
/// OS word is on the row at all.
///
/// The LAN ports are the ones those listeners landed on rather than the default,
/// which is what a row really says: an advertisement naming any other number is
/// one nothing can be dialled at. The tailnet ones are the peer port, which is
/// what a probe assumes because a peer list names none — and the row found both
/// ways carries its LAN address first, that being the shorter road.
#[cfg(unix)]
async fn a_discovering_devices_app() -> (tempfile::TempDir, Router) {
    let heard = vec![
        Found {
            device: A_MEMBER.to_owned(),
            name: "laptop".to_owned(),
            os: "macOS".to_owned(),
            addresses: vec!["192.168.1.31:8423".to_owned(), "10.0.0.31:8423".to_owned()],
        },
        Found {
            device: ANOTHER_MEMBER.to_owned(),
            name: "workbench".to_owned(),
            os: "Linux (WSL)".to_owned(),
            addresses: vec!["172.29.0.14:9423".to_owned()],
        },
    ];

    let answered = vec![
        Found {
            device: ANOTHER_MEMBER.to_owned(),
            name: "workbench".to_owned(),
            os: "Linux (WSL)".to_owned(),
            addresses: vec!["100.64.0.14:8423".to_owned()],
        },
        Found {
            device: A_THIRD_DEVICE.to_owned(),
            name: "kitchen-mini".to_owned(),
            os: "macOS".to_owned(),
            addresses: vec!["100.64.0.9:8423".to_owned()],
        },
    ];

    let (dir, _pool, app) = devices_app_over_a_store(
        Platform::Linux,
        None,
        Browse::stated(heard),
        Probe::stated(answered),
    )
    .await;

    (dir, app)
}

/// One Devices reading with the three things in it that are this run's or this
/// build's own written back out as a machine anybody would recognise.
///
/// The fingerprint is the SHA-256 of a certificate made fresh in a temporary
/// directory, so it is different every run; the name is the hostname of the box
/// the suite is on. Both are committed fixtures' enemies, and the fingerprint is
/// what a pending row draws for two people to compare by eye — so the fixture
/// carries a string somebody chose rather than one this run happened to mint.
#[cfg(unix)]
fn a_stated_machine(json: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    payload["this"]["fingerprint"] = A_FINGERPRINT.into();
    payload["this"]["name"] = A_MACHINE_NAME.into();

    // And the release, which is this build's own and so moves at every bump:
    // a fixture rewritten by a version number is a diff nobody meant.
    payload["this"]["version"] = A_RELEASE.into();

    serde_json::to_string(&payload).unwrap()
}

/// A machine on a tailnet with the workbench served on its tailnet name.
#[cfg(unix)]
const SERVING: &str = r#"
case "$1" in
  status) printf '%s' '{"BackendState":"Running","Self":{"DNSName":"workbench.tailnet-name.ts.net."}}' ;;
  serve) printf '%s' '{"TCP":{"443":{"HTTPS":true}},"Web":{"workbench.tailnet-name.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:8422"}}}}}' ;;
esac
"#;

/// The same machine with no serve on it at all.
#[cfg(unix)]
const NOT_SERVING: &str = r#"
case "$1" in
  status) printf '%s' '{"BackendState":"Running","Self":{"DNSName":"workbench.tailnet-name.ts.net."}}' ;;
  serve) printf '%s' 'null' ;;
esac
"#;

/// And one whose daemon is not running, which is what `tailscale` says about it.
#[cfg(unix)]
const NO_DAEMON: &str = r#"
echo "failed to connect to local tailscaled; it doesn't appear to be running (sudo systemctl start tailscaled ?)" >&2
exit 1
"#;

/// And one whose daemon is running and which has joined no tailnet.
#[cfg(unix)]
const NOT_LOGGED_IN: &str = r#"printf '%s' '{"BackendState":"NeedsLogin","Self":{}}'"#;

/// And the machine with no `tailscale` on it, which is a program that is not
/// there rather than a script that says anything.
#[cfg(unix)]
const NO_TAILSCALE: &str = "";

/// And a machine whose Tailscale will not take a serve from the user this
/// server is running as, which is the operator grant not yet made.
#[cfg(unix)]
const REFUSES_SERVE: &str = r#"
echo "Access denied: serve config denied" >&2
exit 1
"#;

/// And a machine that is up whose serve configuration answered in a shape this
/// build does not know — which is *cannot tell*, and the one state the switch is
/// not drawn over.
#[cfg(unix)]
const UNREADABLE_SERVE: &str = r#"
case "$1" in
  status) printf '%s' '{"BackendState":"Running","Self":{"DNSName":"workbench.tailnet-name.ts.net."}}' ;;
  serve) printf '%s' '{"Sites":{"workbench.tailnet-name.ts.net:443":{}}}' ;;
esac
"#;

/// The port the fixtures' workbench is served on, which is the one the serve
/// above proxies to.
#[cfg(unix)]
const WORKBENCH: u16 = 8422;

/// A server reading a machine whose `tailscale` is `script` — or one with no
/// `tailscale` at all, which is what the empty script stands for: there is
/// nothing a script could print that would say *this program does not exist*.
#[cfg(unix)]
async fn tailscale_app(script: &str) -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let tailscale = match script.is_empty() {
        true => Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], WORKBENCH),
        false => Tailscale::running(
            vec![
                "/bin/sh".to_owned(),
                "-c".to_owned(),
                script.to_owned(),
                // `sh -c` gives `$0` the script's own name, so what Verkstead
                // passes lands in `$1` onwards.
                "tailscale".to_owned(),
            ],
            WORKBENCH,
        ),
    }
    // Stated, because the operator grant names it: a fixture whose command
    // said whoever ran `cargo test` would be a fixture of this machine.
    .as_user("ada".to_owned())
    // And the Workbench Key stated for the same reason: the login link the pane
    // draws as a QR code is the served address with this on the end of it, and
    // thirty-two random bytes would be a fixture nobody could pin.
    .keyed(WorkbenchKey::stated(dir.path(), "a-stated-workbench-key").unwrap());

    (dir, router_reading_tailscale(pool, tailscale))
}

/// A router, and the directory holding its database alive.
///
/// Nothing is configured on it: a browse consults no boundary and no setting, so
/// the plainest router there is answers the one ask written over it.
async fn browsing_app() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    (dir, router(pool))
}

/// A server on a Mac whose only `tailscale` is the Tailscale app's own CLI,
/// which is `script`: nothing on the PATH it looks over, and the app under the
/// temporary directory's `Applications`.
///
/// The directory resolved before anything is put in it, so that the path the
/// grant line names is the one [`pin_under`] looks for.
#[cfg(unix)]
async fn tailscale_app_in_the_app(script: &str) -> (tempfile::TempDir, Router) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let applications = dir.path().canonicalize().unwrap().join("Applications");
    let cli = applications.join("Tailscale.app/Contents/MacOS/Tailscale");
    std::fs::create_dir_all(cli.parent().unwrap()).unwrap();

    // Written by a child shell rather than from here, so that no fork of a
    // sibling test holds it open for writing when it is run — see the crate's
    // own `stand_ins::program`.
    let mut writing = Command::new("/bin/sh")
        .arg("-c")
        .arg(r#"cat > "$1" && chmod 755 "$1""#)
        .arg("sh")
        .arg(&cli)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();

    writing
        .stdin
        .take()
        .unwrap()
        .write_all(format!("#!/bin/sh\n{script}").as_bytes())
        .unwrap();

    assert!(writing.wait().unwrap().success());

    let tailscale = Tailscale::on_a_mac(
        dir.path().join("nothing-on-the-path").into_os_string(),
        vec![applications],
        WORKBENCH,
    )
    .as_user("ada".to_owned())
    .keyed(WorkbenchKey::stated(dir.path(), "a-stated-workbench-key").unwrap());

    (dir, router_reading_tailscale(pool, tailscale))
}

/// Put a payload's temporary directory back to a stated one, wherever it
/// appears.
///
/// A listing is nothing but paths — the directory, and every row in it — so
/// there is no one field to pin: what is written over a directory made fresh on
/// every run is put back by the prefix it was made under. Resolved first,
/// because the paths in the payload are: a temporary directory on macOS is
/// reached through a symlink.
fn pin_under(json: &str, made: &Path, at: &str) -> String {
    let made = made.canonicalize().unwrap();
    let made = made.to_str().unwrap();

    assert!(json.contains(made), "nothing under {made} to pin:\n{json}");

    json.replace(made, at)
}

/// A server keeping settings files of its own, whose `gh` answers `gh api user`
/// as one stated account.
///
/// The stub is what lets a fixture carry a verified token without a network or
/// somebody's credentials — what a token really verifies as is
/// `tests/suite/settings.rs`'s subject, and this is only the shape of the answer.
///
/// A `/bin/sh` script, which is what keeps it and its one caller off Windows.
#[cfg(unix)]
async fn told_app() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    let data_dir = dir.path().to_owned();

    let gh = Gh::running(vec![
        "/bin/sh".to_owned(),
        "-c".to_owned(),
        r#"printf '{"login":"ada"}'"#.to_owned(),
        // `sh -c` gives `$0` the script's own name, so what Verkstead passes
        // lands in `$1` onwards.
        "gh".to_owned(),
    ]);

    (dir, router_asking_github(pool, data_dir, gh))
}

/// Pin when `secrets.yaml` was written, which is the file's own modification
/// time and so a different minute on every run.
///
/// `at` is the field's path from the root: the settings themselves carry the
/// token at the top, and a save carries them one level down.
fn pin_written_at(json: &str, under: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    let settings = if under.is_empty() {
        &mut payload
    } else {
        &mut payload[under]
    };

    assert!(
        settings["tokens"]
            .as_array()
            .is_some_and(|tokens| !tokens.is_empty()),
        "no saved token here to pin:\n{settings}"
    );
    for token in settings["tokens"].as_array_mut().into_iter().flatten() {
        token["saved"]["at"] = "2026-08-03T09:07:11.000Z".into();
    }

    // And every Author's in the list, which is the same stamp read off the
    // same file.
    for author in settings["authors"].as_array_mut().into_iter().flatten() {
        for token in author["tokens"].as_array_mut().into_iter().flatten() {
            token["saved"]["at"] = "2026-08-03T09:07:11.000Z".into();
        }
    }

    // And every declaration's uuid, which a save mints fresh: pinned to the one
    // its name would be taken up under, which is a uuid all the same.
    for server in settings["mcp_servers"].as_array_mut().into_iter().flatten() {
        let name = server["name"].as_str().unwrap_or_default().to_owned();
        server["id"] = verkstead_server::replicating::mcp_servers::derived_uuid(&name).into();
    }

    serde_json::to_string(&payload).unwrap()
}

/// Pin what came of trying the two declarations, which is what the *network*
/// would otherwise decide — `pin_health` below, said about a socket.
///
/// The fixture declares `mcp.example.com`, which is a name reserved so that it
/// is nobody's: what happens when this server speaks to it is a resolver's
/// answer and a machine's connectivity, so the real outcome is a different
/// sentence on every machine and a diff on every run. What is pinned is the
/// pair the page has the most to draw — one reached and naming itself, one
/// refused — because both are shapes it has to say something about, and a
/// fixture where both said the same would prove only one of them. That the
/// server really tries them, and what it makes of each way one can fail, is
/// `tests/suite/settings.rs`'s subject.
fn pin_tried(json: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    assert_eq!(
        payload["tried"].as_array().map(Vec::len),
        Some(2),
        "no pair of declarations was tried here to pin:\n{payload}"
    );

    payload["tried"] = serde_json::json!([
        { "server": "docs", "outcome": { "Reached": { "named": "Docs MCP" } } },
        {
            "server": "tickets",
            "outcome": {
                "Refused": {
                    "why": "It didn't answer: failed to lookup address information.",
                },
            },
        },
    ]);

    serde_json::to_string(&payload).unwrap()
}

/// The uuid the `nth` Profile in a fixture is stated as: the digit, over and
/// over, in the shape of a version-4 uuid.
///
/// A Profile's uuid is minted by SQLite as it is saved, so a fixture written
/// with the ones it was given would be different bytes on every run — and the
/// files are committed, the diff being the review. These are what the viewer's
/// tests read instead, and a reader can tell at a glance which row is which.
fn stated_uuid(nth: u32) -> String {
    let digit = char::from_digit(nth, 10).expect("a fixture states fewer than ten Profiles");
    let run = |many: usize| std::iter::repeat_n(digit, many).collect::<String>();

    format!("{}-{}-4{}-8{}-{}", run(8), run(4), run(3), run(3), run(12))
}

/// Renumber the Profiles a fixture saved to [`stated_uuid`]'s, in the order they
/// were saved, and hand them back as they now read.
///
/// Done straight after they are saved, while nothing but a Profile's own
/// binding names it, and in one transaction: a record and its binding change
/// key together or not at all.
async fn numbered(pool: &SqlitePool, profiles: Vec<store::Profile>) -> Vec<store::Profile> {
    let mut tx = pool.begin().await.unwrap();

    let mut stated = Vec::new();

    for (nth, profile) in (1..).zip(&profiles) {
        let id = stated_uuid(nth);

        for statement in [
            "UPDATE replicated SET uuid = ? WHERE kind = 'profiles' AND uuid = ?",
            "UPDATE replicated SET uuid = ?1 || substr(uuid, length(?2) + 1)
             WHERE kind = 'profile_bindings' AND uuid LIKE ?2 || '/%'",
        ] {
            sqlx::query(statement)
                .bind(&id)
                .bind(&profile.id)
                .execute(&mut *tx)
                .await
                .unwrap();
        }

        stated.push(id);
    }

    tx.commit().await.unwrap();

    let mut read = Vec::new();

    for id in stated {
        read.push(store::load_profile(pool, &id).await.unwrap().unwrap());
    }

    read
}

/// Pin everything in a payload that the filesystem would otherwise decide: a
/// Profile's pair, a Conversation's worktree, and the readiness that turns on
/// the first of them.
///
/// These fixtures name accounts under `/srv/accounts` and worktrees under
/// `/var/lib/verkstead` that nothing is at — read as they stand, every Profile
/// would come back broken and every worktree missing, which is the exceptional
/// case and not the shape a viewer test wants to be fed. That the server does
/// report both, and when, is `tests/suite/profiles.rs`'s and `tests/suite/conversations.rs`'s
/// subject.
///
/// Readiness is pinned to what it would be with the pairs mended rather than to
/// `true`: it turns on the Conversation still drafting as well, and a
/// Conversation that has started is not ready to start again.
///
/// **The Pairings are read as the view sends them** — one row per role the
/// Conversation's Process declares, each carrying what was picked for it
/// (ADR-0030, *Process*). So is the state, which is the word the record holds
/// rather than a variant: a payload read against the three role fields and the
/// spelling `Draft` is a payload nothing is pinned in, which is a fixture of
/// broken accounts that is never ready to start.
fn pin_health(json: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    // A list of Profiles, or one Conversation carrying a Pairing per role —
    // whose Profile half is the one the filesystem has an opinion of.
    match payload.as_array_mut() {
        Some(rows) => rows.iter_mut().for_each(mend),
        None => {
            let mut ready = payload["state"] == store::State::DRAFT;

            for role in payload["pairings"].as_array_mut().into_iter().flatten() {
                let picked = &mut role["picked"];

                // What `profiles::every_role_settled` asks of each row, with
                // the one thing the filesystem decides mended first: a row that
                // runs no session at all is settled, a Pairing is settled once
                // it names a model and its account is where it was left, and a
                // role nothing was picked for is what a Start waits on.
                match picked {
                    _ if *picked == "Skipped" => {}

                    _ if picked.get("Under").is_some() => {
                        mend(&mut picked["Under"]["profile"]);
                        ready &= !picked["Under"]["model"].is_null();
                    }

                    // Nothing picked, however it is spelled.
                    _ => ready = false,
                }
            }

            payload["ready_to_grill"] = ready.into();

            if let Some(worktree) = payload.get_mut("worktree").filter(|it| !it.is_null()) {
                worktree["missing"] = false.into();
            }
        }
    }

    serde_json::to_string(&payload).unwrap()
}

/// Pin where a Conversation's worktree is, for the one fixture whose worktree
/// has to be a real directory.
///
/// A task list's content is not in the store at all — it is read out of
/// `.tasks/` every time the Conversation is — so the payload carrying one is
/// written over a temporary directory whose name is different on every run. The
/// path is put back to a stated one here, exactly as [`pin_health`] puts back
/// everything else the filesystem would otherwise decide.
fn pin_worktree(json: &str, at: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    assert!(
        payload["worktree"].get("path").is_some(),
        "no worktree here to pin:\n{payload}"
    );
    payload["worktree"]["path"] = at.into();

    serde_json::to_string(&payload).unwrap()
}

/// Pin where a Conversation's Repo is, for the one fixture whose Repo has to be
/// a real repository.
///
/// What an adopting Conversation's page says about the roadmap is read out of
/// the Repo itself at a commit, so that repository is made fresh on every run
/// and lives wherever the temporary directory landed. Every other fixture names
/// a Repo under `/srv/repos` that nothing is at, and this puts this one back
/// among them.
fn pin_repo(json: &str, at: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    assert!(
        payload["repo"].get("path").is_some(),
        "no Repo here to pin:\n{payload}"
    );
    payload["repo"]["path"] = at.into();

    serde_json::to_string(&payload).unwrap()
}

/// The same, for a payload that *is* the Repo: its path is a field of its own
/// rather than one on a Repo hanging off something else.
fn pin_path(json: &str, at: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    assert!(
        payload.get("path").is_some(),
        "no path here to pin:\n{payload}"
    );
    payload["path"] = at.into();

    serde_json::to_string(&payload).unwrap()
}

/// The Repo a create answered with, out of the outcome carrying it.
///
/// The fixture is the Repo rather than the whole answer, because that is what
/// the viewer holds: what a create's other outcomes look like is written in the
/// viewer's own tests, and each of them is a word or a sentence beside this.
/// Anything but a Repo here is a create that did not happen, which is a broken
/// fixture run rather than a shape to write.
fn made_repo(json: &str) -> String {
    let payload: serde_json::Value = serde_json::from_str(json).unwrap();

    let made = payload
        .get("Made")
        .unwrap_or_else(|| panic!("the create should have made one:\n{payload}"));

    serde_json::to_string(made).unwrap()
}

/// Pin what a Conversation's branch came off, for the one fixture whose base
/// commit has to be a real one.
///
/// A stage list is not in the store either — which roadmap is the
/// Conversation's is asked of git against this commit — so the payload carrying
/// one is written over a repository made fresh on every run, whose commits have
/// a different hash each time.
fn pin_base(json: &str, commit: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    assert!(
        payload["base_commit"].is_string(),
        "no base commit here to pin:\n{payload}"
    );
    payload["base_commit"] = commit.into();

    serde_json::to_string(&payload).unwrap()
}

/// A Conversation with two real checkouts behind it, for the Code fixtures: its
/// own Worktree and a read-only companion's.
///
/// Both are repositories git itself made a worktree of, because what the tree
/// draws is what git says is not ignored — a directory with a `.gitignore` in it
/// and no repository around it ignores nothing. The Conversation's own holds the
/// shape of a checkout somebody is working in: a folder to expand, a file or two
/// to open, and a `target/` that is ignored and so is nowhere in the answer.
///
/// Answered with the Conversation's id. The paths are the caller's, being what
/// it pins.
async fn coded(pool: &SqlitePool, under: &Path) -> i64 {
    let repo = coded_repository(&under.join("repos/verkstead"));
    let registered = store::register_repo(pool, &repo, "verkstead", "main")
        .await
        .unwrap()
        .expect("nothing is registered at that path yet");

    let conversation =
        store::start_conversation(pool, registered.id, "code-pane", THIS_DEVICE, None)
            .await
            .unwrap()
            .expect("the Repo was just registered");

    let base = git(&repo, &["rev-parse", "HEAD"]).trim().to_owned();
    let worktree = under.join("worktrees/verkstead-code-pane");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-b",
            "code-pane",
            &worktree.to_string_lossy(),
            &base,
        ],
    );

    // What a checkout somebody has been building in looks like: a couple of
    // folders, the files at its top, and the build directory its `.gitignore`
    // keeps out of the tree.
    std::fs::create_dir_all(worktree.join("crates/server")).unwrap();
    std::fs::create_dir_all(worktree.join("web/src")).unwrap();
    std::fs::create_dir_all(worktree.join("target/debug")).unwrap();
    std::fs::write(worktree.join("Cargo.toml"), "[workspace]\n").unwrap();
    std::fs::write(worktree.join("crates/server/lib.rs"), "").unwrap();
    std::fs::write(worktree.join("target/debug/verkstead"), "").unwrap();

    // And a picture in it, which is the one kind of file the pane draws rather
    // than edits: a one-pixel PNG, there being nothing about what is *in* it
    // that a fixture is pinning.
    std::fs::write(worktree.join("icon.png"), PIXEL).unwrap();

    // And the companion beside it, read-only: checked out detached, and a root
    // the tree marks rather than one it leaves out.
    let alongside = coded_repository(&under.join("repos/askance"));
    let companion = store::register_repo(pool, &alongside, "askance", "main")
        .await
        .unwrap()
        .expect("nothing is registered at that path yet");

    store::add_companion(pool, conversation, companion.id)
        .await
        .unwrap();
    store::configure_companion(
        pool,
        conversation,
        companion.id,
        store::Change::Mode(store::CompanionMode::ReadOnly),
    )
    .await
    .unwrap();

    let at = git(&alongside, &["rev-parse", "HEAD"]).trim().to_owned();
    let checkout = under.join("worktrees/askance-code-pane");
    git(
        &alongside,
        &[
            "worktree",
            "add",
            "--detach",
            &checkout.to_string_lossy(),
            &at,
        ],
    );

    store::start_in(
        pool,
        conversation,
        &store::State::named("grilling"),
        &base,
        &worktree,
        &[store::CompanionWorktree {
            repo_id: companion.id,
            path: checkout,
            base_commit: Some(at),
        }],
    )
    .await
    .unwrap();

    conversation
}

/// The picture in that checkout: a one-pixel PNG, which is the smallest thing
/// that is really one.
const PIXEL: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D', b'R',
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89,
];

/// A repository with one commit in it, ignoring what a Rust checkout ignores.
fn coded_repository(path: &Path) -> std::path::PathBuf {
    std::fs::create_dir_all(path).unwrap();
    git(path, &["init", "--initial-branch", "main"]);
    git(path, &["config", "user.email", "tests@verkstead.invalid"]);
    git(path, &["config", "user.name", "Verkstead Tests"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    std::fs::write(path.join("README.md"), "# a repository\n").unwrap();
    std::fs::write(path.join(".gitignore"), "target/\n").unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-m", "first"]);

    path.to_owned()
}

/// Run git in `dir` and take its stdout, for the one fixture whose worktree is a
/// repository rather than a directory.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .expect("git should be on the PATH for these tests");

    assert!(output.status.success(), "git {args:?} failed");

    String::from_utf8(output.stdout).unwrap()
}

/// One Profile read as one whose account is where it was left and logged in.
///
/// **Both facts, because both are read off the machine writing this.** Whether
/// the pair is there is what `broken` says of one of this device's own rows;
/// whether the account holds a login file is `login`, and for a **mirror** it
/// is the harness's presence on this box that decides `broken` — a `PATH` walk,
/// which is a different answer on a developer's machine and on a runner with no
/// `claude` installed. A fixture that moved with either would be a fixture the
/// drift check failed on for nothing.
fn mend(profile: &mut serde_json::Value) {
    assert!(
        profile.get("broken").is_some(),
        "no Profile here to pin:\n{profile}"
    );
    profile["broken"] = serde_json::Value::Null;
    profile["login"] = true.into();
}

/// Pin the GitHub repository each Repo row's origin names, which is the other
/// thing in these fixtures a filesystem decides.
///
/// The Repo list asks `git remote get-url origin` in each Repo's own directory
/// — the one read no other page makes — and these two are paths under
/// `/srv/repos` that nothing is at. Nothing, that is, except on a box that
/// keeps its checkouts there: `/srv/repos/verkstead` is this very repository on
/// one of those, and the row came out naming its origin. A fixture written on
/// such a machine says *tobico/verkstead* and one written on a runner says
/// nothing, and whichever is committed, the drift check fails on the other kind
/// of box.
///
/// So the answer is stated, and it is the one every other payload here already
/// gives: no Repo in these fixtures has an origin, these being paths nothing is
/// at. What a Repo with one looks like is `tests/suite/repos.rs`'s subject,
/// over repositories it makes.
fn pin_origins(json: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    for row in payload.as_array_mut().unwrap() {
        assert!(
            row.get("github").is_some(),
            "no Repo row here to pin:\n{row}"
        );

        row["github"] = serde_json::Value::Null;
    }

    serde_json::to_string(&payload).unwrap()
}

/// Pin the times a Conversation's Timeline carries, so the fixture does not
/// change with the clock. Every Event gets the one stated minute: what the
/// viewer's tests read off these is what an Event says, not when this run
/// happened to write it.
fn pin_timeline(json: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    for event in payload["timeline"].as_array_mut().unwrap() {
        // Each Event is its kind and its body — the stamp is inside.
        let (_, body) = event.as_object_mut().unwrap().iter_mut().next().unwrap();
        body["at"] = "2026-08-03T09:07:11.000Z".into();

        // And a Question Set carries a second one, in the standing of a Set that
        // has been answered. It is the only value in these payloads the server
        // hands over raw — the viewer words it, against its own clock.
        if let Some(answered) = body
            .get_mut("standing")
            .and_then(|standing| standing.get_mut("Answered"))
        {
            answered["submitted_at"] = "2026-08-03T09:07:11.000Z".into();
        }
    }

    // And the one pinned Event that carries a stamp of its own: the pull
    // request is on the record, unlike the task list beside it, so it is
    // stamped like everything else on it.
    for pinned in payload["pinned"].as_array_mut().unwrap() {
        let (_, body) = pinned.as_object_mut().unwrap().iter_mut().next().unwrap();

        if body.get("at").is_some() {
            body["at"] = "2026-08-03T09:07:11.000Z".into();
        }
    }

    serde_json::to_string(&payload).unwrap()
}

/// The same, for a share — whose Conversation is one level down, and which
/// carries a stamp of its own: the moment the share was taken.
fn pin_share(json: &str) -> String {
    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();

    payload["exported_at"] = "2026-08-03T09:07:11.000Z".into();

    let conversation = serde_json::to_string(&payload["conversation"]).unwrap();
    payload["conversation"] =
        serde_json::from_str(&pin_health(&pin_timeline(&conversation))).unwrap();

    serde_json::to_string(&payload).unwrap()
}

/// Pin the one stamp a settled Set carries, so the fixture does not change with
/// the clock. It is the only value in these payloads the server hands over
/// raw — the viewer words it, against its own clock — so it is pinned far
/// enough back that the wording is the date, which never moves.
fn pinned(json: &str) -> String {
    let settled = "2025-08-03T09:07:11.000Z";

    let mut payload: serde_json::Value = serde_json::from_str(json).unwrap();
    // A level down, because the reading says which of the two kinds it is
    // holding before it says anything about the Set — and only a Set this build
    // could read has a standing to pin.
    let standing = &mut payload["Set"]["standing"];

    if let Some(answered) = standing.get_mut("Answered") {
        answered["submitted_at"] = settled.into();
    } else if standing.get("LockedUnanswered").is_some() {
        standing["LockedUnanswered"] = settled.into();
    }

    serde_json::to_string(&payload).unwrap()
}

async fn stamp(pool: &SqlitePool, query: &str, stamp: &str, id: i64) {
    sqlx::query(query)
        .bind(stamp)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

/// The body of a GET, as it went out.
async fn get(app: &Router, path: &str) -> String {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK, "GET {path}");
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The body of a POST of JSON, as it came back.
async fn post(app: &Router, path: &str, body: &serde_json::Value) -> String {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(path)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();

    assert_eq!(status, StatusCode::OK, "POST {path}: {body}");
    body
}

/// Write one fixture, indented so that a review of it is a review of the shape.
fn write(name: &str, json: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURES);
    std::fs::create_dir_all(&dir).unwrap();

    let payload: serde_json::Value = serde_json::from_str(json).unwrap();
    let mut pretty = serde_json::to_string_pretty(&payload).unwrap();
    pretty.push('\n');

    std::fs::write(dir.join(name), pretty).unwrap();
}

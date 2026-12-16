//! A join up to the press that settles it: A asks, B holds the question and
//! raises it in front of its human, and somebody there presses Allow or Deny
//! (ADR-0020, *The join*).
//!
//! **Two Verksteads, and every join here is a real dial over a real socket.**
//! What is being asked is what the product does when somebody types an address
//! and presses Add — which certificate is presented, which is accepted, what the
//! far end writes down, and what is left on the pane afterwards — and none of
//! that is a question a router asked in process can answer. So B stands its peer
//! listener up on the loopback, and A presses Add through the same workbench
//! route the browser presses.
//!
//! **A is not answering here, so the press stops at B.** Allow records A as a
//! member over here and settles the question, and the dial back that would
//! close the link finds nothing at the addresses A advertised — which are two
//! addresses this file chose and nothing is at. That is the point of the
//! arrangement rather than a gap in it: what this file is about is the question
//! and the press, and what a press does when it *can* reach the far end is
//! `tests/suite/exchange.rs`'s, where both devices are listening. So a join in this
//! file ends one of four ways — cancelled, expired, allowed or denied — and in
//! none of them is there a link.
//!
//! Which is also why the presses go through a workbench in a hurry: a dial back
//! to two addresses nobody is at costs the real deadline twice, and what is
//! being asked has nothing to do with how long that takes.
//!
//! **And the Nudge is read off the stream a page really listens on.** A join
//! lands on B's *peer* listener and the modal it raises is drawn on a page B's
//! *workbench* listener served; the two are one process sharing one handle, and
//! the only way to ask whether that holds is to open the page's own connection
//! and wait on it — see [`Listening`].
//!
//! The machines both devices are on are stated rather than read, for the reason
//! `tests/suite/devices.rs` states one: what a WSL reads as is the whole point of the
//! OS word, and the box a suite happens to be running on is the one machine that
//! cannot be asked about it. Which is also what makes the addresses assertable —
//! a join carries every address the asking device has, and here that is a list
//! this file chose.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use tokio::task::JoinHandle;
use tower::ServiceExt;
use verkstead_render::{AskingDevice, DevicesView};
use verkstead_schema::Nudge;
use verkstead_server::annex::{self, booting::Annexed};
use verkstead_server::device::reading::{RUNNING, Reading};
use verkstead_server::device::{Device, Devices};
use verkstead_server::nudge::Nudges;
use verkstead_server::open_database;
use verkstead_server::peer::dialling::Peers;
use verkstead_server::peer::joining::{HELD, HELD_AT_ONCE, Joins};
use verkstead_server::peer::{self, Members};
use verkstead_server::platform::{self, Platform};
use verkstead_server::remote::Tailscale;
use verkstead_server::router_answering_devices_telling;
use verkstead_server::settings::{Config, KeptBy, Secrets, Settings};
use verkstead_store::{
    AskedJoin, HeldJoin, ask_join, asked_joins, held_join, held_joins, hold_join,
};

/// Where the pane reads the section, and where its one press goes.
const DEVICES: &str = "/api/ui/devices";
const ADD: &str = "/api/ui/devices/joins";

/// The ids the two devices are stated as, so that what a test asserts against is
/// a string it chose rather than sixteen random bytes — see [`Device::stated`],
/// which is here for that reason.
const A: &str = "aa00bb11cc22dd33ee44ff5566778899";
const B: &str = "0011223344556677889900aabbccddee";

/// What a WSL kernel calls itself, which is the one thing that says one apart
/// from the Linux it is in every other way — and the case the whole of cluster
/// mode was written for. A is stated as one so that the OS word travelling with
/// a join is a word this file chose.
const WSL_KERNEL: &str = "5.15.167.4-microsoft-standard-WSL2";

/// The addresses A advertises, which is what B has to write down: a join carries
/// every address the asking device has, in the order to try them.
const A_ADDRESSES: [&str; 2] = ["192.168.1.24", "10.0.0.7"];

/// The port the workbench is taken to be on, which nothing here asks about: each
/// reading's Tailscale is built with it and never runs.
const PORT: u16 = 8422;

/// How long a dial in this suite gives one address, rather than the two seconds
/// a running server gives one.
///
/// Spent by the test about an address nobody is at, and by every press: a dial
/// back in this file reaches none of the two addresses A advertises, and what
/// each of those tests is asking has nothing to do with how long that takes.
const PATIENCE: Duration = Duration::from_millis(300);

/// A moment well behind any test run: the far side of *has this run out*.
const LONG_AGO: &str = "2020-01-01T00:00:00Z";

/// A machine with no Tailscale on it: `verkstead-no-such-tailscale` is a program
/// that is not there, which is what having none *is*.
fn no_tailscale() -> Tailscale {
    Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], PORT)
}

/// One Verkstead: what it is, where it keeps things, and — where it is answering
/// — the socket another one dials it on.
struct Verkstead {
    device: Device,
    pool: SqlitePool,
    members: Members,
    joins: Joins,

    /// The stream its open workbenches hear what moved on, made once and given
    /// to both its listeners: a join lands on the peer one and the modal it
    /// raises is drawn on a page the other serves, so a test asking whether a
    /// page hears a join is asking about one handle.
    nudges: Nudges,

    /// The machine it is on, stated: what it answers for itself, and what a
    /// join it posts carries.
    reading: Reading,

    /// Where its peer listener landed, for the one that is answering. `None` is
    /// a Verkstead that only ever does the asking.
    address: Option<SocketAddr>,

    /// The listener, served — held so that a test can stop it, the way
    /// `tests/suite/advertised.rs` holds its own.
    serving: Option<JoinHandle<anyhow::Result<()>>>,

    /// Its Data Directory, held for the length of the test: the identity, the
    /// database and the `config.yaml` an Annex is told it is kept in all live
    /// in it — and a Keeper links an Annex by naming it.
    dir: tempfile::TempDir,
}

impl Verkstead {
    /// A Verkstead with a store of its own and an identity in it, on the machine
    /// `reading` describes.
    async fn called(id: &str, reading: Reading) -> Verkstead {
        let dir = tempfile::tempdir().unwrap();
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        Verkstead {
            device: Device::stated(dir.path(), id).unwrap(),
            members: Members::recorded(pool.clone()),
            joins: Joins::recorded(pool.clone()),
            nudges: Nudges::new(),
            reading,
            pool,
            address: None,
            serving: None,
            dir,
        }
    }

    /// The device that presses Add: a WSL, so that the OS word a join carries is
    /// one this file chose, on the two addresses above.
    async fn asking() -> Verkstead {
        Verkstead::called(
            A,
            Reading::stated(
                no_tailscale(),
                Platform::Linux,
                Some(WSL_KERNEL.to_owned()),
                A_ADDRESSES.iter().map(|at| at.parse().unwrap()).collect(),
            ),
        )
        .await
    }

    /// And the device that is asked, with its peer listener up on a port the
    /// machine picked — the real one would fight whatever is already on 8423,
    /// and two of these tests at once would fight each other.
    async fn answering() -> Verkstead {
        let mut asked = Verkstead::called(
            B,
            Reading::stated(no_tailscale(), Platform::HERE, None, Vec::new()),
        )
        .await;

        asked.answer();
        asked
    }

    /// And the device asked as a running server reads itself: told by its own
    /// `config.yaml` whether it is somebody's **Annex**, which is what a Keeper
    /// links it by writing.
    async fn annex() -> Verkstead {
        Verkstead::annex_serving(Router::new()).await
    }

    /// The same, serving `workbench` to its members over the link.
    async fn annex_serving(workbench: Router) -> Verkstead {
        let mut annex = Verkstead::called(
            B,
            Reading::stated(no_tailscale(), Platform::HERE, None, Vec::new()),
        )
        .await;

        annex.reading = annex
            .reading
            .clone()
            .told_by(Settings::in_data_dir(annex.dir.path()));

        annex.answer_with(workbench);
        annex
    }

    /// Stand the peer listener up, serving what a Verkstead serves.
    fn answer(&mut self) {
        // And none of the workbench over the link: what these suites ask
        // about is the link itself — see `tests/suite/relayed.rs`, which is the
        // suite about what a member reaches through one.
        self.answer_with(Router::new());
    }

    /// The same, serving `workbench` to its members over the link — what a
    /// Keeper reads its Annex's Conversations out of.
    fn answer_with(&mut self, workbench: Router) {
        let listener = peer::Listener::bound("127.0.0.1:0".parse().unwrap(), &self.device)
            .expect("the loopback on a port the machine picked is free");

        self.address = Some(listener.address());

        self.serving = Some(tokio::spawn(listener.serving(peer::router(
            self.device.clone(),
            self.reading.clone(),
            self.members.clone(),
            self.joins.clone(),
            self.nudges.clone(),
            workbench,
        ))));
    }

    /// Stop its peer listener, and wait until nothing is listening there: a
    /// Verkstead that was answering and is not any more.
    async fn stopped(&mut self) {
        if let Some(serving) = self.serving.take() {
            serving.abort();
            let _ = serving.await;
        }
    }

    /// Where another device dials it.
    fn at(&self) -> String {
        format!(
            "127.0.0.1:{}",
            self.address.expect("this Verkstead is answering").port(),
        )
    }

    /// The workbench this Verkstead's browser would be talking to, which is what
    /// Add is pressed through.
    ///
    /// Built afresh on each call, and over the same store: a router is a handle
    /// over the rows rather than a copy of them, so one built after a press reads
    /// what the press wrote — which is what makes it a stand-in for a restart.
    fn workbench(&self) -> Router {
        router_answering_devices_telling(self.pool.clone(), self.devices(), self.nudges.clone())
    }

    /// And the same with every dial given [`PATIENCE`], for the one test about
    /// an address nobody is at.
    fn workbench_in_a_hurry(&self) -> Router {
        router_answering_devices_telling(
            self.pool.clone(),
            self.devices().waiting(PATIENCE),
            self.nudges.clone(),
        )
    }

    fn devices(&self) -> Devices {
        Devices::of(
            self.device.clone(),
            self.reading.clone(),
            self.members.clone(),
            self.joins.clone(),
        )
    }

    /// Its settings files, which a Keeper hands its Annex its settings about
    /// the work out of.
    fn settings(&self) -> Settings {
        Settings::in_data_dir(self.dir.path())
    }

    /// How it dials, for the questions that are about a call rather than about a
    /// press.
    fn peers(&self) -> Peers {
        Peers::of(self.device.clone(), self.members.clone())
    }
}

/// Press Add against `address`, and hand back what the workbench answered.
async fn add(app: &Router, address: &str) -> (StatusCode, String) {
    let body = serde_json::to_vec(&serde_json::json!({ "address": address })).unwrap();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(ADD)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// And press Cancel — or Dismiss, which is the same press — on a pending row.
async fn cancel(app: &Router, request: &str) -> StatusCode {
    app.clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("{ADD}/{request}/cancel"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
        .status()
}

/// What the section reads, parsed as the type the pane draws.
async fn listing(app: &Router) -> DevicesView {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(DEVICES).body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK, "GET {DEVICES}");

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

/// Add against B's address leaves a pending row on A and a recorded request on
/// B, and the request holds the whole of what A said about itself.
///
/// The one test that is the criterion whole, because the two halves are one
/// dial: what B wrote down is only there because A's press got that far, and
/// what A drew is only there because B answered.
#[tokio::test]
async fn add_leaves_a_pending_row_here_and_a_request_there() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let app = asking.workbench();
    let (status, said) = add(&app, &asked.at()).await;

    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    // A's side: one pending row, waiting on the device that answered, with the
    // address that was typed.
    let listing = listing(&app).await;

    assert_eq!(listing.pending.len(), 1);
    assert!(
        listing.members.is_empty(),
        "nothing has been agreed — a member is made by a press on the other machine",
    );

    let pending = &listing.pending[0];

    assert_eq!(pending.address, asked.at());
    assert_eq!(
        pending.name,
        platform::hostname(),
        "the row says which device is being waited on, which is what that device \
         answered it is shown under",
    );
    assert!(!pending.expired, "it has just been asked");

    // And the fingerprint the row draws is this device's own, which is the whole
    // point of it: the modal on the other machine draws the same string, and the
    // two are there to be compared by eye.
    assert_eq!(listing.this.fingerprint, asking.device.fingerprint());

    // B's side: the request, holding what A said and the certificate A presented.
    let held = held_join(&asked.pool, &pending.request)
        .await
        .unwrap()
        .expect("the device that was asked should be holding the request");

    assert_eq!(held.device, A);
    assert_eq!(held.name, platform::hostname());
    assert_eq!(
        held.os, "Linux (WSL)",
        "the OS word travels with the join, which is what tells a WSL from the \
         Windows it shares a hostname with",
    );
    assert_eq!(held.addresses, A_ADDRESSES, "every address, in order");
    assert_eq!(
        held.fingerprint,
        asking.device.fingerprint(),
        "the certificate the handshake took is what is pinned into the request, \
         and it is what the dial back will be matched against",
    );
}

/// The join post reaches a device that holds no membership for the caller, and
/// posting one does not make it one.
///
/// **Which is the whole arrangement.** A join comes from a non-member by
/// definition — that is what a join is — so the post stands outside the member
/// gate; and it is still no membership afterwards, because the gate reads the
/// members table and the join writes a pending request. What that same caller
/// meets on every gated route is `tests/suite/peer.rs`'s own question, asked there
/// with a dial that shows an unrecorded certificate: refused, in words that say
/// it is a membership rather than a missing path.
#[tokio::test]
async fn a_join_reaches_a_device_that_holds_no_membership_for_the_caller() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    assert!(
        !verkstead_store::member_holding(&asked.pool, asking.device.fingerprint())
            .await
            .unwrap(),
        "the caller is a stranger before it posts",
    );

    let (status, said) = add(&asking.workbench(), &asked.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    assert!(
        !verkstead_store::member_holding(&asked.pool, asking.device.fingerprint())
            .await
            .unwrap(),
        "and it is still a stranger after — a join asks for a membership rather \
         than taking one, which is what the press on the other machine is for",
    );
}

/// Cancel takes the request off the device that was asked as well as off this
/// one, and a second press is not a second thing happening.
#[tokio::test]
async fn cancel_takes_the_request_off_both_devices() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let app = asking.workbench();
    add(&app, &asked.at()).await;

    let request = listing(&app).await.pending[0].request.clone();

    assert_eq!(cancel(&app, &request).await, StatusCode::OK);

    assert!(
        listing(&app).await.pending.is_empty(),
        "the row is off the device that pressed it",
    );
    assert_eq!(
        held_join(&asked.pool, &request).await.unwrap(),
        None,
        "and the question is off the device that was holding it",
    );

    assert_eq!(
        cancel(&app, &request).await,
        StatusCode::OK,
        "a second Cancel is not a second thing happening: the row it names is \
         already gone, and saying so twice is one thing said twice",
    );
}

/// A request older than ten minutes reads expired on the row that asked for it,
/// and is dismissed from it.
#[tokio::test]
async fn an_expired_request_reads_so_and_is_dismissed() {
    let asking = Verkstead::asking().await;

    // Written straight in, because what is being asked about is a request that
    // was made ten minutes ago and there is no ten minutes to spend on it.
    ask_join(
        &asking.pool,
        &AskedJoin {
            request: "1122334455667788".to_owned(),
            address: "192.168.1.31".to_owned(),
            device: B.to_owned(),
            name: "workbench".to_owned(),
            fingerprint: "AA:BB:CC".to_owned(),
            asked_at: LONG_AGO.to_owned(),
            expires_at: LONG_AGO.to_owned(),
            refused: false,
        },
    )
    .await
    .unwrap();

    let app = asking.workbench();
    let waiting = listing(&app).await;

    assert_eq!(waiting.pending.len(), 1);
    assert!(
        waiting.pending[0].expired,
        "the ten minutes are up, and the row says so rather than going on reading \
         waiting for ever",
    );

    assert_eq!(cancel(&app, "1122334455667788").await, StatusCode::OK);

    assert!(
        listing(&app).await.pending.is_empty(),
        "and it is dismissed by the same press that cancels a live one — nothing \
         is dialled for it, the other device having let go of it already",
    );
}

/// And the device that was asked refuses anything naming a request whose ten
/// minutes have run out.
#[tokio::test]
async fn a_request_that_ran_out_is_refused_by_the_device_holding_it() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    // A request that arrived ten minutes ago, pinned on the certificate the
    // caller below really presents: what refuses this call has to be the expiry
    // rather than the certificate.
    hold_join(
        &asked.pool,
        &HeldJoin {
            request: "1122334455667788".to_owned(),
            device: A.to_owned(),
            name: "laptop".to_owned(),
            os: "Linux (WSL)".to_owned(),
            addresses: A_ADDRESSES.iter().map(|at| (*at).to_owned()).collect(),
            fingerprint: asking.device.fingerprint().to_owned(),
            asked_at: LONG_AGO.to_owned(),
            expires_at: LONG_AGO.to_owned(),
            version: None,
        },
    )
    .await
    .unwrap();

    let why = asking
        .peers()
        .cancel(&asked.at(), "1122334455667788", asked.device.fingerprint())
        .await
        .expect_err("a request whose ten minutes are up is one there is nothing to do about");

    assert!(
        format!("{why:#}").contains("404"),
        "and it is refused in the same words as a request that was never there, \
         so that what a caller is told cannot depend on whether the housekeeping \
         has been round yet, got: {why:#}",
    );
}

/// Both records survive a restart of the server holding them, with the ten
/// minutes counted from when the request was made.
///
/// The restart is a fresh set of handles over the same database, which is what a
/// start really is: nothing here is held in memory, so what the second one reads
/// is what the first one wrote.
#[tokio::test]
async fn both_records_survive_a_restart() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    add(&asking.workbench(), &asked.at()).await;

    let before = asked_joins(&asking.pool).await.unwrap();
    assert_eq!(before.len(), 1);

    let request = before[0].request.clone();
    let expires_at = before[0].expires_at.clone();

    // The device that asked, come up again.
    let again = listing(&asking.workbench()).await;

    assert_eq!(again.pending.len(), 1);
    assert_eq!(again.pending[0].request, request);
    assert!(!again.pending[0].expired);
    assert_eq!(
        asked_joins(&asking.pool).await.unwrap()[0].expires_at,
        expires_at,
        "the moment it runs out at is where it was, rather than ten fresh minutes \
         counted from the start",
    );

    // And the device that was asked, likewise: the same request, still pinned on
    // the certificate the handshake took, read through a handle of its own.
    let held = held_join(&asked.pool, &request)
        .await
        .unwrap()
        .expect("the request is still held over there");

    assert_eq!(held.fingerprint, asking.device.fingerprint());
    assert!(
        asked_joins(&asked.pool).await.unwrap().is_empty(),
        "and it is holding a question rather than waiting on one — the two sides \
         of a join are two records",
    );
}

/// An address that says which port is dialled at that port.
///
/// Which is this suite's whole way of reaching anything: every device here
/// answers on a port the operating system picked, so every address in every
/// other test carries one. A bare address goes to the peer port instead — see
/// `dialling`'s own unit tests, which is where that is asked, there being no way
/// for a suite to take 8423 without fighting whatever is on it.
#[tokio::test]
async fn an_address_that_names_a_port_is_asked_at_it() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let at = asked.at();
    assert!(at.contains(':'), "the address carries the port: {at}");

    let app = asking.workbench();
    let (status, said) = add(&app, &at).await;

    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");
    assert_eq!(listing(&app).await.pending[0].address, at);
}

/// An address with nothing at it leaves no row and says what happened, in the
/// words the dial put it in.
///
/// Because what the human can do about each way of not getting through is
/// different — a machine that is off, a Verkstead too old to have the route, one
/// that refused — and a press that said only *it did not work* would leave them
/// nothing to act on.
#[tokio::test]
async fn an_address_nobody_is_at_leaves_no_row() {
    let asking = Verkstead::asking().await;

    // A port taken and given straight back, which is a machine that refuses
    // rather than one that says nothing.
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let nowhere = taken.local_addr().unwrap();
    drop(taken);

    let app = asking.workbench_in_a_hurry();
    let (status, said) = add(&app, &format!("127.0.0.1:{}", nowhere.port())).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY, "{said}");
    assert!(
        said.contains("127.0.0.1"),
        "the refusal names the address that answered nothing, got: {said}",
    );
    assert!(
        listing(&app).await.pending.is_empty(),
        "a request that was never made leaves nothing to cancel",
    );
}

/// And an empty address is refused before anything is dialled.
#[tokio::test]
async fn an_empty_address_is_refused() {
    let asking = Verkstead::asking().await;

    let (status, said) = add(&asking.workbench(), "   ").await;

    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(
        asked_joins(&asking.pool).await.unwrap().is_empty(),
        "and nothing is written down about it",
    );
}

/// A device asking itself is refused, and the question it asked is taken back
/// off itself.
///
/// The pane draws this machine's own addresses a few lines above the box, so
/// typing one in is an easy mistake — and the state it would otherwise leave is
/// this workbench raising a modal asking whether to link to this workbench.
#[tokio::test]
async fn a_device_cannot_ask_itself() {
    let mut itself = Verkstead::asking().await;
    itself.answer();

    let app = itself.workbench();
    let (status, said) = add(&app, &itself.at()).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY, "{said}");
    assert!(
        listing(&app).await.pending.is_empty(),
        "no row is left on the device that asked",
    );
    assert!(
        asked_joins(&itself.pool).await.unwrap().is_empty(),
        "and none on the device that was asked, which is the same one",
    );
}

/// A device already holding as many questions as it will refuses the next one,
/// and nothing of it is written down.
///
/// **The one route a stranger reaches that writes**, so how much of this machine
/// it is worth is this machine's to decide rather than the caller's — see
/// `HELD_AT_ONCE`. Every held request is a row, a push to this human's phones, a
/// Nudge to every open workbench and a task that wakes ten minutes later to dial
/// the addresses the post named; without the ceiling, all of that is spent as
/// often as anybody who can reach the port cares to ask.
#[tokio::test]
async fn a_device_holding_all_the_questions_it_will_refuses_the_next() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    fill(&asked, &far_ahead()).await;

    let (status, said) = add(&asking.workbench(), &asked.at()).await;

    assert_eq!(
        status,
        StatusCode::BAD_GATEWAY,
        "the press says what the far end said: {said}",
    );
    assert!(
        said.contains("as many join requests as it will"),
        "in the far end's own words, so the human can tell it from a machine that \
         is off: {said}",
    );

    assert_eq!(
        held_joins(&asked.pool).await.unwrap().len(),
        HELD_AT_ONCE,
        "nothing was written, so nothing was pushed and no timer was set",
    );

    assert!(
        listing(&asking.workbench()).await.pending.is_empty(),
        "and nothing is drawn over here either: there is no request to cancel",
    );
}

/// And questions that ran out do not keep a device from being asked, because the
/// sweep runs before the counting.
///
/// A device turned away for questions nobody answered last week is a device that
/// stopped taking them a week ago — which is the ceiling refusing the thing it
/// exists to protect.
#[tokio::test]
async fn questions_that_ran_out_leave_room_for_another() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    fill(&asked, LONG_AGO).await;

    let (status, said) = add(&asking.workbench(), &asked.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    assert_eq!(
        held_joins(&asked.pool).await.unwrap().len(),
        1,
        "the ones that had run out went with the sweep, and the new one is held",
    );
}

/// As many questions as a device will hold, written straight into its store:
/// what the ceiling is asked about is the count, and posting sixteen real joins
/// would be asking the same question sixteen times over a socket.
async fn fill(asked: &Verkstead, expires_at: &str) {
    for held in 0..HELD_AT_ONCE {
        hold_join(
            &asked.pool,
            &HeldJoin {
                request: format!("{held:032x}"),
                device: format!("{held:032x}"),
                name: "laptop".to_owned(),
                os: "Linux".to_owned(),
                addresses: vec!["192.168.1.99".to_owned()],
                fingerprint: format!("AA:BB:{held:02X}"),
                asked_at: LONG_AGO.to_owned(),
                expires_at: expires_at.to_owned(),
                version: None,
            },
        )
        .await
        .unwrap();
    }
}

/// A moment well ahead of any test run: the near side of *has this run out*.
fn far_ahead() -> String {
    (time::OffsetDateTime::now_utc() + Duration::from_secs(600))
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap()
}

/// The ten minutes on the row are the ten minutes the ADR says, taken from when
/// the request was made.
#[tokio::test]
async fn the_request_runs_out_ten_minutes_after_it_was_made() {
    use time::OffsetDateTime;
    use time::format_description::well_known::Rfc3339;

    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let pressed = OffsetDateTime::now_utc();
    add(&asking.workbench(), &asked.at()).await;

    let rows = asked_joins(&asking.pool).await.unwrap();
    let expires = OffsetDateTime::parse(&rows[0].expires_at, &Rfc3339).unwrap();

    let held_for = expires - pressed;

    // Measured from just before the press, so the ten minutes are counted from a
    // moment a hair later than this one — the slack is for that and for nothing
    // else.
    assert!(
        held_for >= HELD && held_for <= HELD + Duration::from_secs(30),
        "a request is held ten minutes from the moment it was made, and this one \
         is held for {held_for}",
    );
}

// ---------------------------------------------------------------------------
// The second half: the human on B is asked, and presses.
// ---------------------------------------------------------------------------

/// Where the workbench of the device that was asked reads the question, and
/// where the two presses that settle it go.
const ASKING: &str = "/api/ui/devices/asking";

/// Where an open page listens for the word that something moved.
const NUDGES: &str = "/api/ui/nudges";

/// How long a test will wait for a Nudge it expects: generous, because it is
/// only ever paid when the assertion is about to fail.
const HEARING: Duration = Duration::from_secs(5);

/// One of that device's open workbenches, listening on the Nudge stream.
///
/// Read off the wire rather than off the channel behind it, the way
/// `tests/suite/nudges.rs` reads one and for a reason of this suite's own: what has to
/// hold here is that a join landing on the *peer* listener reaches a page served
/// by the *workbench* one, and the only thing that can be asked about is what
/// comes down the page's own connection.
struct Listening {
    body: Body,

    /// What has been read off the stream and is not a whole frame yet. SSE
    /// frames are not the chunks they arrive in.
    buffered: String,
}

impl Listening {
    /// Open the stream the way a page does. Returns once the response is in
    /// hand, which is after the handler has subscribed — so anything the test
    /// does next is something this page is listening for.
    async fn open(app: &Router) -> Listening {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(NUDGES).body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK, "GET {NUDGES}");

        Listening {
            body: response.into_body(),
            buffered: String::new(),
        }
    }

    /// The next Nudge, past the keep-alives that are the stream's other traffic.
    async fn nudge(&mut self) -> Nudge {
        let waited_for = tokio::time::timeout(HEARING, async {
            loop {
                let frame = self.frame().await;

                if let Some(data) = frame.lines().find_map(|line| line.strip_prefix("data: ")) {
                    return serde_json::from_str(data).unwrap();
                }
            }
        });

        waited_for.await.expect("waited for a Nudge in vain")
    }

    /// The next whole frame off the stream, whatever kind it is.
    async fn frame(&mut self) -> String {
        loop {
            if let Some(end) = self.buffered.find("\n\n") {
                return self.buffered.drain(..end + 2).collect();
            }

            let chunk = self
                .body
                .frame()
                .await
                .expect("the stream ended")
                .unwrap()
                .into_data()
                .expect("the stream carries data frames");

            self.buffered.push_str(std::str::from_utf8(&chunk).unwrap());
        }
    }
}

/// What the modal is drawn from, parsed as the type it draws.
async fn being_asked(app: &Router) -> Vec<AskingDevice> {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(ASKING).body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK, "GET {ASKING}");

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

/// Press Allow — or Deny, which goes to the route beside it — and hand back what
/// the workbench answered with.
async fn press(app: &Router, request: &str, button: &str) -> (StatusCode, Vec<AskingDevice>) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("{ASKING}/{request}/{button}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    let left = if status == StatusCode::OK {
        serde_json::from_slice(&bytes).unwrap()
    } else {
        panic!(
            "POST {ASKING}/{request}/{button}: {}",
            String::from_utf8_lossy(&bytes),
        )
    };

    (status, left)
}

/// A join asked of B, with B's workbench and the request's own name in hand.
///
/// Every test below this line starts here: what each of them is about is the
/// press, and the press needs a question to be pressed on.
async fn a_join_asked_of(asked: &Verkstead, asking: &Verkstead) -> String {
    let (status, said) = add(&asking.workbench(), &asked.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    let held = held_joins(&asked.pool).await.unwrap();
    assert_eq!(held.len(), 1, "one question, just asked");

    held[0].request.clone()
}

/// The modal reads the device asking by the four things it names it with: its
/// name, the word for its OS, the address it advertised and the fingerprint of
/// the certificate it presented.
///
/// And that last is the string the *asking* device's own pending row is drawing,
/// which is the whole reason both ends show one: two people, one at each screen,
/// comparing one certificate by eye.
#[tokio::test]
async fn the_modal_reads_the_device_asking_by_name_os_address_and_fingerprint() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let request = a_join_asked_of(&asked, &asking).await;

    let being = being_asked(&asked.workbench()).await;
    assert_eq!(being.len(), 1);

    let card = &being[0];

    assert_eq!(card.request, request);
    assert_eq!(card.identity.device, A);
    assert_eq!(card.identity.name, platform::hostname());
    assert_eq!(
        card.identity.os, "Linux (WSL)",
        "the OS word is what tells a WSL from the Windows it shares a hostname \
         with, which is the case this whole card is drawn for",
    );
    assert_eq!(
        card.identity.addresses, A_ADDRESSES,
        "every address it advertised, in the order it advertised them — the modal \
         draws the first",
    );

    // The one string the two screens are compared on.
    assert_eq!(card.identity.fingerprint, asking.device.fingerprint());
    assert_eq!(
        card.identity.fingerprint,
        listing(&asking.workbench()).await.this.fingerprint,
        "the modal over here and the pending row over there draw one certificate",
    );
}

/// Allow records the device that asked as a member of this one, and settles the
/// request.
///
/// **And a dial back that reaches nobody does not undo the press.** A is not
/// answering in this file, so what B tells it goes nowhere at all — the human
/// pressed Allow and A is a member of B for it, which is the whole of what the
/// press means. What is left over there is a row that runs out, and an Add to
/// press again once that machine is up.
#[tokio::test]
async fn allow_records_the_device_asking_and_settles_the_request() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let request = a_join_asked_of(&asked, &asking).await;

    let over_here = asked.workbench_in_a_hurry();
    let (_, left) = press(&over_here, &request, "allow").await;

    assert!(
        left.is_empty(),
        "the question is answered, so the modal goes"
    );

    // The membership's first real row, out of what the asker said about itself.
    let members = listing(&over_here).await.members;
    assert_eq!(members.len(), 1);

    let member = &members[0];

    assert_eq!(member.identity.device, A);
    assert_eq!(member.identity.name, platform::hostname());
    assert_eq!(member.identity.os, "Linux (WSL)");
    assert_eq!(member.identity.addresses, A_ADDRESSES);
    assert_eq!(
        member.identity.fingerprint,
        asking.device.fingerprint(),
        "a member *is* a fingerprint — the certificate the join was posted under",
    );

    // Nothing is said here about whether the row is drawn reachable. The Allow
    // writes it so, but the router's own refreshers read every member the moment
    // the joins move — see `merging::refreshing` and `mirroring::refreshing` —
    // and A answers nothing in this file, so by the time the list is read one of
    // them may already have dimmed it. Which of the two it reads is a race with
    // those dials, not something the press decides.

    assert!(
        held_joins(&asked.pool).await.unwrap().is_empty(),
        "and the question is let go of rather than left lying about",
    );

    // And the other machine has not been told a thing.
    let there = listing(&asking.workbench()).await;

    assert_eq!(there.pending.len(), 1, "still waiting");
    assert!(
        !there.pending[0].expired,
        "waiting rather than run out: nothing has happened to it at all",
    );
    assert!(
        there.members.is_empty(),
        "the dial back that would have made this a link reached none of the \
         addresses A advertised, so nothing of B is recorded over there",
    );
}

/// The release the asker answers with goes over on the join and is what its
/// row reads at the Allow — one a release behind this device as one, and one
/// from before the release was said as none — while this device's own row
/// says the release it is.
#[tokio::test]
async fn allow_records_the_release_the_asker_said_it_runs() {
    for (said, recorded) in [(Some("0.2.0"), Some("0.2.0")), (None, None)] {
        let asked = Verkstead::answering().await;
        let mut asking = Verkstead::asking().await;
        asking.reading = asking.reading.clone().running(said);

        let request = a_join_asked_of(&asked, &asking).await;

        let over_here = asked.workbench_in_a_hurry();
        press(&over_here, &request, "allow").await;

        let listed = listing(&over_here).await;

        assert_eq!(
            listed.members[0].identity.version.as_deref(),
            recorded,
            "the row reads the release the asker said it runs, {said:?}",
        );
        assert_eq!(
            listed.this.version.as_deref(),
            Some(RUNNING),
            "and this device's own row says the release it is",
        );
    }
}

/// Deny settles the request and records nothing.
#[tokio::test]
async fn deny_settles_the_request_and_records_nothing() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let request = a_join_asked_of(&asked, &asking).await;

    let over_here = asked.workbench_in_a_hurry();
    let (_, left) = press(&over_here, &request, "deny").await;

    assert!(
        left.is_empty(),
        "the question is answered, so the modal goes"
    );
    assert!(
        listing(&over_here).await.members.is_empty(),
        "a device turned away is a device this one is not linked to",
    );
    assert!(held_joins(&asked.pool).await.unwrap().is_empty());
}

/// Neither press can be made twice to any effect, which is what two workbenches
/// showing one modal need: the first settles the request, and the second finds
/// nothing held.
///
/// Both orders, because they are the same shrug from two directions — a second
/// Allow must not be a second member, and a Deny after an Allow must not take
/// the member away.
#[tokio::test]
async fn neither_press_can_be_made_twice_to_any_effect() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let request = a_join_asked_of(&asked, &asking).await;
    let over_here = asked.workbench_in_a_hurry();

    press(&over_here, &request, "allow").await;

    // The second workbench, which is a router built afresh over the same store —
    // and pressing on it is what the human who did not see the first press does.
    let over_there = asked.workbench_in_a_hurry();

    let (_, left) = press(&over_there, &request, "allow").await;
    assert!(left.is_empty(), "there is nothing left to be asked about");

    press(&over_there, &request, "deny").await;

    assert_eq!(
        listing(&over_here).await.members.len(),
        1,
        "one press, one member — and a Deny that lost the race takes nothing away",
    );
}

/// A press on a request this device never held is nothing happening, which is
/// the same answer a request that has been settled gets.
#[tokio::test]
async fn a_press_on_a_request_that_was_never_there_does_nothing() {
    let asked = Verkstead::answering().await;
    let over_here = asked.workbench();

    let (_, left) = press(&over_here, "nosuchrequest0000", "allow").await;

    assert!(left.is_empty());
    assert!(listing(&over_here).await.members.is_empty());
}

/// A question whose ten minutes have run out is not one the modal is drawn
/// over, and pressing Allow on it records nobody.
///
/// **Which is how the modal goes by itself.** The page reads this list again at
/// the moment the ten minutes are up — the Nudge the request's own arrival
/// scheduled is what makes it — and the question it was holding open is not in
/// what comes back.
#[tokio::test]
async fn a_question_that_has_run_out_is_not_asked_about_and_cannot_be_allowed() {
    let asked = Verkstead::answering().await;

    hold_join(
        &asked.pool,
        &HeldJoin {
            request: "0011223344556677".to_owned(),
            device: A.to_owned(),
            name: "laptop".to_owned(),
            os: "macOS".to_owned(),
            addresses: vec!["100.64.0.2".to_owned()],
            fingerprint: "AA:BB:CC:DD".to_owned(),
            asked_at: LONG_AGO.to_owned(),
            expires_at: LONG_AGO.to_owned(),
            version: None,
        },
    )
    .await
    .unwrap();

    let over_here = asked.workbench();

    assert!(
        being_asked(&over_here).await.is_empty(),
        "there is nothing left to answer, so there is nothing to draw",
    );

    press(&over_here, "0011223344556677", "allow").await;

    assert!(
        listing(&over_here).await.members.is_empty(),
        "and a press on a modal somebody was still looking at records nobody",
    );
}

/// A join arriving on the peer listener nudges every open workbench of the
/// device it was asked of, which is what raises the modal wherever the human
/// happens to be looking.
///
/// Read off the stream a page really listens on rather than off the channel
/// behind it: what has to hold is that a join landing on *that* listener reaches
/// a page served by *this* one, and the two are one process sharing one handle.
#[tokio::test]
async fn a_join_arriving_nudges_every_open_workbench_of_the_device_asked() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let over_here = asked.workbench();
    let mut page = Listening::open(&over_here).await;

    a_join_asked_of(&asked, &asking).await;

    assert_eq!(page.nudge().await, Nudge::Joins);
}

/// And a press settles it for every workbench: the one that pressed is answered
/// with the list read again, and the one that did not is told the joins moved.
#[tokio::test]
async fn a_press_tells_the_workbench_that_did_not_press() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let request = a_join_asked_of(&asked, &asking).await;

    // The second workbench, listening. Opened after the join so that the Nudge
    // it hears is the press rather than the arrival.
    let over_there = asked.workbench();
    let mut page = Listening::open(&over_there).await;

    press(&asked.workbench_in_a_hurry(), &request, "allow").await;

    // Read past the other kind this one press announces, rather than taking the
    // first thing off the stream: an Allow settles the question here and admits
    // the member, so Joins comes out of the handler and Devices out of the task
    // the press leaves running — see [`crate::device::Devices::allow`], which
    // carries it. Which of the two lands first is a race the dialling in that
    // task only usually loses, and notify-only is a stream of kinds rather than
    // a sequence (ADR-0009), so what this page is owed is that the kind its
    // modal is drawn from arrives at all.
    while page.nudge().await != Nudge::Joins {}

    assert!(
        being_asked(&over_there).await.is_empty(),
        "and what it reads back is a question that is no longer being asked",
    );
}

/// And the presses on the pane itself tell this device's other workbenches, so
/// a pending row appears and goes on a page that pressed nothing.
///
/// **The same arrangement every other way this section moves already makes.** A
/// member naming a newcomer, a member saying a device is out and a press on the
/// modal each say so as they land; Add and Cancel are the same list moving, on
/// the machine the press was made on. Re-reads in the viewer are the Nudge and
/// nothing else — nothing polls — so a second workbench that heard neither
/// would go on drawing the section as it was before the press.
#[tokio::test]
async fn the_presses_on_the_pane_tell_the_workbench_that_did_not_press() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    // The second workbench of the device doing the asking, opened before any
    // press so that what it hears is the press.
    let over_here = asking.workbench();
    let mut page = Listening::open(&over_here).await;

    let (status, said) = add(&asking.workbench(), &asked.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    assert_eq!(page.nudge().await, Nudge::Devices);

    let pending = listing(&over_here).await.pending;
    assert_eq!(
        pending.len(),
        1,
        "and what it reads back is the row the press left behind",
    );

    assert_eq!(
        cancel(&asking.workbench(), &pending[0].request).await,
        StatusCode::OK,
    );

    assert_eq!(page.nudge().await, Nudge::Devices);
    assert!(
        listing(&over_here).await.pending.is_empty(),
        "and the row it was drawing is gone",
    );
}

/// And a cancel from the device that asked settles it the same way, so a modal
/// standing over a question that has been taken back goes too.
#[tokio::test]
async fn a_cancel_from_the_asking_device_tells_the_workbenches_too() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    let request = a_join_asked_of(&asked, &asking).await;

    let over_here = asked.workbench();
    let mut page = Listening::open(&over_here).await;

    assert_eq!(cancel(&asking.workbench(), &request).await, StatusCode::OK);

    assert_eq!(page.nudge().await, Nudge::Joins);
    assert!(being_asked(&over_here).await.is_empty());
}

/// A push that cannot be sent costs the notification and nothing else: the
/// question is written down, the modal is up, and the press works.
///
/// The subscription is a device at an endpoint nothing answers at, which is what
/// a push service being unreachable looks like from here — and the point is that
/// none of it is on the path the join takes.
#[tokio::test]
async fn a_push_that_cannot_be_sent_costs_the_notification_and_not_the_request() {
    let asked = Verkstead::answering().await;
    let asking = Verkstead::asking().await;

    verkstead_store::store_subscription(
        &asked.pool,
        &verkstead_store::PushSubscription {
            endpoint: "http://127.0.0.1:1/nowhere".to_owned(),
            p256dh: "not a key at all".to_owned(),
            auth: "nor is this".to_owned(),
        },
    )
    .await
    .unwrap();

    let request = a_join_asked_of(&asked, &asking).await;

    let over_here = asked.workbench();
    assert_eq!(being_asked(&over_here).await.len(), 1);

    press(&over_here, &request, "allow").await;

    assert_eq!(listing(&over_here).await.members.len(), 1);
}

// The Keeper's Join (ADR-0024): an Annex linked by the one device that can read
// both Data Directories, with nobody asked.

/// Where a Keeper links its Annex — a route with no button, which a Keeper's
/// start calls.
const ANNEXES: &str = "/api/ui/devices/annexes";

/// Link the Annex whose Data Directory is `data_dir` and whose peer listener is
/// at `address`, through `app`, and hand back what the workbench answered.
async fn keep(app: &Router, data_dir: &std::path::Path, address: &str) -> (StatusCode, String) {
    let body = serde_json::to_vec(&serde_json::json!({
        "data_dir": data_dir.to_str().unwrap(),
        "address": address,
    }))
    .unwrap();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(ANNEXES)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// The Keeper's Join settles in one round trip: the Keeper holds the Annex,
/// marked as its own, and the Annex holds the Keeper — with no question held
/// on the Annex, no Nudge of the joins there, and no pending row on the Keeper.
#[tokio::test]
async fn a_keepers_join_settles_in_one_round_trip() {
    let annex = Verkstead::annex().await;
    let keeper = Verkstead::asking().await;

    let mut annex_page = Listening::open(&annex.workbench()).await;

    let (status, said) = keep(&keeper.workbench(), annex.dir.path(), &annex.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ANNEXES}: {said}");

    // The Keeper's side: the Annex, marked as this device's, and nothing
    // pending — the reply was the whole of the link.
    let kept = listing(&keeper.workbench()).await;

    assert_eq!(kept.members.len(), 1);
    assert_eq!(kept.members[0].identity.device, B);
    assert_eq!(
        kept.members[0].identity.kept_by.as_deref(),
        Some(A),
        "the Annex says whose it is, and the Keeper's row for it keeps that",
    );
    assert_eq!(
        kept.members[0].identity.fingerprint,
        annex.device.fingerprint()
    );
    assert!(kept.pending.is_empty(), "no pending row on the Keeper");
    assert!(asked_joins(&keeper.pool).await.unwrap().is_empty());

    // The Annex's side: the Keeper, under the certificate it presented, and no
    // question held about it.
    let keeping = listing(&annex.workbench()).await;

    assert_eq!(keeping.members.len(), 1);
    assert_eq!(keeping.members[0].identity.device, A);
    assert_eq!(
        keeping.members[0].identity.fingerprint,
        keeper.device.fingerprint()
    );
    assert_eq!(
        keeping.this.kept_by.as_deref(),
        Some(A),
        "the Annex answers for itself as its Keeper's",
    );
    assert!(
        held_joins(&annex.pool).await.unwrap().is_empty(),
        "nothing held, so nothing for a modal or a push to be raised about",
    );

    assert_eq!(
        annex_page.nudge().await,
        Nudge::Devices,
        "the Annex's pages hear the Devices list move, and not a question arrive",
    );

    // And the Keeper wrote itself into the Annex's config, current fingerprint
    // and all, before it dialled.
    assert_eq!(
        Settings::in_data_dir(annex.dir.path()).config().kept_by(),
        Some(&KeptBy::of(A, keeper.device.fingerprint())),
    );
}

/// Any join but the Keeper's is held and asked about as before: one from a
/// device the config does not name, and one from the Keeper's id presenting a
/// certificate that is not the Keeper's.
#[tokio::test]
async fn a_join_the_annex_is_not_kept_by_is_held_as_before() {
    let annex = Verkstead::annex().await;
    let keeper = Verkstead::asking().await;

    Settings::in_data_dir(annex.dir.path())
        .keep_by(&KeptBy::of(A, keeper.device.fingerprint()))
        .unwrap();

    // A third device, named nowhere in the config.
    let stranger = Verkstead::called(
        "ffeeddccbbaa99887766554433221100",
        Reading::stated(no_tailscale(), Platform::Linux, None, Vec::new()),
    )
    .await;

    let (status, said) = add(&stranger.workbench(), &annex.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    // And the Keeper's own id under a certificate made afresh, which is the
    // Keeper's id said by a device the config does not name.
    let impostor = Verkstead::called(
        A,
        Reading::stated(no_tailscale(), Platform::Linux, None, Vec::new()),
    )
    .await;

    assert_ne!(impostor.device.fingerprint(), keeper.device.fingerprint());

    let (status, said) = add(&impostor.workbench(), &annex.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ADD}: {said}");

    assert_eq!(
        held_joins(&annex.pool).await.unwrap().len(),
        2,
        "both are questions for the Annex's human",
    );
    assert!(
        listing(&annex.workbench()).await.members.is_empty(),
        "and neither is a member until somebody answers",
    );
    assert_eq!(listing(&stranger.workbench()).await.pending.len(), 1);
    assert_eq!(listing(&impostor.workbench()).await.pending.len(), 1);
}

/// A Data Directory whose `device.pem` is not the certificate the address
/// answers with is refused at the handshake, and nothing is recorded on either
/// side.
#[tokio::test]
async fn a_link_whose_device_pem_is_not_the_annexs_is_refused() {
    let annex = Verkstead::annex().await;
    let keeper = Verkstead::asking().await;

    // Some other device's directory, with a certificate of its own in it.
    let elsewhere = tempfile::tempdir().unwrap();
    Device::stated(elsewhere.path(), "ffeeddccbbaa99887766554433221100").unwrap();

    let (status, said) = keep(&keeper.workbench(), elsewhere.path(), &annex.at()).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY, "{said}");
    assert!(
        said.contains(annex.device.fingerprint()),
        "the refusal names the certificate that answered: {said}",
    );

    assert!(listing(&keeper.workbench()).await.members.is_empty());
    assert!(asked_joins(&keeper.pool).await.unwrap().is_empty());
    assert!(listing(&annex.workbench()).await.members.is_empty());
    assert!(held_joins(&annex.pool).await.unwrap().is_empty());
}

/// An Annex that does not take the join as its Keeper's — here one whose config
/// it never reads — holds it as a question, and the Keeper takes the question
/// straight back and refuses the link rather than leaving a pending row.
#[tokio::test]
async fn a_keepers_join_held_as_a_question_is_taken_back() {
    let unkept = Verkstead::answering().await;
    let keeper = Verkstead::asking().await;

    let (status, said) = keep(&keeper.workbench(), unkept.dir.path(), &unkept.at()).await;

    assert_eq!(status, StatusCode::BAD_GATEWAY, "{said}");
    assert!(said.contains("Keeper"), "{said}");

    assert!(listing(&keeper.workbench()).await.members.is_empty());
    assert!(asked_joins(&keeper.pool).await.unwrap().is_empty());
    assert!(
        held_joins(&unkept.pool).await.unwrap().is_empty(),
        "the question was taken back",
    );
}

/// Linking is idempotent — a Keeper runs it at every start — and follows the
/// Keeper's certificate: run again after it changes, `kept_by` is rewritten
/// and the join is still taken.
#[tokio::test]
async fn linking_again_leaves_one_row_each_and_follows_a_new_certificate() {
    let annex = Verkstead::annex().await;
    let keeper = Verkstead::asking().await;
    let config = Settings::in_data_dir(annex.dir.path());

    for _ in 0..2 {
        let (status, said) = keep(&keeper.workbench(), annex.dir.path(), &annex.at()).await;
        assert_eq!(status, StatusCode::OK, "POST {ANNEXES}: {said}");
    }

    assert_eq!(listing(&keeper.workbench()).await.members.len(), 1);
    assert_eq!(listing(&annex.workbench()).await.members.len(), 1);
    assert_eq!(
        config.config().kept_by(),
        Some(&KeptBy::of(A, keeper.device.fingerprint())),
    );

    // The same Keeper with its certificate made again, over the same store.
    let renewed_dir = tempfile::tempdir().unwrap();
    let renewed = Verkstead {
        device: Device::stated(renewed_dir.path(), A).unwrap(),
        ..keeper
    };

    assert_ne!(
        Some(renewed.device.fingerprint()),
        config.config().kept_by().map(KeptBy::fingerprint),
    );

    let (status, said) = keep(&renewed.workbench(), annex.dir.path(), &annex.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ANNEXES}: {said}");

    assert_eq!(
        config.config().kept_by(),
        Some(&KeptBy::of(A, renewed.device.fingerprint())),
        "the pin follows the Keeper's certificate",
    );

    let keeping = listing(&annex.workbench()).await.members;

    assert_eq!(keeping.len(), 1);
    assert_eq!(
        keeping[0].identity.fingerprint,
        renewed.device.fingerprint()
    );
    assert_eq!(listing(&renewed.workbench()).await.members.len(), 1);
}

/// An identity dial that refreshes the Annex's row on the Keeper leaves the mark
/// in place: the refresh is rebuilt from what the Annex says, and it says whose
/// it is.
#[tokio::test]
async fn an_identity_dial_leaves_the_mark_in_place() {
    let annex = Verkstead::annex().await;
    let keeper = Verkstead::asking().await;

    let (status, said) = keep(&keeper.workbench(), annex.dir.path(), &annex.at()).await;
    assert_eq!(status, StatusCode::OK, "POST {ANNEXES}: {said}");

    let row = verkstead_store::members(&keeper.pool)
        .await
        .unwrap()
        .pop()
        .unwrap();

    // Dialled where it is listening: the Annex here is stated with no addresses
    // of its own, and what is being asked is what the answer does to the row.
    let dialled = verkstead_store::Member {
        addresses: vec![annex.at()],
        ..row.clone()
    };

    keeper.peers().identity(&dialled).await.unwrap();

    let refreshed = verkstead_store::members(&keeper.pool)
        .await
        .unwrap()
        .pop()
        .unwrap();

    assert_ne!(refreshed.last_seen, row.last_seen, "the row was refreshed");
    assert_eq!(refreshed.kept_by.as_deref(), Some(A));
}

// The Keeper's start (ADR-0024, *Boot with the Keeper, terminate with it*): the
// box booted, the two addresses read off it, and the Keeper's Join run with
// them — over a box that is the Annex's own Data Directory, read and written
// the way the real one is from inside, and a peer listener on this loopback.

/// A box standing in for the distro: what its probe says, where it says the
/// pair dial each other, what its service says of itself, how many times it
/// was booted and terminated, what is in its `/etc/nixos`, and what was run in
/// it.
#[derive(Debug)]
struct Boxed {
    probed: annex::Probed,
    data_dir: std::path::PathBuf,
    annex_at: SocketAddr,
    keeper_at: SocketAddr,
    service: &'static str,
    booted: AtomicUsize,
    terminated: AtomicUsize,

    /// `/etc/nixos`, by path.
    nixos: std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>,

    /// Every command run in the box, and every read of where the pair dial
    /// each other as `addresses`, in order — which is what says the rebuild
    /// came before the link.
    ran: std::sync::Mutex<Vec<String>>,

    /// What the rebuild prints, and whether it succeeds.
    rebuild: (&'static str, bool),

    /// The Annex this box is under, whose Components row is read while it is
    /// rebuilt, and what it read.
    under: std::sync::OnceLock<std::sync::Weak<Annexed>>,
    read_while_rebuilt: std::sync::Mutex<Vec<verkstead_render::AnnexState>>,
}

impl Boxed {
    /// The same box, running — what Update finds once the Keeper's start has
    /// booted it, and asks about what runs in it.
    fn running(annex: &Verkstead, keeper_at: &str) -> Boxed {
        Boxed {
            probed: annex::Probed::Present { running: true },
            ..Boxed::of(annex, keeper_at)
        }
    }

    /// A box made to the end, whose Annex is `annex` and whose Keeper is
    /// reached at `keeper_at`, pinned to this Keeper's own release.
    fn of(annex: &Verkstead, keeper_at: &str) -> Boxed {
        let pinned = annex::flake::system("winvm", &annex::flake::Binary::Released).flake;

        Boxed {
            probed: annex::Probed::Present { running: false },
            data_dir: annex.dir.path().to_owned(),
            annex_at: annex.at().parse().unwrap(),
            keeper_at: keeper_at.parse().unwrap(),
            service: "active",
            booted: AtomicUsize::new(0),
            terminated: AtomicUsize::new(0),
            nixos: std::sync::Mutex::new(
                [
                    (annex::flake::IN_THE_BOX.to_owned(), pinned.into_bytes()),
                    (
                        annex::flake::LOCK_IN_THE_BOX.to_owned(),
                        LOCK.as_bytes().to_vec(),
                    ),
                ]
                .into(),
            ),
            ran: std::sync::Mutex::new(Vec::new()),
            rebuild: ("activating the configuration...\n", true),
            under: std::sync::OnceLock::new(),
            read_while_rebuilt: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// The same, pinned to a release that is not this build's — what a Keeper
    /// updated since finds.
    fn pinned_before(annex: &Verkstead, keeper_at: &str) -> Boxed {
        let boxed = Boxed::of(annex, keeper_at);
        boxed.put(annex::flake::IN_THE_BOX, OLD_FLAKE);
        boxed
    }

    /// The file at `path` inside, which is the Data Directory's own.
    fn inside(&self, path: &str) -> std::path::PathBuf {
        let name = path
            .strip_prefix(annex::DATA_DIR)
            .expect("only the Data Directory and /etc/nixos are read or written");

        self.data_dir.join(name.trim_start_matches('/'))
    }

    fn put(&self, path: &str, text: &str) {
        self.nixos
            .lock()
            .unwrap()
            .insert(path.to_owned(), text.as_bytes().to_vec());
    }

    /// The file at `path` in `/etc/nixos`, as text.
    fn nixos(&self, path: &str) -> Option<String> {
        self.nixos
            .lock()
            .unwrap()
            .get(path)
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }

    /// What was run in the box, but the `chown` the link hands its settings
    /// files over with.
    fn ran(&self) -> Vec<String> {
        self.ran
            .lock()
            .unwrap()
            .iter()
            .filter(|ran| !ran.starts_with("chown "))
            .cloned()
            .collect()
    }
}

/// What a box pinned to another release has for its flake: the `verkstead`
/// input as the Keeper writes it, at a release that is not this build's.
const OLD_FLAKE: &str = "{
  inputs.verkstead = {
    url = \"github:tobico/verkstead/v0.9.1\";
  };
}
";

/// And the lock beside it, every input the flake declares at a revision of its
/// own: a re-pin moves the Verkstead two, and an Update every one but
/// `nixos-wsl`.
const LOCK: &str = r#"{
  "nodes": {
    "nixos-wsl": { "locked": { "rev": "5e1c2a90" } },
    "nixpkgs": { "locked": { "rev": "0b4defa2" } },
    "nixpkgs-unstable": { "locked": { "rev": "9d7e31c4" } },
    "verkstead": { "locked": { "rev": "a1b2c3d4" } },
    "verkstead-binary": { "locked": { "rev": "e5f6a7b8" } }
  }
}
"#;

/// The revision `lock` holds for `input`.
fn rev(lock: &str, input: &str) -> String {
    let lock: serde_json::Value = serde_json::from_str(lock).unwrap();

    lock["nodes"][input]["locked"]["rev"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The revision of `input` in [`LOCK`] once `nix flake update` has moved it,
/// as the box's `nix` moves it.
fn moved(input: &str) -> String {
    format!("{}-moved", rev(LOCK, input))
}

/// A program that ran to its end, having said `out`.
fn ran(out: &str) -> std::process::Output {
    #[cfg(unix)]
    let status = std::os::unix::process::ExitStatusExt::from_raw(0);
    #[cfg(windows)]
    let status = std::os::windows::process::ExitStatusExt::from_raw(0);

    std::process::Output {
        status,
        stdout: out.as_bytes().to_vec(),
        stderr: Vec::new(),
    }
}

impl annex::Backend for Boxed {
    fn probe(&self) -> annex::Probed {
        self.probed
    }

    fn turning_on(&self) -> &'static [annex::Step] {
        &[]
    }

    fn image(&self) -> annex::Image {
        unreachable!("a booted box is not made")
    }

    fn disk(&self) -> &std::path::Path {
        &self.data_dir
    }

    fn taken(&self) -> Option<u64> {
        None
    }

    fn make(&self, _: &std::path::Path) -> anyhow::Result<()> {
        unreachable!("a booted box is not made")
    }

    fn made(&self) -> anyhow::Result<()> {
        unreachable!("a booted box is not made")
    }

    fn opening(&self, _: u16) -> Option<String> {
        None
    }

    fn boot(&self) -> anyhow::Result<()> {
        self.booted.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn terminate(&self) -> anyhow::Result<()> {
        self.terminated.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn networking(&self) -> annex::Networking {
        annex::Networking::Nat
    }

    fn run(&self, _: annex::Inside, argv: &[&str]) -> anyhow::Result<std::process::Output> {
        self.ran.lock().unwrap().push(argv.join(" "));

        // `nix flake update --flake /etc/nixos <input>…` moves each input it
        // names in the lock, and nothing else.
        if let Some(at) = argv.windows(2).position(|pair| pair == ["flake", "update"]) {
            let mut nixos = self.nixos.lock().unwrap();
            let lock = &nixos[annex::flake::LOCK_IN_THE_BOX];
            let mut lock: serde_json::Value = serde_json::from_slice(lock).unwrap();

            for input in &argv[at + 4..] {
                let rev = &mut lock["nodes"][*input]["locked"]["rev"];
                *rev = format!("{}-moved", rev.as_str().unwrap()).into();
            }

            nixos.insert(
                annex::flake::LOCK_IN_THE_BOX.to_owned(),
                serde_json::to_vec_pretty(&lock).unwrap(),
            );

            return Ok(ran(""));
        }

        Ok(match argv[0] {
            "systemctl" => ran(self.service),
            "journalctl" => ran("verkstead: the peer listener could not be bound\n"),
            _ => ran(""),
        })
    }

    fn follow(
        &self,
        _: annex::Inside,
        argv: &[&str],
        line: &mut dyn FnMut(&str),
    ) -> anyhow::Result<std::process::ExitStatus> {
        self.ran.lock().unwrap().push(argv.join(" "));

        if let Some(annexed) = self.under.get().and_then(std::sync::Weak::upgrade) {
            self.read_while_rebuilt
                .lock()
                .unwrap()
                .push(annexed.reading(None).state);
        }

        let (said, succeeds) = self.rebuild;
        said.lines().for_each(&mut *line);

        let code = if succeeds { 0 } else { 1 };
        #[cfg(unix)]
        let status = std::os::unix::process::ExitStatusExt::from_raw(code << 8);
        #[cfg(windows)]
        let status = std::os::windows::process::ExitStatusExt::from_raw(code as u32);

        Ok(status)
    }

    fn write(&self, path: &str, bytes: &[u8], _: u32) -> anyhow::Result<()> {
        if path.starts_with(annex::flake::NIXOS) {
            self.nixos
                .lock()
                .unwrap()
                .insert(path.to_owned(), bytes.to_vec());
            return Ok(());
        }

        Ok(std::fs::write(self.inside(path), bytes)?)
    }

    fn read(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        if path.starts_with(annex::flake::NIXOS) {
            return self
                .nixos
                .lock()
                .unwrap()
                .get(path)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("cat: {path}: No such file or directory"));
        }

        Ok(std::fs::read(self.inside(path))?)
    }

    fn addresses(&self, _: annex::Networking, _: u16) -> anyhow::Result<annex::Addresses> {
        self.ran.lock().unwrap().push("addresses".to_owned());

        Ok(annex::Addresses {
            annex: self.annex_at,
            keeper_at: self.keeper_at,
        })
    }
}

/// An Annex as the install run leaves one: a `config.yaml` and a
/// `secrets.yaml` written in, which are what the link rewrites.
///
/// **And answering the Keeper's background reads of it with nothing**, the way
/// a fresh Annex does: its Conversations, whether any are archived and its
/// records, each read once as the Keeper's workbench starts. Left unserved they
/// would be refusals, which the Keeper draws on the Annex's row — and whether
/// one had landed by the time a test reads that row would be a race.
async fn made_annex() -> Verkstead {
    let nothing_archived = verkstead_render::ShowingArchived {
        showing: false,
        any: false,
    };

    made_annex_serving(
        its_conversations(&[])
            .route(
                "/api/ui/conversations/archived",
                axum::routing::get(move || async move { axum::Json(nothing_archived) }),
            )
            .route(
                verkstead_server::replicating::RECORDS,
                axum::routing::get(|| async { axum::Json(Vec::<serde_json::Value>::new()) }),
            ),
    )
    .await
}

/// The same, serving `workbench` to its Keeper over the link.
async fn made_annex_serving(workbench: Router) -> Verkstead {
    let annex = Verkstead::annex_serving(workbench).await;

    let settings = Settings::in_data_dir(annex.dir.path());
    settings.save_config(&Config::default()).unwrap();
    settings.save_secrets(&Secrets::default()).unwrap();

    annex
}

/// Where the Annex reaches the Keeper in these tests: the Windows side of a
/// WSL NAT, as a probe reads it.
const KEEPER_AT: &str = "172.24.16.1:8423";

/// At a Keeper's start, a box made to the end is booted and linked with the
/// two addresses read off it: the Keeper holds the Annex at the one, and the
/// Annex is told the other as its `kept_by`'s `at` — and nothing is pressed.
#[tokio::test]
async fn a_keepers_start_boots_its_annex_and_links_it() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::of(&annex, KEEPER_AT));

    Annexed::of(boxed.clone(), keeper.settings())
        .started(&keeper.devices())
        .await;

    assert_eq!(boxed.booted.load(Ordering::SeqCst), 1);

    let kept = listing(&keeper.workbench()).await;

    assert_eq!(kept.members.len(), 1, "the Annex, linked");
    assert_eq!(kept.members[0].identity.device, B);
    assert_eq!(kept.members[0].identity.kept_by.as_deref(), Some(A));
    assert!(kept.members[0].reachable);
    assert_eq!(kept.members[0].trouble, None);

    assert_eq!(
        verkstead_store::members(&keeper.pool).await.unwrap()[0]
            .direct
            .as_deref(),
        Some(annex.at().as_str()),
        "the Keeper holds the Annex at the address the probe read",
    );

    assert_eq!(
        Settings::in_data_dir(annex.dir.path())
            .config()
            .kept_by()
            .and_then(KeptBy::at),
        Some(KEEPER_AT),
        "the Annex reaches its Keeper at the address the probe read",
    );
}

/// The release the box's flake pins is read at the start that boots it and
/// held: the Components row draws it of a box that has stopped since, and
/// reading the row boots nothing.
#[tokio::test]
async fn a_keepers_start_holds_the_release_its_annex_is_pinned_to() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::of(&annex, KEEPER_AT));

    let annexed = Annexed::of(boxed.clone(), keeper.settings());
    assert_eq!(annexed.reading(None).version, None, "nothing read yet");

    annexed.started(&keeper.devices()).await;

    let reading = annexed.reading(None);
    assert_eq!(reading.version.as_deref(), Some(annex::flake::VERSION));
    assert_eq!(
        reading.state,
        verkstead_render::AnnexState::Stopped,
        "the box probes stopped, and is drawn so"
    );
    assert_eq!(
        boxed.booted.load(Ordering::SeqCst),
        1,
        "booted by the start alone"
    );
}

/// An Annex pinned to the Keeper's own release is booted and linked with
/// nothing written into `/etc/nixos` and nothing rebuilt.
#[tokio::test]
async fn a_keeper_of_the_same_release_boots_its_annex_without_rebuilding() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::of(&annex, KEEPER_AT));
    let pinned = boxed.nixos(annex::flake::IN_THE_BOX);

    Annexed::of(boxed.clone(), keeper.settings())
        .started(&keeper.devices())
        .await;

    assert_eq!(boxed.ran(), ["addresses"], "nothing run but the link");
    assert_eq!(boxed.nixos(annex::flake::IN_THE_BOX), pinned);
    assert_eq!(listing(&keeper.workbench()).await.members.len(), 1);
}

/// A Keeper one release ahead of its Annex pins it to its own before the
/// link: the flake and configuration written again, the Verkstead inputs alone
/// relocked, and the box rebuilt with the Components row reading *updating* —
/// and then linked, reporting the Keeper's own release.
#[tokio::test]
async fn a_keeper_one_release_ahead_repins_its_annex_before_linking_it() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::pinned_before(&annex, KEEPER_AT));

    let annexed = Arc::new(Annexed::of(boxed.clone(), keeper.settings()));
    boxed.under.set(Arc::downgrade(&annexed)).unwrap();

    annexed.started(&keeper.devices()).await;

    let flakes = "NIX_CONFIG=experimental-features = nix-command flakes";
    assert_eq!(
        boxed.ran(),
        [
            format!("{flakes} nix flake update --flake /etc/nixos verkstead verkstead-binary"),
            "pwd -P".to_owned(),
            format!(
                "{flakes} sh -c {} nixos-rebuild switch --flake /etc/nixos#verkstead",
                annex::pinning::COREUTILS_FIRST
            ),
            "addresses".to_owned(),
        ],
        "relocked, asked where it stands, rebuilt, and then linked"
    );

    let system = annex::flake::system(&platform::hostname(), &annex::flake::Binary::Released);
    assert_eq!(
        boxed.nixos(annex::flake::IN_THE_BOX).as_deref(),
        Some(system.flake.as_str())
    );
    assert_eq!(
        boxed
            .nixos(annex::flake::CONFIGURATION_IN_THE_BOX)
            .as_deref(),
        Some(system.configuration.as_str())
    );
    let lock = boxed.nixos(annex::flake::LOCK_IN_THE_BOX).unwrap();
    for input in ["verkstead", "verkstead-binary"] {
        assert_eq!(rev(&lock, input), moved(input), "{input} moved");
    }
    for input in ["nixpkgs", "nixpkgs-unstable", "nixos-wsl"] {
        assert_eq!(rev(&lock, input), rev(LOCK, input), "{input} where it was");
    }

    assert_eq!(
        *boxed.read_while_rebuilt.lock().unwrap(),
        [verkstead_render::AnnexState::Updating]
    );

    let reading = annexed.reading(None);
    assert_eq!(reading.version.as_deref(), Some(annex::flake::VERSION));
    assert_eq!(reading.state, verkstead_render::AnnexState::Stopped);

    let kept = listing(&keeper.workbench()).await;
    assert_eq!(kept.members.len(), 1, "linked once it was rebuilt");
    assert_eq!(kept.members[0].trouble, None);
}

/// A re-pin whose rebuild fails leaves the box on its old release, its files
/// as they were, and the rebuild's last line on the Annex's row — and the
/// Annex is linked on what it ran, for the next start to try again.
#[tokio::test]
async fn a_failed_repin_leaves_its_line_on_the_row_and_the_old_release() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed {
        rebuild: (
            "building the system configuration...\n\
             error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1\n",
            false,
        ),
        ..Boxed::pinned_before(&annex, KEEPER_AT)
    });

    // At a running server's deadlines, as the start that boots and links has
    // them: the link this test asserts is a dial of a live Annex, and nothing
    // here dials nobody.
    let devices = keeper.devices();
    let annexed = Annexed::of(boxed.clone(), keeper.settings());
    annexed.started(&devices).await;

    assert_eq!(
        boxed.nixos(annex::flake::IN_THE_BOX).as_deref(),
        Some(OLD_FLAKE)
    );
    assert_eq!(
        boxed.nixos(annex::flake::LOCK_IN_THE_BOX).as_deref(),
        Some(LOCK)
    );

    // `nix`'s own `error:` comes off on the way to the row, screen copy
    // carrying no such prefix — see `annex::pinning::reason`.
    let line = "The annex couldn't be updated: builder for \
                '/nix/store/abc-verkstead.drv' failed with exit code 1.";

    let reading = annexed.reading(devices.annex_trouble());
    assert_eq!(reading.version.as_deref(), Some("0.9.1"));
    assert_eq!(reading.trouble.as_deref(), Some(line));

    let app = router_answering_devices_telling(keeper.pool.clone(), devices, keeper.nudges.clone());
    let kept = listing(&app).await;
    assert_eq!(kept.members.len(), 1, "linked on the release it ran");
    assert_eq!(kept.members[0].trouble.as_deref(), Some(line));
}

// Update on the Components row (ADR-0024): every input but `nixos-wsl` moved
// and the box rebuilt and linked again, refused while a session runs there.

/// Where the Components pane presses Update.
const UPDATE: &str = "/api/ui/components/update";

/// How a row of [`its_conversations`] came by its branch: typed by the human,
/// named by its first session, or still being named — which last the sidebar
/// calls a draft.
enum Named {
    Typed,
    Session,
    Naming,
}

/// An Annex's workbench as its Keeper reads it over the link: its sidebar
/// list, one row per `(branch, named, working)`, and nothing else.
fn its_conversations(rows: &[(&str, Named, bool)]) -> Router {
    let rows: Vec<serde_json::Value> = rows
        .iter()
        .map(|(branch, named, working)| {
            serde_json::json!({
                "branch": branch,
                "branch_named": matches!(named, Named::Typed),
                "state": "Implementing",
                "naming": matches!(named, Named::Naming),
                "working": working,
            })
        })
        .collect();

    Router::new().route(
        "/api/ui/conversations",
        axum::routing::get(move || {
            let rows = rows.clone();
            async move { axum::Json(rows) }
        }),
    )
}

/// A Keeper whose Annex is over `boxed`, started — booted, pinned and linked
/// — with the handle its workbench presses Update through.
async fn kept_and_started(keeper: &Verkstead, boxed: &Arc<Boxed>) -> (Arc<Annexed>, Devices) {
    let annexed = Arc::new(Annexed::of(boxed.clone(), keeper.settings()));
    boxed.under.set(Arc::downgrade(&annexed)).unwrap();

    let devices = keeper.devices().keeping_an_annex(annexed.clone());
    annexed.started(&devices).await;

    (annexed, devices)
}

/// Press Update through `devices`' workbench, and hand back what it answered.
async fn press_update(keeper: &Verkstead, devices: &Devices) -> (StatusCode, String) {
    let app = router_answering_devices_telling(
        keeper.pool.clone(),
        devices.clone(),
        keeper.nudges.clone(),
    );

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(UPDATE)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// Wait out the Update going in the background, which is over once the row
/// no longer reads *updating*.
async fn update_over(annexed: &Annexed) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);

    while annexed.reading(None).state == verkstead_render::AnnexState::Updating {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the Update never ended"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Update with a session running in the Annex is refused with a line naming
/// its Conversation, and nothing is written, relocked or rebuilt.
#[tokio::test]
async fn update_with_a_session_running_in_the_annex_is_refused_naming_it() {
    let annex = made_annex_serving(its_conversations(&[
        ("old-work", Named::Typed, false),
        ("solid-viewer", Named::Session, true),
    ]))
    .await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::running(&annex, KEEPER_AT));

    let (annexed, devices) = kept_and_started(&keeper, &boxed).await;
    let before = boxed.ran();

    let (status, said) = press_update(&keeper, &devices).await;

    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(
        said.contains(
            "The annex can't be updated while a session runs on solid-viewer. Stop it first."
        ),
        "{said}"
    );
    assert_eq!(boxed.ran(), before, "nothing run in the box");
    assert_eq!(
        boxed.nixos(annex::flake::LOCK_IN_THE_BOX).as_deref(),
        Some(LOCK)
    );
    assert_ne!(
        annexed.reading(None).state,
        verkstead_render::AnnexState::Updating
    );
}

/// And with several, the first is named and the rest counted.
#[tokio::test]
async fn update_with_sessions_running_names_the_first_and_counts_the_rest() {
    let annex = made_annex_serving(its_conversations(&[
        ("solid-viewer", Named::Session, true),
        ("draft", Named::Naming, true),
        ("pwa-and-push", Named::Typed, true),
    ]))
    .await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::running(&annex, KEEPER_AT));

    let (_annexed, devices) = kept_and_started(&keeper, &boxed).await;
    let (status, said) = press_update(&keeper, &devices).await;

    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(
        said.contains(
            "The annex can't be updated while sessions run on solid-viewer and 2 more \
             conversations. Stop them first."
        ),
        "{said}"
    );
}

/// And one whose first session is still naming its branch is called a draft,
/// as the sidebar calls it, rather than by a name nobody chose.
#[tokio::test]
async fn update_with_a_session_still_naming_its_branch_calls_it_a_draft() {
    let annex =
        made_annex_serving(its_conversations(&[("grand-otter", Named::Naming, true)])).await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::running(&annex, KEEPER_AT));

    let (_annexed, devices) = kept_and_started(&keeper, &boxed).await;
    let (status, said) = press_update(&keeper, &devices).await;

    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(
        said.contains("The annex can't be updated while a session runs on a draft. Stop it first."),
        "{said}"
    );
}

/// A stopped box runs no session, so Update on one is taken without asking
/// it anything: booted, relocked, rebuilt and linked.
#[tokio::test]
async fn update_on_a_stopped_box_boots_and_updates_it_without_asking() {
    let annex =
        made_annex_serving(its_conversations(&[("solid-viewer", Named::Typed, true)])).await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::of(&annex, KEEPER_AT));

    let annexed = Arc::new(Annexed::of(boxed.clone(), keeper.settings()));
    let devices = keeper.devices().keeping_an_annex(annexed.clone());

    let (status, said) = press_update(&keeper, &devices).await;
    assert_eq!(status, StatusCode::OK, "{said}");

    update_over(&annexed).await;

    let flakes = "NIX_CONFIG=experimental-features = nix-command flakes";
    assert_eq!(boxed.booted.load(Ordering::SeqCst), 1, "booted first");
    assert_eq!(
        boxed.ran()[..3],
        [
            format!(
                "{flakes} nix flake update --flake /etc/nixos \
                 nixpkgs nixpkgs-unstable verkstead verkstead-binary"
            ),
            "pwd -P".to_owned(),
            format!(
                "{flakes} sh -c {} nixos-rebuild switch --flake /etc/nixos#verkstead",
                annex::pinning::COREUTILS_FIRST
            ),
        ],
    );
    assert!(boxed.ran().contains(&"addresses".to_owned()), "and linked");
}

/// An Annex that cannot be asked what it is running — never linked here — is
/// refused rather than guessed about.
#[tokio::test]
async fn update_on_an_annex_that_cannot_be_asked_is_refused() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::running(&annex, KEEPER_AT));

    let annexed = Arc::new(Annexed::of(boxed.clone(), keeper.settings()));
    let devices = keeper.devices().keeping_an_annex(annexed);

    let (status, said) = press_update(&keeper, &devices).await;

    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(
        said.contains("The annex couldn't be asked what it's running, so it wasn't updated."),
        "{said}"
    );
    assert!(boxed.ran().is_empty(), "nothing run in the box");
}

/// Update on an idle Annex moves both nixpkgs with the Verkstead inputs and
/// leaves `nixos-wsl` where it was, rebuilds with the row reading *updating*,
/// and links the Annex again once it is back — the rebuild having restarted
/// its server.
#[tokio::test]
async fn update_on_an_idle_annex_moves_every_input_but_nixos_wsl_and_links_it_again() {
    let annex = made_annex_serving(its_conversations(&[("old-work", Named::Typed, false)])).await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::running(&annex, KEEPER_AT));

    let (annexed, devices) = kept_and_started(&keeper, &boxed).await;
    assert_eq!(
        boxed.ran(),
        ["addresses"],
        "pinned already, so linked alone"
    );

    let (status, said) = press_update(&keeper, &devices).await;

    assert_eq!(status, StatusCode::OK, "{said}");
    let reading: verkstead_render::ComponentsView = serde_json::from_str(&said).unwrap();
    assert_eq!(
        reading.annex.unwrap().state,
        verkstead_render::AnnexState::Updating,
        "the press is answered with the row reading updating"
    );

    update_over(&annexed).await;

    let flakes = "NIX_CONFIG=experimental-features = nix-command flakes";
    assert_eq!(
        boxed.ran(),
        [
            "addresses".to_owned(),
            format!(
                "{flakes} nix flake update --flake /etc/nixos \
                 nixpkgs nixpkgs-unstable verkstead verkstead-binary"
            ),
            "pwd -P".to_owned(),
            format!(
                "{flakes} sh -c {} nixos-rebuild switch --flake /etc/nixos#verkstead",
                annex::pinning::COREUTILS_FIRST
            ),
            "addresses".to_owned(),
        ],
        "relocked, asked where it stands, rebuilt, and linked again"
    );

    let lock = boxed.nixos(annex::flake::LOCK_IN_THE_BOX).unwrap();
    for input in [
        "nixpkgs",
        "nixpkgs-unstable",
        "verkstead",
        "verkstead-binary",
    ] {
        assert_eq!(rev(&lock, input), moved(input), "{input} moved");
    }
    assert_eq!(
        rev(&lock, "nixos-wsl"),
        rev(LOCK, "nixos-wsl"),
        "nixos-wsl where it was"
    );

    assert_eq!(
        *boxed.read_while_rebuilt.lock().unwrap(),
        [verkstead_render::AnnexState::Updating]
    );

    let reading = annexed.reading(devices.annex_trouble());
    assert_eq!(reading.state, verkstead_render::AnnexState::Running);
    assert_eq!(reading.version.as_deref(), Some(annex::flake::VERSION));
    assert_eq!(reading.trouble, None);

    let kept = listing(&keeper.workbench()).await;
    assert_eq!(kept.members.len(), 1, "one row, linked again");
    assert!(kept.members[0].reachable);
}

/// An Update whose rebuild fails leaves its line on the row and the box on
/// what it ran before, its files put back — and the Annex linked again on it.
#[tokio::test]
async fn a_failed_update_leaves_its_line_on_the_row_and_the_annex_answering() {
    let annex = made_annex_serving(its_conversations(&[])).await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed {
        rebuild: (
            "building the system configuration...\n\
             error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1\n",
            false,
        ),
        ..Boxed::running(&annex, KEEPER_AT)
    });
    let pinned = boxed.nixos(annex::flake::IN_THE_BOX);

    let (annexed, devices) = kept_and_started(&keeper, &boxed).await;

    let (status, said) = press_update(&keeper, &devices).await;
    assert_eq!(status, StatusCode::OK, "{said}");

    update_over(&annexed).await;

    assert_eq!(boxed.nixos(annex::flake::IN_THE_BOX), pinned);
    assert_eq!(
        boxed.nixos(annex::flake::LOCK_IN_THE_BOX).as_deref(),
        Some(LOCK),
        "the lock it had, put back"
    );
    assert_eq!(
        boxed.ran().last().map(String::as_str),
        Some("addresses"),
        "linked again after the rebuild that failed"
    );

    // As above: the prefix comes off on the way to the row.
    let line = "The annex couldn't be updated: builder for \
                '/nix/store/abc-verkstead.drv' failed with exit code 1.";

    let reading = annexed.reading(devices.annex_trouble());
    assert_eq!(reading.trouble.as_deref(), Some(line));
    assert_eq!(reading.version.as_deref(), Some(annex::flake::VERSION));

    let app = router_answering_devices_telling(keeper.pool.clone(), devices, keeper.nudges.clone());
    let kept = listing(&app).await;
    assert_eq!(kept.members.len(), 1);

    // First on the row: the box here is a stand-in that answers none of the
    // background reads a Keeper makes of its Annex, which the row says after it.
    let trouble = kept.members[0].trouble.as_deref().unwrap_or_default();
    assert!(trouble.starts_with(line), "the row read {trouble:?}");
}

/// What a Keeper says in its `config.yaml`: the at-once numbers it hands its
/// Annex, and beside them every key about the work it does not — each of
/// those a **Replicated record** since ADR-0033, written in by hand here so
/// the test can say the copy-in leaves the Annex's own standing. The
/// Instructions and the second MCP server are as given.
fn keepers_config(instructions: &str, second: &str) -> String {
    format!(
        "authors:\n  - id: work\n    name: Ada Lovelace\n    email: ada@example.com\n\
         instructions: {instructions}\n\
         mcp_servers:\n\
         - name: docs\n  url: https://docs.example.com/mcp\n  headers: [Authorization]\n\
         {second}\
         at_once:\n  conversations: 2\n  stages_side_by_side: true\n\
         cleanup:\n  delete:\n    enabled: true\n    days: 9\n\
         ignored_comments:\n- author: coderabbitai\n\
         conflict_resolution: rebase\n\
         share_on_done: true\n\
         sandbox_binds:\n- /keepers/own\n"
    )
}

/// What a Keeper hands its Annex at every start is the **at-once numbers**,
/// which say how much of a machine Verkstead helps itself to — and the machine
/// an Annex runs on is its Keeper's. Nothing else: not its Authors or their
/// tokens, nor the Instructions or the MCP servers and their header values,
/// which reach the Annex as records pulled and copies fetched like any
/// member's (ADR-0028) — and, since ADR-0033, nothing about the *work*
/// either. The Cleanup, the comments a review ignores, how a conflict is
/// resolved, whether the record is shared on Done and whether a roadmap's
/// stages run side by side are Replicated records as well, so the Annex pulls
/// them as a member of the cluster rather than being handed them at a boot;
/// that half is
/// `replicating::an_annex_obeys_a_work_setting_saved_on_its_keeper_and_on_any_other_device`.
///
/// So the Keeper writes in no `instructions:` or `mcp_servers:` key, none of
/// the five, and nothing into the Annex's `secrets.yaml`, and the Annex's own
/// old copy of any of them is left for its start to drop. A number changed on
/// the Keeper reaches the Annex the next time the two start together, and the
/// Annex's own keys stand.
#[tokio::test]
async fn a_keepers_start_hands_its_annex_the_at_once_numbers_and_nothing_else() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::of(&annex, KEEPER_AT));

    let kept = Settings::in_data_dir(annex.dir.path());
    std::fs::write(
        kept.config_path(),
        "sandbox_binds:\n- /annexes/own\ninstructions: The annex's own words.\n",
    )
    .unwrap();

    std::fs::write(
        keeper.settings().config_path(),
        keepers_config(
            "Say it plainly.",
            "- name: tracker\n  url: https://tracker.example.com/mcp\n  headers: [X-Api-Key]\n",
        ),
    )
    .unwrap();
    std::fs::write(
        keeper.settings().secrets_path(),
        "author_tokens:\n  work: ghp_first\n\
         mcp_headers:\n  docs:\n    Authorization: Bearer abc\n  tracker:\n    X-Api-Key: k1\n",
    )
    .unwrap();

    Annexed::of(boxed.clone(), keeper.settings())
        .started(&keeper.devices())
        .await;

    let config = kept.config();
    assert!(
        config.authors().is_empty(),
        "the Keeper's Authors arrive as pulled records rather than copied"
    );
    assert_eq!(
        config.instructions(),
        "The annex's own words.",
        "the Keeper's text is not written in",
    );
    assert!(
        config.mcp_servers().is_empty(),
        "the Keeper's declarations arrive as pulled records rather than copied"
    );
    assert_eq!(config.at_once().conversations_configured(), Some(2));

    // And nothing about the work, every key of it standing where a file that
    // says none of them stands: the Keeper's `cleanup:`, `ignored_comments:`,
    // `conflict_resolution:`, `share_on_done:` and `stages_side_by_side:` are
    // written in nowhere, records being what the Annex reads them off.
    assert!(!config.cleanup().deletes(), "the Cleanup is not handed in");
    assert_eq!(config.cleanup().delete_after_configured(), None);
    assert!(
        config.ignored_comments().is_empty(),
        "nor the comments a review ignores"
    );
    assert_eq!(format!("{:?}", config.conflict_resolution()), "Merge");
    assert!(
        !config.share_on_done(),
        "nor whether Done shares the record"
    );
    assert!(
        !config.at_once().stages_side_by_side(),
        "nor the switch beside the numbers, which the Annex keeps its own"
    );
    assert_eq!(
        config.sandbox_binds(),
        ["/annexes/own"],
        "the Annex's binds are its own"
    );
    assert_eq!(
        config.kept_by().map(KeptBy::device),
        Some(A),
        "the link's own key stands beside them",
    );

    let secrets = kept.secrets();
    assert_eq!(secrets.author_token("work"), None, "and so do their tokens");
    assert_eq!(
        secrets.mcp_header("docs", "Authorization"),
        None,
        "and the header values, which it fetches as a member"
    );
    assert_eq!(secrets.mcp_header("tracker", "X-Api-Key"), None);

    // And the Keeper's changed — new Instructions, the tracker gone — which
    // the next start carries across.
    std::fs::write(
        keeper.settings().config_path(),
        keepers_config("Say it at length.", ""),
    )
    .unwrap();
    std::fs::write(
        keeper.settings().secrets_path(),
        "author_tokens:\n  work: ghp_second\nmcp_headers:\n  docs:\n    Authorization: Bearer abc\n",
    )
    .unwrap();

    Annexed::of(boxed.clone(), keeper.settings())
        .started(&keeper.devices())
        .await;

    let config = kept.config();
    assert_eq!(config.instructions(), "The annex's own words.");
    assert_eq!(config.sandbox_binds(), ["/annexes/own"]);

    let secrets = kept.secrets();
    assert_eq!(secrets.author_token("work"), None);
    assert_eq!(secrets.mcp_header("docs", "Authorization"), None);

    // And a start with nothing changed since writes neither file.
    boxed.ran.lock().unwrap().clear();

    Annexed::of(boxed.clone(), keeper.settings())
        .started(&keeper.devices())
        .await;

    let ran = boxed.ran.lock().unwrap().clone();
    assert!(
        !ran.iter().any(|ran| ran.starts_with("chown ")),
        "nothing handed over, so nothing written: {ran:?}"
    );
}

/// An Annex whose service never answers is a line on its row with what the
/// service says of itself, and the Keeper's workbench goes on answering.
#[tokio::test]
async fn an_annex_that_never_answers_is_a_line_on_its_row() {
    let mut annex = made_annex().await;
    let keeper = Verkstead::asking().await;

    Annexed::of(Arc::new(Boxed::of(&annex, KEEPER_AT)), keeper.settings())
        .started(&keeper.devices())
        .await;

    // And the Annex's own listener stops with it, so nothing answers at the
    // address the Keeper holds it at either. Stopped rather than left to the
    // dead address below, because a Keeper reads every member of its own
    // accord — its Conversations, its Agent Profiles, the rest — and a stub
    // Annex that is still listening answers each of those reads with a 404,
    // which is a line of its own on the row this test is about. A read that
    // reaches nobody leaves none.
    annex.stopped().await;

    // And at the next start the service will not come up: nothing is on the
    // port it would answer at.
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let nowhere = nobody.local_addr().unwrap();
    drop(nobody);

    let failing = Boxed {
        annex_at: nowhere,
        service: "failed",
        ..Boxed::of(&annex, KEEPER_AT)
    };

    let devices = keeper.devices().waiting(PATIENCE);
    Annexed::of(Arc::new(failing), keeper.settings())
        .waiting(Duration::from_secs(1))
        .started(&devices)
        .await;

    let app = router_answering_devices_telling(keeper.pool.clone(), devices, keeper.nudges.clone());
    let kept = listing(&app).await;

    assert_eq!(kept.members.len(), 1, "the Annex's row stays");
    assert_eq!(
        kept.members[0].trouble.as_deref(),
        Some(
            "The annex didn't answer: its service is failed. \
             verkstead: the peer listener could not be bound."
        ),
    );
    assert_eq!(kept.annex_trouble, None, "said once, on the Annex's row");
}

/// An Annex that has never been linked has no row to carry the line, so it is
/// said beside this device's own instead — never only in the log.
#[tokio::test]
async fn an_annex_never_linked_that_never_answers_is_said_beside_this_device() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;

    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let nowhere = nobody.local_addr().unwrap();
    drop(nobody);

    let failing = Boxed {
        annex_at: nowhere,
        service: "failed",
        ..Boxed::of(&annex, KEEPER_AT)
    };

    let devices = keeper.devices().waiting(PATIENCE);
    let came_up = Annexed::of(Arc::new(failing), keeper.settings())
        .waiting(Duration::from_secs(1))
        .up(&devices)
        .await;

    let line = "The annex didn't answer: its service is failed. \
                verkstead: the peer listener could not be bound.";
    assert_eq!(
        came_up,
        Err(line.to_owned()),
        "and the install run's reason"
    );

    let app = router_answering_devices_telling(keeper.pool.clone(), devices, keeper.nudges.clone());
    let kept = listing(&app).await;

    assert!(kept.members.is_empty(), "no row was ever made");
    assert_eq!(kept.annex_trouble.as_deref(), Some(line));
}

/// A machine with no box made to the end has nothing booted at the start, and
/// nothing terminated at the stop.
#[tokio::test]
async fn no_box_is_booted_where_none_was_made() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;

    let boxed = Arc::new(Boxed {
        probed: annex::Probed::NoDistro,
        ..Boxed::of(&annex, KEEPER_AT)
    });

    let annexed = Annexed::of(boxed.clone(), keeper.settings());
    annexed.started(&keeper.devices()).await;
    annexed.stopped().await;

    assert_eq!(boxed.booted.load(Ordering::SeqCst), 0);
    assert_eq!(boxed.terminated.load(Ordering::SeqCst), 0);
    assert!(listing(&keeper.workbench()).await.members.is_empty());
}

/// A third device, beside the Keeper and its Annex.
const C: &str = "ffeeddccbbaa99887766554433221100";

/// A distro unregistered by hand is forgotten at the Keeper's next start, on
/// every member: the Annex's row is gone from the Keeper's list and from the
/// third device's, whose open page is told, and the Components row reads *not
/// installed*. The Annex itself is not dialled — it is gone.
#[tokio::test]
async fn a_keepers_start_with_its_box_gone_forgets_its_annex_on_every_member() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;

    Annexed::of(Arc::new(Boxed::of(&annex, KEEPER_AT)), keeper.settings())
        .started(&keeper.devices())
        .await;

    let mut laptop = Verkstead::called(
        C,
        Reading::stated(no_tailscale(), Platform::HERE, None, Vec::new()),
    )
    .await;
    laptop.answer();

    let linking =
        |of: &Verkstead, addresses: Vec<String>, kept_by: Option<&str>| verkstead_store::Linking {
            device: of.device.id().to_owned(),
            name: of.device.id().to_owned(),
            os: "Linux".to_owned(),
            addresses,
            fingerprint: of.device.fingerprint().to_owned(),
            kept_by: kept_by.map(str::to_owned),
            version: None,
            install: None,
        };

    verkstead_store::record_member(&keeper.pool, &linking(&laptop, vec![laptop.at()], None))
        .await
        .unwrap();
    for (member, kept_by) in [(&keeper, None), (&annex, Some(A))] {
        verkstead_store::record_member(&laptop.pool, &linking(member, Vec::new(), kept_by))
            .await
            .unwrap();
    }

    let mut listening = Listening::open(&laptop.workbench()).await;

    let gone = Arc::new(Boxed {
        probed: annex::Probed::NoDistro,
        ..Boxed::of(&annex, KEEPER_AT)
    });
    // The laptop is dialled at the ordinary patience, not [`PATIENCE`]: it is
    // there, and a dial cut short on a slow machine writes the drop down as owed
    // rather than telling it, so its page would hear nothing.
    let annexed = Annexed::of(gone.clone(), keeper.settings());
    annexed.started(&keeper.devices()).await;

    let ids = |view: DevicesView| -> Vec<String> {
        view.members
            .into_iter()
            .map(|member| member.identity.device)
            .collect()
    };

    assert_eq!(ids(listing(&keeper.workbench()).await), [C]);
    assert_eq!(listening.nudge().await, Nudge::Devices);
    assert_eq!(ids(listing(&laptop.workbench()).await), [A]);
    assert_eq!(
        annexed.reading(None).state,
        verkstead_render::AnnexState::NotInstalled
    );

    assert_eq!(gone.booted.load(Ordering::SeqCst), 0);
    assert_eq!(
        ids(listing(&annex.workbench()).await),
        [A],
        "the Annex was told nothing",
    );
}

/// A probe that could not be read is not a box gone: the Annex's row stays.
#[tokio::test]
async fn a_keepers_start_whose_probe_could_not_be_read_keeps_its_annex() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;

    Annexed::of(Arc::new(Boxed::of(&annex, KEEPER_AT)), keeper.settings())
        .started(&keeper.devices())
        .await;

    let unread = Arc::new(Boxed {
        probed: annex::Probed::Unread,
        ..Boxed::of(&annex, KEEPER_AT)
    });
    Annexed::of(unread, keeper.settings())
        .started(&keeper.devices())
        .await;

    let kept = listing(&keeper.workbench()).await;
    assert_eq!(kept.members.len(), 1);
    assert_eq!(kept.members[0].identity.device, B);
}

/// The ordered stop terminates the box this start booted, once.
#[tokio::test]
async fn the_stop_terminates_the_box_the_start_booted() {
    let annex = made_annex().await;
    let keeper = Verkstead::asking().await;
    let boxed = Arc::new(Boxed::of(&annex, KEEPER_AT));

    let annexed = Annexed::of(boxed.clone(), keeper.settings());
    annexed.started(&keeper.devices()).await;

    annexed.stopped().await;
    annexed.stopped().await;

    assert_eq!(boxed.terminated.load(Ordering::SeqCst), 1);
}

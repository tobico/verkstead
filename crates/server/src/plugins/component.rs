//! A Plugin's wasm component, instantiated under what its manifest asked for
//! and nothing else (ADR-0030, *Capabilities and trust*).
//!
//! **What a component can reach is its `capabilities:` and no more.** A
//! `filesystem:` path is a preopen, read-only or read-write as written, and is
//! the only directory the component holds a handle on: WASI has no ambient
//! filesystem, so a path nobody granted is not refused so much as unnameable.
//! An `environment:` name is that one variable, with this server's value. An
//! `outbound:` host is reached through WASI HTTP, whose request to any other
//! host is refused before a connection is made — see [`Outbound`]. Raw sockets
//! and name lookups are not granted at all, and nothing of the server's stdio,
//! arguments or environment is inherited.
//!
//! **What fails is [`Trouble`], never a panic and never an error that stops
//! the server** (Set 1762, Q15): bytes that are not a component, a component
//! importing what this host does not provide, one that traps while it starts,
//! and one that is still starting after [`STARTING`] — stopped there, so a
//! component that never finishes cannot hold up every load after it.
//! The same sentence is what `verkstead plugin check` prints and what the
//! Plugins page draws on the row.
//!
//! **wasmtime's errors are its own type**, not `std::error::Error`, so they
//! are worded into a [`Trouble`] here, at the loader's edge, and go no further.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use sha2::{Digest, Sha256};

use wasmtime::component::{Component, HasData, Instance, InstancePre, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store, Trap};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};
use wasmtime_wasi_http::{
    WasiHttpCtx, WasiHttpCtxView, WasiHttpHooks, WasiHttpView, default_hooks,
};

use super::manifest::{Access, Activity, Capability, Category, Files, Manifest};

/// The bindings to `wit/plugin.wit`: the base world every component is checked
/// against, and one world per Category, each filled in by the stage that gives
/// its Category a grammar.
pub mod worlds {
    wasmtime::component::bindgen!({ path: "wit", world: "plugin" });

    /// The Category worlds, which the stages that give each Category its
    /// grammar fill in.
    pub mod category {
        /// An agent's three exports, called on the store the component was
        /// started in, which is an async one.
        pub mod agent {
            wasmtime::component::bindgen!({
                path: "wit",
                world: "agent",
                exports: { default: async },
            });
        }
        pub mod process {
            wasmtime::component::bindgen!({ path: "wit", world: "process" });
        }
        /// A Forge's operations, called on the store the component was
        /// started in, which is an async one.
        pub mod forge {
            wasmtime::component::bindgen!({
                path: "wit",
                world: "forge",
                exports: { default: async },
            });
        }
        pub mod language {
            wasmtime::component::bindgen!({ path: "wit", world: "language" });
        }
        /// An Activity's world: the host functions it imports, which the
        /// host implements as async and may trap a component through, and the
        /// `run` it exports, called async.
        pub mod activity {
            wasmtime::component::bindgen!({
                path: "wit",
                world: "activity",
                imports: { default: async | trappable },
                exports: { default: async },
            });
        }
        pub mod skills {
            wasmtime::component::bindgen!({ path: "wit", world: "skills" });
        }
    }
}

/// Why a plugin's component did not load: screen copy, drawn on its row as it
/// is and printed by `verkstead plugin check`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub why: String,
}

impl Trouble {
    fn of(why: impl Into<String>) -> Self {
        Trouble { why: why.into() }
    }
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Trouble {}

/// A component instantiated and standing, with the store it lives in.
pub struct Loaded {
    pub store: Store<Host>,
    pub instance: Instance,

    /// What starts the same component again — see [`Again`].
    pub again: Again,
}

/// What starts a loaded component again, in a store of its own, under the
/// same grant with one directory more.
///
/// **For an export handed a path the grant never named**: a harness's
/// `parse-transcript` finds a session's record under the account it ran on,
/// and which account that is is the session's, not the plugin's. WASI's
/// directories are fixed when a store is made, so the one to read is a store
/// made for it — compiled once, at load, and instantiated per reader.
#[derive(Clone)]
pub struct Again {
    pre: InstancePre<Host>,
    capabilities: Vec<Capability>,
    home: Option<PathBuf>,

    /// Where a granted host is reached instead, where anything is — see
    /// [`Redirect`].
    redirect: Redirect,

    /// The SHA-256 of the component's bytes, which is what says whether a
    /// plugin read again is running the same code — see [`Again::same_as`].
    digest: [u8; 32],
}

/// What a directory granted by [`Again::reading`] is named inside the
/// component, on every platform.
pub const ACCOUNT: &str = "/account";

impl Again {
    /// Whether `other` starts the same component as this, under the same
    /// grant: a plugin **Update** may change its component and nothing in its
    /// manifest, and what it was loaded as is then not what it is.
    pub fn same_as(&self, other: &Again) -> bool {
        self.digest == other.digest
            && self.capabilities == other.capabilities
            && self.home == other.home
    }

    /// The component started again with `dir` granted read-only beside what
    /// its manifest was granted, named [`ACCOUNT`] inside it.
    ///
    /// **The name is fixed rather than the host's path**, so that the export is
    /// handed one absolute path on every platform: a Windows path such as
    /// `C:\Users\…` is not absolute inside the component, and says where
    /// the host keeps its accounts, which is nothing of the component's.
    pub async fn reading(&self, dir: &Path) -> Result<Loaded, Trouble> {
        let mut grant = self.granted()?;
        grant
            .wasi
            .preopened_dir(dir, ACCOUNT, FsPerms::ReadOnly)
            .map_err(|error| {
                Trouble::of(format!(
                    "`{}` couldn't be opened for the component: {}.",
                    dir.display(),
                    worded(&error)
                ))
            })?;

        started(self.clone(), grant, STARTING).await
    }

    /// The component started again under what its manifest was granted and
    /// nothing more: a store of its own, for an export whose answers build on
    /// what it was asked before — a harness's `login`, one per login.
    pub async fn afresh(&self) -> Result<Loaded, Trouble> {
        started(self.clone(), self.granted()?, STARTING).await
    }

    /// And the same again holding `secret`, set in the environment variable
    /// the manifest's `secrets` capability names — for this instance and no
    /// other (ADR-0030, *Capabilities and trust*).
    ///
    /// **An instance per call is what *for that call* means.** WASI fixes a
    /// store's environment when the store is made, so a secret set for one
    /// call and gone by the next is a store made for the one call: the
    /// component is compiled once, at load, and started here with the value
    /// the host read a moment ago — which is also why nothing of it has to be
    /// cleared afterwards. A manifest that asked for no secret is handed
    /// none, whatever the caller holds.
    pub async fn holding(&self, secret: &str) -> Result<Loaded, Trouble> {
        started(self.clone(), self.granted()?.holding(secret), STARTING).await
    }

    /// What its manifest granted, with the host's redirects on it.
    fn granted(&self) -> Result<Grant, Trouble> {
        Ok(grant(&self.capabilities, self.home.as_deref())?.redirecting(&self.redirect))
    }
}

/// What a component's store holds: its WASI context, built from the grant, and
/// the outbound hosts its HTTP requests are held to.
pub struct Host {
    wasi: WasiCtx,
    http: WasiHttpCtx,
    outbound: Outbound,
    table: ResourceTable,
}

impl WasiView for Host {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl WasiHttpView for Host {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        WasiHttpCtxView {
            ctx: &mut self.http,
            table: &mut self.table,
            hooks: &mut self.outbound,
        }
    }
}

/// The hosts a component's manifest named under `outbound:`. A request to one
/// of them is sent; a request to anything else is refused as denied, without a
/// connection being opened.
#[derive(Debug, Clone, Default)]
pub struct Outbound {
    hosts: Vec<String>,

    /// And where each of them is actually reached — see [`Redirect`].
    redirect: Redirect,
}

impl Outbound {
    fn permits(&self, host: Option<&str>) -> bool {
        host.is_some_and(|host| {
            self.hosts
                .iter()
                .any(|granted| granted.eq_ignore_ascii_case(host))
        })
    }
}

/// Where a granted host is reached instead of where its name says.
///
/// **A seam for the suites, and nothing a plugin or a human can set.** What a
/// test of a Forge's component needs is GitHub, and standing up the real one
/// would be a test that needed a network, an account and somebody's pull
/// request — so the test stands up an HTTP server of its own and the host
/// sends the granted host there. The grant is untouched: the request is still
/// made to `api.github.com`, still checked against the hosts the manifest
/// asked for, and only the connection goes somewhere else. A host nobody
/// redirected is reached where its name says, which is every host on every
/// running Verkstead.
#[derive(Debug, Clone, Default)]
pub struct Redirect {
    to: Vec<(String, String)>,
}

impl Redirect {
    /// Nothing redirected, which is what a running server has.
    pub fn none() -> Redirect {
        Redirect::default()
    }

    /// `host` reached at `address` — `127.0.0.1:8422`, say — over plain HTTP,
    /// a stand-in on this machine having no certificate anything would trust.
    pub fn to(host: &str, address: &str) -> Redirect {
        Redirect {
            to: vec![(host.to_ascii_lowercase(), address.to_owned())],
        }
    }

    /// Where `host` is to be reached, or `None` where it is reached where its
    /// name says.
    fn at(&self, host: Option<&str>) -> Option<&str> {
        let host = host?;

        self.to
            .iter()
            .find(|(named, _)| named.eq_ignore_ascii_case(host))
            .map(|(_, address)| address.as_str())
    }
}

impl WasiHttpHooks for Outbound {
    fn send_request(
        &mut self,
        request: http::Request<wasmtime_wasi_http::WasiBody>,
        options: Option<wasmtime_wasi_http::RequestOptions>,
        fut: Box<dyn Future<Output = wasmtime_wasi_http::Result<()>> + Send>,
    ) -> Box<
        dyn Future<
                Output = wasmtime_wasi_http::Result<(
                    http::Response<wasmtime_wasi_http::WasiBody>,
                    Box<dyn Future<Output = wasmtime_wasi_http::Result<()>> + Send>,
                )>,
            > + Send,
    > {
        if !self.permits(request.uri().host()) {
            return Box::new(async { Err(wasmtime_wasi_http::Error::HttpRequestDenied) });
        }

        // Granted, and sent where the host says it is — which is where its
        // name says on every running Verkstead, and a suite's stand-in under
        // test. The request's own words are left as the component wrote them
        // but the authority it is dialled at.
        match self.redirect.at(request.uri().host()) {
            None => default_hooks().send_request(request, options, fut),
            Some(address) => match sent(request, address) {
                Ok(request) => default_hooks().send_request(request, options, fut),
                Err(error) => Box::new(async move { Err(error) }),
            },
        }
    }
}

/// `request` dialled at `address` instead of at its own host: the scheme and
/// the authority swapped, the path, the headers and the body as they were.
///
/// Plain HTTP, a stand-in on this machine having no certificate anything would
/// trust. What the component wrote — the method, the path, the headers it set
/// and the body — is what the stand-in is asked, so what it answers is an
/// answer to the request GitHub would have had.
fn sent(
    request: http::Request<wasmtime_wasi_http::WasiBody>,
    address: &str,
) -> Result<http::Request<wasmtime_wasi_http::WasiBody>, wasmtime_wasi_http::Error> {
    let (mut parts, body) = request.into_parts();

    let mut uri = http::uri::Builder::new().scheme("http").authority(address);
    if let Some(path) = parts.uri.path_and_query() {
        uri = uri.path_and_query(path.clone());
    }

    parts.uri = uri
        .build()
        .map_err(|_| wasmtime_wasi_http::Error::HttpRequestUriInvalid)?;

    Ok(http::Request::from_parts(parts, body))
}

/// How long a component may take to start before it is stopped and is
/// trouble.
pub const STARTING: Duration = Duration::from_secs(10);

/// How often the engine's epoch moves on, which is how finely a deadline is
/// kept.
pub(crate) const TICK: Duration = Duration::from_millis(100);

/// The one engine every component is compiled by, compiled to stop at an epoch
/// deadline, and the thread that moves its epoch on.
static ENGINE: LazyLock<Engine> = LazyLock::new(|| {
    let engine = Engine::new(Config::new().epoch_interruption(true))
        .expect("the engine's configuration is this build's own");

    let ticking = engine.clone();
    std::thread::Builder::new()
        .name("plugin-epoch".to_owned())
        .spawn(move || {
            loop {
                std::thread::sleep(TICK);
                ticking.increment_epoch();
            }
        })
        .expect("the epoch thread should start");

    engine
});

/// Instantiate `manifest`'s component, read out of `files` — an installed
/// plugin's directory or a built-in's embedded files, the one loader for both —
/// under its capabilities, with `home` as what a leading `~` in a granted path
/// means, and check each of its Activities' components against the
/// `activity` world. `Ok(None)` is a plugin with no component of its own,
/// which has nothing to load.
pub async fn load(
    files: Files<'_>,
    manifest: &Manifest,
    home: Option<&Path>,
) -> Result<Option<Loaded>, Trouble> {
    load_redirecting(files, manifest, home, Redirect::none()).await
}

/// The same, reaching each granted host where `redirect` says — see
/// [`Redirect`].
pub async fn load_redirecting(
    files: Files<'_>,
    manifest: &Manifest,
    home: Option<&Path>,
    redirect: Redirect,
) -> Result<Option<Loaded>, Trouble> {
    for activity in &manifest.activities {
        checked(files, activity)?;
    }

    let Some(file) = &manifest.component else {
        return Ok(None);
    };

    let bytes = files.read(file).ok_or_else(|| {
        Trouble::of(format!(
            "The component `{}` couldn't be read.",
            file.display()
        ))
    })?;

    let mut loaded =
        instantiate_redirecting(&bytes, &manifest.capabilities, home, redirect).await?;
    exports_what_it_provides(&mut loaded, manifest)?;
    Ok(Some(loaded))
}

/// Refused where `manifest` provides a Category whose world has exports and
/// the component does not export them: an agent is its three exports, and
/// one missing would be a harness that fails the first time a session needs
/// it rather than at load.
fn exports_what_it_provides(loaded: &mut Loaded, manifest: &Manifest) -> Result<(), Trouble> {
    let agent = manifest
        .provides
        .iter()
        .any(|provision| provision.category == Category::Agent);
    if agent {
        worlds::category::agent::Agent::new(&mut loaded.store, &loaded.instance).map_err(
            |error| {
                Trouble::of(format!(
                    "The component provides an agent and doesn't export what one needs: {}.",
                    worded(&error)
                ))
            },
        )?;
    }

    let forge = manifest
        .provides
        .iter()
        .any(|provision| provision.category == Category::Forge);
    if forge {
        worlds::category::forge::Forge::new(&mut loaded.store, &loaded.instance).map_err(
            |error| {
                Trouble::of(format!(
                    "The component provides a forge and doesn't export what one needs: {}.",
                    worded(&error)
                ))
            },
        )?;
    }

    Ok(())
}

/// Instantiate a component's bytes under `capabilities`, stopped where it is
/// still starting after [`STARTING`].
pub async fn instantiate(
    bytes: &[u8],
    capabilities: &[Capability],
    home: Option<&Path>,
) -> Result<Loaded, Trouble> {
    started_within(bytes, capabilities, home, Redirect::none(), STARTING).await
}

/// The same, reaching each granted host where `redirect` says — see
/// [`Redirect`], which is a suite's seam and nothing a running server sets.
pub async fn instantiate_redirecting(
    bytes: &[u8],
    capabilities: &[Capability],
    home: Option<&Path>,
    redirect: Redirect,
) -> Result<Loaded, Trouble> {
    started_within(bytes, capabilities, home, redirect, STARTING).await
}

async fn started_within(
    bytes: &[u8],
    capabilities: &[Capability],
    home: Option<&Path>,
    redirect: Redirect,
    within: Duration,
) -> Result<Loaded, Trouble> {
    let digest: [u8; 32] = Sha256::digest(bytes).into();

    let again = Again {
        pre: compiled(&digest, bytes)?,
        capabilities: capabilities.to_vec(),
        home: home.map(Path::to_owned),
        redirect,
        digest,
    };
    let grant = again.granted()?;
    started(again, grant, within).await
}

/// The bytes compiled and linked, or whatever an earlier load of the same
/// bytes compiled.
///
/// **Compiling is the expensive half of a load, and the half that depends on
/// nothing else.** What an [`InstancePre`] is made of is the component and the
/// host's own linker, and both are fixed: the capabilities, the home and the
/// redirect belong to the *store*, handed to each instance as it starts — see
/// [`Again::granted`]. So two loads of one component differ in everything but
/// this, and the second is a lookup rather than a compile.
///
/// Which is what a Verkstead holding a Forge on every router needs: GitHub's
/// own component is compiled once per process however many routers ask for
/// one, and a suite standing a router up per test pays for it once.
///
/// Keyed by the SHA-256 of the bytes, so a plugin **Update** that changed its
/// component is compiled again — the digest is what says whether a plugin read
/// again is running the same code, which is how [`Again::same_as`] reads it
/// too.
fn compiled(digest: &[u8; 32], bytes: &[u8]) -> Result<InstancePre<Host>, Trouble> {
    static COMPILED: LazyLock<Mutex<HashMap<[u8; 32], InstancePre<Host>>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));

    if let Some(pre) = COMPILED
        .lock()
        .expect("nothing panics holding it")
        .get(digest)
    {
        return Ok(pre.clone());
    }

    let component = Component::new(&ENGINE, bytes).map_err(|error| {
        Trouble::of(format!(
            "The component isn't a WebAssembly component Verkstead can load: {}.",
            worded(&error)
        ))
    })?;

    let mut linker = Linker::<Host>::new(&ENGINE);
    wasmtime_wasi::p2::add_to_linker_async(&mut linker).map_err(internal)?;
    wasmtime_wasi_http::p2::add_only_http_to_linker_async(&mut linker).map_err(internal)?;

    // What the component imports is checked here, before anything runs, so
    // a refusal at this point is about what it asked for rather than what it
    // did.
    let pre = linker.instantiate_pre(&component).map_err(|error| {
        Trouble::of(format!(
            "The component needs something Verkstead doesn't provide: {}.",
            worded(&error)
        ))
    })?;

    COMPILED
        .lock()
        .expect("nothing panics holding it")
        .insert(*digest, pre.clone());

    Ok(pre)
}

/// `again`'s component started in a store holding `grant`, stopped where it
/// is still starting after `within`.
async fn started(again: Again, grant: Grant, within: Duration) -> Result<Loaded, Trouble> {
    let mut store = Store::new(&ENGINE, grant.host());
    store.epoch_deadline_trap();
    store.set_epoch_deadline(within.div_duration_f64(TICK).ceil() as u64);

    let instance = again
        .pre
        .instantiate_async(&mut store)
        .await
        .map_err(|error| {
            // A trap is worded as the trap alone: what wasmtime wraps around it
            // is a backtrace, which is the component author's to read with their
            // own tools rather than a row's to draw.
            if let Some(Trap::Interrupt) = error.downcast_ref::<Trap>() {
                Trouble::of(format!(
                    "The component didn't finish starting within {} seconds, so it was stopped.",
                    within.as_secs()
                ))
            } else if let Some(trap) = error.downcast_ref::<Trap>() {
                Trouble::of(format!(
                    "The component stopped while it was starting: {trap}."
                ))
            } else {
                Trouble::of(format!(
                    "The component couldn't be started: {}.",
                    worded(&error)
                ))
            }
        })?;

    worlds::Plugin::new(&mut store, &instance).map_err(|error| {
        Trouble::of(format!(
            "The component isn't written against Verkstead's plugin world: {}.",
            worded(&error)
        ))
    })?;

    // Started, it has no deadline: what a Category later calls into it for
    // sets its own.
    store.set_epoch_deadline(u64::MAX);

    Ok(Loaded {
        store,
        instance,
        again,
    })
}

/// Check an Activity's component, read out of `files`, against the `activity`
/// world: that it is a component, that it imports nothing the host does not
/// give an Activity, and that it exports what the world asks. Nothing of it
/// runs — an Activity is started per Conversation, with that Conversation's
/// facts, and never at load.
pub fn checked(files: Files<'_>, activity: &Activity) -> Result<(), Trouble> {
    let file = &activity.component;
    let name = &activity.name;
    let bytes = files.read(file).ok_or_else(|| {
        Trouble::of(format!(
            "The component `{}`, for {name}, couldn't be read.",
            file.display()
        ))
    })?;

    let component = Component::new(&ENGINE, &bytes).map_err(|error| {
        Trouble::of(format!(
            "The component for {name} isn't a WebAssembly component Verkstead can load: {}.",
            worded(&error)
        ))
    })?;

    let mut linker = Linker::<Host>::new(&ENGINE);
    wasmtime_wasi::p2::add_to_linker_async(&mut linker).map_err(internal)?;
    wasmtime_wasi_http::p2::add_only_http_to_linker_async(&mut linker).map_err(internal)?;
    worlds::category::activity::Activity::add_to_linker::<Host, Unlent>(&mut linker, |_| Unlent)
        .map_err(internal)?;

    let pre = linker.instantiate_pre(&component).map_err(|error| {
        Trouble::of(format!(
            "The component for {name} needs something Verkstead doesn't provide: {}.",
            worded(&error)
        ))
    })?;

    worlds::category::activity::ActivityPre::new(pre).map_err(|error| {
        Trouble::of(format!(
            "The component for {name} isn't written against Verkstead's activity world: {}.",
            worded(&error)
        ))
    })?;

    Ok(())
}

/// What a running Activity's store holds: the WASI context its manifest
/// granted, as any component's, and what the host lends it.
pub(crate) struct Lending<T> {
    host: Host,
    lent: T,
}

impl<T: Send> WasiView for Lending<T> {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        self.host.ctx()
    }
}

impl<T: Send> WasiHttpView for Lending<T> {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        self.host.http()
    }
}

/// Run an Activity's component, read out of `files`, under `capabilities`,
/// with `lent` as its host functions, to the Outcome word it answers.
///
/// What fails is a [`Trouble`] saying so, as at load: a component that
/// cannot be read or started, and one that traps — a host function trapping
/// it included — while it runs. A running Activity has no deadline, its
/// sessions taking as long as they take, but it yields to the runtime on every
/// tick, so one spinning in a loop of its own holds up nothing else.
pub(crate) async fn run_activity<T>(
    files: Files<'_>,
    activity: &Activity,
    capabilities: &[Capability],
    home: Option<&Path>,
    lent: T,
    facts: &worlds::category::activity::verkstead::plugin::activity_types::Facts,
) -> Result<String, Trouble>
where
    T: worlds::category::activity::verkstead::plugin::host::Host
        + worlds::category::activity::verkstead::plugin::activity_types::Host
        + Send
        + 'static,
{
    use worlds::category::activity::Activity as World;

    let name = &activity.name;
    let bytes = files.read(&activity.component).ok_or_else(|| {
        Trouble::of(format!(
            "The component `{}`, for {name}, couldn't be read.",
            activity.component.display()
        ))
    })?;

    let component = Component::new(&ENGINE, &bytes).map_err(|error| {
        Trouble::of(format!(
            "The component for {name} isn't a WebAssembly component Verkstead can load: {}.",
            worded(&error)
        ))
    })?;

    let mut linker = Linker::<Lending<T>>::new(&ENGINE);
    wasmtime_wasi::p2::add_to_linker_async(&mut linker).map_err(internal)?;
    wasmtime_wasi_http::p2::add_only_http_to_linker_async(&mut linker).map_err(internal)?;
    World::add_to_linker::<Lending<T>, wasmtime::component::HasSelf<T>>(&mut linker, |lending| {
        &mut lending.lent
    })
    .map_err(internal)?;

    let mut store = Store::new(
        &ENGINE,
        Lending {
            host: grant(capabilities, home)?.host(),
            lent,
        },
    );
    store.epoch_deadline_trap();
    store.set_epoch_deadline(STARTING.div_duration_f64(TICK).ceil() as u64);

    let world = World::instantiate_async(&mut store, &component, &linker)
        .await
        .map_err(|error| {
            Trouble::of(format!(
                "{name} couldn't be started: {}.",
                trapped(&error).unwrap_or_else(|| worded(&error))
            ))
        })?;

    store.epoch_deadline_async_yield_and_update(1);

    world.call_run(&mut store, facts).await.map_err(|error| {
        Trouble::of(format!(
            "{name} stopped while it was running: {}.",
            trapped(&error).unwrap_or_else(|| worded(&error))
        ))
    })
}

/// A trap worded as the trap alone, the backtrace wasmtime wraps around it
/// left out — or, where a host function trapped the component, what that
/// function said. `None` where the error is not a trap.
fn trapped(error: &wasmtime::Error) -> Option<String> {
    match error.downcast_ref::<Trap>() {
        Some(trap) => Some(trap.to_string()),
        None => error
            .downcast_ref::<Ended>()
            .map(|ended| ended.0.trim_end_matches('.').to_owned()),
    }
}

/// What a host function traps a running Activity with, in the sentence that
/// says why.
#[derive(Debug)]
pub(crate) struct Ended(pub(crate) String);

impl std::fmt::Display for Ended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Ended {}

/// The host functions an Activity's component is checked against: every one
/// linked, and none lent, since a check never runs the component.
struct Unlent;

impl HasData for Unlent {
    type Data<'a> = Unlent;
}

mod unlent {
    use super::Unlent;
    use super::worlds::category::activity::verkstead::plugin::{activity_types, host};

    fn refused() -> wasmtime::Error {
        wasmtime::Error::msg("an Activity being checked is lent nothing")
    }

    impl activity_types::Host for Unlent {}

    impl host::Host for Unlent {
        async fn launch(
            &mut self,
            _skill: String,
            _role: String,
            _prompt: String,
            _evidence: activity_types::Evidence,
            _ends: activity_types::Ends,
            _for_repo: Option<String>,
        ) -> wasmtime::Result<Result<activity_types::Session, String>> {
            Err(refused())
        }

        async fn wait(
            &mut self,
            _session: activity_types::Session,
        ) -> wasmtime::Result<activity_types::Waited> {
            Err(refused())
        }

        async fn git_facts(
            &mut self,
            _repo: String,
        ) -> wasmtime::Result<Result<activity_types::BranchFacts, String>> {
            Err(refused())
        }

        async fn notice(&mut self, _text: String) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn stop(&mut self, _reason: String) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn read_file(
            &mut self,
            _repo: String,
            _at: host::Revision,
            _path: String,
        ) -> wasmtime::Result<Result<Option<Vec<u8>>, String>> {
            Err(refused())
        }

        async fn list_directory(
            &mut self,
            _repo: String,
            _at: host::Revision,
            _path: String,
        ) -> wasmtime::Result<Result<Option<Vec<String>>, String>> {
            Err(refused())
        }

        async fn place_task(
            &mut self,
            _task: u32,
            _label: String,
            _platform: String,
        ) -> wasmtime::Result<host::Placed> {
            Err(refused())
        }

        async fn join_chain(&mut self) -> wasmtime::Result<Vec<host::Link>> {
            Err(refused())
        }

        async fn start_conversation(
            &mut self,
            _stage: host::Stage,
        ) -> wasmtime::Result<Result<host::Started, host::NotStarted>> {
            Err(refused())
        }

        async fn conversation_state(
            &mut self,
            _conversation: i64,
        ) -> wasmtime::Result<Result<host::Stands, String>> {
            Err(refused())
        }

        async fn stage_standings(
            &mut self,
            _roadmap: String,
        ) -> wasmtime::Result<Result<host::Standings, String>> {
            Err(refused())
        }

        async fn stage_chain(
            &mut self,
            _roadmap: String,
        ) -> wasmtime::Result<Result<Vec<host::Link>, String>> {
            Err(refused())
        }

        async fn wait_any(
            &mut self,
            _sessions: Vec<activity_types::Session>,
            _timeout: u64,
        ) -> wasmtime::Result<activity_types::Woke> {
            Err(refused())
        }

        async fn pull_requests(&mut self) -> wasmtime::Result<Vec<activity_types::PullRequest>> {
            Err(refused())
        }

        async fn forge_standing(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Result<activity_types::PullRequestStanding, activity_types::Unforged>>
        {
            Err(refused())
        }

        async fn forge_checks(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Result<activity_types::Suite, activity_types::Unforged>> {
            Err(refused())
        }

        async fn review_unread(&mut self) -> wasmtime::Result<bool> {
            Err(refused())
        }

        async fn forge_comments(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Result<Vec<activity_types::Comment>, activity_types::Unforged>>
        {
            Err(refused())
        }

        async fn forge_reply(
            &mut self,
            _pull_request: activity_types::PullRequest,
            _markdown: String,
        ) -> wasmtime::Result<Result<String, activity_types::Unforged>> {
            Err(refused())
        }

        async fn forge_opened(
            &mut self,
            _repo: String,
            _branch: String,
        ) -> wasmtime::Result<Result<Option<activity_types::Opened>, activity_types::Unforged>>
        {
            Err(refused())
        }

        async fn wrap_up(&mut self) -> wasmtime::Result<activity_types::Wrapped> {
            Err(refused())
        }

        async fn record_opened(
            &mut self,
        ) -> wasmtime::Result<Result<activity_types::PullRequest, String>> {
            Err(refused())
        }

        async fn settle(&mut self, _watcher: activity_types::Watcher) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn unsettle(&mut self, _watcher: activity_types::Watcher) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn fix_attempts(
            &mut self,
            _pull_request: activity_types::PullRequest,
            _check: String,
        ) -> wasmtime::Result<Result<i64, String>> {
            Err(refused())
        }

        async fn count_fix_attempt(
            &mut self,
            _pull_request: activity_types::PullRequest,
            _check: String,
        ) -> wasmtime::Result<Result<i64, String>> {
            Err(refused())
        }

        async fn addressed(
            &mut self,
            _repo: String,
        ) -> wasmtime::Result<Result<Vec<String>, String>> {
            Err(refused())
        }

        async fn mark_addressed(
            &mut self,
            _repo: String,
            _comments: Vec<String>,
        ) -> wasmtime::Result<Result<(), String>> {
            Err(refused())
        }

        async fn pushed_head(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Option<String>> {
            Err(refused())
        }

        async fn conflict_attempts(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Result<i64, String>> {
            Err(refused())
        }

        async fn count_conflict_attempt(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Result<i64, String>> {
            Err(refused())
        }

        async fn resolution(
            &mut self,
            _pull_request: activity_types::PullRequest,
        ) -> wasmtime::Result<Result<String, String>> {
            Err(refused())
        }

        async fn give_up(
            &mut self,
            _pull_request: activity_types::PullRequest,
            _what: String,
            _how: String,
        ) -> wasmtime::Result<bool> {
            Err(refused())
        }

        async fn ignored(
            &mut self,
            _repo: String,
            _comments: Vec<activity_types::Comment>,
        ) -> wasmtime::Result<Vec<String>> {
            Err(refused())
        }

        async fn settled(&mut self, _watcher: activity_types::Watcher) -> wasmtime::Result<bool> {
            Err(refused())
        }

        async fn cover(&mut self) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn review_wanted(&mut self, _afresh: bool) -> wasmtime::Result<bool> {
            Err(refused())
        }

        async fn reviewing(
            &mut self,
            _said: Option<String>,
        ) -> wasmtime::Result<Result<String, String>> {
            Err(refused())
        }

        async fn review_over(&mut self, _how: Option<String>) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn batch_over(
            &mut self,
            _pull_request: activity_types::PullRequest,
            _comments: Vec<String>,
            _how: Option<String>,
        ) -> wasmtime::Result<()> {
            Err(refused())
        }

        async fn left_behind(&mut self) -> wasmtime::Result<bool> {
            Err(refused())
        }
    }
}

/// What a store is to be made holding: the WASI context a grant builds, and
/// the outbound hosts its HTTP requests are held to.
struct Grant {
    wasi: WasiCtxBuilder,
    outbound: Outbound,

    /// The variable a secret is to be set in, where the manifest asked for
    /// one — see [`Grant::holding`].
    secret: Option<String>,
}

impl Grant {
    /// The same grant, reaching each granted host where `redirect` says.
    fn redirecting(mut self, redirect: &Redirect) -> Grant {
        self.outbound.redirect = redirect.clone();
        self
    }

    /// And the same holding `secret`, in the variable the manifest's `secrets`
    /// capability named — nothing at all where it asked for none.
    fn holding(mut self, secret: &str) -> Grant {
        if let Some(name) = self.secret.clone() {
            self.wasi.env(name, secret);
        }
        self
    }

    fn host(mut self) -> Host {
        Host {
            wasi: self.wasi.build(),
            http: WasiHttpCtx::new(),
            outbound: self.outbound,
            table: ResourceTable::new(),
        }
    }
}

/// What the store a component runs in holds: exactly what `capabilities`
/// grant.
fn grant(capabilities: &[Capability], home: Option<&Path>) -> Result<Grant, Trouble> {
    let mut wasi = WasiCtxBuilder::new();
    wasi.allow_tcp(false)
        .allow_udp(false)
        .allow_ip_name_lookup(false);
    let mut outbound = Outbound::default();
    let mut secret = None;

    for capability in capabilities {
        match capability {
            Capability::Filesystem { path, access } => {
                let host = expanded(path, home);
                // A granted directory that isn't there yet is nothing to hand
                // over, rather than a plugin that cannot load: a cache it
                // will make on first use is the ordinary case.
                if !host.is_dir() {
                    if host.exists() {
                        return Err(Trouble::of(format!(
                            "`{path}` is granted as a directory, and it isn't one."
                        )));
                    }
                    continue;
                }
                let perms = match access {
                    Access::ReadOnly => FsPerms::ReadOnly,
                    Access::ReadWrite => FsPerms::ReadWrite,
                };
                // The component names a granted directory by the path it
                // was granted as, `~` spelt out, so that what the manifest
                // says and what the code opens are the same words.
                wasi.preopened_dir(&host, host.to_string_lossy(), perms)
                    .map_err(|error| {
                        Trouble::of(format!(
                            "`{path}` couldn't be opened for the component: {}.",
                            worded(&error)
                        ))
                    })?;
            }
            Capability::Environment { name } => {
                if let Ok(value) = std::env::var(name) {
                    wasi.env(name, value);
                }
            }
            Capability::Outbound { host } => outbound.hosts.push(host.clone()),
            // Nothing of WASI's: the host functions that start a Conversation
            // ask the grant themselves — see [`crate::activities`].
            Capability::Conversations => {}
            // Nothing at the start: the variable is noted here and the host
            // sets the secret in it for the one call that needs it — see
            // [`Again::holding`].
            Capability::Secrets { name } => secret = Some(name.clone()),
        }
    }

    Ok(Grant {
        wasi,
        outbound,
        secret,
    })
}

/// A granted path with a leading `~` read as `home`.
fn expanded(path: &str, home: Option<&Path>) -> PathBuf {
    let rest = path
        .strip_prefix("~/")
        .or_else(|| path.strip_prefix("~\\"))
        .or_else(|| (path == "~").then_some(""));
    match (rest, home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

/// wasmtime's account of an error, its causes included, as one line.
pub(crate) fn worded(error: &wasmtime::Error) -> String {
    format!("{error:#}").trim_end_matches('.').to_owned()
}

/// A failure of the host's own setup, which no component can cause.
fn internal(error: wasmtime::Error) -> Trouble {
    Trouble::of(format!(
        "Verkstead couldn't prepare to run the component: {}.",
        worded(&error)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A component with nothing in it, which is the least that loads.
    const EMPTY: &str = "(component)";

    /// A component whose core module traps in its start function, which runs
    /// as the component is instantiated.
    const TRAPS: &str = r#"
(component
  (core module $m
    (func $start unreachable)
    (start $start))
  (core instance (instantiate $m)))
"#;

    /// A component whose core module never finishes its start function.
    const SPINS: &str = r#"
(component
  (core module $m
    (func $start (loop $forever (br $forever)))
    (start $start))
  (core instance (instantiate $m)))
"#;

    /// The slice of `wasi:filesystem` the reader below imports, the types
    /// written exactly as WASI's own, which is what the linker checks them
    /// against.
    const FILESYSTEM: &str = r#"
package wasi:filesystem@0.2.0;

interface types {
  type filesize = u64;

  flags descriptor-flags {
    read, write, file-integrity-sync, data-integrity-sync,
    requested-write-sync, mutate-directory,
  }
  flags path-flags { symlink-follow }
  flags open-flags { create, directory, exclusive, truncate }

  enum error-code {
    access, would-block, already, bad-descriptor, busy, deadlock, quota,
    exist, file-too-large, illegal-byte-sequence, in-progress, interrupted,
    invalid, io, is-directory, loop, too-many-links, message-size,
    name-too-long, no-device, no-entry, no-lock, insufficient-memory,
    insufficient-space, not-directory, not-empty, not-recoverable,
    unsupported, no-tty, no-such-device, overflow, not-permitted, pipe,
    read-only, invalid-seek, text-file-busy, cross-device,
  }

  resource descriptor {
    read: func(length: filesize, offset: filesize)
      -> result<tuple<list<u8>, bool>, error-code>;
    open-at: func(path-flags: path-flags, path: string,
      open-flags: open-flags, %flags: descriptor-flags)
      -> result<descriptor, error-code>;
  }
}

interface preopens {
  use types.{descriptor};
  get-directories: func() -> list<tuple<descriptor, string>>;
}
"#;

    const READER_WORLD: &str = r#"
package fixture:reader;

world reader {
  import wasi:filesystem/types@0.2.0;
  import wasi:filesystem/preopens@0.2.0;
  export read: func(path: string) -> s64;
}
"#;

    /// `read(path)` opens `path` under the first directory the component was
    /// handed and answers how many bytes it read — `-1` where it was handed
    /// none, and `-2 - code` where WASI refused it with `error-code` `code`.
    const READER: &str = r#"
(module
  (import "wasi:filesystem/preopens@0.2.0" "get-directories"
    (func $directories (param i32)))
  (import "wasi:filesystem/types@0.2.0" "[method]descriptor.open-at"
    (func $open (param i32 i32 i32 i32 i32 i32 i32)))
  (import "wasi:filesystem/types@0.2.0" "[method]descriptor.read"
    (func $read (param i32 i64 i64 i32)))
  (memory (export "memory") 1)
  (global $next (mut i32) (i32.const 1024))

  (func (export "cabi_realloc")
    (param $old i32) (param $old_size i32) (param $align i32) (param $size i32)
    (result i32)
    (local $at i32)
    (local.set $at
      (i32.and
        (i32.add (global.get $next) (i32.sub (local.get $align) (i32.const 1)))
        (i32.sub (i32.const 0) (local.get $align))))
    (global.set $next (i32.add (local.get $at) (local.get $size)))
    (local.get $at))

  (func (export "read") (param $path i32) (param $length i32) (result i64)
    ;; The list of directories: its pointer at 16, its length at 20.
    (call $directories (i32.const 16))
    (if (i32.eqz (i32.load (i32.const 20)))
      (then (return (i64.const -1))))

    ;; Open the path for reading under the first one's handle.
    (call $open
      (i32.load (i32.load (i32.const 16)))
      (i32.const 0)
      (local.get $path) (local.get $length)
      (i32.const 0)
      (i32.const 1)
      (i32.const 32))
    (if (i32.load8_u (i32.const 32))
      (then (return
        (i64.sub (i64.const -2) (i64.extend_i32_u (i32.load8_u (i32.const 36)))))))

    ;; Read it: the bytes' length lands at 56.
    (call $read (i32.load (i32.const 36)) (i64.const 4096) (i64.const 0) (i32.const 48))
    (if (i32.load8_u (i32.const 48))
      (then (return
        (i64.sub (i64.const -2) (i64.extend_i32_u (i32.load8_u (i32.const 52)))))))
    (i64.extend_i32_u (i32.load (i32.const 56)))))
"#;

    /// `error-code`'s `not-permitted`, which is what a path out of a granted
    /// directory is refused as.
    const NOT_PERMITTED: i64 = 31;

    fn assembled(wat: &str) -> Vec<u8> {
        wat::parse_str(wat).expect("the fixture should assemble")
    }

    /// The reader, made into a component against its WIT.
    fn reader() -> Vec<u8> {
        let mut resolve = wit_parser::Resolve::default();
        resolve
            .push_str("filesystem.wit", FILESYSTEM)
            .expect("the WASI slice should parse");
        let package = resolve
            .push_str("reader.wit", READER_WORLD)
            .expect("the reader's world should parse");
        let world = resolve
            .select_world(&[package], Some("reader"))
            .expect("the reader's world should be there");

        let mut module = assembled(READER);
        wit_component::embed_component_metadata(
            &mut module,
            &resolve,
            world,
            wit_component::StringEncoding::UTF8,
            false,
        )
        .expect("the reader's world should embed");

        wit_component::ComponentEncoder::default()
            .module(&module)
            .expect("the reader should be a module wit-component reads")
            .validate(true)
            .encode()
            .expect("the reader should encode as a component")
    }

    /// A component exporting the `agent` world, made from `wit/` itself by
    /// wit-component: each export traps if it is called, which nothing here
    /// does — what a component providing an agent is checked for at load is
    /// that it has them.
    fn exporting_an_agent() -> Vec<u8> {
        let mut resolve = wit_parser::Resolve::default();
        let (package, _) = resolve
            .push_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("wit"))
            .expect("the plugin WIT should parse");
        let world = resolve
            .select_world(&[package], Some("agent"))
            .expect("the agent world should be there");

        let mut module =
            wit_component::dummy_module(&resolve, world, wit_parser::ManglingAndAbi::Standard32);
        wit_component::embed_component_metadata(
            &mut module,
            &resolve,
            world,
            wit_component::StringEncoding::UTF8,
            false,
        )
        .expect("the agent world should embed");

        wit_component::ComponentEncoder::default()
            .module(&module)
            .expect("the dummy should be a module wit-component reads")
            .validate(true)
            .encode()
            .expect("the dummy should encode as a component")
    }

    /// The agent manifest of the grammar's tests, its component `bytes`.
    async fn load_agent(bytes: &[u8]) -> Result<Option<Loaded>, Trouble> {
        let files: &[(&str, &[u8])] = &[
            ("mark.svg", b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
            ("agent.wasm", bytes),
        ];
        let manifest = Manifest::parse(
            crate::plugins::manifest::agent::tests::AGENT,
            Files::Embedded(files),
            crate::platform::Platform::HERE,
        )
        .expect("the agent manifest should be read");

        load(Files::Embedded(files), &manifest, None).await
    }

    #[tokio::test]
    async fn a_component_exporting_an_agent_loads_for_an_agent() {
        let loaded = load_agent(&exporting_an_agent()).await;

        assert!(matches!(loaded, Ok(Some(_))), "{:?}", loaded.err());
    }

    /// A plugin read again keeps the harness already standing only where its
    /// component is the same: an **Update** that changed nothing but the
    /// component stands up a new one, running the new code.
    #[tokio::test]
    async fn a_harness_read_again_with_another_component_is_replaced() {
        let agent = Manifest::parse(
            crate::plugins::manifest::agent::tests::AGENT,
            Files::Embedded(&[("mark.svg", b"<svg/>"), ("agent.wasm", b"")]),
            crate::platform::Platform::HERE,
        )
        .expect("the agent manifest should be read")
        .provides
        .iter()
        .find_map(|provision| provision.agent().cloned())
        .expect("it provides an agent");
        let uuid = "3a7d1c52-0e8b-4f6a-9d21-7b5c4e8f0a13";
        let standing = |bytes: Vec<u8>| {
            let agent = agent.clone();
            async move {
                let loaded = load_agent(&bytes).await.unwrap().unwrap();
                let id = crate::harness::plugged(uuid, &agent, "<svg/>".to_owned(), loaded);
                crate::harness::of(id).expect("it is stood up")
                    as *const dyn crate::harness::Harness as *const ()
            }
        };

        let first = standing(exporting_an_agent()).await;
        let same = standing(exporting_an_agent()).await;
        // The same component with a custom section on the end: other bytes,
        // the same exports.
        let mut changed = exporting_an_agent();
        changed.extend_from_slice(&[0, 5, 4, b'n', b'e', b'x', b't']);
        let updated = standing(changed).await;

        assert_eq!(first, same, "the same component keeps the harness standing");
        assert_ne!(first, updated, "another component replaces it");
    }

    /// A `write-configuration` that traps answers nothing, and the call after
    /// it is answered by a component started afresh rather than by the one
    /// that stopped, which would never be entered again.
    #[tokio::test]
    async fn a_harness_whose_configuration_trapped_configures_the_next_session() {
        use crate::harness::Harness as _;

        let stub = std::fs::read(env!("VERKSTEAD_STUB_HARNESS_WASM")).unwrap();
        let loaded = load_agent(&stub).await.unwrap().unwrap();
        let agent = Manifest::parse(
            crate::plugins::manifest::agent::tests::AGENT,
            Files::Embedded(&[("mark.svg", b"<svg/>"), ("agent.wasm", b"")]),
            crate::platform::Platform::HERE,
        )
        .expect("the agent manifest should be read")
        .provides
        .iter()
        .find_map(|provision| provision.agent().cloned())
        .expect("it provides an agent");
        let harness = crate::harness::plugged::Plugged::new(
            crate::store::AgentType::read("6c0e2f4a-8b1d-4e7a-a3c5-9f2d1b7e4c80"),
            agent,
            "<svg/>".to_owned(),
            loaded,
        );
        let settings = |found: &[u8]| {
            harness
                .configured(vec![Some(found.to_vec()), None], &[], None, None)
                .into_iter()
                .find(|(path, _)| path == Path::new("settings.json"))
                .map(|(_, contents)| contents)
        };

        assert_eq!(
            settings(br#"{"trap":true}"#),
            None,
            "a trap answers nothing"
        );
        assert_eq!(
            settings(br#"{"model":"large"}"#).as_deref(),
            Some(&serde_json::to_vec_pretty(&serde_json::json!({ "model": "large" })).unwrap()[..]),
            "the next call is answered"
        );
    }

    /// An account's paths after its directory are given to a session too: a
    /// file joined as it is, and a directory built in the root as the first
    /// is — its login joined, its memory joined or made empty of its own by
    /// the switch, and its configuration copied in with the account's own MCP
    /// servers taken out.
    #[tokio::test]
    async fn every_path_of_a_plugin_account_is_given_to_a_session() {
        use crate::sandbox::root::Root;

        let stub = std::fs::read(env!("VERKSTEAD_STUB_HARNESS_WASM")).unwrap();
        let loaded = load_agent(&stub).await.unwrap().unwrap();
        let yaml = crate::plugins::manifest::agent::tests::AGENT.replace(
            "      - key: file\n        label: Settings file\n",
            "      - key: shared\n        label: Shared directory\n        kind: directory\n        \
             mounted: .config/stub\n        allowlist: [prefs.json]\n        credentials: \
             [token]\n        memory: [notes]\n      - key: file\n        label: Settings file\n",
        );
        let agent = Manifest::parse(
            &yaml,
            Files::Embedded(&[("mark.svg", b"<svg/>"), ("agent.wasm", b"")]),
            crate::platform::Platform::HERE,
        )
        .expect("the agent manifest should be read")
        .provides
        .iter()
        .find_map(|provision| provision.agent().cloned())
        .expect("it provides an agent");
        let id = crate::harness::plugged(
            "5e1f9c37-2a8d-4b60-8e4c-d3f7a1b9c205",
            &agent,
            "<svg/>".to_owned(),
            loaded,
        );

        let host = tempfile::tempdir().unwrap();
        let (dir, shared, file) = (
            host.path().join("dir"),
            host.path().join("shared"),
            host.path().join("stub.json"),
        );
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&shared).unwrap();
        std::fs::write(shared.join("token"), "secret").unwrap();
        std::fs::write(
            shared.join("prefs.json"),
            r#"{"tone":"dry","mcpServers":{"own":{"url":"http://own"}}}"#,
        )
        .unwrap();
        std::fs::write(&file, "{}").unwrap();
        let account = crate::store::Account::new(
            id,
            [
                ("dir", dir.clone()),
                ("shared", shared.clone()),
                ("file", file.clone()),
            ],
        );

        let root = Root::of(
            &account,
            crate::platform::Platform::HERE,
            host.path(),
            host.path(),
        )
        .expect("the harness is stood up");
        root.made_in_account().unwrap();
        let (built, inside) = (Path::new("/built"), Path::new("/home"));

        assert_eq!(root.built(), [".stub", ".config/stub"]);
        let joined = root.joined(inside);
        for (from, to) in [
            (shared.join("token"), "/home/.config/stub/token"),
            (shared.join("notes"), "/home/.config/stub/notes"),
            (file.clone(), "/home/.stub.json"),
        ] {
            assert!(
                joined.contains(&(from.clone(), PathBuf::from(to))),
                "{from:?}: {joined:?}"
            );
        }
        assert!(
            shared.join("notes").is_dir(),
            "its memory is made to be joined"
        );

        let prefs = root
            .written(built, &[], None, None)
            .into_iter()
            .find(|(path, _)| path == Path::new("/built/.config/stub/prefs.json"))
            .map(|(_, contents)| serde_json::from_slice::<serde_json::Value>(&contents).unwrap());
        assert_eq!(prefs, Some(serde_json::json!({ "tone": "dry" })));

        let unshared = root.remembering(false);
        assert!(
            unshared
                .unshared_in(built)
                .contains(&PathBuf::from("/built/.config/stub/notes")),
            "a root sharing no memory makes the directory's own"
        );
        assert!(
            !unshared
                .joined(inside)
                .iter()
                .any(|(from, _)| from == &shared.join("notes")),
            "and joins none of the account's"
        );
    }

    #[tokio::test]
    async fn a_component_exporting_nothing_is_refused_for_an_agent() {
        let trouble = load_agent(&assembled(EMPTY))
            .await
            .err()
            .expect("an agent with none of its exports should not load");

        assert!(
            trouble
                .why
                .starts_with("The component provides an agent and doesn't export what one needs"),
            "{trouble}"
        );
    }

    async fn read(loaded: &mut Loaded, path: &str) -> i64 {
        let read = loaded
            .instance
            .get_typed_func::<(&str,), (i64,)>(&mut loaded.store, "read")
            .expect("the reader exports `read`");
        let (answer,) = read
            .call_async(&mut loaded.store, (path,))
            .await
            .expect("`read` should answer");
        answer
    }

    /// A directory holding `granted/secret` and `ungranted/secret` beside it.
    fn two_directories() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for side in ["granted", "ungranted"] {
            std::fs::create_dir(root.path().join(side)).unwrap();
            std::fs::write(root.path().join(side).join("secret"), side).unwrap();
        }
        root
    }

    fn granting(dir: &Path) -> Vec<Capability> {
        vec![Capability::Filesystem {
            path: dir.to_string_lossy().into_owned(),
            access: Access::ReadOnly,
        }]
    }

    /// The least that is an Activity, a core module: see the file.
    const ACTIVITY: &str = include_str!("../../tests/fixtures/activity.wat");

    /// [`ACTIVITY`], made into a component against `wit/plugin.wit`'s
    /// `activity` world.
    fn activity_component() -> Vec<u8> {
        let mut resolve = wit_parser::Resolve::default();
        let (package, _) = resolve
            .push_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("wit"))
            .expect("the plugin WIT should parse");
        let world = resolve
            .select_world(&[package], Some("activity"))
            .expect("the activity world should be there");

        let mut module = assembled(ACTIVITY);
        wit_component::embed_component_metadata(
            &mut module,
            &resolve,
            world,
            wit_component::StringEncoding::UTF8,
            false,
        )
        .expect("the activity world should embed");

        wit_component::ComponentEncoder::default()
            .module(&module)
            .expect("the activity should be a module wit-component reads")
            .validate(true)
            .encode()
            .expect("the activity should encode as a component")
    }

    /// An Activity named `Rounds` whose component is `bytes`.
    fn checking(bytes: Vec<u8>) -> Result<(), Trouble> {
        let bytes: &'static [u8] = bytes.leak();
        let files: &'static [(&'static str, &'static [u8])] =
            Vec::from([("rounds.wasm", bytes)]).leak();
        checked(
            Files::Embedded(files),
            &Activity {
                id: "rounds".to_owned(),
                name: "Rounds".to_owned(),
                component: PathBuf::from("rounds.wasm"),
                outcomes: vec!["committed".to_owned()],
                skills: Vec::new(),
            },
        )
    }

    #[test]
    fn a_component_exporting_the_activity_world_passes() {
        assert_eq!(checking(activity_component()), Ok(()));
    }

    #[test]
    fn a_component_lacking_the_activity_worlds_exports_is_trouble() {
        let trouble = checking(assembled(EMPTY)).expect_err("an empty component is no Activity");

        assert!(
            trouble.why.starts_with(
                "The component for Rounds isn't written against Verkstead's activity world"
            ),
            "{trouble}"
        );
    }

    #[test]
    fn an_activity_importing_what_isnt_provided_is_trouble() {
        let trouble = checking(assembled(r#"(component (import "nowhere" (func)))"#))
            .expect_err("an unsatisfied import should not load");

        assert!(
            trouble
                .why
                .starts_with("The component for Rounds needs something Verkstead doesn't provide"),
            "{trouble}"
        );
    }

    #[tokio::test]
    async fn a_component_exporting_nothing_loads() {
        let loaded = instantiate(&assembled(EMPTY), &[], None).await;

        assert!(loaded.is_ok(), "{:?}", loaded.err());
    }

    #[tokio::test]
    async fn a_granted_path_can_be_read() {
        let root = two_directories();
        let capabilities = granting(&root.path().join("granted"));

        let mut loaded = instantiate(&reader(), &capabilities, None)
            .await
            .expect("the reader should load");

        assert_eq!(read(&mut loaded, "secret").await, "granted".len() as i64);
    }

    #[tokio::test]
    async fn a_path_outside_what_was_granted_cannot_be_read() {
        let root = two_directories();
        let capabilities = granting(&root.path().join("granted"));

        let mut loaded = instantiate(&reader(), &capabilities, None)
            .await
            .expect("the reader should load");

        assert_eq!(
            read(&mut loaded, "../ungranted/secret").await,
            -2 - NOT_PERMITTED
        );
        let absolute = root.path().join("ungranted").join("secret");
        assert!(read(&mut loaded, &absolute.to_string_lossy()).await < 0);
    }

    #[tokio::test]
    async fn a_component_granted_nothing_has_no_directory_at_all() {
        let mut loaded = instantiate(&reader(), &[], None)
            .await
            .expect("the reader should load");

        assert_eq!(read(&mut loaded, "secret").await, -1);
    }

    #[test]
    fn a_tilde_is_the_home_directory() {
        let home = Path::new("/home/ada");

        assert_eq!(
            expanded("~/.config/glab", Some(home)),
            home.join(".config/glab")
        );
        assert_eq!(expanded("/etc/glab", Some(home)), Path::new("/etc/glab"));
        assert_eq!(expanded("~/.config", None), Path::new("~/.config"));
    }

    #[tokio::test]
    async fn a_component_that_traps_while_starting_is_trouble() {
        let trouble = instantiate(&assembled(TRAPS), &[], None)
            .await
            .err()
            .expect("a trap at instantiation should not load");

        assert_eq!(
            trouble.why,
            "The component stopped while it was starting: \
             wasm trap: wasm `unreachable` instruction executed."
        );
    }

    #[tokio::test]
    async fn a_component_that_never_finishes_starting_is_stopped_and_is_trouble() {
        let trouble = started_within(
            &assembled(SPINS),
            &[],
            None,
            Redirect::none(),
            Duration::from_secs(2),
        )
        .await
        .err()
        .expect("a start that never finishes should not load");

        assert_eq!(
            trouble.why,
            "The component didn't finish starting within 2 seconds, so it was stopped."
        );
    }

    #[tokio::test]
    async fn a_component_that_started_has_no_deadline_left() {
        let root = two_directories();
        let capabilities = granting(&root.path().join("granted"));
        let mut loaded = started_within(
            &reader(),
            &capabilities,
            None,
            Redirect::none(),
            Duration::from_millis(200),
        )
        .await
        .expect("the reader should load");

        std::thread::sleep(Duration::from_millis(500));

        assert_eq!(read(&mut loaded, "secret").await, "granted".len() as i64);
    }

    #[tokio::test]
    async fn a_component_importing_what_isnt_provided_is_trouble() {
        let bytes = assembled(r#"(component (import "nowhere" (func)))"#);

        let trouble = instantiate(&bytes, &[], None)
            .await
            .err()
            .expect("an unsatisfied import should not load");

        assert!(
            trouble
                .why
                .starts_with("The component needs something Verkstead doesn't provide"),
            "{trouble}"
        );
    }

    #[tokio::test]
    async fn bytes_that_are_not_a_component_are_trouble() {
        let trouble = instantiate(b"not wasm", &[], None)
            .await
            .err()
            .expect("garbage should not load");

        assert!(trouble.why.starts_with("The component isn't"), "{trouble}");
    }

    #[tokio::test]
    async fn a_request_to_a_host_not_granted_is_refused() {
        let mut outbound = Outbound {
            hosts: vec!["gitlab.com".to_owned()],
            ..Outbound::default()
        };
        let request = http::Request::builder()
            .uri("https://example.com/")
            .body(Default::default())
            .unwrap();

        let sent =
            Box::into_pin(outbound.send_request(request, None, Box::new(async { Ok(()) }))).await;

        assert!(
            matches!(sent, Err(wasmtime_wasi_http::Error::HttpRequestDenied)),
            "{:?}",
            sent.err()
        );
    }

    #[test]
    fn only_a_named_host_is_permitted() {
        let outbound = Outbound {
            hosts: vec!["gitlab.com".to_owned()],
            ..Outbound::default()
        };

        assert!(outbound.permits(Some("gitlab.com")));
        assert!(outbound.permits(Some("GitLab.com")));
        assert!(!outbound.permits(Some("gitlab.com.evil.example")));
        assert!(!outbound.permits(Some("api.gitlab.com")));
        assert!(!outbound.permits(None));
    }
}

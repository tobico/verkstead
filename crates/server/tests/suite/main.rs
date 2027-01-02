//! The server's tests, as one test binary rather than one per file.
//!
//! A test binary is a link, and on Windows a link of the server and everything
//! under it is most of what building a test costs — so the files are modules of
//! this one, and each is the suite it was when it was a binary of its own. One
//! suite is run by its module's name: `cargo test -p verkstead-server --test
//! suite -- conversations::`.
//!
//! **Seven stay out**, each a test binary of its own beside this one:
//! `per_user_path`, `servers_path`, `session_path` and `vendor_installers` move
//! `HOME` and `PATH` on the process and look again, `advertising_opt_out` and
//! `update_opt_out` set and clear an opt-out variable, and `withdrawing` raises
//! `SIGTERM` at the process it is in. What makes each of them safe is being the
//! only test in its process, which a module of this one would not be — every
//! file here runs on threads of the one process under `cargo test`, beside
//! every other.
//!
//! Five modules are not suites: `fixture_repositories` is the git repository a
//! test copies rather than makes, for the suites that can reach it, `pace` is
//! the one ruler the suites judged on wall clock stretch their waits by,
//! `stub_harness` is the harness plugin the suites install to launch a session
//! on one, `session_home` is what a session's HOME holds that is a fact about
//! this machine, asked by every suite that lists one and on every platform they
//! run on, and `opencode_login` is the login a sandbox test lends and the
//! stand-in that lends it, asked by `sandbox` and `sandbox_macos` alike.
//!
//! The last two are each here because of the same build failure: a suite of one
//! platform cannot see what a suite of another keeps, and on the platform that
//! cannot the cost is not a red test but a suite that will not compile.

mod account_windows;
mod accounts;
mod adding;
mod advertised;
mod advertising;
mod annex_forward;
mod announcing;
mod asking;
mod attaching;
mod bridging;
mod browsing;
mod conversations;
mod device;
mod devices;
mod dialling;
mod discovering;
mod exchange;
mod files;
mod fixture_repositories;
mod freshness;
mod installing;
mod joining;
mod kept;
mod logins;
mod logins_windows;
mod matching;
mod member_updates;
mod merging;
mod models;
mod news;
mod notices;
mod nudges;
mod onboarding;
mod opencode_login;
mod pace;
mod package_stores;
mod peer;
mod pictures;
mod pipe_windows;
mod plugins;
mod ports;
mod preflight;
mod probing;
mod processes;
mod profiles;
mod push_delivery;
mod relayed;
mod relaying;
mod releases;
mod remote;
mod renewing;
mod replicated_profiles;
mod replicating;
mod repos;
mod responses;
mod sandbox;
mod sandbox_macos;
mod sandbox_windows;
mod screen;
mod session_home;
mod sessions;
mod sessions_windows;
mod sets;
mod settings;
mod sharing;
mod skeleton;
mod stub_harness;
mod terminal;
mod terminal_windows;
mod transcripts;
mod transfer;
mod ui_api;
mod ui_content;
mod unlinking;
mod updates;
mod viewer;
mod watching;
mod workbench_key;

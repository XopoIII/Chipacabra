//! Core domain logic for chipacabra.
//!
//! The crate is UI-agnostic: it scans the machine, matches installed software to
//! update providers and produces an update plan. Frontends (CLI, TUI, GUI) only
//! render the results and send commands back.

pub mod associations;
pub mod aur;
pub mod automation;
pub mod autostart;
pub mod blockers;
pub mod brand;
pub mod cache;
pub mod cancel;
pub(crate) mod cli;
pub mod config;
pub mod deep_link;
pub mod doctor;
pub mod download;
pub(crate) mod ecosystems;
pub mod elevate;
pub mod gist_sync;
pub mod github_auth;
pub mod github_device;
pub mod gui_settings;
pub mod guidance;
pub mod i18n;
pub mod icon;
pub mod journal;
pub mod leftovers;
#[cfg(target_os = "linux")]
pub mod linux_privilege;
#[cfg(target_os = "macos")]
pub(crate) mod macos_apps;
pub mod maintenance;
pub mod matching;
pub mod model;
pub mod network;
pub mod oplog;
pub mod ops;
pub mod osv;
pub mod policy;
pub mod portability;
#[cfg(target_os = "macos")]
pub mod privilege;
pub mod process_env;
pub mod progress;
pub mod providers;
pub mod quarantine;
pub mod scan;
pub mod self_update;
pub mod state;
pub mod storage;
pub mod sync;
pub(crate) mod system;
pub mod text;
pub mod timeouts;
pub mod trust;
pub mod unattended;
pub mod uninstall;
pub mod verify;
pub mod version;
#[cfg(windows)]
pub mod wsl;

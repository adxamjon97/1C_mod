//! The launcher's core: the user's infobase list (`ibases.v8i`), installed 1C platforms,
//! and the command lines and environment that start them.

mod ibases;
mod info;
mod launch;
mod platform;

pub use ibases::{Infobase, connect_string, default_ibases, parse_ibases, save_infobase};
pub use info::{
    ConfigSummary, FileFacts, cache_dir, config_summary, file_facts, ibcmd, inspect_file_base,
};
pub use launch::{
    LOOKS, Look, Mode, WINDOW_MODES, build_command, create_file_infobase, gl_env, look_env, spawn,
    taxi_kiosk, v8dark, window_mode, with_window_mode,
};
pub use platform::{Platform, Version, default_roots, find_platforms, pick_platform};

/// Errors are messages for the person: what is wrong and with which value.
pub type Result<T> = std::result::Result<T, String>;

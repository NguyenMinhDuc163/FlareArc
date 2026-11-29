//! Pure business logic. No I/O, no credentials, compiled for both native and WASM.

pub mod deploy;
pub mod diagnose;
pub mod dns;
pub mod ingress;
pub mod install;
pub mod preflight;
pub mod redirect;
pub mod selectors;
pub mod validate;
pub mod zonematch;

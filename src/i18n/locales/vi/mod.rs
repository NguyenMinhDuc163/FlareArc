//! VI catalogue. One file per area; keys are prefixed with the area name.

mod common;
mod login;
mod overview;
mod tunnels;
mod access;
mod dns;
mod rules;
mod deploy;
mod ssh;
mod settings;
mod checks;
mod srv_core;
mod srv_tunnels;
mod srv_access;
mod srv_dns;
mod srv_deploy;
mod srv_checks;

use super::Entries;

pub const ALL: &[Entries] = &[
    common::ENTRIES,
    login::ENTRIES,
    overview::ENTRIES,
    tunnels::ENTRIES,
    access::ENTRIES,
    dns::ENTRIES,
    rules::ENTRIES,
    deploy::ENTRIES,
    ssh::ENTRIES,
    settings::ENTRIES,
    checks::ENTRIES,
    srv_core::ENTRIES,
    srv_tunnels::ENTRIES,
    srv_access::ENTRIES,
    srv_dns::ENTRIES,
    srv_deploy::ENTRIES,
    srv_checks::ENTRIES,
];


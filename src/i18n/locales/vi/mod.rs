//! VI catalogue. One file per area; keys are prefixed with the area name.

mod access;
mod checks;
mod cloud_deploy;
mod common;
mod databases;
mod deploy;
mod dns;
mod drive;
mod help;
mod interactive;
mod login;
mod mail;
mod mcp;
mod onboarding;
mod overview;
mod remote_access;
mod rules;
mod settings;
mod setup;
mod srv_access;
mod srv_checks;
mod srv_core;
mod srv_deploy;
mod srv_dns;
mod srv_remote;
mod srv_tunnels;
mod ssh;
mod tunnels;
mod workspace;

use super::Entries;

pub const ALL: &[Entries] = &[
    common::ENTRIES,
    cloud_deploy::ENTRIES,
    databases::ENTRIES,
    login::ENTRIES,
    overview::ENTRIES,
    onboarding::ENTRIES,
    help::ENTRIES,
    interactive::ENTRIES,
    setup::ENTRIES,
    mcp::ENTRIES,
    tunnels::ENTRIES,
    workspace::ENTRIES,
    access::ENTRIES,
    dns::ENTRIES,
    drive::ENTRIES,
    rules::ENTRIES,
    remote_access::ENTRIES,
    deploy::ENTRIES,
    ssh::ENTRIES,
    settings::ENTRIES,
    checks::ENTRIES,
    mail::ENTRIES,
    srv_core::ENTRIES,
    srv_tunnels::ENTRIES,
    srv_access::ENTRIES,
    srv_dns::ENTRIES,
    srv_remote::ENTRIES,
    srv_deploy::ENTRIES,
    srv_checks::ENTRIES,
];

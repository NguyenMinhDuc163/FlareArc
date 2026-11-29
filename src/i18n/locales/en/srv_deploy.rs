use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("srv.deploy.choose_zone", r##"Choose a zone."##),
    (
        "srv.deploy.fix_checks",
        r##"Fix the checks marked red, then deploy again."##,
    ),
    (
        "srv.deploy.not_zone",
        r##"{host} is not inside the zone {zone}."##,
    ),
    (
        "srv.deploy.protocol",
        r##"Choose a protocol: http, https, ssh, rdp, tcp or vnc."##,
    ),
    (
        "srv.deploy.pick_tunnel",
        r##"Pick a tunnel or name a new one."##,
    ),
    (
        "srv.deploy.need_allow",
        r##"Protected services need at least one allowed email, domain or existing policy."##,
    ),
    (
        "srv.deploy.browser_proto",
        r##"Browser access is available for SSH and VNC origins."##,
    ),
    (
        "srv.deploy.browser_protect",
        r##"Browser access needs Access protection."##,
    ),
    ("srv.deploy.step_tunnel", r##"Create tunnel"##),
    ("srv.deploy.step_access", r##"Protect with Access"##),
    ("srv.deploy.step_ingress", r##"Route hostname to origin"##),
    ("srv.deploy.step_dns", r##"Publish DNS record"##),
    (
        "srv.deploy.not_run",
        r##"Not run because "{step}" failed."##,
    ),
    (
        "srv.deploy.local_tunnel",
        r##"That tunnel is managed locally. Pick a remotely managed tunnel or create a new one."##,
    ),
    (
        "srv.deploy.dns_blocked",
        r##"{host} already has a {rtype} record. Remove it first; a CNAME cannot share a name."##,
    ),
    (
        "srv.deploy.dns_conflict",
        r##"{host} already has a CNAME pointing to {content}. Enable "replace the existing record" to repoint it."##,
    ),
    (
        "srv.deploy.dns_exists",
        r##"{host} already has a {rtype} record. Enable "replace the existing record" for CNAMEs, or remove it first."##,
    ),
    (
        "srv.deploy.app_exists",
        r##"An Access application ("{name}") already covers {host}. Edit it under Applications instead."##,
    ),
    ("srv.deploy.tunnel_created", r##"Created "{name}""##),
    (
        "srv.deploy.app_created",
        r##"Access application "{name}" created"##,
    ),
    (
        "srv.deploy.already_routed",
        r##"Already routed to this origin"##,
    ),
    (
        "srv.deploy.route_exists",
        r##"{host} already routes to {service}. Edit it under Tunnels instead."##,
    ),
    ("srv.deploy.dns_created", r##"DNS record created"##),
    ("srv.deploy.dns_updated", r##"DNS record updated"##),
    ("srv.deploy.dns_unchanged", r##"DNS record unchanged"##),
    ("srv.deploy.dns_skipped", r##"DNS record skipped"##),
    ("srv.ssh.enter_user", r##"Enter a username."##),
    ("srv.ssh.enter_pass", r##"Enter a password."##),
    ("srv.ssh.paste_key", r##"Paste a private key."##),
    (
        "srv.ssh.confirm_key",
        r##"Confirm the host key to continue."##,
    ),
    (
        "srv.ssh.load_failed",
        r##"The terminal could not be loaded."##,
    ),
    ("srv.ssh.bad_request", r##"Bad request."##),
    ("srv.ssh.unreachable", r##"Could not reach the server."##),
    ("srv.ssh.conn_closed", r##"Connection closed"##),
    ("srv.ssh.disconnected_cap", r##"Disconnected"##),
    ("srv.ssh.too_large", r##"Message too large."##),
    ("srv.ssh.malformed", r##"Malformed message."##),
    ("srv.ssh.size_range", r##"Terminal size is out of range."##),
    (
        "srv.ssh.user_chars",
        r##"Username may contain letters, digits and _ - . @ only."##,
    ),
    ("srv.ssh.resolve", r##"Could not resolve {host}."##),
    (
        "srv.ssh.blocked_loopback",
        r##"{host} resolves to an address that is blocked: loopback addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_linklocal_meta",
        r##"{host} resolves to an address that is blocked: link-local and metadata addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_unspecified",
        r##"{host} resolves to an address that is blocked: unspecified addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_multicast",
        r##"{host} resolves to an address that is blocked: multicast and broadcast addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_cloudmeta",
        r##"{host} resolves to an address that is blocked: cloud metadata addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_unspec_multi",
        r##"{host} resolves to an address that is blocked: unspecified and multicast addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_linklocal",
        r##"{host} resolves to an address that is blocked: link-local addresses are not allowed."##,
    ),
    (
        "srv.ssh.blocked_none",
        r##"{host} resolves to an address that is blocked: no usable address."##,
    ),
    ("srv.ssh.limit", r##"The server is at its terminal limit."##),
    (
        "srv.ssh.expected_connect",
        r##"Expected a connect request."##,
    ),
    (
        "srv.ssh.forbidden",
        r##"That target is not available for this account."##,
    ),
    (
        "srv.ssh.hostkey_mismatch",
        r##"The host key does not match known_hosts. Connection refused."##,
    ),
    (
        "srv.ssh.hostkey_unsupported",
        r##"Host certificates are not supported."##,
    ),
    ("srv.ssh.timeout", r##"Connection timed out."##),
    (
        "srv.ssh.connect_failed",
        r##"Could not connect to the SSH server."##,
    ),
    (
        "srv.ssh.key_unreadable",
        r##"That private key could not be read. Check the passphrase and format."##,
    ),
    (
        "srv.ssh.rejected",
        r##"The server rejected those credentials."##,
    ),
    ("srv.ssh.auth_failed", r##"Authentication failed."##),
    ("srv.ssh.no_session", r##"Could not open a session."##),
    ("srv.ssh.no_shell", r##"The server refused a shell."##),
    ("srv.ssh.r_time", r##"session time limit reached"##),
    ("srv.ssh.r_idle", r##"idle timeout"##),
    ("srv.ssh.r_frame", r##"frame too large"##),
    ("srv.ssh.r_lost", r##"connection lost"##),
    ("srv.ssh.r_disconnected", r##"disconnected"##),
    ("srv.ssh.r_protocol", r##"protocol error"##),
    ("srv.ssh.r_browser", r##"browser closed"##),
    ("srv.ssh.r_remote", r##"remote closed"##),
];

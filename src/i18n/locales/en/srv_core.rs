use crate::i18n::locales::Entries;

// Messages the server and the shared validators write in English. The English text is also the
// pattern that maps them to the active language.
pub const ENTRIES: Entries = &[
    ("srv.core.network", "Network error: {m}"),
    ("srv.core.session_store", "Session store error."),
    ("srv.core.session_id", "Session id missing."),
    (
        "srv.core.renew",
        "Could not renew the Cloudflare authorization. Try again in a moment.",
    ),
    ("srv.core.state", "Server state is not available."),
    (
        "srv.core.stale_page",
        "The page is out of date. Reload and try again.",
    ),
    (
        "srv.core.account_not_covered",
        "This account is not covered by your Cloudflare authorization.",
    ),
    (
        "srv.core.zone_not_in_account",
        "That zone does not belong to the selected account.",
    ),
    (
        "srv.core.unexpected_shape",
        "Unexpected response shape from Cloudflare: {e}",
    ),
    (
        "srv.core.no_permission",
        "Your authorization does not include this permission. Reconnect to grant it.",
    ),
    ("srv.core.resource_not_found", "Resource not found."),
    (
        "srv.core.conflict",
        "Conflicts with existing configuration.",
    ),
    ("srv.core.http_status", "Cloudflare returned HTTP {s}."),
    (
        "srv.core.unreadable",
        "Cloudflare returned an unreadable response (HTTP {status}).",
    ),
    ("srv.core.timeout", "Cloudflare did not answer in time."),
    ("srv.core.unreachable", "Could not reach Cloudflare."),
    ("srv.core.cut_off", "Cloudflare response was cut off."),
    ("srv.core.hostname_required", "Hostname is required."),
    (
        "srv.core.hostname_long",
        "Hostname is longer than 253 characters.",
    ),
    (
        "srv.core.hostname_full",
        "Use a full hostname such as app.example.com.",
    ),
    (
        "srv.core.hostname_label",
        "\"{label}\" is not a valid hostname label.",
    ),
    ("srv.core.port_range", "Port must be between 1 and 65535."),
    ("srv.core.ipv4", "\"{ip}\" is not a valid IPv4 address."),
    ("srv.core.ipv6", "\"{ip}\" is not a valid IPv6 address."),
    ("srv.core.ip", "\"{ip}\" is not a valid IP address."),
    ("srv.core.prefix_number", "Prefix length must be a number."),
    (
        "srv.core.prefix_max",
        "Prefix length must be at most {max}.",
    ),
    (
        "srv.core.url_scheme",
        "Destination must start with http:// or https://.",
    ),
    ("srv.core.url_host", "Destination URL has no host."),
    (
        "srv.core.url_chars",
        "Destination URL must not contain spaces or control characters.",
    ),
];

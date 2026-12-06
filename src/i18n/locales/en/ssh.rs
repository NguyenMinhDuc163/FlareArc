use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("ssh.title", r##"SSH"##),
    (
        "ssh.sub",
        r##"A terminal in your browser for the hosts your operator approved. Credentials go straight to the SSH server and are never stored."##,
    ),
    (
        "ssh.none_title",
        r##"No SSH target is enabled for this account"##,
    ),
    (
        "ssh.none_body",
        r##"The integrated terminal only connects to hosts the server operator lists in SSH_ALLOWED_TARGETS for your Cloudflare account. Nothing is open by default, and you cannot add a host from the browser. If you run this server yourself, see the README, section Web SSH."##,
    ),
    ("ssh.browser_title", r##"Cloudflare browser SSH"##),
    ("ssh.browser_none_title", r##"No browser SSH applications"##),
    (
        "ssh.browser_none_body",
        r##"Create an Access application of type SSH and Cloudflare serves a terminal at its hostname, with no connector on your side beyond the tunnel."##,
    ),
    ("ssh.add_app", r##"Add an SSH application"##),
    ("ssh.open_browser", r##"Open browser SSH"##),
    ("ssh.target", r##"Target"##),
    ("ssh.username", r##"Username"##),
    ("ssh.auth", r##"Authentication"##),
    ("ssh.password", r##"Password"##),
    ("ssh.private_key", r##"Private key"##),
    (
        "ssh.key_hint",
        r##"OpenSSH, PEM or PuTTY format. Used once, kept only in memory."##,
    ),
    ("ssh.passphrase", r##"Passphrase (if any)"##),
    ("ssh.disconnect", r##"Disconnect"##),
    ("ssh.connect", r##"Connect"##),
    (
        "ssh.hostkey_note",
        r##"The server checks the host key against its known_hosts file. A new host asks you to confirm its fingerprint, and a changed key is refused."##,
    ),
    ("ssh.terminal", r##"Terminal"##),
    ("ssh.st_connected", r##"Connected"##),
    ("ssh.st_connecting", r##"Connecting…"##),
    ("ssh.st_idle", r##"Not connected"##),
    ("ssh.copy_sel", r##"Copy selection"##),
    ("ssh.paste", r##"Paste"##),
    ("ssh.fullscreen", r##"Toggle full screen"##),
    ("ssh.trust_title", r##"Trust this host key?"##),
    ("ssh.trust_confirm", r##"Trust and connect"##),
    (
        "ssh.trust_body",
        r##"This host is not in the server's known_hosts. Compare the fingerprint with one you got from a trusted source, such as the host's console or your provisioning notes."##,
    ),
    (
        "ssh.trust_pin",
        r##"Only this connection is pinned. Add the key to known_hosts on the server to remember it."##,
    ),
    // Form validation error messages (previously hardcoded)
    ("ssh.err_username", r###"Enter a username."###),
    ("ssh.err_password", r###"Enter a password."###),
    ("ssh.err_key", r###"Paste a private key."###),
    (
        "ssh.terminal_error",
        r###"The terminal could not be loaded."###,
    ),
];

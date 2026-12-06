use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("deploy.title", r##"Quick Connect"##),
    (
        "deploy.sub",
        r##"Set up a Tunnel, Access, routes and DNS for remote access to your service."##,
    ),
    ("deploy.service", r##"Service name"##),
    ("deploy.tunnel", r##"Tunnel"##),
    ("deploy.tunnel_new", r##"Create a new tunnel"##),
    ("deploy.new_tunnel", r##"New tunnel name"##),
    ("deploy.hostname", r##"Hostname"##),
    (
        "deploy.hostname_hint",
        r##"The full address people will visit. The zone is found for you."##,
    ),
    ("deploy.protocol", r##"Protocol"##),
    ("deploy.origin_host", r##"Origin host or IP"##),
    ("deploy.origin_port", r##"Origin port"##),
    (
        "deploy.self_signed",
        r##"Origin uses a self-signed certificate"##,
    ),
    ("deploy.protect", r##"Protect with Cloudflare Access"##),
    (
        "deploy.public_warn",
        r##"Anyone on the internet can reach this hostname. Choose this only for services that are meant to be public."##,
    ),
    ("deploy.emails", r##"Allowed emails"##),
    (
        "deploy.emails_hint",
        r##"Separate with commas or new lines."##,
    ),
    ("deploy.domains", r##"Allowed email domains"##),
    ("deploy.domains_hint", r##"For example example.com"##),
    ("deploy.policies", r##"Also attach existing policies"##),
    (
        "deploy.no_policies",
        r##"No reusable policies in this account."##,
    ),
    ("deploy.session", r##"Session duration"##),
    ("deploy.dur.1h", r##"1 hour"##),
    ("deploy.dur.6h", r##"6 hours"##),
    ("deploy.dur.12h", r##"12 hours"##),
    ("deploy.dur.24h", r##"24 hours"##),
    ("deploy.dur.168h", r##"1 week"##),
    (
        "deploy.browser",
        r##"Open it in the browser (Access browser rendering)"##,
    ),
    (
        "deploy.replace_dns",
        r##"If the hostname already has a CNAME, replace it"##,
    ),
    ("deploy.deploy", r##"Set up connection"##),
    ("deploy.run_checks", r##"Run checks"##),
    ("deploy.plan", r##"What will happen"##),
    ("deploy.preflight_aria", r##"Preflight checks"##),
    ("deploy.result", r##"Result"##),
    ("deploy.badge_ok", r##"Connection configured"##),
    ("deploy.badge_stopped", r##"Stopped"##),
    ("deploy.open", r##"Open {host}"##),
    (
        "deploy.not_rolled_back",
        r##"Nothing that already worked was rolled back and nothing that existed before was removed. Fix the failed step and press Set up connection again; steps that already match are recognised."##,
    ),
    (
        "deploy.no_connector",
        r##"This tunnel is new and has no connector yet. Open Tunnels, choose it and use the Install tab to run cloudflared."##,
    ),
    ("deploy.go_tunnels", r##"Go to Tunnels"##),
    ("deploy.deployed", r##"Connection configured"##),
    (
        "deploy.stopped_toast",
        r##"Connection setup stopped part way. See the steps below."##,
    ),
    ("deploy.tag.create", r##"Create"##),
    ("deploy.tag.attach", r##"Attach"##),
    ("deploy.tag.skip", r##"Skip"##),
    ("deploy.tag.route", r##"Route"##),
    ("deploy.tag.dns", r##"DNS"##),
    ("deploy.pv.tunnel_new", r##"A new tunnel (name it above)"##),
    ("deploy.pv.tunnel", r##"Tunnel "{name}""##),
    (
        "deploy.pv.policy",
        r##"Access policy "{name} allow list" ({emails} emails, {domains} domains)"##,
    ),
    ("deploy.pv.attach.one", r##"{n} existing policy"##),
    ("deploy.pv.attach.other", r##"{n} existing policies"##),
    (
        "deploy.pv.app",
        r##"Access application for {host} ({kind})"##,
    ),
    ("deploy.pv.kind_browser", r##"{proto} in the browser"##),
    ("deploy.pv.kind_web", r##"web app"##),
    (
        "deploy.pv.public",
        r##"No Access protection: the hostname will be public"##,
    ),
    ("deploy.pv.route", r##"{host} to {origin}"##),
    ("deploy.pv.dns", r##"Proxied CNAME {host} to the tunnel"##),

    ("deploy.choose_zone", r###"Choose a zone."###),

    ("deploy.fix_checks", r###"Fix the checks marked red, then deploy again."###),

        ("deploy.err_email", r###"Must contain @"###),
];

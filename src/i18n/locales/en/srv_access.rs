use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("srv.access.path_spaces", "Path must not contain spaces."),
    ("srv.access.choose_type", "Choose Self-hosted, SSH or VNC."),
    ("srv.access.add_hostname", "Add at least one hostname."),
    (
        "srv.access.app_created_unexpected",
        "Application created, but the response was unexpected. Reload the list.",
    ),
    (
        "srv.access.app_saved_unexpected",
        "Application saved, but the response was unexpected. Reload the list.",
    ),
    (
        "srv.access.app_read_only",
        r#"Applications of type "{t}" are read-only here. Edit them in the Cloudflare dashboard."#,
    ),
    (
        "srv.access.policy_created_unexpected",
        "Policy created, but the response was unexpected.",
    ),
    (
        "srv.access.policy_saved_unexpected",
        "Policy saved, but the response was unexpected.",
    ),
    (
        "srv.access.app_name_required",
        "Application name is required.",
    ),
    (
        "srv.access.app_name_max",
        "Application name must be at most 100 characters.",
    ),
    (
        "srv.access.policy_name_required",
        "Policy name is required.",
    ),
    (
        "srv.access.policy_name_max",
        "Policy name must be at most 100 characters.",
    ),
    ("srv.access.group_required", "Group is required."),
    ("srv.access.token_required", "Service token is required."),
    (
        "srv.access.policy_bad_id",
        "Policy is not a valid Cloudflare id.",
    ),
    (
        "srv.access.app_bad_id",
        "Application is not a valid Cloudflare id.",
    ),
    (
        "srv.access.bad_email_domain",
        r#""{d}" is not a valid email domain."#,
    ),
    (
        "srv.access.country_code",
        "Country must be a two-letter code such as VN.",
    ),
    (
        "srv.access.choose_decision",
        "Choose Allow, Block, Bypass or Service Auth.",
    ),
    (
        "srv.access.need_include",
        "Add at least one Include rule. A policy without one matches nobody.",
    ),
    (
        "srv.access.service_auth_tokens_only",
        "Service Auth policies can only include service tokens.",
    ),
    (
        "srv.access.tokens_need_service_auth",
        "Service tokens belong in a Service Auth policy.",
    ),
    (
        "srv.access.open_needs_confirm",
        "This policy lets people in without identity checks. Confirm that you want it.",
    ),
];

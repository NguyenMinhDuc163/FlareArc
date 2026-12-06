use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    // ── Page head ──────────────────────────────────────────────────────────────
    ("cloud_deploy.title", "Pages · FlareArc"),
    ("cloud_deploy.page_heading", "Pages"),
    (
        "cloud_deploy.page_sub",
        "Build and run websites on your Cloudflare account. Cloudflare stays the source of truth.",
    ),
    ("cloud_deploy.new_project", "New project"),
    // ── List toolbar ───────────────────────────────────────────────────────────
    ("cloud_deploy.search", "Search projects"),
    ("cloud_deploy.filter_aria", "Filter projects"),
    ("cloud_deploy.filter_all", "All"),
    ("cloud_deploy.sort_aria", "Sort projects"),
    ("cloud_deploy.sort_updated", "Last deployed"),
    ("cloud_deploy.sort_name", "Name"),
    ("cloud_deploy.refresh_aria", "Refresh projects"),
    // ── Project list ───────────────────────────────────────────────────────────
    ("cloud_deploy.empty_title", "No deploy projects yet"),
    (
        "cloud_deploy.empty_body",
        "Import a Git repository or open the static upload guidance. Nothing is created until you confirm the provider configuration.",
    ),
    ("cloud_deploy.import_git", "Import Git repository"),
    ("cloud_deploy.upload_static", "Upload static files"),
    ("cloud_deploy.cf_managed", "Cloudflare-managed resource"),
    ("cloud_deploy.no_branch", "No Git branch"),
    ("cloud_deploy.no_deploy_time", "No deployment time"),
    ("cloud_deploy.open_prod_aria", "Open production site"),
    // suffix appended after the platform label: "{platform} unavailable"
    ("cloud_deploy.platform_unavailable", " unavailable"),
    // ── Import wizard ──────────────────────────────────────────────────────────
    ("cloud_deploy.back", "Back"),
    ("cloud_deploy.import_title", "Import Git repository"),
    (
        "cloud_deploy.import_sub",
        "Inspect configuration without cloning or executing repository code.",
    ),
    ("cloud_deploy.steps_aria", "Import progress"),
    ("cloud_deploy.step_repo", "Repository"),
    ("cloud_deploy.step_configure", "Configure"),
    ("cloud_deploy.step_review", "Review"),
    // ── Step 1 – Repository ────────────────────────────────────────────────────
    ("cloud_deploy.repo_hero_title", "Bring the repository. Keep the build native."),
    (
        "cloud_deploy.repo_hero_body",
        "FlareArc reads a bounded set of public metadata and configuration files. Cloudflare performs the build, deploy and HTTPS work.",
    ),
    (
        "cloud_deploy.pipeline_aria",
        "GitHub repository flows through framework detection to Cloudflare",
    ),
    ("cloud_deploy.url_label", "Public GitHub repository URL"),
    (
        "cloud_deploy.url_hint",
        "Private repositories need the operator GitHub App and Cloudflare GitHub App grant.",
    ),
    ("cloud_deploy.root_label", "Root directory"),
    ("cloud_deploy.root_hint", "Optional relative path for a monorepo."),
    (
        "cloud_deploy.security_note",
        "No source is cloned, built or executed on FlareArc. Private repositories are never fetched from a URL without a grant.",
    ),
    ("cloud_deploy.inspect_btn", "Inspect repository"),
    // ── Step 2 – Configure ─────────────────────────────────────────────────────
    ("cloud_deploy.detected_config", "Detected configuration"),
    ("cloud_deploy.compatible", "Compatible"),
    ("cloud_deploy.needs_work", "Needs repository work"),
    ("cloud_deploy.pkg_manager", "Package manager"),
    (
        "cloud_deploy.pkg_manager_hint",
        "Detected from the repository. Dependencies are installed automatically.",
    ),
    ("cloud_deploy.project_name", "Project name"),
    ("cloud_deploy.platform", "Platform"),
    ("cloud_deploy.prod_branch", "Production branch"),
    ("cloud_deploy.output_dir", "Output directory"),
    ("cloud_deploy.build_cmd", "Build command"),
    ("cloud_deploy.advanced", "Advanced settings"),
    ("cloud_deploy.pkg_version", "Package manager version"),
    (
        "cloud_deploy.pkg_version_hint",
        "Pinned automatically when declared in the repository.",
    ),
    ("cloud_deploy.node_version", "Node.js version"),
    (
        "cloud_deploy.node_version_hint",
        "Leave empty to use the Cloudflare default.",
    ),
    ("cloud_deploy.deploy_cmd", "Deploy command"),
    (
        "cloud_deploy.deploy_cmd_hint",
        "Workers only; the repository must declare a supported deploy contract.",
    ),
    ("cloud_deploy.auto_production", "Deploy production branch pushes"),
    ("cloud_deploy.auto_preview", "Build preview branches"),
    (
        "cloud_deploy.publish_note",
        "Deploy creates a public Cloudflare resource and may use quota or billable services under your plan. It does not change repository files.",
    ),
    ("cloud_deploy.review_btn", "Review deployment"),
    // ── Step 3 – Review ────────────────────────────────────────────────────────
    ("cloud_deploy.deploy_review", "Deployment review"),
    ("cloud_deploy.connect_github", "GitHub authorization required"),
    (
        "cloud_deploy.connect_github_body",
        "Cloudflare needs access to your GitHub account before it can build your repository. Your form settings are kept here.",
    ),
    (
        "cloud_deploy.connect_github_steps",
        "1. Click \"Open Cloudflare\". 2. Click \"+ Create application\". 3. Choose \"From Git repository\" → \"Continue with GitHub\". 4. Authorize the GitHub app when prompted. 5. Return here and click Retry.",
    ),
    ("cloud_deploy.setup_github", "Open Cloudflare → Workers & Pages"),
    ("cloud_deploy.retry_deploy", "Retry deployment"),
    ("cloud_deploy.deploy_btn", "Deploy project"),
    // ── Delete project (simple modal from list) ────────────────────────────────
    ("cloud_deploy.delete_btn", "Delete project"),
    ("cloud_deploy.delete_title", "Delete project?"),
    ("cloud_deploy.delete_confirm", "Delete project"),
    (
        "cloud_deploy.delete_body",
        "Delete {platform} {name} and its deployments? This will take the deployed application offline.",
    ),
    ("cloud_deploy.type_name_label", "Type the exact project name"),
    ("cloud_deploy.expected_name", "Expected: {name}"),
    // ── Toasts ─────────────────────────────────────────────────────────────────
    (
        "cloud_deploy.created_toast",
        "Project created. Follow its first build below.",
    ),
    ("cloud_deploy.deleted_toast", "Project deleted."),
    // ── Workspace header ───────────────────────────────────────────────────────
    ("cloud_deploy.projects_back", "Projects"),
    // appended after platform label: "{platform} project on the selected Cloudflare account"
    (
        "cloud_deploy.project_on_account",
        "project on the selected Cloudflare account",
    ),
    ("cloud_deploy.refresh_project_aria", "Refresh project"),
    // ── Workspace tabs ─────────────────────────────────────────────────────────
    ("cloud_deploy.tab_build", "Build"),
    ("cloud_deploy.tab_overview", "Overview"),
    ("cloud_deploy.tab_deployments", "Deployments"),
    ("cloud_deploy.tab_settings", "Settings"),
    ("cloud_deploy.tabs_aria", "Project sections"),
    // ── Build view ─────────────────────────────────────────────────────────────
    ("cloud_deploy.latest_build", "Latest build"),
    (
        "cloud_deploy.latest_build_sub",
        "Build output and deployment status from Cloudflare.",
    ),
    ("cloud_deploy.pause_updates", "Pause updates"),
    ("cloud_deploy.resume_updates", "Resume updates"),
    ("cloud_deploy.refresh", "Refresh"),
    ("cloud_deploy.retry_update", "Retry update"),
    ("cloud_deploy.no_build", "No build has started"),
    (
        "cloud_deploy.no_build_body",
        "The project exists. Start its first build from the production branch.",
    ),
    ("cloud_deploy.start_build", "Start build"),
    // Build stage labels (matched from raw Cloudflare stage keys)
    ("cloud_deploy.stage_queued", "Queued"),
    ("cloud_deploy.stage_initialize", "Initialize"),
    ("cloud_deploy.stage_clone", "Clone repository"),
    ("cloud_deploy.stage_build", "Build"),
    ("cloud_deploy.stage_deploy", "Deploy"),
    // Build action buttons
    ("cloud_deploy.open_deployment", "Open deployment"),
    ("cloud_deploy.retry_build", "Retry build"),
    // Build log toolbar
    ("cloud_deploy.search_logs_aria", "Search build logs"),
    ("cloud_deploy.search_logs_ph", "Find errors or text in build logs"),
    ("cloud_deploy.copy_logs", "Copy build logs"),
    ("cloud_deploy.waiting_logs", "Waiting for build logs\u{2026}"),
    ("cloud_deploy.truncated_logs", "Showing the latest available log lines."),
    // ── Overview ───────────────────────────────────────────────────────────────
    ("cloud_deploy.production_eyebrow", "Production"),
    (
        "cloud_deploy.cf_direct",
        "This resource is managed directly in Cloudflare.",
    ),
    ("cloud_deploy.visit_site", "Visit site"),
    ("cloud_deploy.copy_url", "Copy production URL"),
    ("cloud_deploy.live_state", "Live state"),
    ("cloud_deploy.provider_reported", "Provider-reported"),
    ("cloud_deploy.last_deployment", "Last deployment"),
    ("cloud_deploy.unavailable", "Unavailable"),
    ("cloud_deploy.no_duration", "No duration"),
    ("cloud_deploy.source", "Source"),
    ("cloud_deploy.direct_unknown", "Direct / unknown"),
    ("cloud_deploy.no_git_branch", "No native Git branch"),
    ("cloud_deploy.recent_deployments", "Recent deployments"),
    (
        "cloud_deploy.deployments_note",
        "Build state and live traffic remain distinct.",
    ),
    ("cloud_deploy.see_deployments", "See deployments"),
    ("cloud_deploy.project_config", "Project configuration"),
    ("cloud_deploy.open_settings", "Open settings"),
    // Deployment short-id heading: "Deployment abc12345"
    ("cloud_deploy.deployment_id", "Deployment {short_id}"),
    // Fallback commit message when none is available
    ("cloud_deploy.commit_fallback", "Deployment"),
    // ── Deployments view ───────────────────────────────────────────────────────
    ("cloud_deploy.deployments_title", "Deployments"),
    (
        "cloud_deploy.deployments_sub",
        "Provider history, commit context and live traffic status.",
    ),
    // Format: "{environment} deployment" when no commit message is set
    ("cloud_deploy.env_deployment", "{environment} deployment"),
    ("cloud_deploy.live_badge", "Live"),
    ("cloud_deploy.view_logs", "View logs"),
    ("cloud_deploy.cancel", "Cancel"),
    ("cloud_deploy.retry", "Retry"),
    ("cloud_deploy.rollback", "Rollback"),
    // Drawer fallback title when no deployment is selected
    ("cloud_deploy.logs_drawer_fallback", "Deployment logs"),
    // ── Log drawer ─────────────────────────────────────────────────────────────
    ("cloud_deploy.find_in_logs", "Find in logs"),
    ("cloud_deploy.auto_scroll", "Auto-scroll"),
    ("cloud_deploy.copy_redacted", "Copy redacted logs"),
    (
        "cloud_deploy.logs_truncated",
        "Cloudflare reports truncated logs. Older lines may be outside provider retention.",
    ),
    // ── Settings nav ───────────────────────────────────────────────────────────
    ("cloud_deploy.settings_nav_aria", "Settings sections"),
    ("cloud_deploy.nav_git", "Git & Build"),
    ("cloud_deploy.nav_env", "Environment"),
    ("cloud_deploy.nav_domains", "Domains"),
    ("cloud_deploy.nav_bindings", "Bindings"),
    ("cloud_deploy.nav_hooks", "Hooks"),
    ("cloud_deploy.nav_danger", "Danger Zone"),
    // ── Git & Build settings ───────────────────────────────────────────────────
    ("cloud_deploy.git_title", "Git & Build"),
    (
        "cloud_deploy.git_sub",
        "Native provider configuration keeps running when FlareArc is offline.",
    ),
    ("cloud_deploy.git_repo", "Repository"),
    ("cloud_deploy.git_prod_branch", "Production branch"),
    ("cloud_deploy.git_auto", "Auto deploy"),
    ("cloud_deploy.git_connected", "Connected at provider"),
    ("cloud_deploy.git_none", "No Git source reported"),
    (
        "cloud_deploy.git_note",
        "Cloudflare owns repository permissions and build triggers. FlareArc never receives the Cloudflare GitHub App credential.",
    ),
    ("cloud_deploy.git_open", "Open provider configuration"),
    ("cloud_deploy.git_repo_none", "Not connected or unavailable"),
    ("cloud_deploy.git_branch_none", "Unavailable"),
    // ── Environment settings ───────────────────────────────────────────────────
    ("cloud_deploy.env_title", "Environment variables"),
    (
        "cloud_deploy.env_sub",
        "Secrets are write-only and cleared from this form after saving.",
    ),
    ("cloud_deploy.var_name", "Variable name"),
    ("cloud_deploy.var_env", "Environment"),
    ("cloud_deploy.var_production", "Production"),
    ("cloud_deploy.var_preview", "Preview"),
    ("cloud_deploy.var_value", "New value"),
    ("cloud_deploy.var_secret", "Store as write-only secret"),
    ("cloud_deploy.save_var", "Save variable"),
    ("cloud_deploy.var_saved", "Environment variable saved."),
    ("cloud_deploy.var_type_secret", "Secret"),
    ("cloud_deploy.var_type_plain", "Plain text"),
    // ── Domains settings ───────────────────────────────────────────────────────
    ("cloud_deploy.domains_title", "Domains and HTTPS"),
    (
        "cloud_deploy.domains_sub",
        "Status comes from the provider; DNS existence alone never means the certificate is ready.",
    ),
    ("cloud_deploy.domain_label", "Custom hostname"),
    ("cloud_deploy.domain_remove", "Remove"),
    ("cloud_deploy.domain_add", "Add domain"),
    ("cloud_deploy.domain_validation", "Provider validation"),
    // ── Bindings settings ──────────────────────────────────────────────────────
    ("cloud_deploy.bindings_title", "Resource bindings"),
    (
        "cloud_deploy.bindings_sub",
        "Current D1, R2 and KV bindings are read without accessing their contents.",
    ),
    ("cloud_deploy.binding_managed", "Provider-managed"),
    // ── Hooks settings ─────────────────────────────────────────────────────────
    ("cloud_deploy.hooks_title", "Deploy hooks"),
    (
        "cloud_deploy.hooks_sub",
        "Hook URLs are trigger credentials. FlareArc never embeds or logs them.",
    ),
    ("cloud_deploy.hook_name", "Hook name"),
    ("cloud_deploy.hook_branch", "Branch"),
    ("cloud_deploy.hook_revoke", "Revoke"),
    ("cloud_deploy.hook_create", "Create deploy hook"),
    (
        "cloud_deploy.hook_created",
        "Deploy hook created. Copy the secret URL only from the provider response when available.",
    ),
    // ── Danger zone ────────────────────────────────────────────────────────────
    ("cloud_deploy.danger_title", "Danger Zone"),
    (
        "cloud_deploy.danger_sub",
        "Deleting this resource does not delete its Git repository, zones, databases, buckets or shared tokens.",
    ),
    ("cloud_deploy.danger_delete_h", "Delete project"),
    (
        "cloud_deploy.danger_delete_body",
        "Existing deployments and provider configuration for this resource will be removed according to Cloudflare behavior.",
    ),
    // ── Settings delete confirm ────────────────────────────────────────────────
    ("cloud_deploy.settings_delete_title", "Delete this deploy project?"),
    (
        "cloud_deploy.settings_delete_body",
        "This action changes the live Cloudflare account and cannot be undone from FlareArc.",
    ),
    (
        "cloud_deploy.settings_deleted_toast",
        "Deploy project deleted. Related repositories and storage were not deleted.",
    ),
    // ── Capability note ────────────────────────────────────────────────────────
    (
        "cloud_deploy.capability_note",
        "This action is unavailable for the current provider contract.",
    ),
    ("cloud_deploy.open_dashboard", "Open Cloudflare Dashboard"),

    // ── GitHub authorization step-by-step guidance ─────────────────────────────
    ("cloud_deploy.git_step1_title", r###"Open Cloudflare Dashboard"###),
    (
        "cloud_deploy.git_step1_body",
        r###"Click the button below to open Workers & Pages in Cloudflare Dashboard."###,
    ),
    ("cloud_deploy.git_step2_title", r###"Click \"+ Create application\""###),
    (
        "cloud_deploy.git_step2_body",
        r###"You will see a blue \"+ Create application\" button in the top right corner."###,
    ),
    ("cloud_deploy.git_step3_title", r###"Choose \"From Git repository\" → \"Continue with GitHub\""###),
    (
        "cloud_deploy.git_step3_body",
        r###"Select \"From Git repository\" from the dropdown, then click \"Continue with GitHub\" (or \"Connect with GitLab\" for GitLab). Complete the authorization on the next screen."###,
    ),
    ("cloud_deploy.git_step4_title", r###"Return here and click Retry"###),
    (
        "cloud_deploy.git_step4_body",
        r###"After completing authorization in Cloudflare, come back to this tab. Your form is still here — just click Retry."###,
    ),
    (
        "cloud_deploy.git_auth_note",
        r###"Authorization is handled entirely by Cloudflare. FlareArc never receives your GitHub credentials."###,
    ),
];

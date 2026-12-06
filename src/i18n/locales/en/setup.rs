use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    ("setup.title", r###"Workspace setup"###),
    (
        "setup.intro",
        r###"Check only what your next task needs. Nothing is activated and no permissions are requested by checking."###,
    ),
    ("setup.no_domain", r###"No domain? Start here."###),
    ("setup.start_pages", r###"Deploy a Pages project"###),
    ("setup.start_d1", r###"Create a D1 database"###),
    ("setup.show_confirmed", r###"Show confirmed requirements"###),
    (
        "setup.session_only",
        r###"Results belong to this account and session. Check again after making changes on Cloudflare. Read access does not guarantee write access."###,
    ),
    (
        "setup.workers",
        r###"Workers · public workers.dev address"###,
    ),
    ("setup.r2", r###"R2 · account storage"###),
    (
        "setup.grant",
        r###"R2 · permission to provision transfer credentials"###,
    ),
    ("setup.access", r###"Access · Zero Trust organization"###),
    ("setup.domains", r###"Domains · visible zones"###),
    ("setup.ssh", r###"SSH · server configuration"###),
    ("setup.mcp", r###"MCP · server configuration"###),
    ("setup.not_checked", r###"Not checked"###),
    ("setup.checking", r###"Checking…"###),
    ("setup.confirmed", r###"Confirmed"###),
    ("setup.missing", r###"Setup needed for this task"###),
    ("setup.pending", r###"Pending"###),
    ("setup.permission", r###"Access needs attention"###),
    ("setup.billing", r###"Billing setup required"###),
    ("setup.operator", r###"Server administrator needed"###),
    ("setup.unsupported", r###"Not supported"###),
    ("setup.unavailable", r###"Could not verify"###),
    ("setup.error", r###"Check failed"###),
    (
        "setup.unverified",
        r###"Check when you need this feature."###,
    ),
    (
        "setup.read_only",
        r###"Cloudflare confirmed this read. Changes still require the appropriate permissions."###,
    ),
    (
        "setup.address_missing",
        r###"Set up a workers.dev address only if you want a public endpoint. Editing and exporting do not need one."###,
    ),
    (
        "setup.storage_inactive",
        r###"Activate storage on Cloudflare, review pricing and payment details there, then return and check again. No domain is needed."###,
    ),
    (
        "setup.grant_present",
        r###"Account API Tokens Write is in this grant. Your account role must also permit credential provisioning; no token was created by this check."###,
    ),
    (
        "setup.grant_missing",
        r###"Authorize Account API Tokens Write only for supported file transfers and credential creation. Bucket management and other products remain available with their own permissions."###,
    ),
    (
        "setup.grant_unknown",
        r###"The provider did not confirm the granted scope set. Check an explicit transfer result; do not assume missing permission or reconnect repeatedly."###,
    ),
    (
        "setup.scope_unconfigured",
        r###"The server administrator must configure the existing optional Account API Tokens Write scope. Reconnecting cannot add an unconfigured scope."###,
    ),
    (
        "setup.role_denied",
        r###"Cloudflare denied this read. Check the grant and ask the account administrator to verify membership. This does not mean the service is inactive."###,
    ),
    (
        "setup.organization_confirmed",
        r###"A Zero Trust organization was returned. App and policy operations still require their own Access permissions."###,
    ),
    (
        "setup.no_zones",
        r###"No zones are visible in this account and grant. You can use Pages, D1 and supported account-level workflows without adding a domain."###,
    ),
    (
        "setup.zone_pending",
        r###"A zone is awaiting Cloudflare activation. DNS editing may be available; proxied production traffic is not confirmed ready."###,
    ),
    (
        "setup.zone_active",
        r###"At least one visible zone is active. Select the correct zone and verify each task's permissions."###,
    ),
    (
        "setup.operator_enabled",
        r###"The server enables this capability. Resource permissions, network reachability and operation results remain separate checks."###,
    ),
    (
        "setup.operator_disabled",
        r###"This capability is not configured for this account on the FlareArc server. Contact its administrator; changing Cloudflare consent will not enable it."###,
    ),
    (
        "setup.rate_limited",
        r###"Cloudflare requested a pause. Wait for the retry delay before checking again; the previous observation may be stale."###,
    ),
    (
        "setup.session_expired",
        r###"The session needs reconnection. Previous observations have been cleared."###,
    ),
    (
        "setup.provider_unknown",
        r###"We could not verify this setting. Review the manual instructions or check again. Unknown does not mean inactive."###,
    ),
    ("setup.inspect", r###"Check setup when needed"###),
    ("setup.stale", r###"Previous observation (stale): "###),
    ("setup.check", r###"Check again"###),
    ("setup.authorize", r###"Authorize transfers"###),
    ("setup.open", r###"Open service"###),
    (
        "setup.cors_origin",
        r###"Application origin for this bucket"###,
    ),
    (
        "setup.cors_confirmed",
        r###"CORS read back for this bucket and origin. A successful transfer is verified separately."###,
    ),
    (
        "setup.cors_unknown",
        r###"CORS could not be verified. This does not mean storage is inactive."###,
    ),
    (
        "setup.cors_missing",
        r###"This bucket needs a CORS rule for direct transfers from this application origin. Existing rules will be preserved."###,
    ),
    (
        "setup.transfer_locked",
        r###"Bucket management remains available. Check transfer authorization before browsing files or creating credentials."###,
    ),
    (
        "setup.managed_bucket",
        r###"Initialize as a FlareArc managed Drive"###,
    ),
    (
        "setup.ordinary_bucket",
        r###"Uncheck to create an ordinary bucket without provisioning transfer credentials. A managed Drive writes a private marker using the existing credential flow."###,
    ),
    (
        "help.manual.r2-activation.title",
        r###"Activate R2 only when you need storage"###,
    ),
    (
        "help.manual.r2-activation.prereq",
        r###"A Cloudflare account with permission to manage R2 and any billing setup Cloudflare requests."###,
    ),
    (
        "help.manual.r2-activation.s0",
        r###"At dash.cloudflare.com, select the account you use in FlareArc. Open Storage & databases → R2 Object Storage → Overview. If Cloudflare shows activation or checkout, review the plan, pricing and payment details there."###,
    ),
    (
        "help.manual.r2-activation.s1",
        r###"Complete activation only if you want R2. Free included usage has limits; FlareArc never subscribes on your behalf. You do not need a domain or public bucket."###,
    ),
    (
        "help.manual.r2-activation.s2",
        r###"Return to FlareArc → R2 Cloud → Check setup when needed → Check again. A successful bucket-list read confirms read access even when the list is empty. Create a bucket only through an explicit create action."###,
    ),
    (
        "help.manual.r2-activation.verify",
        r###"The correct account returns its real bucket list or a successful empty list. Check transfer authorization and selected-bucket CORS separately."###,
    ),
    (
        "help.manual.r2-activation.limit",
        r###"A 403, unknown response or failed read does not prove R2 is inactive. Ask the account administrator about membership. Payment information belongs only on Cloudflare."###,
    ),
    (
        "help.manual.zero-trust.title",
        r###"Set up a Zero Trust organization"###,
    ),
    (
        "help.manual.zero-trust.prereq",
        r###"Only Access-dependent tasks need this setup. Pages, D1, private R2 storage and ordinary Workers do not."###,
    ),
    (
        "help.manual.zero-trust.s0",
        r###"At dash.cloudflare.com, select the correct account and open Zero Trust. If the onboarding screen appears, choose a team name: this identifies your organization and its Cloudflare Access domain. Keep an existing organization rather than creating a duplicate."###,
    ),
    (
        "help.manual.zero-trust.s1",
        r###"Review the subscription choices and payment details on Cloudflare. Its current onboarding requires payment details even for the Free plan; check the displayed plan and limits before confirming. FlareArc does not choose a plan or collect billing details."###,
    ),
    (
        "help.manual.zero-trust.s2",
        r###"Complete the Cloudflare onboarding, then return to FlareArc → Access Apps → Check setup when needed → Check again. After the organization is confirmed, configure an application and its policy through their existing flows."###,
    ),
    (
        "help.manual.zero-trust.verify",
        r###"The organization read returns an auth domain for the selected account. Verify the real application, login policy and connector separately before accessing a protected service."###,
    ),
    (
        "help.manual.zero-trust.limit",
        r###"An empty app list is not evidence that the organization is missing. A 404, 403 or unfamiliar API response remains unverified. If the organization cannot be read with your grant, use the dashboard and ask the account administrator; reconnecting cannot increase your membership."###,
    ),
    (
        "help.manual.domain-readiness.title",
        r###"Add or activate a domain for a domain-based task"###,
    ),
    (
        "help.manual.domain-readiness.prereq",
        r###"Only add a domain you control when the task needs DNS, a custom hostname, redirects or domain email."###,
    ),
    (
        "help.manual.domain-readiness.s0",
        r###"Check the selected FlareArc account first. No visible zones may mean a different account or limited grant; it does not prove you own no domain. Pages, D1 and account-level tasks remain usable without adding one."###,
    ),
    (
        "help.manual.domain-readiness.s1",
        r###"If you need a new zone, open Cloudflare Dashboard → Onboard a domain, enter your existing registered domain and choose the setup/plan that fits your account. Review imported DNS records before changing anything at your registrar."###,
    ),
    (
        "help.manual.domain-readiness.s2",
        r###"For a full setup, copy the exact assigned nameservers from the domain Overview and update them at your registrar. Preserve existing mail records. Return to the zone Overview to check activation, then refresh FlareArc and select the correct zone."###,
    ),
    (
        "help.manual.domain-readiness.verify",
        r###"The selected zone reports active before you rely on proxied production traffic. Pending or initializing is a real waiting state, not active. DNS editing may still be available while pending."###,
    ),
    (
        "help.manual.domain-readiness.limit",
        r###"Nameserver verification takes time. Do not purchase a domain just to complete onboarding. Permission errors are not an empty zone list; ask the account administrator to check the grant and membership."###,
    ),
    ("setup.reconnect", "Reconnect"),
    ("setup.dashboard", "Open Cloudflare"),
    (
        "help.manual.r2-transfers.title",
        r###"Authorize FlareArc file transfers"###,
    ),
    (
        "help.manual.r2-transfers.prereq",
        r###"Use the intended account and a role allowed to provision scoped R2 credentials."###,
    ),
    (
        "help.manual.r2-transfers.s0",
        r###"In FlareArc → R2 Cloud, expand the transfer-permission setup check and choose Check again. If Account API Tokens Write is already confirmed, do not reconnect merely to repeat consent."###,
    ),
    (
        "help.manual.r2-transfers.s1",
        r###"If the configured grant is missing, choose Authorize transfers. This uses the existing Cloudflare sign-in flow. Review Account API Tokens Write under the requested sensitive permissions and approve only if you need transfers or credential provisioning. Canceling leaves other products available."###,
    ),
    (
        "help.manual.r2-transfers.s2",
        r###"Return to R2 Cloud, choose the correct account and bucket, then explicitly refresh. Check bucket CORS in Storage separately. Start an actual upload/download only when ready; no API key needs to be pasted into FlareArc."###,
    ),
    (
        "help.manual.r2-transfers.verify",
        r###"The grant check confirms the exact scope if Cloudflare reports its scope set. Real credential creation and transfer results confirm the account role and operation separately."###,
    ),
    (
        "help.manual.r2-transfers.limit",
        r###"If the optional scope is not configured, contact the FlareArc server administrator. A role denial needs the Cloudflare account administrator, not repeated consent. If scopes are unconfirmed, do not claim permission is missing."###,
    ),
    (
        "srv.setup.transfer_locked",
        r###"Bucket management remains available. Check transfer authorization before browsing files or creating credentials."###,
    ),
    (
        "srv.setup.cors_readback",
        r###"The CORS change was submitted but could not be confirmed. Refresh this bucket before retrying."###,
    ),

    // F04: Per-requirement brief descriptions shown in Details before user clicks Manual setup
    ("setup.workers_hint", r###"Needed for public Worker endpoints. Workers.dev subdomain is optional; editing and exporting work without it."###),
    ("setup.r2_hint", r###"Needed for R2 storage, buckets and direct file transfers from this browser."###),
    ("setup.grant_hint", r###"Needed for browser-to-R2 transfers and scoped S3 credentials. Other R2 management works without it."###),
    ("setup.access_hint", r###"Needed for Access apps, login policies and Zero Trust features. Pages, D1 and standard Workers do not require it."###),
    ("setup.domains_hint", r###"Needed for DNS editing, URL redirects, custom hostnames and email. Pages, D1 and account-level Workers are independent."###),
    ("setup.ssh_hint", r###"Needed for the integrated SSH terminal. Configured by the FlareArc server administrator, not Cloudflare consent."###),
    ("setup.mcp_hint", r###"Needed for the MCP server on this FlareArc instance. Configured by the server administrator."###),
];

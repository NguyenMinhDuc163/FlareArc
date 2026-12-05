# Manual setup without FlareArc

[Tiếng Việt](MANUAL-SETUP.vi.md)

If FlareArc is unavailable, sign in to the correct Cloudflare account and inspect existing resources before changing anything. Keep credentials private. Provider outages or missing permissions may also affect Dashboard.

Menu names follow reviewed English documentation and may vary by rollout. If a control differs, use the exact official workflow linked below.

Replace all examples with real values. These instructions do not execute commands or change resources.

## Task index

- [Choose an account and task](#account)
- [Add or edit a DNS record](#dns-record)
- [Create a tunnel and connect a server](#tunnel-connector)
- [Connect a private service through a hostname](#tunnel-public)
- [Route a private IP network](#tunnel-private)
- [Deploy a Pages Git project](#pages-git)
- [Attach a Pages custom domain](#pages-domain)
- [Review Pages environments and build settings](#pages-settings)
- [Create and verify a basic Worker](#workers-create)
- [Configure workers.dev and public exposure](#workers-endpoint)
- [Bind a Cloudflare resource to a Worker](#workers-binding)
- [Set a Worker variable or secret](#workers-secret)
- [Review Worker versions and traffic](#workers-release)
- [Attach a Worker domain or route](#workers-routing)
- [Configure a Worker schedule](#workers-cron)
- [Inspect Worker logs and HTTP behavior](#workers-observe)
- [Create a private R2 bucket and upload](#r2-bucket)
- [Allow a specific browser origin](#r2-cors)
- [Create scoped S3 access](#r2-keys)
- [Share one object temporarily](#r2-presigned)
- [Create D1 and run a safe query](#d1-query)
- [Connect application code to D1](#d1-connect)
- [Review a D1 point-in-time restore](#d1-restore)
- [Import SQL or migrate CSV deliberately](#d1-import)
- [Forward mail to a verified inbox](#mail-routing)
- [Verify a sending domain and send](#mail-sending)
- [Connect a backend with SMTP or REST](#mail-credentials)
- [Protect a self-hosted application](#access-app)
- [Create and attach an Access policy](#access-policy)
- [Create a Single Redirect](#redirect)
- [Connect to RDP in the browser](#rdp-browser)
- [Render an SSH terminal in the browser](#ssh-browser)
- [Render a VNC desktop in the browser](#vnc-browser)
- [Connect with native SSH, RDP or VNC clients](#remote-native)
- [Prepare FlareArc built-in SSH](#ssh-operator)
- [Connect an MCP client to FlareArc](#mcp)
- [Review preferences and authorization](#preferences)
- [Use a native RDP client](#rdp-native)
- [Use native SSH through Access](#ssh-native)
- [Use a native VNC viewer over a private route](#vnc-native)
- [Create a KV namespace for a binding](#workers-kv)

- [Activate R2 only when you need storage](#r2-activation)

- [Set up a Zero Trust organization](#zero-trust)

- [Add or activate a domain for a domain-based task](#domain-readiness)

- [Authorize FlareArc file transfers](#r2-transfers)

<a id="account"></a>

## Choose an account and task

**Before you begin:** Sign in with the membership needed for your task.

1. At dash.cloudflare.com, choose the account that owns the resource. A zone is one domain; Workers, D1 and R2 can be used without one.
2. Open the product you need. If a domain is required, use Onboard a domain and follow the DNS onboarding instructions before changing nameservers.
3. For missing access, ask an account administrator to inspect Members and the assigned role/resource scope. Reconnect FlareArc only through its supported sign-in flow.

**Verify the result:** Confirm the correct account and resource are visible; return to FlareArc and explicitly refresh.

**Limits and recovery:** OAuth consent cannot exceed your Cloudflare membership. Unknown counts do not mean zero resources.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-members/manage/), [Cloudflare 2](https://developers.cloudflare.com/fundamentals/manage-domains/add-site/). Documentation reviewed: **2026-12-05**.

<a id="dns-record"></a>

## Add or edit a DNS record

**Before you begin:** An eligible zone, DNS edit access and the real destination from your service provider.

1. Choose the account and domain, then DNS → Records → Add record, or Edit an existing matching record.
2. For an A record use Name api and your real public IPv4; 203.0.113.10 is documentation only. AAAA takes IPv6; CNAME takes a hostname, not a URL. MX needs mail-host priority; TXT needs the exact provider value.
3. Review Proxy status and TTL; use Auto when appropriate. Save, then inspect the record rather than creating a duplicate after a timeout.

**Verify the result:** Verify the saved type/name/value, DNS resolution after cache expiry and the actual service separately.

**Limits and recovery:** Proxy is for eligible traffic; verification, mail and unsupported protocols may require DNS only.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/dns/manage-dns-records/how-to/create-dns-records/), [Cloudflare 2](https://developers.cloudflare.com/dns/manage-dns-records/), [Cloudflare 3](https://developers.cloudflare.com/dns/manage-dns-records/reference/dns-record-types/). Documentation reviewed: **2026-12-05**.

<a id="tunnel-connector"></a>

## Create a tunnel and connect a server

**Before you begin:** A server with outbound connectivity, tunnel edit access; a domain is needed only for a published hostname.

1. Choose your account → Networking → Tunnels → Create Tunnel. Name it home-server and select Create Tunnel; reuse an existing remotely managed tunnel when suitable.
2. Under Setup Environment choose the actual OS and architecture. Run the generated Install and Run commands on the connector host yourself.
3. Wait for the connector to connect and select Continue. Read the tunnel status and connector list.

**Verify the result:** A connected connector/Healthy status proves the tunnel link, not origin availability.

**Limits and recovery:** Keep the generated token private. Local configuration belongs on the locally managed connector; do not replace it with a remote ingress flow.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/tunnel/get-started/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/get-started/create-remote-tunnel/). Documentation reviewed: **2026-12-05**.

<a id="tunnel-public"></a>

## Connect a private service through a hostname

**Before you begin:** An origin reachable from cloudflared, a connected tunnel and a suitable domain.

1. For a private service, first create the restrictive Access application for app.example.com using the Access guide below.
2. Open Networking → Tunnels → the tunnel → Routes → Add route → Published application. Set Hostname to app and choose example.com.
3. Set Service URL to the address reachable by the connector, for example http://localhost:3000 only in the same network namespace. A UI with separate Type and URL fields needs HTTP plus localhost:3000.
4. Review route order, conflicts and DNS. Current docs show Add route in the Tunnel starter and Save in the Routes guide; use the displayed final control, then read back route and CNAME before adding anything else.

**Verify the result:** Open the hostname with the intended identity. Check DNS, Access, connector and origin separately; refresh existing FlareArc diagnostics on return.

**Limits and recovery:** Quick Connect is orchestration, not a native Cloudflare wizard. A partial report means inspect existing IDs first; do not create duplicate resources or bypass checks.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/routes/add-routes/), [Cloudflare 2](https://developers.cloudflare.com/tunnel/get-started/), [Cloudflare 3](https://developers.cloudflare.com/tunnel/concepts/routing/). Documentation reviewed: **2026-12-05**.

<a id="tunnel-private"></a>

## Route a private IP network

**Before you begin:** A connected cloudflared tunnel and client/network authorization.

1. Open Networking → Routes → Create route → Tunnel CIDR.
2. Select the connector and enter the smallest required IP/CIDR. Select the correct virtual network when ranges overlap, then Create route.
3. Configure the Cloudflare One Client enrollment, split tunnels and network policy using the linked private-network guide; review account-wide policy changes first.

**Verify the result:** Connect the authorized client and verify the target service, not just the route entry.

**Limits and recovery:** Creating a route alone does not capture client traffic. A CIDR route is not a published application hostname.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/routes/add-routes/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/). Documentation reviewed: **2026-12-05**.

<a id="pages-git"></a>

## Deploy a Pages Git project

**Before you begin:** A repository you can authorize and the correct framework build settings.

1. Open Workers & Pages → Create application if prompted → Get started or Continue to Pages → Import an existing Git repository.
2. Authorize GitHub/GitLab and select the repository → Begin setup. If it is missing, review the Cloudflare GitHub App repository access; private repository support in the provider does not imply private discovery in FlareArc.
3. Set project name, Production branch and framework. Use the real Build command, Build output directory and Root directory; a Vite example uses npm run build and dist, not universal defaults.
4. Save and deploy; inspect build logs and the production URL. Change Git-managed source through the repository.

**Verify the result:** Confirm the production deployment and open its URL; preview branches are separate.

**Limits and recovery:** Pages and Workers Builds are different paths. Raw source upload does not compile framework projects. Missing Git access is not fixed by increasing FlareArc scopes.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/pages/get-started/git-integration/), [Cloudflare 2](https://developers.cloudflare.com/pages/configuration/build-configuration/), [Cloudflare 3](https://developers.cloudflare.com/pages/configuration/git-integration/github-integration/). Documentation reviewed: **2026-12-05**.

<a id="pages-domain"></a>

## Attach a Pages custom domain

**Before you begin:** A working Pages project and control over the desired hostname/DNS.

1. Select Workers & Pages → your Pages project → Custom domains → Set up a custom domain.
2. Enter site.example.com → Continue. Review existing DNS before accepting the proposed change; an apex needs the zone in the project account.
3. For external subdomain DNS, associate it with Pages first, then add the CNAME to your project pages.dev hostname at the DNS provider.

**Verify the result:** Wait for active domain/certificate status, then open HTTPS.

**Limits and recovery:** A pre-existing DNS record may belong to another service. Inspect it before replacing it.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/pages/configuration/custom-domains/), [Cloudflare 2](https://developers.cloudflare.com/pages/configuration/preview-deployments/). Documentation reviewed: **2026-12-05**.

<a id="pages-settings"></a>

## Review Pages environments and build settings

**Before you begin:** Access to the project and knowledge of its production branch.

1. Select the Pages project → Settings. In Build review build command, output/root directory and Branch control.
2. Configure the intended production or preview environment separately. Use the documented environment variable/binding controls; encrypt sensitive values instead of committing them to Git.
3. Review Deploy hooks only when required and keep hook URLs secret. Trigger a deployment deliberately, then inspect logs.

**Verify the result:** Verify the intended environment and build result; a saved setting does not redeploy existing code by itself.

**Limits and recovery:** Workers Builds uses different settings. Follow its official guide rather than assuming Pages controls exist.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/pages/configuration/build-configuration/), [Cloudflare 2](https://developers.cloudflare.com/pages/functions/bindings/), [Cloudflare 3](https://developers.cloudflare.com/pages/configuration/deploy-hooks/). Documentation reviewed: **2026-12-05**.

<a id="workers-create"></a>

## Create and verify a basic Worker

**Before you begin:** Workers edit access; no custom domain is required.

1. Open Workers & Pages → Create application. The learning path documents Create Worker → Deploy; the newer dashboard guide starts with templates/Git. Follow the available documented variant.
2. For the basic editor/Hello World flow, name the Worker and deploy static code such as: export default { fetch() { return Response.json({ ok: true }); } };. If the editor is absent, use the official CLI guide instead.
3. Inspect the actual deployment, then open the enabled workers.dev URL and verify its JSON response. For an existing Git-managed Worker edit the repository, not downloaded build output.

```
export default {
  fetch() { return Response.json({ ok: true }); }
};
```

**Verify the result:** Read back active traffic and request the endpoint deliberately. Upload/save alone is not production deployment.

**Limits and recovery:** Template, editor and create labels differ across current official guides; a provider rollout may require the linked CLI alternative.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/learning-paths/workers/get-started/first-worker/), [Cloudflare 2](https://developers.cloudflare.com/workers/get-started/dashboard/), [Cloudflare 3](https://developers.cloudflare.com/workers/get-started/guide/). Documentation reviewed: **2026-12-05**.

<a id="workers-endpoint"></a>

## Configure workers.dev and public exposure

**Before you begin:** An existing Worker and account settings access.

1. Open Workers & Pages. Under Your subdomain use Change to configure the account workers.dev subdomain; review impact on existing Workers before renaming.
2. For an existing Worker, open Workers & Pages → select the Worker → Domains. Review workers.dev and Preview URLs separately. Account-level subdomain setup is under Workers & Pages account subdomain settings; do not rename an existing account address.
3. Save the explicit exposure setting, then read back the enabled URL and test access.

**Verify the result:** Confirm both active deployment and enabled routing.

**Limits and recovery:** FlareArc login does not secure runtime HTTP requests. Disabling workers.dev does not disable custom domains or routes.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/routing/workers-dev/), [Cloudflare 2](https://developers.cloudflare.com/workers/versions-and-deployments/version-urls/). Documentation reviewed: **2026-12-05**.

<a id="workers-binding"></a>

## Bind a Cloudflare resource to a Worker

**Before you begin:** An existing same-account resource and permission to edit the Worker.

1. Select Workers & Pages → Worker → Bindings → Add binding. Choose the resource type documented for that service.
2. For D1 select D1 database, set Variable name DB and select the database. For KV/R2 use the matching namespace/bucket; create a missing resource in its product first.
3. Confirm with the displayed binding save/deploy control. Read back the binding and use env.DB in code; service/email bindings require their own documented configuration and eligibility.

**Verify the result:** Verify resource identity and variable name, then deliberately exercise the intended application operation.

**Limits and recovery:** A binding grants resource access to code. Detaching it does not delete data. Git configuration may overwrite Dashboard edits.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/d1/get-started/), [Cloudflare 2](https://developers.cloudflare.com/workers/runtime-apis/bindings/), [Cloudflare 3](https://developers.cloudflare.com/kv/get-started/), [Cloudflare 4](https://developers.cloudflare.com/r2/get-started/workers-api/), [Cloudflare 5](https://developers.cloudflare.com/workers/runtime-apis/bindings/service-bindings/). Documentation reviewed: **2026-12-05**.

<a id="workers-secret"></a>

## Set a Worker variable or secret

**Before you begin:** Know which values are sensitive and which environment receives the change.

1. Select Workers & Pages → Worker → Settings → Variables and Secrets → Add.
2. Choose Secret for API keys/passwords; enter Variable name and Value in the provider UI. Plain text variables are for non-sensitive configuration.
3. Select Deploy when ready. Update consumers if rotating a value; never paste real credentials into help, Git or a shared screenshot.

**Verify the result:** Confirm the name exists and the intended application can use it without printing its value.

**Limits and recovery:** Secret values cannot be read back. A secret change can immediately affect production; code rollback is not a secret recovery mechanism.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/secrets/), [Cloudflare 2](https://developers.cloudflare.com/workers/configuration/environment-variables/). Documentation reviewed: **2026-12-05**.

<a id="workers-release"></a>

## Review Worker versions and traffic

**Before you begin:** An existing Worker, a known good version and review of data compatibility.

1. Select Workers & Pages → Worker → Deployments. Inspect current version IDs and production percentages.
2. For a gradual rollout follow the documented deployment flow to choose two versions and percentages totaling 100. The official CLI alternative uses wrangler versions upload then wrangler versions deploy.
3. For an editor-based change, use Edit code → the arrow beside Deploy → Save to create an inactive version; then Deployments → Promote deployment. Review before changing traffic or rolling back, and read back active versions/errors.

**Verify the result:** Active version IDs and traffic must match the reviewed plan.

**Limits and recovery:** Rollback changes code traffic, not database/storage contents, cron or domains. Dashboard controls may differ; use the verified CLI guide if a control is unavailable.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/workers/versions-and-deployments/gradual-deployments/), [Cloudflare 2](https://developers.cloudflare.com/workers/versions-and-deployments/rollbacks/). Documentation reviewed: **2026-12-05**.

<a id="workers-routing"></a>

## Attach a Worker domain or route

**Before you begin:** A suitable active zone and no conflicting DNS/Tunnel/Pages association.

1. Select Workers & Pages → Worker → Settings → Domains & Routes → Add. Choose Custom Domain when the Worker is the origin.
2. Enter api.example.com, review DNS/certificate effects and use Add Custom Domain. For a route in front of an existing proxied origin, follow the Routes guide and use a narrow pattern.
3. Read back the domain/route and certificate status before deliberately requesting the hostname.

**Verify the result:** Check routing and actual HTTP response separately.

**Limits and recovery:** Do not overwrite a hostname attached to another service. A custom domain and a route have different origin behavior.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/), [Cloudflare 2](https://developers.cloudflare.com/workers/configuration/routing/routes/). Documentation reviewed: **2026-12-05**.

<a id="workers-cron"></a>

## Configure a Worker schedule

**Before you begin:** The deployed module exports a scheduled handler.

1. For a Dashboard-managed Worker, select Workers & Pages → Worker → Settings → Triggers → Cron Triggers.
2. Add the five-field UTC expression, for example 0 * * * * for hourly, through the displayed schedule control. Keep existing schedules you still need.
3. For a Wrangler/Git-managed project, manage triggers.crons in configuration instead; deploy deliberately and allow propagation.

**Verify the result:** Inspect the schedule and later invocation evidence in Cron events/Logs.

**Limits and recovery:** Adding a schedule does not run it immediately. UTC differs from your local timezone; propagation can take minutes.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/cron-triggers/), [Cloudflare 2](https://developers.cloudflare.com/workers/runtime-apis/handlers/scheduled/). Documentation reviewed: **2026-12-05**.

<a id="workers-observe"></a>

## Inspect Worker logs and HTTP behavior

**Before you begin:** A deployed Worker; avoid logging sensitive values.

1. Open Workers & Pages → Worker → Logs → Live for the documented real-time view.
2. Deliberately send a safe request to the intended endpoint and inspect the corresponding event. Use the Worker metrics view for the intended time window.
3. If browser Playground cannot read a response, inspect CORS, Access and redirects; use a documented native client rather than weakening authentication.

**Verify the result:** A request response proves that request only. Empty or sampled logs do not establish health.

**Limits and recovery:** Provider retention and sampling apply. FlareArc tail data is temporary and redaction is best-effort.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/workers/observability/logs/real-time-logs/), [Cloudflare 2](https://developers.cloudflare.com/workers/observability/metrics-and-analytics/). Documentation reviewed: **2026-12-05**.

<a id="r2-bucket"></a>

## Create a private R2 bucket and upload

**Before you begin:** R2 availability and informed approval of any subscription/usage costs.

1. Select Storage & databases → R2 → Overview. If activation is required, review the checkout yourself before proceeding.
2. Use Create bucket in the R2 interface, choose a unique lowercase name such as app-files and review location/jurisdiction. Keep public access disabled. If creation controls differ, use the linked bucket guide/CLI alternative.
3. Open the bucket and use Upload to choose a non-sensitive file. Inspect the resulting key and size in the object listing.

**Verify the result:** Verify the completed object, not just byte progress.

**Limits and recovery:** Native R2 has no equivalent of managed Drive Trash. Do not modify .flarearc/ metadata or use public access as an upload fix.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/r2/get-started/), [Cloudflare 2](https://developers.cloudflare.com/r2/buckets/create-buckets/), [Cloudflare 3](https://developers.cloudflare.com/r2/objects/upload-objects/). Documentation reviewed: **2026-12-05**.

<a id="r2-cors"></a>

## Allow a specific browser origin

**Before you begin:** Know the exact application origin, required methods and headers.

1. Open R2 → your bucket → Settings → CORS Policy → Add CORS policy → JSON.
2. For a PUT upload example, set AllowedOrigins to ["https://app.example.com"], AllowedMethods to ["PUT"], AllowedHeaders to ["Content-Type"] and ExposeHeaders to ["ETag"]. Adjust only to actual client requirements.
3. Review the complete policy and Save. Retry the intended request from that exact origin with a valid signed URL.

```
[{
  "AllowedOrigins": ["https://app.example.com"],
  "AllowedMethods": ["PUT"],
  "AllowedHeaders": ["Content-Type"],
  "ExposeHeaders": ["ETag"]
}]
```

**Verify the result:** Verify preflight and the intended operation; CORS errors can hide an expired URL error.

**Limits and recovery:** CORS is not authentication. Do not use wildcard origins or public buckets as a blanket fix.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/r2/buckets/cors/), [Cloudflare 2](https://developers.cloudflare.com/r2/api/s3/presigned-urls/). Documentation reviewed: **2026-12-05**.

<a id="r2-keys"></a>

## Create scoped S3 access

**Before you begin:** R2 active; permission to create the appropriate user/account token.

1. Open R2 object storage → Account Details → API Tokens → Manage. Choose Create User API token or Create Account API token according to your role.
2. Choose Object Read or Object Read and Write, select only the intended buckets and expiry when available, then explicitly create the token.
3. Store the one-time Access Key ID and Secret Access Key in a trusted backend. Use the account S3 endpoint; select the documented jurisdiction endpoint when applicable.

**Verify the result:** Use a least-privilege read against the selected bucket and verify denied access elsewhere.

**Limits and recovery:** S3 credentials are different from FlareArc OAuth. Do not put the secret in browser code or shared connection exports.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/r2/api/tokens/), [Cloudflare 2](https://developers.cloudflare.com/r2/get-started/s3/), [Cloudflare 3](https://developers.cloudflare.com/r2/reference/data-location/). Documentation reviewed: **2026-12-05**.

<a id="r2-presigned"></a>

## Share one object temporarily

**Before you begin:** A private bucket and a trusted server-side S3 signer.

1. Read the exact bucket and object key from R2. Choose GET for download, the intended object and a short expiry.
2. Generate a presigned URL using the official S3 SDK example with scoped credentials in your backend; no equivalent native share button is assumed.
3. Give the URL only to the intended recipient; for browser requests configure the exact CORS origin if needed.

**Verify the result:** Test the intended operation and confirm expiry; never paste a real signed URL into support/help text.

**Limits and recovery:** Anyone holding the URL can use its permitted operation until expiry. It does not make the entire bucket public.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/r2/api/s3/presigned-urls/), [Cloudflare 2](https://developers.cloudflare.com/r2/examples/aws/aws-sdk-js-v3/). Documentation reviewed: **2026-12-05**.

<a id="d1-query"></a>

## Create D1 and run a safe query

**Before you begin:** D1 edit access; choose the intended database/location before writing.

1. Select D1 SQL database in the account dashboard → Create Database. Name it app-db and review the location/jurisdiction options shown.
2. Open the selected database → Console. Enter SELECT 1 AS ok; and explicitly execute it.
3. Inspect the returned row. Review schema/column/index changes separately; use bound parameters for application input.

```
SELECT 1 AS ok;
```

**Verify the result:** The result should contain ok = 1; this does not prove your application tables exist.

**Limits and recovery:** D1 uses SQLite semantics, not a generic TCP host/port or PostgreSQL DATABASE_URL.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/d1/get-started/), [Cloudflare 2](https://developers.cloudflare.com/d1/configuration/data-location/), [Cloudflare 3](https://developers.cloudflare.com/d1/best-practices/query-d1/). Documentation reviewed: **2026-12-05**.

<a id="d1-connect"></a>

## Connect application code to D1

**Before you begin:** Choose whether code runs in Workers or a trusted external backend.

1. For Workers, select the Worker → Bindings → Add binding → D1 database; name it DB and select the same-account database. Save/deploy as prompted.
2. Use env.DB.prepare("SELECT 1 AS ok").first() in your own authenticated handler. For an external backend use the documented D1 REST API with a narrowly scoped server-side token.
3. If using an independently deployed proxy Worker, implement and review its allowed queries and authentication yourself. Inspect returned data without exposing tokens.

**Verify the result:** Verify binding/database identity and the deliberate read result.

**Limits and recovery:** Cloudflare has no native equivalent of FlareArc Gateway policies, one-time keys or managed lifecycle. A proxy is an alternative architecture, not a clone.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/d1/tutorials/build-an-api-to-access-d1/), [Cloudflare 2](https://developers.cloudflare.com/d1/get-started/), [Cloudflare 3](https://developers.cloudflare.com/api/resources/d1/subresources/database/methods/query/). Documentation reviewed: **2026-12-05**.

<a id="d1-restore"></a>

## Review a D1 point-in-time restore

**Before you begin:** Correct database, a current export and an approved restore window.

1. Select the database and inspect Time Travel/bookmark history in its supported interface. If Dashboard controls are unavailable, use the official Wrangler Time Travel guide.
2. Record the database ID and chosen UTC timestamp/bookmark, export current data and review the effect on writes after that point.
3. After review, use wrangler d1 time-travel restore app-db --bookmark=&lt;reviewed-bookmark&gt; for the selected database. Replace app-db and the bookmark with the reviewed target; inspect the result before any retry.

**Verify the result:** Read the restored schema/data and validate application behavior.

**Limits and recovery:** Restore changes real data. Available retention depends on the plan/storage version; help never performs a restore.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/d1/reference/time-travel/), [Cloudflare 2](https://developers.cloudflare.com/d1/best-practices/import-export-data/). Documentation reviewed: **2026-12-05**.

<a id="d1-import"></a>

## Import SQL or migrate CSV deliberately

**Before you begin:** A backup, reviewed schema and target database identity.

1. Review SQL statements, encoding, dependencies and destructive operations. Raw SQLite binary files must be converted to supported SQL first.
2. Use documented Wrangler d1 execute with the chosen database, --remote and the reviewed --file. A CSV needs deliberate conversion/column mapping; do not assume a native copy of FlareArc CSV jobs.
3. Inspect statement/job outcomes and query the intended tables. For an interrupted import inspect what exists before resuming.

**Verify the result:** Confirm schema and expected row counts; partial results are not full success.

**Limits and recovery:** Keep database exports private. R2 backups require the correct account and jurisdiction, and are distinct from Time Travel.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/d1/best-practices/import-export-data/), [Cloudflare 2](https://developers.cloudflare.com/d1/platform/limits/). Documentation reviewed: **2026-12-05**.

<a id="mail-routing"></a>

## Forward mail to a verified inbox

**Before you begin:** A Cloudflare DNS domain and an inbox you control; review existing mail DNS first.

1. Select Compute → Email Service → Email Routing → Onboard Domain. Choose the domain, review MX/SPF/DKIM changes and select Done only after resolving existing mail conflicts.
2. In Destination Addresses submit your destination mailbox, open its verification email and select Verify email address.
3. Select the domain → Routing Rules → Create routing rule. Set Email pattern support, Action Send to an email and your verified Destination → Save.

**Verify the result:** Send a deliberate message from a different mailbox and inspect the destination/spam folder and provider activity.

**Limits and recovery:** Routing does not create an inbox. Review catch-all and plus-addressing scope; enabled forwarding is not delivery proof.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/email-service/get-started/route-emails/), [Cloudflare 2](https://developers.cloudflare.com/email-service/configuration/email-routing-addresses/), [Cloudflare 3](https://developers.cloudflare.com/email-service/configuration/domains/). Documentation reviewed: **2026-12-05**.

<a id="mail-sending"></a>

## Verify a sending domain and send

**Before you begin:** Email Sending eligibility, Cloudflare DNS and permission to change mail records.

1. Open Compute → Email Service → Email Sending → Onboard Domain. Select the domain and review the generated sending/bounce SPF, DKIM, MX and DMARC records.
2. Keep working MX/SPF/DMARC configuration intact; resolve conflicts and select Done. Confirm provider verification and the allowed sender/recipient for the actual plan.
3. Use the documented Worker binding, REST or SMTP method with scoped credentials. Deliberately send one message to an eligible recipient, then inspect its returned outcome and activity.

**Verify the result:** Distinguish accepted/queued, delivered, bounced and suppressed outcomes.

**Limits and recovery:** Free-plan sending requires verified destination addresses. This feature is not an inbox and does not override suppression or plan restrictions.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/email-service/get-started/send-emails/), [Cloudflare 2](https://developers.cloudflare.com/email-service/configuration/domains/), [Cloudflare 3](https://developers.cloudflare.com/email-service/configuration/destination-addresses/). Documentation reviewed: **2026-12-05**.

<a id="mail-credentials"></a>

## Connect a backend with SMTP or REST

**Before you begin:** A verified sending domain and a trusted backend that can store a scoped token.

1. In the Cloudflare API token interface create a token with the Email Sending permission required by the documented operation, only for the intended account.
2. For SMTP use the documented smtp.mx.cloudflare.net TLS settings and api_token username with the token as password. For REST use the account sending endpoint from the official example.
3. Store credentials in the backend environment/secret store, then deliberately send to an eligible recipient and inspect the provider result.

**Verify the result:** Read actual delivery/bounce status; a successful connection does not guarantee delivery.

**Limits and recovery:** Do not put the token in client-side JavaScript or exported public files. No credential is created by opening this guide.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/email-service/get-started/send-emails/), [Cloudflare 2](https://developers.cloudflare.com/fundamentals/api/get-started/create-token/). Documentation reviewed: **2026-12-05**.

<a id="access-app"></a>

## Protect a self-hosted application

**Before you begin:** An active eligible zone and a configured identity provider/Access organization.

1. Open Zero Trust → Access controls → Applications → Create new application → Self-hosted and private → Add public hostname.
2. Choose the exact domain/subdomain/path, add a restrictive Access policy, select identity providers and Session Duration, then Create.
3. For an internal origin, configure the Tunnel route afterward. Follow token-validation guidance to prevent direct-origin bypass.

**Verify the result:** Test with both permitted and denied identities; inspect the app policy and hostname.

**Limits and recovery:** Create Access protection before exposing a private service. A policy existing by itself does not prove it is attached to this app.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/self-hosted-public-app/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/policy-management/). Documentation reviewed: **2026-12-05**.

<a id="access-policy"></a>

## Create and attach an Access policy

**Before you begin:** Know the intended identities and every application sharing the policy.

1. Open Zero Trust → Access controls → Policies → Add a policy. Enter Policy name, Action and Session duration.
2. Add narrow Include selectors, mandatory Require conditions and Exclude exceptions as needed. Review Allow, Block, Bypass or Service Auth deliberately, then Save.
3. Attach the policy to the intended Access application. Use Policy tester for eligible existing identities and verify real permitted/denied access.

**Verify the result:** Read back the application attachment and test result.

**Limits and recovery:** Bypass skips Access checks. Editing a reusable policy changes all attached applications; creating it alone grants nothing until attached.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/policy-management/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/). Documentation reviewed: **2026-12-05**.

<a id="redirect"></a>

## Create a Single Redirect

**Before you begin:** The source hostname traffic is proxied and you control the target URL.

1. Choose the zone → Rules overview → Create rule → Redirect Rule. Enter Rule name.
2. Choose a narrow Custom filter expression for old.example.com and set a static Target URL https://new.example.com. Start with temporary 302 when appropriate; review query preservation.
3. Review loops and priority, then Deploy or Save as Draft. Place specific rules before broader matches.

**Verify the result:** Deliberately request the source and inspect HTTP status/Location before using a permanent redirect.

**Limits and recovery:** Single Redirect is not DNS or legacy Page Rules. 307/308 preserve the request method; do not redirect sensitive requests casually.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/rules/url-forwarding/single-redirects/create-dashboard/), [Cloudflare 2](https://developers.cloudflare.com/rules/url-forwarding/single-redirects/settings/). Documentation reviewed: **2026-12-05**.

<a id="rdp-browser"></a>

## Connect to RDP in the browser

**Before you begin:** A supported Windows RDP server with TLS/Negotiate, an eligible domain, tunnel and Access identities.

1. In Networking → Routes create a Tunnel CIDR route for the server; in Zero Trust → Access controls → Targets → Add a target, choose its IP and virtual network.
2. Follow the official browser-RDP guide to create the public hostname/DNS and self-hosted Access app. Enable Allow access through browser-based RDP, SSH, or VNC sessions → RDP; select the intended target/port and restrictive identity policies.
3. Review every shared Gateway policy change in Zero Trust → Traffic controls → Firewall policies. The Infrastructure Target allowance can affect all targets; it does not replace Access authorization.
4. Use the App Launcher or documented direct URL and authenticate with Access, then the Windows account. Do not expose a raw RDP port to the Internet.

**Verify the result:** Verify the intended Windows desktop with the permitted identity.

**Limits and recovery:** RDP browser setup differs from SSH/VNC and native clients. Inspect the full official prerequisites; a healthy tunnel is not a successful RDP session.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-browser/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/). Documentation reviewed: **2026-12-05**.

<a id="ssh-browser"></a>

## Render an SSH terminal in the browser

**Before you begin:** A reachable SSH server, eligible domain, connected tunnel and restrictive Access policy.

1. In Networking → Tunnels → tunnel → Routes → Add route → Published application, choose ssh.example.com. Use Service SSH with localhost:22 only when the connector can reach that service.
2. Create the matching self-hosted Access app first for private access. Edit it under Zero Trust → Access controls → Applications; enable Allow access through browser-based RDP, SSH, or VNC sessions → SSH and save.
3. Confirm server username/identity requirements in the linked browser-rendering guide, then visit https://ssh.example.com and sign in through Access.

**Verify the result:** Verify the terminal is connected to the intended server.

**Limits and recovery:** This is Cloudflare browser rendering, not FlareArc built-in SSH. Browser rendering is hostname-based, not a path-specific terminal.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-browser-rendering/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/). Documentation reviewed: **2026-12-05**.

<a id="vnc-browser"></a>

## Render a VNC desktop in the browser

**Before you begin:** A working VNC server and restrictive Access protection on an eligible hostname.

1. Verify the actual VNC port locally; display :1 commonly uses 5901. Keep the server private.
2. In Networking → Tunnels → tunnel → Routes → Add route → Published application, choose vnc.example.com and Service TCP with the reachable server address/port.
3. Edit the matching self-hosted Access app → enable Allow access through browser-based RDP, SSH, or VNC sessions → VNC. Review identity/server-username requirements, save and visit the hostname.

**Verify the result:** Sign in with the intended identity and verify the desktop/VNC credentials as required.

**Limits and recovery:** Do not use the SSH or RDP route type for the documented VNC flow. Port and server implementation can differ.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/vnc-browser-rendering/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/). Documentation reviewed: **2026-12-05**.

<a id="remote-native"></a>

## Connect with native SSH, RDP or VNC clients

**Before you begin:** Choose one supported native method and keep its connector/client process running.

1. For native SSH over a protected hostname, use a Tunnel SSH route plus Access, install client-side cloudflared and configure SSH ProxyCommand with cloudflared access ssh --hostname %h as documented. Verify the SSH host key.
2. For native RDP over a protected hostname, use Service RDP and Access. Run cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389 on the client, then connect the RDP client to localhost:13389 with Windows credentials.
3. For native VNC over a private network, create the intended Tunnel CIDR route, enroll Cloudflare One Client and review split-tunnel/network policy. Connect the VNC viewer to the private IP and actual VNC port using server credentials.

**Verify the result:** Verify each native client reaches the intended host and denied identities remain denied.

**Limits and recovery:** These are separate alternatives. FlareArc may emit a localhost TCP bridge instead; follow its reviewed connection instructions for the selected method. No raw port forwarding to the Internet is required.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-cloudflared-authentication/), [Cloudflare 3](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/). Documentation reviewed: **2026-12-05**.

<a id="ssh-operator"></a>

## Prepare FlareArc built-in SSH

**Before you begin:** Operator control of the FlareArc host and a reachable SSH target.

Cloudflare Dashboard has no exact equivalent for this FlareArc workflow. Follow the operator instructions or underlying resource alternatives below.

1. The operator sets SSH_ALLOWED_TARGETS with entries in &lt;account_id&gt;@&lt;host&gt;:&lt;port&gt; format, separated by semicolons, then restarts normally. Use your real 32-character account ID and allowed target; the backend must reach it.
2. In SSH select an allowed target, enter the actual server username and chosen key/password method. Compare the host-key fingerprint with a trusted source before accepting.
3. Connect deliberately. If FlareArc is unavailable, use your authorized native SSH path or the separate Cloudflare browser/native guide.

**Verify the result:** Verify the intended host and connection state before running any command.

**Limits and recovery:** Cloudflare OAuth is not SSH authentication. Dashboard cannot reproduce FlareArc target allowlists or its built-in terminal.

[Existing operator runbook](RUNBOOK.md) · [MCP configuration](../README.md#access-and-security)

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/). Documentation reviewed: **2026-12-05**.

<a id="mcp"></a>

## Connect an MCP client to FlareArc

**Before you begin:** An operator-enabled FlareArc MCP endpoint and a supported authenticated client.

Cloudflare Dashboard has no exact equivalent for this FlareArc workflow. Follow the operator instructions or underlying resource alternatives below.

1. The operator sets MCP_ENABLED=true and restarts using the existing MCP runbook. Opening help cannot enable the service.
2. In MCP Server → Integrations choose your supported client and use its actual endpoint/configuration. Complete OAuth in that client and review account, zone, tool scope and expiry; read-only is the default.
3. Refresh Agents to inspect the real grant. Review every mutation plan before approving; apply only through the supported flow, and revoke access when no longer needed.

**Verify the result:** Confirm the grant and an authorized read in Activity. Copying configuration is not a connection.

**Limits and recovery:** There is no native Cloudflare control for FlareArc grants, approvals or plan/apply. When FlareArc is down, use the corresponding resource guides instead.

[Existing operator runbook](RUNBOOK.md) · [MCP configuration](../README.md#access-and-security)

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-members/manage/). Documentation reviewed: **2026-12-05**.

<a id="preferences"></a>

## Review preferences and authorization

**Before you begin:** Your current FlareArc browser/account session.

Cloudflare Dashboard has no exact equivalent for this FlareArc workflow. Follow the operator instructions or underlying resource alternatives below.

1. Use the account picker and Settings to inspect the active account, granted scopes and language/theme. Reconnect only through the existing supported login flow if required.
2. Guidance preferences can hide invitations/checklists without disabling manual help. Reset changes guidance preferences for the current browser/account only.
3. For missing Cloudflare privileges, ask the account administrator to review membership. On return, explicitly refresh the resource; opening Dashboard is not success evidence.

**Verify the result:** Confirm preferences take effect without changing resources or drafts.

**Limits and recovery:** Guidance preferences are shared by account/browser; there is no verified per-user identity or cross-browser sync. Cloudflare Dashboard cannot edit FlareArc preferences.

[Existing operator runbook](RUNBOOK.md) · [MCP configuration](../README.md#access-and-security)

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-members/manage/). Documentation reviewed: **2026-12-05**.

<a id="rdp-native"></a>

## Use a native RDP client

**Before you begin:** A reachable Windows RDP server, protected hostname and client-side cloudflared.

1. Create/reuse the tunnel. In Routes → Add route → Published application set rdp.example.com, Service RDP and the origin address, for example localhost:3389 on the connector host.
2. Attach restrictive Access protection for that hostname before exposing the private server. Install cloudflared on the client.
3. Run the client command shown below and keep it running. In the native RDP client connect to localhost:13389, complete Access login and use the Windows server credentials.

```
cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389
```

**Verify the result:** Verify the intended desktop and Access policy result.

**Limits and recovery:** 13389 is an example free local port. The tunnel origin port remains the actual server port; no public raw RDP listener is needed.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-cloudflared-authentication/). Documentation reviewed: **2026-12-05**.

<a id="ssh-native"></a>

## Use native SSH through Access

**Before you begin:** SSH server credentials, a protected hostname and cloudflared installed on both sides.

1. Create/reuse a tunnel. In Routes → Add route → Published application set ssh.example.com, Service SSH and the reachable SSH server address/port.
2. Create the restrictive Access app for the hostname. On the client edit ~/.ssh/config with the example below, using the actual installed cloudflared executable path when necessary.
3. Run ssh username@ssh.example.com with your real server username. Complete Access login, verify the host fingerprint and use your authorized SSH credentials.

```
Host ssh.example.com
  ProxyCommand cloudflared access ssh --hostname %h
```

**Verify the result:** Confirm the connected server before running commands.

**Limits and recovery:** Access authorization and SSH server authentication are separate. Do not disable host-key checks.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/). Documentation reviewed: **2026-12-05**.

<a id="vnc-native"></a>

## Use a native VNC viewer over a private route

**Before you begin:** A working VNC service and approved Cloudflare One Client/network configuration.

1. Create/reuse a tunnel and go to Networking → Routes → Create route → Tunnel CIDR. Enter the smallest required server IP/CIDR, correct connector/VNET, then Create route.
2. Deploy Cloudflare One Client in Traffic and DNS mode and define device enrollment rules using the linked guide. Configure Split Tunnels so this IP is included; in Exclude mode preserve exclusions for unrelated private networks.
3. Review shared changes before enabling Traffic controls → Traffic settings → Proxy and inspection → Allow Secure Web Gateway to proxy traffic → TCP. Restrict network policy to intended identities and VNC target/port.
4. Enroll/connect the intended client. Open the native VNC viewer to the private server IP and actual listening port, then authenticate with VNC credentials.

**Verify the result:** Verify the desktop, correct VNET and denied-identity behavior.

**Limits and recovery:** This private-network alternative differs from FlareArc’s generated localhost bridge. Do not mix methods or open a raw public VNC port.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/connect-cidr/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/). Documentation reviewed: **2026-12-05**.

<a id="workers-kv"></a>

## Create a KV namespace for a binding

**Before you begin:** Workers KV access in the intended account.

1. In the account dashboard open Workers KV → Create instance. Name the namespace app-cache and select Create.
2. Select the Worker → Bindings → Add binding → KV namespace. Set the variable name CACHE and select app-cache, then deploy/save as required.
3. Read back the namespace identity and use env.CACHE in application code. Only perform an explicit reviewed read/write to verify it.

**Verify the result:** Verify the binding and deliberate operation independently.

**Limits and recovery:** There is no standalone KV Manager page in FlareArc. KV consistency/retention differs from a transactional SQL database.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/kv/get-started/), [Cloudflare 2](https://developers.cloudflare.com/kv/concepts/kv-bindings/). Documentation reviewed: **2026-12-05**.

## Review before retrying

After a timeout or partial result, inspect existing resources before retrying. Returning from Dashboard does not confirm success; use the service’s Refresh control.

<a id="r2-activation"></a>

## Activate R2 only when you need storage

**Before you begin:** A Cloudflare account with permission to manage R2 and any billing setup Cloudflare requests.

1. At dash.cloudflare.com, select the account you use in FlareArc. Open Storage & databases → R2 Object Storage → Overview. If Cloudflare shows activation or checkout, review the plan, pricing and payment details there.
2. Complete activation only if you want R2. Free included usage has limits; FlareArc never subscribes on your behalf. You do not need a domain or public bucket.
3. Return to FlareArc → R2 Cloud → Check setup when needed → Check again. A successful bucket-list read confirms read access even when the list is empty. Create a bucket only through an explicit create action.

**Verify the result:** The correct account returns its real bucket list or a successful empty list. Check transfer authorization and selected-bucket CORS separately.

**Limits and recovery:** A 403, unknown response or failed read does not prove R2 is inactive. Ask the account administrator about membership. Payment information belongs only on Cloudflare.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/r2/get-started/). Documentation reviewed: **2026-12-05**.

<a id="zero-trust"></a>

## Set up a Zero Trust organization

**Before you begin:** Only Access-dependent tasks need this setup. Pages, D1, private R2 storage and ordinary Workers do not.

1. At dash.cloudflare.com, select the correct account and open Zero Trust. If the onboarding screen appears, choose a team name: this identifies your organization and its Cloudflare Access domain. Keep an existing organization rather than creating a duplicate.
2. Review the subscription choices and payment details on Cloudflare. Its current onboarding requires payment details even for the Free plan; check the displayed plan and limits before confirming. FlareArc does not choose a plan or collect billing details.
3. Complete the Cloudflare onboarding, then return to FlareArc → Access Apps → Check setup when needed → Check again. After the organization is confirmed, configure an application and its policy through their existing flows.

**Verify the result:** The organization read returns an auth domain for the selected account. Verify the real application, login policy and connector separately before accessing a protected service.

**Limits and recovery:** An empty app list is not evidence that the organization is missing. A 404, 403 or unfamiliar API response remains unverified. If the organization cannot be read with your grant, use the dashboard and ask the account administrator; reconnecting cannot increase your membership.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/setup/), [Cloudflare 2](https://developers.cloudflare.com/api/resources/zero_trust/subresources/organizations/methods/list/). Documentation reviewed: **2026-12-05**.

<a id="domain-readiness"></a>

## Add or activate a domain for a domain-based task

**Before you begin:** Only add a domain you control when the task needs DNS, a custom hostname, redirects or domain email.

1. Check the selected FlareArc account first. No visible zones may mean a different account or limited grant; it does not prove you own no domain. Pages, D1 and account-level tasks remain usable without adding one.
2. If you need a new zone, open Cloudflare Dashboard → Onboard a domain, enter your existing registered domain and choose the setup/plan that fits your account. Review imported DNS records before changing anything at your registrar.
3. For a full setup, copy the exact assigned nameservers from the domain Overview and update them at your registrar. Preserve existing mail records. Return to the zone Overview to check activation, then refresh FlareArc and select the correct zone.

**Verify the result:** The selected zone reports active before you rely on proxied production traffic. Pending or initializing is a real waiting state, not active. DNS editing may still be available while pending.

**Limits and recovery:** Nameserver verification takes time. Do not purchase a domain just to complete onboarding. Permission errors are not an empty zone list; ask the account administrator to check the grant and membership.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-domains/add-site/), [Cloudflare 2](https://developers.cloudflare.com/dns/zone-setups/full-setup/setup/), [Cloudflare 3](https://developers.cloudflare.com/dns/zone-setups/reference/domain-status/). Documentation reviewed: **2026-12-05**.

<a id="r2-transfers"></a>

## Authorize FlareArc file transfers

**Before you begin:** Use the intended account and a role allowed to provision scoped R2 credentials.

1. In FlareArc → R2 Cloud, expand the transfer-permission setup check and choose Check again. If Account API Tokens Write is already confirmed, do not reconnect merely to repeat consent.
2. If the configured grant is missing, choose Authorize transfers. This uses the existing Cloudflare sign-in flow. Review Account API Tokens Write under the requested sensitive permissions and approve only if you need transfers or credential provisioning. Canceling leaves other products available.
3. Return to R2 Cloud, choose the correct account and bucket, then explicitly refresh. Check bucket CORS in Storage separately. Start an actual upload/download only when ready; no API key needs to be pasted into FlareArc.

**Verify:** The grant check confirms the exact scope if Cloudflare reports its scope set. Real credential creation and transfer results confirm the account role and operation separately.

**Limits:** If the optional scope is not configured, contact the FlareArc server administrator. A role denial needs the Cloudflare account administrator, not repeated consent. If scopes are unconfirmed, do not claim permission is missing.

**Sources:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/), [Cloudflare 2](https://developers.cloudflare.com/r2/api/tokens/). **2026-12-05**.

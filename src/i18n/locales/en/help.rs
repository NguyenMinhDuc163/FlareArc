use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    (
        "help.manual.account.title",
        r###"Choose an account and task"###,
    ),
    (
        "help.manual.account.prereq",
        r###"Sign in with the membership needed for your task."###,
    ),
    (
        "help.manual.account.verify",
        r###"Confirm the correct account and resource are visible; return to FlareArc and explicitly refresh."###,
    ),
    (
        "help.manual.account.limit",
        r###"OAuth consent cannot exceed your Cloudflare membership. Unknown counts do not mean zero resources."###,
    ),
    (
        "help.manual.account.s0",
        r###"At dash.cloudflare.com, choose the account that owns the resource. A zone is one domain; Workers, D1 and R2 can be used without one."###,
    ),
    (
        "help.manual.account.s1",
        r###"Open the product you need. If a domain is required, use Onboard a domain and follow the DNS onboarding instructions before changing nameservers."###,
    ),
    (
        "help.manual.account.s2",
        r###"For missing access, ask an account administrator to inspect Members and the assigned role/resource scope. Reconnect FlareArc only through its supported sign-in flow."###,
    ),
    (
        "help.manual.dns-record.title",
        r###"Add or edit a DNS record"###,
    ),
    (
        "help.manual.dns-record.prereq",
        r###"An eligible zone, DNS edit access and the real destination from your service provider."###,
    ),
    (
        "help.manual.dns-record.verify",
        r###"Verify the saved type/name/value, DNS resolution after cache expiry and the actual service separately."###,
    ),
    (
        "help.manual.dns-record.limit",
        r###"Proxy is for eligible traffic; verification, mail and unsupported protocols may require DNS only."###,
    ),
    (
        "help.manual.dns-record.s0",
        r###"Choose the account and domain, then DNS → Records → Add record, or Edit an existing matching record."###,
    ),
    (
        "help.manual.dns-record.s1",
        r###"For an A record use Name api and your real public IPv4; 203.0.113.10 is documentation only. AAAA takes IPv6; CNAME takes a hostname, not a URL. MX needs mail-host priority; TXT needs the exact provider value."###,
    ),
    (
        "help.manual.dns-record.s2",
        r###"Review Proxy status and TTL; use Auto when appropriate. Save, then inspect the record rather than creating a duplicate after a timeout."###,
    ),
    (
        "help.manual.tunnel-connector.title",
        r###"Create a tunnel and connect a server"###,
    ),
    (
        "help.manual.tunnel-connector.prereq",
        r###"A server with outbound connectivity, tunnel edit access; a domain is needed only for a published hostname."###,
    ),
    (
        "help.manual.tunnel-connector.verify",
        r###"A connected connector/Healthy status proves the tunnel link, not origin availability."###,
    ),
    (
        "help.manual.tunnel-connector.limit",
        r###"Keep the generated token private. Local configuration belongs on the locally managed connector; do not replace it with a remote ingress flow."###,
    ),
    (
        "help.manual.tunnel-connector.s0",
        r###"Choose your account → Networking → Tunnels → Create Tunnel. Name it home-server and select Create Tunnel; reuse an existing remotely managed tunnel when suitable."###,
    ),
    (
        "help.manual.tunnel-connector.s1",
        r###"Under Setup Environment choose the actual OS and architecture. Run the generated Install and Run commands on the connector host yourself."###,
    ),
    (
        "help.manual.tunnel-connector.s2",
        r###"Wait for the connector to connect and select Continue. Read the tunnel status and connector list."###,
    ),
    (
        "help.manual.tunnel-public.title",
        r###"Connect a private service through a hostname"###,
    ),
    (
        "help.manual.tunnel-public.prereq",
        r###"An origin reachable from cloudflared, a connected tunnel and a suitable domain."###,
    ),
    (
        "help.manual.tunnel-public.verify",
        r###"Open the hostname with the intended identity. Check DNS, Access, connector and origin separately; refresh existing FlareArc diagnostics on return."###,
    ),
    (
        "help.manual.tunnel-public.limit",
        r###"Quick Connect is orchestration, not a native Cloudflare wizard. A partial report means inspect existing IDs first; do not create duplicate resources or bypass checks."###,
    ),
    (
        "help.manual.tunnel-public.s0",
        r###"For a private service, first create the restrictive Access application for app.example.com using the Access guide below."###,
    ),
    (
        "help.manual.tunnel-public.s1",
        r###"Open Networking → Tunnels → the tunnel → Routes → Add route → Published application. Set Hostname to app and choose example.com."###,
    ),
    (
        "help.manual.tunnel-public.s2",
        r###"Set Service URL to the address reachable by the connector, for example http://localhost:3000 only in the same network namespace. A UI with separate Type and URL fields needs HTTP plus localhost:3000."###,
    ),
    (
        "help.manual.tunnel-public.s3",
        r###"Review route order, conflicts and DNS. Current docs show Add route in the Tunnel starter and Save in the Routes guide; use the displayed final control, then read back route and CNAME before adding anything else."###,
    ),
    (
        "help.manual.tunnel-private.title",
        r###"Route a private IP network"###,
    ),
    (
        "help.manual.tunnel-private.prereq",
        r###"A connected cloudflared tunnel and client/network authorization."###,
    ),
    (
        "help.manual.tunnel-private.verify",
        r###"Connect the authorized client and verify the target service, not just the route entry."###,
    ),
    (
        "help.manual.tunnel-private.limit",
        r###"Creating a route alone does not capture client traffic. A CIDR route is not a published application hostname."###,
    ),
    (
        "help.manual.tunnel-private.s0",
        r###"Open Networking → Routes → Create route → Tunnel CIDR."###,
    ),
    (
        "help.manual.tunnel-private.s1",
        r###"Select the connector and enter the smallest required IP/CIDR. Select the correct virtual network when ranges overlap, then Create route."###,
    ),
    (
        "help.manual.tunnel-private.s2",
        r###"Configure the Cloudflare One Client enrollment, split tunnels and network policy using the linked private-network guide; review account-wide policy changes first."###,
    ),
    (
        "help.manual.pages-git.title",
        r###"Deploy a Pages Git project"###,
    ),
    (
        "help.manual.pages-git.prereq",
        r###"A repository you can authorize and the correct framework build settings."###,
    ),
    (
        "help.manual.pages-git.verify",
        r###"Confirm the production deployment and open its URL; preview branches are separate."###,
    ),
    (
        "help.manual.pages-git.limit",
        r###"Pages and Workers Builds are different paths. Raw source upload does not compile framework projects. Missing Git access is not fixed by increasing FlareArc scopes."###,
    ),
    (
        "help.manual.pages-git.s0",
        r###"Open Workers & Pages → Create application if prompted → Get started or Continue to Pages → Import an existing Git repository."###,
    ),
    (
        "help.manual.pages-git.s1",
        r###"Authorize GitHub/GitLab and select the repository → Begin setup. If it is missing, review the Cloudflare GitHub App repository access; private repository support in the provider does not imply private discovery in FlareArc."###,
    ),
    (
        "help.manual.pages-git.s2",
        r###"Set project name, Production branch and framework. Use the real Build command, Build output directory and Root directory; a Vite example uses npm run build and dist, not universal defaults."###,
    ),
    (
        "help.manual.pages-git.s3",
        r###"Save and deploy; inspect build logs and the production URL. Change Git-managed source through the repository."###,
    ),
    (
        "help.manual.pages-domain.title",
        r###"Attach a Pages custom domain"###,
    ),
    (
        "help.manual.pages-domain.prereq",
        r###"A working Pages project and control over the desired hostname/DNS."###,
    ),
    (
        "help.manual.pages-domain.verify",
        r###"Wait for active domain/certificate status, then open HTTPS."###,
    ),
    (
        "help.manual.pages-domain.limit",
        r###"A pre-existing DNS record may belong to another service. Inspect it before replacing it."###,
    ),
    (
        "help.manual.pages-domain.s0",
        r###"Select Workers & Pages → your Pages project → Custom domains → Set up a custom domain."###,
    ),
    (
        "help.manual.pages-domain.s1",
        r###"Enter site.example.com → Continue. Review existing DNS before accepting the proposed change; an apex needs the zone in the project account."###,
    ),
    (
        "help.manual.pages-domain.s2",
        r###"For external subdomain DNS, associate it with Pages first, then add the CNAME to your project pages.dev hostname at the DNS provider."###,
    ),
    (
        "help.manual.pages-settings.title",
        r###"Review Pages environments and build settings"###,
    ),
    (
        "help.manual.pages-settings.prereq",
        r###"Access to the project and knowledge of its production branch."###,
    ),
    (
        "help.manual.pages-settings.verify",
        r###"Verify the intended environment and build result; a saved setting does not redeploy existing code by itself."###,
    ),
    (
        "help.manual.pages-settings.limit",
        r###"Workers Builds uses different settings. Follow its official guide rather than assuming Pages controls exist."###,
    ),
    (
        "help.manual.pages-settings.s0",
        r###"Select the Pages project → Settings. In Build review build command, output/root directory and Branch control."###,
    ),
    (
        "help.manual.pages-settings.s1",
        r###"Configure the intended production or preview environment separately. Use the documented environment variable/binding controls; encrypt sensitive values instead of committing them to Git."###,
    ),
    (
        "help.manual.pages-settings.s2",
        r###"Review Deploy hooks only when required and keep hook URLs secret. Trigger a deployment deliberately, then inspect logs."###,
    ),
    (
        "help.manual.workers-create.title",
        r###"Create and verify a basic Worker"###,
    ),
    (
        "help.manual.workers-create.prereq",
        r###"Workers edit access; no custom domain is required."###,
    ),
    (
        "help.manual.workers-create.verify",
        r###"Read back active traffic and request the endpoint deliberately. Upload/save alone is not production deployment."###,
    ),
    (
        "help.manual.workers-create.limit",
        r###"Template, editor and create labels differ across current official guides; a provider rollout may require the linked CLI alternative."###,
    ),
    (
        "help.manual.workers-create.s0",
        r###"Open Workers & Pages → Create application. The learning path documents Create Worker → Deploy; the newer dashboard guide starts with templates/Git. Follow the available documented variant."###,
    ),
    (
        "help.manual.workers-create.s1",
        r###"For the basic editor/Hello World flow, name the Worker and deploy static code such as: export default { fetch() { return Response.json({ ok: true }); } };. If the editor is absent, use the official CLI guide instead."###,
    ),
    (
        "help.manual.workers-create.s2",
        r###"Inspect the actual deployment, then open the enabled workers.dev URL and verify its JSON response. For an existing Git-managed Worker edit the repository, not downloaded build output."###,
    ),
    (
        "help.manual.workers-create.example",
        r###"export default {
  fetch() { return Response.json({ ok: true }); }
};"###,
    ),
    (
        "help.manual.workers-endpoint.title",
        r###"Configure workers.dev and public exposure"###,
    ),
    (
        "help.manual.workers-endpoint.prereq",
        r###"An existing Worker and account settings access."###,
    ),
    (
        "help.manual.workers-endpoint.verify",
        r###"Confirm both active deployment and enabled routing."###,
    ),
    (
        "help.manual.workers-endpoint.limit",
        r###"FlareArc login does not secure runtime HTTP requests. Disabling workers.dev does not disable custom domains or routes."###,
    ),
    (
        "help.manual.workers-endpoint.s0",
        r###"Open Workers & Pages. Under Your subdomain use Change to configure the account workers.dev subdomain; review impact on existing Workers before renaming."###,
    ),
    (
        "help.manual.workers-endpoint.s1",
        r###"For an existing Worker, open Workers & Pages → select the Worker → Domains. Review workers.dev and Preview URLs separately. Account-level subdomain setup is under Workers & Pages account subdomain settings; do not rename an existing account address."###,
    ),
    (
        "help.manual.workers-endpoint.s2",
        r###"Save the explicit exposure setting, then read back the enabled URL and test access."###,
    ),
    (
        "help.manual.workers-binding.title",
        r###"Bind a Cloudflare resource to a Worker"###,
    ),
    (
        "help.manual.workers-binding.prereq",
        r###"An existing same-account resource and permission to edit the Worker."###,
    ),
    (
        "help.manual.workers-binding.verify",
        r###"Verify resource identity and variable name, then deliberately exercise the intended application operation."###,
    ),
    (
        "help.manual.workers-binding.limit",
        r###"A binding grants resource access to code. Detaching it does not delete data. Git configuration may overwrite Dashboard edits."###,
    ),
    (
        "help.manual.workers-binding.s0",
        r###"Select Workers & Pages → Worker → Bindings → Add binding. Choose the resource type documented for that service."###,
    ),
    (
        "help.manual.workers-binding.s1",
        r###"For D1 select D1 database, set Variable name DB and select the database. For KV/R2 use the matching namespace/bucket; create a missing resource in its product first."###,
    ),
    (
        "help.manual.workers-binding.s2",
        r###"Confirm with the displayed binding save/deploy control. Read back the binding and use env.DB in code; service/email bindings require their own documented configuration and eligibility."###,
    ),
    (
        "help.manual.workers-secret.title",
        r###"Set a Worker variable or secret"###,
    ),
    (
        "help.manual.workers-secret.prereq",
        r###"Know which values are sensitive and which environment receives the change."###,
    ),
    (
        "help.manual.workers-secret.verify",
        r###"Confirm the name exists and the intended application can use it without printing its value."###,
    ),
    (
        "help.manual.workers-secret.limit",
        r###"Secret values cannot be read back. A secret change can immediately affect production; code rollback is not a secret recovery mechanism."###,
    ),
    (
        "help.manual.workers-secret.s0",
        r###"Select Workers & Pages → Worker → Settings → Variables and Secrets → Add."###,
    ),
    (
        "help.manual.workers-secret.s1",
        r###"Choose Secret for API keys/passwords; enter Variable name and Value in the provider UI. Plain text variables are for non-sensitive configuration."###,
    ),
    (
        "help.manual.workers-secret.s2",
        r###"Select Deploy when ready. Update consumers if rotating a value; never paste real credentials into help, Git or a shared screenshot."###,
    ),
    (
        "help.manual.workers-release.title",
        r###"Review Worker versions and traffic"###,
    ),
    (
        "help.manual.workers-release.prereq",
        r###"An existing Worker, a known good version and review of data compatibility."###,
    ),
    (
        "help.manual.workers-release.verify",
        r###"Active version IDs and traffic must match the reviewed plan."###,
    ),
    (
        "help.manual.workers-release.limit",
        r###"Rollback changes code traffic, not database/storage contents, cron or domains. Dashboard controls may differ; use the verified CLI guide if a control is unavailable."###,
    ),
    (
        "help.manual.workers-release.s0",
        r###"Select Workers & Pages → Worker → Deployments. Inspect current version IDs and production percentages."###,
    ),
    (
        "help.manual.workers-release.s1",
        r###"For a gradual rollout follow the documented deployment flow to choose two versions and percentages totaling 100. The official CLI alternative uses wrangler versions upload then wrangler versions deploy."###,
    ),
    (
        "help.manual.workers-release.s2",
        r###"For an editor-based change, use Edit code → the arrow beside Deploy → Save to create an inactive version; then Deployments → Promote deployment. Review before changing traffic or rolling back, and read back active versions/errors."###,
    ),
    (
        "help.manual.workers-routing.title",
        r###"Attach a Worker domain or route"###,
    ),
    (
        "help.manual.workers-routing.prereq",
        r###"A suitable active zone and no conflicting DNS/Tunnel/Pages association."###,
    ),
    (
        "help.manual.workers-routing.verify",
        r###"Check routing and actual HTTP response separately."###,
    ),
    (
        "help.manual.workers-routing.limit",
        r###"Do not overwrite a hostname attached to another service. A custom domain and a route have different origin behavior."###,
    ),
    (
        "help.manual.workers-routing.s0",
        r###"Select Workers & Pages → Worker → Settings → Domains & Routes → Add. Choose Custom Domain when the Worker is the origin."###,
    ),
    (
        "help.manual.workers-routing.s1",
        r###"Enter api.example.com, review DNS/certificate effects and use Add Custom Domain. For a route in front of an existing proxied origin, follow the Routes guide and use a narrow pattern."###,
    ),
    (
        "help.manual.workers-routing.s2",
        r###"Read back the domain/route and certificate status before deliberately requesting the hostname."###,
    ),
    (
        "help.manual.workers-cron.title",
        r###"Configure a Worker schedule"###,
    ),
    (
        "help.manual.workers-cron.prereq",
        r###"The deployed module exports a scheduled handler."###,
    ),
    (
        "help.manual.workers-cron.verify",
        r###"Inspect the schedule and later invocation evidence in Cron events/Logs."###,
    ),
    (
        "help.manual.workers-cron.limit",
        r###"Adding a schedule does not run it immediately. UTC differs from your local timezone; propagation can take minutes."###,
    ),
    (
        "help.manual.workers-cron.s0",
        r###"For a Dashboard-managed Worker, select Workers & Pages → Worker → Settings → Triggers → Cron Triggers."###,
    ),
    (
        "help.manual.workers-cron.s1",
        r###"Add the five-field UTC expression, for example 0 * * * * for hourly, through the displayed schedule control. Keep existing schedules you still need."###,
    ),
    (
        "help.manual.workers-cron.s2",
        r###"For a Wrangler/Git-managed project, manage triggers.crons in configuration instead; deploy deliberately and allow propagation."###,
    ),
    (
        "help.manual.workers-observe.title",
        r###"Inspect Worker logs and HTTP behavior"###,
    ),
    (
        "help.manual.workers-observe.prereq",
        r###"A deployed Worker; avoid logging sensitive values."###,
    ),
    (
        "help.manual.workers-observe.verify",
        r###"A request response proves that request only. Empty or sampled logs do not establish health."###,
    ),
    (
        "help.manual.workers-observe.limit",
        r###"Provider retention and sampling apply. FlareArc tail data is temporary and redaction is best-effort."###,
    ),
    (
        "help.manual.workers-observe.s0",
        r###"Open Workers & Pages → Worker → Logs → Live for the documented real-time view."###,
    ),
    (
        "help.manual.workers-observe.s1",
        r###"Deliberately send a safe request to the intended endpoint and inspect the corresponding event. Use the Worker metrics view for the intended time window."###,
    ),
    (
        "help.manual.workers-observe.s2",
        r###"If browser Playground cannot read a response, inspect CORS, Access and redirects; use a documented native client rather than weakening authentication."###,
    ),
    (
        "help.manual.r2-bucket.title",
        r###"Create a private R2 bucket and upload"###,
    ),
    (
        "help.manual.r2-bucket.prereq",
        r###"R2 availability and informed approval of any subscription/usage costs."###,
    ),
    (
        "help.manual.r2-bucket.verify",
        r###"Verify the completed object, not just byte progress."###,
    ),
    (
        "help.manual.r2-bucket.limit",
        r###"Native R2 has no equivalent of managed Drive Trash. Do not modify .flarearc/ metadata or use public access as an upload fix."###,
    ),
    (
        "help.manual.r2-bucket.s0",
        r###"Select Storage & databases → R2 → Overview. If activation is required, review the checkout yourself before proceeding."###,
    ),
    (
        "help.manual.r2-bucket.s1",
        r###"Use Create bucket in the R2 interface, choose a unique lowercase name such as app-files and review location/jurisdiction. Keep public access disabled. If creation controls differ, use the linked bucket guide/CLI alternative."###,
    ),
    (
        "help.manual.r2-bucket.s2",
        r###"Open the bucket and use Upload to choose a non-sensitive file. Inspect the resulting key and size in the object listing."###,
    ),
    (
        "help.manual.r2-cors.title",
        r###"Allow a specific browser origin"###,
    ),
    (
        "help.manual.r2-cors.prereq",
        r###"Know the exact application origin, required methods and headers."###,
    ),
    (
        "help.manual.r2-cors.verify",
        r###"Verify preflight and the intended operation; CORS errors can hide an expired URL error."###,
    ),
    (
        "help.manual.r2-cors.limit",
        r###"CORS is not authentication. Do not use wildcard origins or public buckets as a blanket fix."###,
    ),
    (
        "help.manual.r2-cors.s0",
        r###"Open R2 → your bucket → Settings → CORS Policy → Add CORS policy → JSON."###,
    ),
    (
        "help.manual.r2-cors.s1",
        r###"For a PUT upload example, set AllowedOrigins to ["https://app.example.com"], AllowedMethods to ["PUT"], AllowedHeaders to ["Content-Type"] and ExposeHeaders to ["ETag"]. Adjust only to actual client requirements."###,
    ),
    (
        "help.manual.r2-cors.s2",
        r###"Review the complete policy and Save. Retry the intended request from that exact origin with a valid signed URL."###,
    ),
    (
        "help.manual.r2-cors.example",
        r###"[{
  "AllowedOrigins": ["https://app.example.com"],
  "AllowedMethods": ["PUT"],
  "AllowedHeaders": ["Content-Type"],
  "ExposeHeaders": ["ETag"]
}]"###,
    ),
    (
        "help.manual.r2-keys.title",
        r###"Create scoped S3 access"###,
    ),
    (
        "help.manual.r2-keys.prereq",
        r###"R2 active; permission to create the appropriate user/account token."###,
    ),
    (
        "help.manual.r2-keys.verify",
        r###"Use a least-privilege read against the selected bucket and verify denied access elsewhere."###,
    ),
    (
        "help.manual.r2-keys.limit",
        r###"S3 credentials are different from FlareArc OAuth. Do not put the secret in browser code or shared connection exports."###,
    ),
    (
        "help.manual.r2-keys.s0",
        r###"Open R2 object storage → Account Details → API Tokens → Manage. Choose Create User API token or Create Account API token according to your role."###,
    ),
    (
        "help.manual.r2-keys.s1",
        r###"Choose Object Read or Object Read and Write, select only the intended buckets and expiry when available, then explicitly create the token."###,
    ),
    (
        "help.manual.r2-keys.s2",
        r###"Store the one-time Access Key ID and Secret Access Key in a trusted backend. Use the account S3 endpoint; select the documented jurisdiction endpoint when applicable."###,
    ),
    (
        "help.manual.r2-presigned.title",
        r###"Share one object temporarily"###,
    ),
    (
        "help.manual.r2-presigned.prereq",
        r###"A private bucket and a trusted server-side S3 signer."###,
    ),
    (
        "help.manual.r2-presigned.verify",
        r###"Test the intended operation and confirm expiry; never paste a real signed URL into support/help text."###,
    ),
    (
        "help.manual.r2-presigned.limit",
        r###"Anyone holding the URL can use its permitted operation until expiry. It does not make the entire bucket public."###,
    ),
    (
        "help.manual.r2-presigned.s0",
        r###"Read the exact bucket and object key from R2. Choose GET for download, the intended object and a short expiry."###,
    ),
    (
        "help.manual.r2-presigned.s1",
        r###"Generate a presigned URL using the official S3 SDK example with scoped credentials in your backend; no equivalent native share button is assumed."###,
    ),
    (
        "help.manual.r2-presigned.s2",
        r###"Give the URL only to the intended recipient; for browser requests configure the exact CORS origin if needed."###,
    ),
    (
        "help.manual.d1-query.title",
        r###"Create D1 and run a safe query"###,
    ),
    (
        "help.manual.d1-query.prereq",
        r###"D1 edit access; choose the intended database/location before writing."###,
    ),
    (
        "help.manual.d1-query.verify",
        r###"The result should contain ok = 1; this does not prove your application tables exist."###,
    ),
    (
        "help.manual.d1-query.limit",
        r###"D1 uses SQLite semantics, not a generic TCP host/port or PostgreSQL DATABASE_URL."###,
    ),
    (
        "help.manual.d1-query.s0",
        r###"Select D1 SQL database in the account dashboard → Create Database. Name it app-db and review the location/jurisdiction options shown."###,
    ),
    (
        "help.manual.d1-query.s1",
        r###"Open the selected database → Console. Enter SELECT 1 AS ok; and explicitly execute it."###,
    ),
    (
        "help.manual.d1-query.s2",
        r###"Inspect the returned row. Review schema/column/index changes separately; use bound parameters for application input."###,
    ),
    ("help.manual.d1-query.example", r###"SELECT 1 AS ok;"###),
    (
        "help.manual.d1-connect.title",
        r###"Connect application code to D1"###,
    ),
    (
        "help.manual.d1-connect.prereq",
        r###"Choose whether code runs in Workers or a trusted external backend."###,
    ),
    (
        "help.manual.d1-connect.verify",
        r###"Verify binding/database identity and the deliberate read result."###,
    ),
    (
        "help.manual.d1-connect.limit",
        r###"Cloudflare has no native equivalent of FlareArc Gateway policies, one-time keys or managed lifecycle. A proxy is an alternative architecture, not a clone."###,
    ),
    (
        "help.manual.d1-connect.s0",
        r###"For Workers, select the Worker → Bindings → Add binding → D1 database; name it DB and select the same-account database. Save/deploy as prompted."###,
    ),
    (
        "help.manual.d1-connect.s1",
        r###"Use env.DB.prepare("SELECT 1 AS ok").first() in your own authenticated handler. For an external backend use the documented D1 REST API with a narrowly scoped server-side token."###,
    ),
    (
        "help.manual.d1-connect.s2",
        r###"If using an independently deployed proxy Worker, implement and review its allowed queries and authentication yourself. Inspect returned data without exposing tokens."###,
    ),
    (
        "help.manual.d1-restore.title",
        r###"Review a D1 point-in-time restore"###,
    ),
    (
        "help.manual.d1-restore.prereq",
        r###"Correct database, a current export and an approved restore window."###,
    ),
    (
        "help.manual.d1-restore.verify",
        r###"Read the restored schema/data and validate application behavior."###,
    ),
    (
        "help.manual.d1-restore.limit",
        r###"Restore changes real data. Available retention depends on the plan/storage version; help never performs a restore."###,
    ),
    (
        "help.manual.d1-restore.s0",
        r###"Select the database and inspect Time Travel/bookmark history in its supported interface. If Dashboard controls are unavailable, use the official Wrangler Time Travel guide."###,
    ),
    (
        "help.manual.d1-restore.s1",
        r###"Record the database ID and chosen UTC timestamp/bookmark, export current data and review the effect on writes after that point."###,
    ),
    (
        "help.manual.d1-restore.s2",
        r###"After review, use wrangler d1 time-travel restore app-db --bookmark=<reviewed-bookmark> for the selected database. Replace app-db and the bookmark with the reviewed target; inspect the result before any retry."###,
    ),
    (
        "help.manual.d1-import.title",
        r###"Import SQL or migrate CSV deliberately"###,
    ),
    (
        "help.manual.d1-import.prereq",
        r###"A backup, reviewed schema and target database identity."###,
    ),
    (
        "help.manual.d1-import.verify",
        r###"Confirm schema and expected row counts; partial results are not full success."###,
    ),
    (
        "help.manual.d1-import.limit",
        r###"Keep database exports private. R2 backups require the correct account and jurisdiction, and are distinct from Time Travel."###,
    ),
    (
        "help.manual.d1-import.s0",
        r###"Review SQL statements, encoding, dependencies and destructive operations. Raw SQLite binary files must be converted to supported SQL first."###,
    ),
    (
        "help.manual.d1-import.s1",
        r###"Use documented Wrangler d1 execute with the chosen database, --remote and the reviewed --file. A CSV needs deliberate conversion/column mapping; do not assume a native copy of FlareArc CSV jobs."###,
    ),
    (
        "help.manual.d1-import.s2",
        r###"Inspect statement/job outcomes and query the intended tables. For an interrupted import inspect what exists before resuming."###,
    ),
    (
        "help.manual.mail-routing.title",
        r###"Forward mail to a verified inbox"###,
    ),
    (
        "help.manual.mail-routing.prereq",
        r###"A Cloudflare DNS domain and an inbox you control; review existing mail DNS first."###,
    ),
    (
        "help.manual.mail-routing.verify",
        r###"Send a deliberate message from a different mailbox and inspect the destination/spam folder and provider activity."###,
    ),
    (
        "help.manual.mail-routing.limit",
        r###"Routing does not create an inbox. Review catch-all and plus-addressing scope; enabled forwarding is not delivery proof."###,
    ),
    (
        "help.manual.mail-routing.s0",
        r###"Select Compute → Email Service → Email Routing → Onboard Domain. Choose the domain, review MX/SPF/DKIM changes and select Done only after resolving existing mail conflicts."###,
    ),
    (
        "help.manual.mail-routing.s1",
        r###"In Destination Addresses submit your destination mailbox, open its verification email and select Verify email address."###,
    ),
    (
        "help.manual.mail-routing.s2",
        r###"Select the domain → Routing Rules → Create routing rule. Set Email pattern support, Action Send to an email and your verified Destination → Save."###,
    ),
    (
        "help.manual.mail-sending.title",
        r###"Verify a sending domain and send"###,
    ),
    (
        "help.manual.mail-sending.prereq",
        r###"Email Sending eligibility, Cloudflare DNS and permission to change mail records."###,
    ),
    (
        "help.manual.mail-sending.verify",
        r###"Distinguish accepted/queued, delivered, bounced and suppressed outcomes."###,
    ),
    (
        "help.manual.mail-sending.limit",
        r###"Free-plan sending requires verified destination addresses. This feature is not an inbox and does not override suppression or plan restrictions."###,
    ),
    (
        "help.manual.mail-sending.s0",
        r###"Open Compute → Email Service → Email Sending → Onboard Domain. Select the domain and review the generated sending/bounce SPF, DKIM, MX and DMARC records."###,
    ),
    (
        "help.manual.mail-sending.s1",
        r###"Keep working MX/SPF/DMARC configuration intact; resolve conflicts and select Done. Confirm provider verification and the allowed sender/recipient for the actual plan."###,
    ),
    (
        "help.manual.mail-sending.s2",
        r###"Use the documented Worker binding, REST or SMTP method with scoped credentials. Deliberately send one message to an eligible recipient, then inspect its returned outcome and activity."###,
    ),
    (
        "help.manual.mail-credentials.title",
        r###"Connect a backend with SMTP or REST"###,
    ),
    (
        "help.manual.mail-credentials.prereq",
        r###"A verified sending domain and a trusted backend that can store a scoped token."###,
    ),
    (
        "help.manual.mail-credentials.verify",
        r###"Read actual delivery/bounce status; a successful connection does not guarantee delivery."###,
    ),
    (
        "help.manual.mail-credentials.limit",
        r###"Do not put the token in client-side JavaScript or exported public files. No credential is created by opening this guide."###,
    ),
    (
        "help.manual.mail-credentials.s0",
        r###"In the Cloudflare API token interface create a token with the Email Sending permission required by the documented operation, only for the intended account."###,
    ),
    (
        "help.manual.mail-credentials.s1",
        r###"For SMTP use the documented smtp.mx.cloudflare.net TLS settings and api_token username with the token as password. For REST use the account sending endpoint from the official example."###,
    ),
    (
        "help.manual.mail-credentials.s2",
        r###"Store credentials in the backend environment/secret store, then deliberately send to an eligible recipient and inspect the provider result."###,
    ),
    (
        "help.manual.access-app.title",
        r###"Protect a self-hosted application"###,
    ),
    (
        "help.manual.access-app.prereq",
        r###"An active eligible zone and a configured identity provider/Access organization."###,
    ),
    (
        "help.manual.access-app.verify",
        r###"Test with both permitted and denied identities; inspect the app policy and hostname."###,
    ),
    (
        "help.manual.access-app.limit",
        r###"Create Access protection before exposing a private service. A policy existing by itself does not prove it is attached to this app."###,
    ),
    (
        "help.manual.access-app.s0",
        r###"Open Zero Trust → Access controls → Applications → Create new application → Self-hosted and private → Add public hostname."###,
    ),
    (
        "help.manual.access-app.s1",
        r###"Choose the exact domain/subdomain/path, add a restrictive Access policy, select identity providers and Session Duration, then Create."###,
    ),
    (
        "help.manual.access-app.s2",
        r###"For an internal origin, configure the Tunnel route afterward. Follow token-validation guidance to prevent direct-origin bypass."###,
    ),
    (
        "help.manual.access-policy.title",
        r###"Create and attach an Access policy"###,
    ),
    (
        "help.manual.access-policy.prereq",
        r###"Know the intended identities and every application sharing the policy."###,
    ),
    (
        "help.manual.access-policy.verify",
        r###"Read back the application attachment and test result."###,
    ),
    (
        "help.manual.access-policy.limit",
        r###"Bypass skips Access checks. Editing a reusable policy changes all attached applications; creating it alone grants nothing until attached."###,
    ),
    (
        "help.manual.access-policy.s0",
        r###"Open Zero Trust → Access controls → Policies → Add a policy. Enter Policy name, Action and Session duration."###,
    ),
    (
        "help.manual.access-policy.s1",
        r###"Add narrow Include selectors, mandatory Require conditions and Exclude exceptions as needed. Review Allow, Block, Bypass or Service Auth deliberately, then Save."###,
    ),
    (
        "help.manual.access-policy.s2",
        r###"Attach the policy to the intended Access application. Use Policy tester for eligible existing identities and verify real permitted/denied access."###,
    ),
    (
        "help.manual.redirect.title",
        r###"Create a Single Redirect"###,
    ),
    (
        "help.manual.redirect.prereq",
        r###"The source hostname traffic is proxied and you control the target URL."###,
    ),
    (
        "help.manual.redirect.verify",
        r###"Deliberately request the source and inspect HTTP status/Location before using a permanent redirect."###,
    ),
    (
        "help.manual.redirect.limit",
        r###"Single Redirect is not DNS or legacy Page Rules. 307/308 preserve the request method; do not redirect sensitive requests casually."###,
    ),
    (
        "help.manual.redirect.s0",
        r###"Choose the zone → Rules overview → Create rule → Redirect Rule. Enter Rule name."###,
    ),
    (
        "help.manual.redirect.s1",
        r###"Choose a narrow Custom filter expression for old.example.com and set a static Target URL https://new.example.com. Start with temporary 302 when appropriate; review query preservation."###,
    ),
    (
        "help.manual.redirect.s2",
        r###"Review loops and priority, then Deploy or Save as Draft. Place specific rules before broader matches."###,
    ),
    (
        "help.manual.rdp-browser.title",
        r###"Connect to RDP in the browser"###,
    ),
    (
        "help.manual.rdp-browser.prereq",
        r###"A supported Windows RDP server with TLS/Negotiate, an eligible domain, tunnel and Access identities."###,
    ),
    (
        "help.manual.rdp-browser.verify",
        r###"Verify the intended Windows desktop with the permitted identity."###,
    ),
    (
        "help.manual.rdp-browser.limit",
        r###"RDP browser setup differs from SSH/VNC and native clients. Inspect the full official prerequisites; a healthy tunnel is not a successful RDP session."###,
    ),
    (
        "help.manual.rdp-browser.s0",
        r###"In Networking → Routes create a Tunnel CIDR route for the server; in Zero Trust → Access controls → Targets → Add a target, choose its IP and virtual network."###,
    ),
    (
        "help.manual.rdp-browser.s1",
        r###"Follow the official browser-RDP guide to create the public hostname/DNS and self-hosted Access app. Enable Allow access through browser-based RDP, SSH, or VNC sessions → RDP; select the intended target/port and restrictive identity policies."###,
    ),
    (
        "help.manual.rdp-browser.s2",
        r###"Review every shared Gateway policy change in Zero Trust → Traffic controls → Firewall policies. The Infrastructure Target allowance can affect all targets; it does not replace Access authorization."###,
    ),
    (
        "help.manual.rdp-browser.s3",
        r###"Use the App Launcher or documented direct URL and authenticate with Access, then the Windows account. Do not expose a raw RDP port to the Internet."###,
    ),
    (
        "help.manual.ssh-browser.title",
        r###"Render an SSH terminal in the browser"###,
    ),
    (
        "help.manual.ssh-browser.prereq",
        r###"A reachable SSH server, eligible domain, connected tunnel and restrictive Access policy."###,
    ),
    (
        "help.manual.ssh-browser.verify",
        r###"Verify the terminal is connected to the intended server."###,
    ),
    (
        "help.manual.ssh-browser.limit",
        r###"This is Cloudflare browser rendering, not FlareArc built-in SSH. Browser rendering is hostname-based, not a path-specific terminal."###,
    ),
    (
        "help.manual.ssh-browser.s0",
        r###"In Networking → Tunnels → tunnel → Routes → Add route → Published application, choose ssh.example.com. Use Service SSH with localhost:22 only when the connector can reach that service."###,
    ),
    (
        "help.manual.ssh-browser.s1",
        r###"Create the matching self-hosted Access app first for private access. Edit it under Zero Trust → Access controls → Applications; enable Allow access through browser-based RDP, SSH, or VNC sessions → SSH and save."###,
    ),
    (
        "help.manual.ssh-browser.s2",
        r###"Confirm server username/identity requirements in the linked browser-rendering guide, then visit https://ssh.example.com and sign in through Access."###,
    ),
    (
        "help.manual.vnc-browser.title",
        r###"Render a VNC desktop in the browser"###,
    ),
    (
        "help.manual.vnc-browser.prereq",
        r###"A working VNC server and restrictive Access protection on an eligible hostname."###,
    ),
    (
        "help.manual.vnc-browser.verify",
        r###"Sign in with the intended identity and verify the desktop/VNC credentials as required."###,
    ),
    (
        "help.manual.vnc-browser.limit",
        r###"Do not use the SSH or RDP route type for the documented VNC flow. Port and server implementation can differ."###,
    ),
    (
        "help.manual.vnc-browser.s0",
        r###"Verify the actual VNC port locally; display :1 commonly uses 5901. Keep the server private."###,
    ),
    (
        "help.manual.vnc-browser.s1",
        r###"In Networking → Tunnels → tunnel → Routes → Add route → Published application, choose vnc.example.com and Service TCP with the reachable server address/port."###,
    ),
    (
        "help.manual.vnc-browser.s2",
        r###"Edit the matching self-hosted Access app → enable Allow access through browser-based RDP, SSH, or VNC sessions → VNC. Review identity/server-username requirements, save and visit the hostname."###,
    ),
    (
        "help.manual.remote-native.title",
        r###"Connect with native SSH, RDP or VNC clients"###,
    ),
    (
        "help.manual.remote-native.prereq",
        r###"Choose one supported native method and keep its connector/client process running."###,
    ),
    (
        "help.manual.remote-native.verify",
        r###"Verify each native client reaches the intended host and denied identities remain denied."###,
    ),
    (
        "help.manual.remote-native.limit",
        r###"These are separate alternatives. FlareArc may emit a localhost TCP bridge instead; follow its reviewed connection instructions for the selected method. No raw port forwarding to the Internet is required."###,
    ),
    (
        "help.manual.remote-native.s0",
        r###"For native SSH over a protected hostname, use a Tunnel SSH route plus Access, install client-side cloudflared and configure SSH ProxyCommand with cloudflared access ssh --hostname %h as documented. Verify the SSH host key."###,
    ),
    (
        "help.manual.remote-native.s1",
        r###"For native RDP over a protected hostname, use Service RDP and Access. Run cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389 on the client, then connect the RDP client to localhost:13389 with Windows credentials."###,
    ),
    (
        "help.manual.remote-native.s2",
        r###"For native VNC over a private network, create the intended Tunnel CIDR route, enroll Cloudflare One Client and review split-tunnel/network policy. Connect the VNC viewer to the private IP and actual VNC port using server credentials."###,
    ),
    (
        "help.manual.ssh-operator.title",
        r###"Prepare FlareArc built-in SSH"###,
    ),
    (
        "help.manual.ssh-operator.prereq",
        r###"Operator control of the FlareArc host and a reachable SSH target."###,
    ),
    (
        "help.manual.ssh-operator.verify",
        r###"Verify the intended host and connection state before running any command."###,
    ),
    (
        "help.manual.ssh-operator.limit",
        r###"Cloudflare OAuth is not SSH authentication. Dashboard cannot reproduce FlareArc target allowlists or its built-in terminal."###,
    ),
    (
        "help.manual.ssh-operator.s0",
        r###"The operator sets SSH_ALLOWED_TARGETS with entries in <account_id>@<host>:<port> format, separated by semicolons, then restarts normally. Use your real 32-character account ID and allowed target; the backend must reach it."###,
    ),
    (
        "help.manual.ssh-operator.s1",
        r###"In SSH select an allowed target, enter the actual server username and chosen key/password method. Compare the host-key fingerprint with a trusted source before accepting."###,
    ),
    (
        "help.manual.ssh-operator.s2",
        r###"Connect deliberately. If FlareArc is unavailable, use your authorized native SSH path or the separate Cloudflare browser/native guide."###,
    ),
    (
        "help.manual.mcp.title",
        r###"Connect an MCP client to FlareArc"###,
    ),
    (
        "help.manual.mcp.prereq",
        r###"An operator-enabled FlareArc MCP endpoint and a supported authenticated client."###,
    ),
    (
        "help.manual.mcp.verify",
        r###"Confirm the grant and an authorized read in Activity. Copying configuration is not a connection."###,
    ),
    (
        "help.manual.mcp.limit",
        r###"There is no native Cloudflare control for FlareArc grants, approvals or plan/apply. When FlareArc is down, use the corresponding resource guides instead."###,
    ),
    (
        "help.manual.mcp.s0",
        r###"The operator sets MCP_ENABLED=true and restarts using the existing MCP runbook. Opening help cannot enable the service."###,
    ),
    (
        "help.manual.mcp.s1",
        r###"In MCP Server → Integrations choose your supported client and use its actual endpoint/configuration. Complete OAuth in that client and review account, zone, tool scope and expiry; read-only is the default."###,
    ),
    (
        "help.manual.mcp.s2",
        r###"Refresh Agents to inspect the real grant. Review every mutation plan before approving; apply only through the supported flow, and revoke access when no longer needed."###,
    ),
    (
        "help.manual.preferences.title",
        r###"Review preferences and authorization"###,
    ),
    (
        "help.manual.preferences.prereq",
        r###"Your current FlareArc browser/account session."###,
    ),
    (
        "help.manual.preferences.verify",
        r###"Confirm preferences take effect without changing resources or drafts."###,
    ),
    (
        "help.manual.preferences.limit",
        r###"Guidance preferences are shared by account/browser; there is no verified per-user identity or cross-browser sync. Cloudflare Dashboard cannot edit FlareArc preferences."###,
    ),
    (
        "help.manual.preferences.s0",
        r###"Use the account picker and Settings to inspect the active account, granted scopes and language/theme. Reconnect only through the existing supported login flow if required."###,
    ),
    (
        "help.manual.preferences.s1",
        r###"Guidance preferences can hide invitations/checklists without disabling manual help. Reset changes guidance preferences for the current browser/account only."###,
    ),
    (
        "help.manual.preferences.s2",
        r###"For missing Cloudflare privileges, ask the account administrator to review membership. On return, explicitly refresh the resource; opening Dashboard is not success evidence."###,
    ),
    (
        "help.manual.rdp-native.title",
        r###"Use a native RDP client"###,
    ),
    (
        "help.manual.rdp-native.prereq",
        r###"A reachable Windows RDP server, protected hostname and client-side cloudflared."###,
    ),
    (
        "help.manual.rdp-native.verify",
        r###"Verify the intended desktop and Access policy result."###,
    ),
    (
        "help.manual.rdp-native.limit",
        r###"13389 is an example free local port. The tunnel origin port remains the actual server port; no public raw RDP listener is needed."###,
    ),
    (
        "help.manual.rdp-native.s0",
        r###"Create/reuse the tunnel. In Routes → Add route → Published application set rdp.example.com, Service RDP and the origin address, for example localhost:3389 on the connector host."###,
    ),
    (
        "help.manual.rdp-native.s1",
        r###"Attach restrictive Access protection for that hostname before exposing the private server. Install cloudflared on the client."###,
    ),
    (
        "help.manual.rdp-native.s2",
        r###"Run the client command shown below and keep it running. In the native RDP client connect to localhost:13389, complete Access login and use the Windows server credentials."###,
    ),
    (
        "help.manual.rdp-native.example",
        r###"cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389"###,
    ),
    (
        "help.manual.ssh-native.title",
        r###"Use native SSH through Access"###,
    ),
    (
        "help.manual.ssh-native.prereq",
        r###"SSH server credentials, a protected hostname and cloudflared installed on both sides."###,
    ),
    (
        "help.manual.ssh-native.verify",
        r###"Confirm the connected server before running commands."###,
    ),
    (
        "help.manual.ssh-native.limit",
        r###"Access authorization and SSH server authentication are separate. Do not disable host-key checks."###,
    ),
    (
        "help.manual.ssh-native.s0",
        r###"Create/reuse a tunnel. In Routes → Add route → Published application set ssh.example.com, Service SSH and the reachable SSH server address/port."###,
    ),
    (
        "help.manual.ssh-native.s1",
        r###"Create the restrictive Access app for the hostname. On the client edit ~/.ssh/config with the example below, using the actual installed cloudflared executable path when necessary."###,
    ),
    (
        "help.manual.ssh-native.s2",
        r###"Run ssh username@ssh.example.com with your real server username. Complete Access login, verify the host fingerprint and use your authorized SSH credentials."###,
    ),
    (
        "help.manual.ssh-native.example",
        r###"Host ssh.example.com
  ProxyCommand cloudflared access ssh --hostname %h"###,
    ),
    (
        "help.manual.vnc-native.title",
        r###"Use a native VNC viewer over a private route"###,
    ),
    (
        "help.manual.vnc-native.prereq",
        r###"A working VNC service and approved Cloudflare One Client/network configuration."###,
    ),
    (
        "help.manual.vnc-native.verify",
        r###"Verify the desktop, correct VNET and denied-identity behavior."###,
    ),
    (
        "help.manual.vnc-native.limit",
        r###"This private-network alternative differs from FlareArc’s generated localhost bridge. Do not mix methods or open a raw public VNC port."###,
    ),
    (
        "help.manual.vnc-native.s0",
        r###"Create/reuse a tunnel and go to Networking → Routes → Create route → Tunnel CIDR. Enter the smallest required server IP/CIDR, correct connector/VNET, then Create route."###,
    ),
    (
        "help.manual.vnc-native.s1",
        r###"Deploy Cloudflare One Client in Traffic and DNS mode and define device enrollment rules using the linked guide. Configure Split Tunnels so this IP is included; in Exclude mode preserve exclusions for unrelated private networks."###,
    ),
    (
        "help.manual.vnc-native.s2",
        r###"Review shared changes before enabling Traffic controls → Traffic settings → Proxy and inspection → Allow Secure Web Gateway to proxy traffic → TCP. Restrict network policy to intended identities and VNC target/port."###,
    ),
    (
        "help.manual.vnc-native.s3",
        r###"Enroll/connect the intended client. Open the native VNC viewer to the private server IP and actual listening port, then authenticate with VNC credentials."###,
    ),
    (
        "help.manual.workers-kv.title",
        r###"Create a KV namespace for a binding"###,
    ),
    (
        "help.manual.workers-kv.prereq",
        r###"Workers KV access in the intended account."###,
    ),
    (
        "help.manual.workers-kv.verify",
        r###"Verify the binding and deliberate operation independently."###,
    ),
    (
        "help.manual.workers-kv.limit",
        r###"There is no standalone KV Manager page in FlareArc. KV consistency/retention differs from a transactional SQL database."###,
    ),
    (
        "help.manual.workers-kv.s0",
        r###"In the account dashboard open Workers KV → Create instance. Name the namespace app-cache and select Create."###,
    ),
    (
        "help.manual.workers-kv.s1",
        r###"Select the Worker → Bindings → Add binding → KV namespace. Set the variable name CACHE and select app-cache, then deploy/save as required."###,
    ),
    (
        "help.manual.workers-kv.s2",
        r###"Read back the namespace identity and use env.CACHE in application code. Only perform an explicit reviewed read/write to verify it."###,
    ),
    (
        "help.topic.account.selection.title",
        r###"Account and zone"###,
    ),
    (
        "help.topic.account.selection.tip",
        r###"An account owns resources; a zone represents a domain. Choose the owner before changing anything."###,
    ),
    (
        "help.topic.account.selection.body",
        r###"An account owns resources; a zone represents a domain. Choose the owner before changing anything."###,
    ),
    (
        "help.topic.account.selection.caution",
        r###"An unknown count is not zero. Refresh before deciding a resource is missing."###,
    ),
    (
        "help.topic.account.permissions.title",
        r###"Authorization"###,
    ),
    (
        "help.topic.account.permissions.tip",
        r###"OAuth scopes and your account role must both permit an operation. Reconnecting cannot exceed your Cloudflare role."###,
    ),
    (
        "help.topic.account.permissions.body",
        r###"OAuth scopes and your account role must both permit an operation. Reconnecting cannot exceed your Cloudflare role."###,
    ),
    (
        "help.topic.settings.guidance.title",
        r###"Guidance preferences"###,
    ),
    (
        "help.topic.settings.guidance.tip",
        r###"These preferences apply to this account in this browser. Hiding invitations does not disable manual help."###,
    ),
    (
        "help.topic.settings.guidance.body",
        r###"These preferences apply to this account in this browser. Hiding invitations does not disable manual help."###,
    ),
    (
        "help.topic.tunnels.management.title",
        r###"Tunnel management"###,
    ),
    (
        "help.topic.tunnels.management.tip",
        r###"A remotely managed tunnel takes configuration from Cloudflare; locally managed ingress is edited on its connector."###,
    ),
    (
        "help.topic.tunnels.management.body",
        r###"A remotely managed tunnel takes configuration from Cloudflare; locally managed ingress is edited on its connector."###,
    ),
    (
        "help.topic.tunnels.install.title",
        r###"Connector installation"###,
    ),
    (
        "help.topic.tunnels.install.tip",
        r###"Choose the OS and architecture of the machine running cloudflared, not your browser device."###,
    ),
    (
        "help.topic.tunnels.install.body",
        r###"Choose the OS and architecture of the machine running cloudflared, not your browser device."###,
    ),
    (
        "help.topic.tunnels.install.caution",
        r###"The generated command contains a secret token. Copying it does not connect the server."###,
    ),
    ("help.topic.tunnels.origin.title", r###"Origin address"###),
    (
        "help.topic.tunnels.origin.tip",
        r###"Enter the service host reachable by cloudflared. localhost is correct only in the same network namespace."###,
    ),
    (
        "help.topic.tunnels.origin.body",
        r###"Enter the service host reachable by cloudflared. localhost is correct only in the same network namespace."###,
    ),
    (
        "help.topic.tunnels.origin.example",
        r###"localhost + 3000"###,
    ),
    (
        "help.topic.tunnels.origin.caution",
        r###"Match protocol and port to the real service. Keep TLS verification enabled unless you have reviewed a specific exception."###,
    ),
    (
        "help.topic.tunnels.hostname.title",
        r###"Published hostname"###,
    ),
    (
        "help.topic.tunnels.hostname.tip",
        r###"Use a hostname in the intended account zone. Review existing DNS and Access before exposing a private service."###,
    ),
    (
        "help.topic.tunnels.hostname.body",
        r###"Use a hostname in the intended account zone. Review existing DNS and Access before exposing a private service."###,
    ),
    (
        "help.topic.tunnels.hostname.example",
        r###"app.example.com"###,
    ),
    ("help.topic.tunnels.order.title", r###"Ingress matching"###),
    (
        "help.topic.tunnels.order.tip",
        r###"More specific hostname/path rules must appear before broader matches; keep the final catch-all rule."###,
    ),
    (
        "help.topic.tunnels.order.body",
        r###"More specific hostname/path rules must appear before broader matches; keep the final catch-all rule."###,
    ),
    (
        "help.topic.tunnels.network.title",
        r###"CIDR and virtual network"###,
    ),
    (
        "help.topic.tunnels.network.tip",
        r###"Route only the IP range you need. A virtual network isolates overlapping address ranges; client routing and authorization are separate."###,
    ),
    (
        "help.topic.tunnels.network.body",
        r###"Route only the IP range you need. A virtual network isolates overlapping address ranges; client routing and authorization are separate."###,
    ),
    (
        "help.topic.tunnels.network.example",
        r###"192.0.2.10/32 (example / ví dụ)"###,
    ),
    ("help.topic.tunnels.tls.title", r###"Origin TLS name"###),
    (
        "help.topic.tunnels.tls.tip",
        r###"SNI must match the name covered by the origin certificate. It is separate from the address cloudflared connects to."###,
    ),
    (
        "help.topic.tunnels.tls.body",
        r###"SNI must match the name covered by the origin certificate. It is separate from the address cloudflared connects to."###,
    ),
    (
        "help.topic.tunnels.tls.example",
        r###"origin.example.com"###,
    ),
    (
        "help.topic.tunnels.host-header.title",
        r###"HTTP Host header"###,
    ),
    (
        "help.topic.tunnels.host-header.tip",
        r###"Override Host only if the origin expects a particular virtual hostname; leave it unchanged otherwise."###,
    ),
    (
        "help.topic.tunnels.host-header.body",
        r###"Override Host only if the origin expects a particular virtual hostname; leave it unchanged otherwise."###,
    ),
    (
        "help.topic.tunnels.host-header.example",
        r###"app.example.com"###,
    ),
    (
        "help.topic.tunnels.timeout.title",
        r###"Origin connection timeout"###,
    ),
    (
        "help.topic.tunnels.timeout.tip",
        r###"This limits how long cloudflared waits to establish the origin connection. A longer timeout does not repair an unreachable service."###,
    ),
    (
        "help.topic.tunnels.timeout.body",
        r###"This limits how long cloudflared waits to establish the origin connection. A longer timeout does not repair an unreachable service."###,
    ),
    ("help.topic.pages.repo.title", r###"Repository access"###),
    (
        "help.topic.pages.repo.tip",
        r###"Use the repository URL supported by this import flow. GitHub App authorization is separate from FlareArc OAuth."###,
    ),
    (
        "help.topic.pages.repo.body",
        r###"Use the repository URL supported by this import flow. GitHub App authorization is separate from FlareArc OAuth."###,
    ),
    (
        "help.topic.pages.repo.example",
        r###"https://github.com/owner/project"###,
    ),
    (
        "help.topic.pages.build.title",
        r###"Build inputs and output"###,
    ),
    (
        "help.topic.pages.build.tip",
        r###"Root is where the project starts; output is the generated site directory. Use your framework’s actual command and production branch."###,
    ),
    (
        "help.topic.pages.build.body",
        r###"Root is where the project starts; output is the generated site directory. Use your framework’s actual command and production branch."###,
    ),
    (
        "help.topic.pages.build.example",
        r###"Vite: npm run build → dist"###,
    ),
    (
        "help.topic.pages.settings.title",
        r###"Production and preview"###,
    ),
    (
        "help.topic.pages.settings.tip",
        r###"Settings, variables and bindings can differ between production and preview. Deploy hook URLs are credentials."###,
    ),
    (
        "help.topic.pages.settings.body",
        r###"Settings, variables and bindings can differ between production and preview. Deploy hook URLs are credentials."###,
    ),
    ("help.topic.pages.domain.title", r###"Custom domain"###),
    (
        "help.topic.pages.domain.tip",
        r###"Associate the hostname with the Pages project before changing external DNS. Inspect existing records first."###,
    ),
    (
        "help.topic.pages.domain.body",
        r###"Associate the hostname with the Pages project before changing external DNS. Inspect existing records first."###,
    ),
    ("help.topic.pages.domain.example", r###"site.example.com"###),
    (
        "help.topic.workers.name.title",
        r###"Worker name and source"###,
    ),
    (
        "help.topic.workers.name.tip",
        r###"The name identifies the Worker and its workers.dev URL. JavaScript modules can run directly; TypeScript/npm projects need the supported build workflow."###,
    ),
    (
        "help.topic.workers.name.body",
        r###"The name identifies the Worker and its workers.dev URL. JavaScript modules can run directly; TypeScript/npm projects need the supported build workflow."###,
    ),
    ("help.topic.workers.name.example", r###"api-service"###),
    (
        "help.topic.workers.template.title",
        r###"Template effects"###,
    ),
    (
        "help.topic.workers.template.tip",
        r###"Choose a template for the real operation. Resource, schema, secret and public endpoint requirements must be reviewed before deployment."###,
    ),
    (
        "help.topic.workers.template.body",
        r###"Choose a template for the real operation. Resource, schema, secret and public endpoint requirements must be reviewed before deployment."###,
    ),
    (
        "help.topic.workers.endpoint.title",
        r###"Endpoint exposure"###,
    ),
    (
        "help.topic.workers.endpoint.tip",
        r###"Production workers.dev and preview URLs are separate exposure settings. A proposed URL is not a live endpoint."###,
    ),
    (
        "help.topic.workers.endpoint.body",
        r###"Production workers.dev and preview URLs are separate exposure settings. A proposed URL is not a live endpoint."###,
    ),
    (
        "help.topic.workers.endpoint.caution",
        r###"FlareArc OAuth does not authenticate requests to your Worker."###,
    ),
    (
        "help.topic.workers.source.title",
        r###"Runtime-ready modules"###,
    ),
    (
        "help.topic.workers.source.tip",
        r###"Import runtime JavaScript/MJS and supported assets. A downloaded bundle is not the original Git or TypeScript project."###,
    ),
    (
        "help.topic.workers.source.body",
        r###"Import runtime JavaScript/MJS and supported assets. A downloaded bundle is not the original Git or TypeScript project."###,
    ),
    (
        "help.topic.workers.entrypoint.title",
        r###"Module entrypoint"###,
    ),
    (
        "help.topic.workers.entrypoint.tip",
        r###"Select the uploaded module exporting the Worker handler. Renaming files does not rewrite imports."###,
    ),
    (
        "help.topic.workers.entrypoint.body",
        r###"Select the uploaded module exporting the Worker handler. Renaming files does not rewrite imports."###,
    ),
    (
        "help.topic.workers.entrypoint.example",
        r###"src/index.js"###,
    ),
    (
        "help.topic.workers.compatibility.title",
        r###"Compatibility date and flags"###,
    ),
    (
        "help.topic.workers.compatibility.tip",
        r###"The date selects compatible runtime behavior. Review runtime changes before raising it for an existing Worker; flags do not bundle npm packages."###,
    ),
    (
        "help.topic.workers.compatibility.body",
        r###"The date selects compatible runtime behavior. Review runtime changes before raising it for an existing Worker; flags do not bundle npm packages."###,
    ),
    (
        "help.topic.workers.compatibility.example",
        r###"YYYY-MM-DD; nodejs_compat"###,
    ),
    (
        "help.topic.workers.binding.title",
        r###"Resource binding"###,
    ),
    (
        "help.topic.workers.binding.tip",
        r###"Choose the correct same-account resource and a JavaScript variable name used through env. Removing a binding leaves resource data intact."###,
    ),
    (
        "help.topic.workers.binding.body",
        r###"Choose the correct same-account resource and a JavaScript variable name used through env. Removing a binding leaves resource data intact."###,
    ),
    ("help.topic.workers.binding.example", r###"DB → env.DB"###),
    (
        "help.topic.workers.secrets.title",
        r###"Variables and write-only secrets"###,
    ),
    (
        "help.topic.workers.secrets.tip",
        r###"Use secrets for credentials and plain variables for non-sensitive configuration. Secret values cannot be read back or recovered by help."###,
    ),
    (
        "help.topic.workers.secrets.body",
        r###"Use secrets for credentials and plain variables for non-sensitive configuration. Secret values cannot be read back or recovered by help."###,
    ),
    (
        "help.topic.workers.secrets.example",
        r###"API_KEY (name only / chỉ tên)"###,
    ),
    (
        "help.topic.workers.secrets.caution",
        r###"Writing or deleting a secret can affect production immediately."###,
    ),
    (
        "help.topic.workers.versions.title",
        r###"Save, deploy and rollback"###,
    ),
    (
        "help.topic.workers.versions.tip",
        r###"Saving an inactive version does not route traffic to it. Deployment selects versions and production percentages."###,
    ),
    (
        "help.topic.workers.versions.body",
        r###"Saving an inactive version does not route traffic to it. Deployment selects versions and production percentages."###,
    ),
    (
        "help.topic.workers.versions.caution",
        r###"Rollback does not restore database/storage data or unrelated configuration."###,
    ),
    ("help.topic.workers.routing.title", r###"Domain or route"###),
    (
        "help.topic.workers.routing.tip",
        r###"A Custom Domain makes the Worker the origin. A Route runs in front of an existing proxied origin."###,
    ),
    (
        "help.topic.workers.routing.body",
        r###"A Custom Domain makes the Worker the origin. A Route runs in front of an existing proxied origin."###,
    ),
    (
        "help.topic.workers.routing.example",
        r###"api.example.com; api.example.com/*"###,
    ),
    ("help.topic.workers.cron.title", r###"Scheduled events"###),
    (
        "help.topic.workers.cron.tip",
        r###"Use five-field UTC cron and export a scheduled handler. A new schedule does not run the job immediately."###,
    ),
    (
        "help.topic.workers.cron.body",
        r###"Use five-field UTC cron and export a scheduled handler. A new schedule does not run the job immediately."###,
    ),
    ("help.topic.workers.cron.example", r###"0 * * * *"###),
    (
        "help.topic.workers.playground.title",
        r###"HTTP requests and CORS"###,
    ),
    (
        "help.topic.workers.playground.tip",
        r###"Requests go directly from this browser to the chosen Worker. Access, CORS and redirects can prevent reading the response."###,
    ),
    (
        "help.topic.workers.playground.body",
        r###"Requests go directly from this browser to the chosen Worker. Access, CORS and redirects can prevent reading the response."###,
    ),
    (
        "help.topic.workers.playground.caution",
        r###"Sending a POST or another mutation method can change real data."###,
    ),
    (
        "help.topic.workers.logs.title",
        r###"Live logs and metrics"###,
    ),
    (
        "help.topic.workers.logs.tip",
        r###"Logs can be sampled or dropped. A connected tail or empty log does not prove a healthy Worker."###,
    ),
    (
        "help.topic.workers.logs.body",
        r###"Logs can be sampled or dropped. A connected tail or empty log does not prove a healthy Worker."###,
    ),
    (
        "help.topic.workers.logs.caution",
        r###"Never log secrets; automated redaction can miss sensitive data."###,
    ),
    ("help.topic.publish.tunnel.title", r###"Tunnel selection"###),
    (
        "help.topic.publish.tunnel.tip",
        r###"Reuse the intended remotely managed tunnel. A new tunnel still needs cloudflared installed and connected."###,
    ),
    (
        "help.topic.publish.tunnel.body",
        r###"Reuse the intended remotely managed tunnel. A new tunnel still needs cloudflared installed and connected."###,
    ),
    (
        "help.topic.publish.origin.title",
        r###"Remote service protocol"###,
    ),
    (
        "help.topic.publish.origin.tip",
        r###"Match the real origin protocol, host and port as seen by cloudflared. Browser SSH/VNC and browser RDP have different prerequisites."###,
    ),
    (
        "help.topic.publish.origin.body",
        r###"Match the real origin protocol, host and port as seen by cloudflared. Browser SSH/VNC and browser RDP have different prerequisites."###,
    ),
    (
        "help.topic.publish.origin.example",
        r###"HTTP + localhost + 3000"###,
    ),
    (
        "help.topic.publish.access.title",
        r###"Access protection"###,
    ),
    (
        "help.topic.publish.access.tip",
        r###"Restrict identities for private services. Without Access protection a published hostname may be public."###,
    ),
    (
        "help.topic.publish.access.body",
        r###"Restrict identities for private services. Without Access protection a published hostname may be public."###,
    ),
    (
        "help.topic.publish.preflight.title",
        r###"Preflight and partial results"###,
    ),
    (
        "help.topic.publish.preflight.tip",
        r###"Checks inspect configuration and conflicts; they do not establish connectivity. After a partial result inspect saved resource IDs before retrying."###,
    ),
    (
        "help.topic.publish.preflight.body",
        r###"Checks inspect configuration and conflicts; they do not establish connectivity. After a partial result inspect saved resource IDs before retrying."###,
    ),
    (
        "help.topic.drive.bucket.title",
        r###"Bucket location and mode"###,
    ),
    (
        "help.topic.drive.bucket.tip",
        r###"Choose the account/location/jurisdiction you need. An ordinary R2 bucket and a managed FlareArc Drive have different metadata and deletion behavior."###,
    ),
    (
        "help.topic.drive.bucket.body",
        r###"Choose the account/location/jurisdiction you need. An ordinary R2 bucket and a managed FlareArc Drive have different metadata and deletion behavior."###,
    ),
    ("help.topic.drive.key.title", r###"Object key and prefix"###),
    (
        "help.topic.drive.key.tip",
        r###"R2 keys identify objects; slash-separated prefixes only look like folders. Verify the full key before moving or deleting."###,
    ),
    (
        "help.topic.drive.key.body",
        r###"R2 keys identify objects; slash-separated prefixes only look like folders. Verify the full key before moving or deleting."###,
    ),
    ("help.topic.drive.key.example", r###"reports/summary.pdf"###),
    (
        "help.topic.drive.trash.title",
        r###"Trash and permanent deletion"###,
    ),
    (
        "help.topic.drive.trash.tip",
        r###"Managed Drive Trash depends on FlareArc metadata. Ordinary bucket deletion can be permanent; native R2 is not a Drive Trash interface."###,
    ),
    (
        "help.topic.drive.trash.body",
        r###"Managed Drive Trash depends on FlareArc metadata. Ordinary bucket deletion can be permanent; native R2 is not a Drive Trash interface."###,
    ),
    (
        "help.topic.drive.cors.title",
        r###"Browser upload origin"###,
    ),
    (
        "help.topic.drive.cors.tip",
        r###"Allow the exact scheme, host and port used by your application, and only the required methods/headers. CORS does not grant object access."###,
    ),
    (
        "help.topic.drive.cors.body",
        r###"Allow the exact scheme, host and port used by your application, and only the required methods/headers. CORS does not grant object access."###,
    ),
    (
        "help.topic.drive.cors.example",
        r###"https://app.example.com"###,
    ),
    (
        "help.topic.drive.share.title",
        r###"Expiring object link"###,
    ),
    (
        "help.topic.drive.share.tip",
        r###"A signed link grants its holder a specific operation on one object until expiry. Treat it as a temporary credential."###,
    ),
    (
        "help.topic.drive.share.body",
        r###"A signed link grants its holder a specific operation on one object until expiry. Treat it as a temporary credential."###,
    ),
    (
        "help.topic.drive.credentials.title",
        r###"S3 credentials"###,
    ),
    (
        "help.topic.drive.credentials.tip",
        r###"Use bucket-scoped permissions, the correct jurisdiction endpoint and trusted backend storage for the one-time secret."###,
    ),
    (
        "help.topic.drive.credentials.body",
        r###"Use bucket-scoped permissions, the correct jurisdiction endpoint and trusted backend storage for the one-time secret."###,
    ),
    (
        "help.topic.drive.transfer.title",
        r###"Transfer completion"###,
    ),
    (
        "help.topic.drive.transfer.tip",
        r###"Bytes reaching 100% do not prove multipart finalization. Inspect the confirmed result and object listing before retrying."###,
    ),
    (
        "help.topic.drive.transfer.body",
        r###"Bytes reaching 100% do not prove multipart finalization. Inspect the confirmed result and object listing before retrying."###,
    ),
    (
        "help.topic.d1.name.title",
        r###"D1 database and location"###,
    ),
    (
        "help.topic.d1.name.tip",
        r###"Create only when you need a new database. Existing tables/data belong to the selected database and jurisdiction."###,
    ),
    (
        "help.topic.d1.name.body",
        r###"Create only when you need a new database. Existing tables/data belong to the selected database and jurisdiction."###,
    ),
    ("help.topic.d1.sql.title", r###"SQL and parameters"###),
    (
        "help.topic.d1.sql.tip",
        r###"Run a deliberate read-only query first. Bind application inputs as parameters rather than concatenating them into SQL."###,
    ),
    (
        "help.topic.d1.sql.body",
        r###"Run a deliberate read-only query first. Bind application inputs as parameters rather than concatenating them into SQL."###,
    ),
    ("help.topic.d1.sql.example", r###"SELECT 1 AS ok;"###),
    (
        "help.topic.d1.schema.title",
        r###"Schema and stable row identity"###,
    ),
    (
        "help.topic.d1.schema.tip",
        r###"Primary keys identify rows; types, defaults, indexes and foreign keys change data behavior. Review triggers and cascades before enabling writes."###,
    ),
    (
        "help.topic.d1.schema.body",
        r###"Primary keys identify rows; types, defaults, indexes and foreign keys change data behavior. Review triggers and cascades before enabling writes."###,
    ),
    (
        "help.topic.d1.import.title",
        r###"Import mapping and outcomes"###,
    ),
    (
        "help.topic.d1.import.tip",
        r###"Match CSV columns and types to the target schema. SQL/CSV import can be partial; inspect errors and existing rows before resuming."###,
    ),
    (
        "help.topic.d1.import.body",
        r###"Match CSV columns and types to the target schema. SQL/CSV import can be partial; inspect errors and existing rows before resuming."###,
    ),
    ("help.topic.d1.restore.title", r###"Time Travel target"###),
    (
        "help.topic.d1.restore.tip",
        r###"Choose the intended UTC timestamp or bookmark for the selected database. Restoring changes real data after that point."###,
    ),
    (
        "help.topic.d1.restore.body",
        r###"Choose the intended UTC timestamp or bookmark for the selected database. Restoring changes real data after that point."###,
    ),
    (
        "help.topic.d1.restore.caution",
        r###"Export current data and review the impact before confirming."###,
    ),
    ("help.topic.d1.backup.title", r###"R2 backup destination"###),
    (
        "help.topic.d1.backup.tip",
        r###"Choose a private bucket in the intended account/jurisdiction. A stored export and D1 Time Travel are separate recovery mechanisms."###,
    ),
    (
        "help.topic.d1.backup.body",
        r###"Choose a private bucket in the intended account/jurisdiction. A stored export and D1 Time Travel are separate recovery mechanisms."###,
    ),
    (
        "help.topic.d1.gateway.title",
        r###"Binding, REST or Gateway"###,
    ),
    (
        "help.topic.d1.gateway.tip",
        r###"Workers use native bindings. External backends can use scoped REST or your proxy; D1 has no generic TCP connection string."###,
    ),
    (
        "help.topic.d1.gateway.body",
        r###"Workers use native bindings. External backends can use scoped REST or your proxy; D1 has no generic TCP connection string."###,
    ),
    ("help.topic.d1.key.title", r###"One-time Gateway key"###),
    (
        "help.topic.d1.key.tip",
        r###"This authenticates a trusted backend to your deployed Gateway. It is not a database TCP password or end-user identity."###,
    ),
    (
        "help.topic.d1.key.body",
        r###"This authenticates a trusted backend to your deployed Gateway. It is not a database TCP password or end-user identity."###,
    ),
    (
        "help.topic.d1.key.caution",
        r###"Do not ship it to browser/mobile code. Rotation invalidates the previous key."###,
    ),
    ("help.topic.d1.policy.title", r###"Gateway allowlists"###),
    (
        "help.topic.d1.policy.tip",
        r###"Only explicitly selected tables, columns and operations are exposed. Review stable row identity and write side effects before allowing CRUD."###,
    ),
    (
        "help.topic.d1.policy.body",
        r###"Only explicitly selected tables, columns and operations are exposed. Review stable row identity and write side effects before allowing CRUD."###,
    ),
    (
        "help.topic.mail.dns.title",
        r###"Mail authentication DNS"###,
    ),
    (
        "help.topic.mail.dns.tip",
        r###"MX routes mail; SPF authorizes senders; DKIM signs messages; DMARC defines handling. Use provider-generated values and review existing mail first."###,
    ),
    (
        "help.topic.mail.dns.body",
        r###"MX routes mail; SPF authorizes senders; DKIM signs messages; DMARC defines handling. Use provider-generated values and review existing mail first."###,
    ),
    (
        "help.topic.mail.routing.title",
        r###"Routing and destination verification"###,
    ),
    (
        "help.topic.mail.routing.tip",
        r###"Forwarding needs a verified destination mailbox. A routing alias is not a new inbox or a sending identity."###,
    ),
    (
        "help.topic.mail.routing.body",
        r###"Forwarding needs a verified destination mailbox. A routing alias is not a new inbox or a sending identity."###,
    ),
    (
        "help.topic.mail.catchall.title",
        r###"Catch-all and plus addressing"###,
    ),
    (
        "help.topic.mail.catchall.tip",
        r###"A catch-all handles otherwise unmatched recipients. Review who receives mail before enabling a broad forwarding rule."###,
    ),
    (
        "help.topic.mail.catchall.body",
        r###"A catch-all handles otherwise unmatched recipients. Review who receives mail before enabling a broad forwarding rule."###,
    ),
    (
        "help.topic.mail.sending.title",
        r###"Sending eligibility"###,
    ),
    (
        "help.topic.mail.sending.tip",
        r###"Verify the sending domain and eligible sender/recipient for your actual plan. Sending and Routing are separate services."###,
    ),
    (
        "help.topic.mail.sending.body",
        r###"Verify the sending domain and eligible sender/recipient for your actual plan. Sending and Routing are separate services."###,
    ),
    (
        "help.topic.mail.credentials.title",
        r###"SMTP and REST credentials"###,
    ),
    (
        "help.topic.mail.credentials.tip",
        r###"Use a scoped Email Sending token only in a trusted backend. OAuth login is not an SMTP password."###,
    ),
    (
        "help.topic.mail.credentials.body",
        r###"Use a scoped Email Sending token only in a trusted backend. OAuth login is not an SMTP password."###,
    ),
    (
        "help.topic.mail.activity.title",
        r###"Accepted, delivered or suppressed"###,
    ),
    (
        "help.topic.mail.activity.tip",
        r###"API acceptance can still lead to queueing, bounce or suppression. Check provider activity and the recipient mailbox separately."###,
    ),
    (
        "help.topic.mail.activity.body",
        r###"API acceptance can still lead to queueing, bounce or suppression. Check provider activity and the recipient mailbox separately."###,
    ),
    (
        "help.topic.access.hostname.title",
        r###"Protected hostname and path"###,
    ),
    (
        "help.topic.access.hostname.tip",
        r###"Match the real application hostname/path. Broader patterns protect or affect more traffic; verify the intended scope."###,
    ),
    (
        "help.topic.access.hostname.body",
        r###"Match the real application hostname/path. Broader patterns protect or affect more traffic; verify the intended scope."###,
    ),
    (
        "help.topic.access.hostname.example",
        r###"app.example.com"###,
    ),
    (
        "help.topic.access.session.title",
        r###"Session and identity providers"###,
    ),
    (
        "help.topic.access.session.tip",
        r###"Session duration controls reauthentication for the application token. It does not necessarily end an already active remote session."###,
    ),
    (
        "help.topic.access.session.body",
        r###"Session duration controls reauthentication for the application token. It does not necessarily end an already active remote session."###,
    ),
    (
        "help.topic.policies.action.title",
        r###"Policy action and selectors"###,
    ),
    (
        "help.topic.policies.action.tip",
        r###"Include selects identities; Require adds mandatory checks; Exclude removes identities. Bypass skips Access and is not an ordinary Allow."###,
    ),
    (
        "help.topic.policies.action.body",
        r###"Include selects identities; Require adds mandatory checks; Exclude removes identities. Bypass skips Access and is not an ordinary Allow."###,
    ),
    (
        "help.topic.policies.action.caution",
        r###"Shared policy changes affect every attached app."###,
    ),
    ("help.topic.dns.type.title", r###"DNS record values"###),
    (
        "help.topic.dns.type.tip",
        r###"A uses IPv4, AAAA IPv6, CNAME a hostname, MX a mail host plus priority, and TXT the exact provider text."###,
    ),
    (
        "help.topic.dns.type.body",
        r###"A uses IPv4, AAAA IPv6, CNAME a hostname, MX a mail host plus priority, and TXT the exact provider text."###,
    ),
    (
        "help.topic.dns.type.example",
        r###"A: 203.0.113.10; CNAME: target.example.com"###,
    ),
    ("help.topic.dns.name.title", r###"Record name"###),
    (
        "help.topic.dns.name.tip",
        r###"Enter the subdomain relative to the selected zone; use @ for its root when appropriate. Verify the full resulting hostname."###,
    ),
    (
        "help.topic.dns.name.body",
        r###"Enter the subdomain relative to the selected zone; use @ for its root when appropriate. Verify the full resulting hostname."###,
    ),
    (
        "help.topic.dns.name.example",
        r###"api → api.example.com"###,
    ),
    ("help.topic.dns.ttl.title", r###"DNS cache lifetime"###),
    (
        "help.topic.dns.ttl.tip",
        r###"TTL controls resolver caching. Auto fits most cases; Cloudflare manages TTL for proxied records."###,
    ),
    (
        "help.topic.dns.ttl.body",
        r###"TTL controls resolver caching. Auto fits most cases; Cloudflare manages TTL for proxied records."###,
    ),
    ("help.topic.dns.ttl.example", r###"Auto"###),
    ("help.topic.dns.proxy.title", r###"Proxy and priority"###),
    (
        "help.topic.dns.proxy.tip",
        r###"Only eligible A/AAAA/CNAME traffic can use the proxy. MX priority is lower-first; mail and verification records may need DNS only."###,
    ),
    (
        "help.topic.dns.proxy.body",
        r###"Only eligible A/AAAA/CNAME traffic can use the proxy. MX priority is lower-first; mail and verification records may need DNS only."###,
    ),
    ("help.topic.dns.import.title", r###"DNS import conflicts"###),
    (
        "help.topic.dns.import.tip",
        r###"Review the supported import format and preview. Compare existing type/name/value before applying; a timeout can leave saved records."###,
    ),
    (
        "help.topic.dns.import.body",
        r###"Review the supported import format and preview. Compare existing type/name/value before applying; a timeout can leave saved records."###,
    ),
    ("help.topic.rules.source.title", r###"Redirect match"###),
    (
        "help.topic.rules.source.tip",
        r###"Limit the source hostname/path before choosing a destination. The first matching redirect wins; incoming traffic must be proxied."###,
    ),
    (
        "help.topic.rules.source.body",
        r###"Limit the source hostname/path before choosing a destination. The first matching redirect wins; incoming traffic must be proxied."###,
    ),
    ("help.topic.rules.source.example", r###"old.example.com"###),
    (
        "help.topic.rules.destination.title",
        r###"Redirect status and preservation"###,
    ),
    (
        "help.topic.rules.destination.tip",
        r###"301/308 are permanent; 302/307 are temporary. 307/308 preserve methods. Review path/query preservation and loops."###,
    ),
    (
        "help.topic.rules.destination.body",
        r###"301/308 are permanent; 302/307 are temporary. 307/308 preserve methods. Review path/query preservation and loops."###,
    ),
    (
        "help.topic.rules.destination.example",
        r###"https://new.example.com"###,
    ),
    (
        "help.topic.remote.name.title",
        r###"Remote access method"###,
    ),
    (
        "help.topic.remote.name.tip",
        r###"Choose the real server OS and browser/native method. RDP, SSH and VNC have different client, identity and routing prerequisites."###,
    ),
    (
        "help.topic.remote.name.body",
        r###"Choose the real server OS and browser/native method. RDP, SSH and VNC have different client, identity and routing prerequisites."###,
    ),
    (
        "help.topic.remote.origin.title",
        r###"Remote target address"###,
    ),
    (
        "help.topic.remote.origin.tip",
        r###"Use the address and port reachable by the selected connector. localhost refers to that connector environment, not this browser."###,
    ),
    (
        "help.topic.remote.origin.body",
        r###"Use the address and port reachable by the selected connector. localhost refers to that connector environment, not this browser."###,
    ),
    (
        "help.topic.remote.infrastructure.title",
        r###"Infrastructure target and Gateway"###,
    ),
    (
        "help.topic.remote.infrastructure.tip",
        r###"Browser RDP may need an IP/VNET target and reviewed Gateway ordering. Shared network policies can affect other targets."###,
    ),
    (
        "help.topic.remote.infrastructure.body",
        r###"Browser RDP may need an IP/VNET target and reviewed Gateway ordering. Shared network policies can affect other targets."###,
    ),
    ("help.topic.ssh.target.title", r###"Allowed SSH target"###),
    (
        "help.topic.ssh.target.tip",
        r###"The operator allowlist and backend network must permit this host/port. Cloudflare OAuth does not replace SSH credentials."###,
    ),
    (
        "help.topic.ssh.target.body",
        r###"The operator allowlist and backend network must permit this host/port. Cloudflare OAuth does not replace SSH credentials."###,
    ),
    (
        "help.topic.ssh.credentials.title",
        r###"SSH authentication and host key"###,
    ),
    (
        "help.topic.ssh.credentials.tip",
        r###"Use the server username and your authorized key/password. Verify the host-key fingerprint against a trusted source before accepting."###,
    ),
    (
        "help.topic.ssh.credentials.body",
        r###"Use the server username and your authorized key/password. Verify the host-key fingerprint against a trusted source before accepting."###,
    ),
    (
        "help.topic.mcp.grants.title",
        r###"MCP scope and approval"###,
    ),
    (
        "help.topic.mcp.grants.tip",
        r###"Review account, zones, allowed tools and expiry. Read-only access is separate from approving and applying a mutation plan."###,
    ),
    (
        "help.topic.mcp.grants.body",
        r###"Review account, zones, allowed tools and expiry. Read-only access is separate from approving and applying a mutation plan."###,
    ),
    ("help.topic.workers.kv.title", r###"KV namespace"###),
    (
        "help.topic.workers.kv.tip",
        r###"A namespace holds key/value data. Bind the correct same-account namespace to CACHE; it is separate from D1 and not a standalone FlareArc page."###,
    ),
    (
        "help.topic.workers.kv.body",
        r###"A namespace holds key/value data. Bind the correct same-account namespace to CACHE; it is separate from D1 and not a standalone FlareArc page."###,
    ),
    ("help.topic.workers.kv.example", r###"CACHE → env.CACHE"###),
    ("help.help", r###"Help with {topic}"###),
    ("help.close", r###"Close help"###),
    ("help.docs", r###"Official documentation"###),
    ("help.manual", r###"View manual steps"###),
    ("help.setup", r###"Manual setup"###),
    ("help.back", r###"Back to help"###),
    ("help.example", r###"Example — replace with your values"###),
    ("help.verify", r###"Verify the result"###),
    ("help.prerequisites", r###"Before you begin"###),
    ("help.limits", r###"Limits and recovery"###),
    ("help.sources", r###"Sources"###),
    ("help.reviewed", r###"Documentation reviewed"###),
    ("help.dashboard", r###"Open Cloudflare Dashboard"###),
    ("help.index", r###"Manual setup guides"###),
    ("help.native_only", r###"FlareArc workflow"###),
    (
        "help.recovery",
        r###"After a timeout or partial result, inspect existing resources before retrying. Returning from Dashboard does not confirm success; use the service’s Refresh control."###,
    ),
    (
        "help.outage",
        r###"If FlareArc is unavailable, sign in to the correct Cloudflare account and inspect existing resources before changing anything. Keep credentials private. Provider outages or missing permissions may also affect Dashboard."###,
    ),
    (
        "help.ui_variants",
        r###"Menu names follow reviewed English documentation and may vary by rollout. If a control differs, use the exact official workflow linked below."###,
    ),
    (
        "help.no_native",
        r###"Cloudflare Dashboard has no exact equivalent for this FlareArc workflow. Follow the operator instructions or underlying resource alternatives below."###,
    ),
    ("help.empty", r###"No manual guide matches this search."###),
    ("help.operator_docs", r###"Operator documentation"###),
];

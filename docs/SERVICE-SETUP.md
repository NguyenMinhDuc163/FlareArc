# Service Setup & Readiness

Incremental additions on top of Guided Onboarding and Contextual Help. No new dependency or persistent store. The server remains authoritative for every operation; readiness is explanatory UI, not an authorization mechanism.

## Entry points and request policy

Settings contains the optional **Workspace setup** section. The existing Getting Started invitation links to it and still honors dismissal. No new navigation item, startup wizard, automatic tour or global domain requirement. Pages and D1 links provide useful starting points without a custom domain.

Each row checks only on an explicit click. At most two checks run concurrently, duplicate checks are disabled, and retry delays disable that requirement until elapsed. Statuses remain in memory for the current account/generation. Late responses after switching accounts or unmounting are discarded. Session-expired results clear earlier observations. Rate limits retain the previous observation marked stale. Nothing polls or automatically activates on external return; use **Check again**.

The existing Overview and DNS zone reads feed the same adapter without extra requests. Existing page zone reads keep their 60-second cache; an explicit setup check bypasses it and updates that cache. Workers list/detail and the existing account-subdomain mutation readback publish a narrow status event through the existing bridge. The bridge carries no source, subdomain, token or provider payload. Setup checks do not complete learning milestones.

## Evidence and limitations

| Requirement | Source | Interpretation and scope |
| --- | --- | --- |
| Account workers.dev address | Existing Studio list/detail; explicit GET account Workers subdomain | A recognized successful empty value means missing; a returned name confirms the account address. 403 is permission required; 404/unknown is unverified. Public exposure and deployment are separate. |
| R2 storage | Explicit GET account R2 buckets, one-item page | Success with a recognized bucket array confirms this read, including an empty array. Only the R2 provider's NotEntitled code 10042 marks activation missing. No subscription mutation. |
| R2 transfer grant | Existing authenticated grant, scope knowledge and configured optional scopes | Exact `account-api-tokens.write`; unknown grants stay unconfirmed. Missing configured grant offers the existing `/auth/login?access=r2`. Missing server configuration points to its administrator. A granted scope is not proof of role authorization or successful credential issuance. |
| Bucket direct-transfer CORS | Existing Storage tab capability read and enable flow | Scoped to selected bucket, jurisdiction and configured application origin. Existing rules are merged, PUT is followed by GET. Unknown CORS is not inactive R2. Token creation and real transfer success remain separate. |
| Zero Trust organization | Explicit GET account Access organizations | Nonempty `auth_domain` confirms the organization. App/policy emptiness is not used. The endpoint does not safely distinguish every absence from unsupported/permission failures: 404 and unfamiliar responses remain unverified with manual recovery. No organization creation or billing action. |
| Domains | Existing guarded zone list, reused Overview/DNS reads | No **visible** zones is specific to account/grant; initializing/pending differs from active. No picker or DNS editing restrictions were added. |
| SSH/MCP operator capability | Existing server configuration | Only enabled/configured state is returned. Host allowlists, credentials and environment values are never returned. Reachability, grants and actual operations require separate checks. |

The model supports billing-required and unsupported states but does not emit them without reliable evidence. No generic error is labeled a billing requirement. A successful account-level read never claims that all product operations are available.

## Guided setup handoff

The same onboarding engine now runs finite setup subtasks (workers.dev, R2 activation/grant/bucket/CORS, domain account/hostname, Zero Trust and Pages Git). They are not another wizard or discovery service. Known missing requirements offer one primary **Guide me** action; Check, external authorization and detailed reference stay secondary. Unknown/role/operator failures do not advertise activation as a fix. Setup can return to the parent step without remounting the form or Monaco. A skipped setup instruction never marks a prerequisite satisfied.

Bucket CORS uses the currently selected bucket/origin capability read; ordinary empty buckets are distinct from inactive R2. Specific hostname verification uses the existing `detect_zone` lookup, debounced latest-result guard and explicit refresh; account-level zone presence alone cannot confirm that hostname. External OAuth returns offer explicit resume using allowlisted guide/step hints, never an automatically opened tour.

## Integrated flows

- Settings and existing Overview Getting Started entry.
- Workers: conditional account-address panel in public endpoint configuration; explicit check preserves source, bindings, variables and editor state. Existing setup/confirm/backend validation and GET readback are reused. Private drafts, exports and inactive versions remain available. Proposed URL is labeled not live.
- R2 Cloud: bucket management is no longer gated by the aggregate optional-scopes flag. Known missing token grant prevents automatic file enumeration from issuing credentials; unknown grants can still attempt the existing guarded flow. Bucket creation offers ordinary vs managed Drive semantics. Storage displays the exact origin, CORS observation and grant explanation. CORS control-plane requests retain jurisdiction.
- Access Apps/Policies: optional organization check. Quick Connect shows it only with Access protection selected. Remote Access shows it for browser-based methods; native method requirements stay in existing preflight/manual validation.
- DNS: optional zone check and existing read reuse. SSH/MCP: optional operator capability checks beside existing product controls.
- Existing help registry, drawer, manual actions, EN/VI catalogs, security guards and OAuth request flow are reused. No baseline or optional scope configuration was changed.

## Manual references

Both [English](MANUAL-SETUP.md) and [Vietnamese](MANUAL-SETUP.vi.md) manuals include account choice/no-domain guidance, R2 activation, Zero Trust onboarding with plan/payment review, domain activation, workers.dev and bucket CORS. They work independently of the running FlareArc server. Provider instructions and API contracts were reviewed against linked Cloudflare references on 2026-12-05; account-specific UI and plan eligibility still require owner verification.

## Owner acceptance — not run by the agent

- Fresh account, no domain/optional grants: dashboard usable, no automatic tour or OAuth escalation; Pages/D1 entry available; dismissed invitation stays dismissed.
- Worker missing address vs existing address vs denied/unknown: only confirmed missing public setup offers creation. Cancel preserves draft; success readback preserves draft and does not deploy. Verify private/inactive/export paths.
- R2 inactive vs active empty vs denied: distinct states. Activate externally, return and check. Decline OAuth, use an unconfigured optional scope, and simulate role denial; bucket management remains accessible and no reconnect loop occurs.
- Ordinary bucket vs managed Drive; two buckets with different CORS and jurisdictions: correct origin and bucket shown, old rules retained, GET readback required. Inspect network traffic for unwanted token creation during setup checks. Verify actual upload/download separately.
- Organization missing/unreadable/existing: unknown stays unknown; external Zero Trust onboarding and refresh work. Access-off Quick Connect and unrelated products have no organization gate.
- No visible zone, pending/initializing, active and forbidden: separate wording, picker preserved, no automatic domain creation or publish.
- Switch accounts during reads/mutations, expire session, reconnect: old results ignored; no stale green state or mutation replay. 403/404/429/network/5xx/malformed responses never become false inactive states; retry delay and stale label work.
- EN/VI, light/dark, 320px mobile, keyboard, 200% zoom and reduced motion: no clipping or automatic overlay; controls remain reachable; existing help/tours remain usable with blocked storage.

No build, compilation, browser/UI test or E2E test was performed. Run SSR/WASM builds, asset packaging and the above scenarios before merging.

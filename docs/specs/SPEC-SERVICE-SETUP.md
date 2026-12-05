# SPEC-SERVICE-SETUP.md — FlareArc · Service Setup & Readiness

> **UX update:** [SPEC-INTERACTIVE-ONBOARDING.md](SPEC-INTERACTIVE-ONBOARDING.md) takes precedence for interactive presentation, direct task launch and action-driven progression. Security, consent, real evidence and capability requirements below remain in force.

**Type:** Incremental product update, not a new Cloudflare management service.  
**Goal:** A person who has just created a Cloudflare account, owns no domain, and has not activated optional products can understand what works, start a real task, and resolve only the prerequisites that task needs.  
**Dependencies:** Existing `SPEC-ONBOARDING.md`, `SPEC-CONTEXTUAL-HELP.md`, Workers/R2/Deploy/D1/Mail/Remote Access specifications, the actual implementation and existing design skills.  
**Design principle:** Ready when needed. No mandatory setup marathon.  
**Source review:** 2026-12-05; public `main` at `41c8f1fab9d1ca5719644455cb2a187ee825f880` (PR #19), and `feat/guided-onboarding` for the existing guidance implementation. At this snapshot main does not contain `src/onboarding/`; the contextual-help implementation was reported completed by the owner but was not independently found on the reviewed public branches. Work on the owner's actual working branch containing the preceding updates. Do not switch/rebase/merge branches yourself. Reconcile changed paths against current source, do not remove existing improvements or recreate old code.

## 0. Agent execution contract — mandatory, overrides conflicting older SPEC/skill instructions

- Read this specification, the relevant previous SPECs, existing source, `.agents/skills/design-taste-frontend/SKILL.md` and `.agents/skills/flarearc-onboarding/SKILL.md` when present. Respect existing repository conventions and current owner's changes. Inspect relevant source before editing; no repeated broad repo scans.
- Prepare necessary dependencies and lockfiles in one pass before implementation. **Default: no new dependency**; use the existing Rust/Leptos/Axum/WASM, JS asset pipeline, Driver.js, CSS tokens, localization and APIs. No new DB/Redis/container/runtime/cloud service.
- Implement real business logic and its integrated UI continuously. Do not overthink, overengineer, write lengthy plans, stop for phase approvals or rewrite already-working features. Address the required paths in this document, not unrelated refactors. Read-only discovery may be reused, not duplicated.
- Ensure correct Rust types, ownership/lifetimes, signals, async cleanup, imports, feature gates, SSR/hydrate, JS bridge lifecycle, server function registration, lockfiles and packaging. Pay attention to CI compatibility by source review, not by running builds.
- Unit tests are optional, write only meaningful ones. **No tests during implementation. Never build or compile**: no `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `cargo leptos build/watch`, `npm run build*`, esbuild/WASM bundling, Docker build, dev server or commands/scripts that indirectly compile. No browser, screenshot, visual automation, integration or E2E testing. No CI trigger, push, merge, rebase, or deployment. Do not run design-skill scripts if they launch browsers or builds. Do not change CI switches to bypass these rules.
- At the end only: one source review/formatting pass (e.g. rustfmt), optional lightweight non-compiling static checks or non-compiling unit tests if truly useful. The owner personally builds and tests E2E. Never claim successful runtime/visual validation or completed setup without evidence.
- Deliver changed files, actual coverage, reused flows, permission/capability limitations, unverified items, and the owner E2E checklist. Do not leave placeholder behavior, fake data, fake success, invented provider menus or guessed API contracts.

## 1. Existing code inventory and delta

These are reviewed anchors, not a mandate to use an obsolete filename. Resolve symbols in the current working branch. Existing public source has 16 canonical pages and `/deploy` and `/quick-deploy` aliases. KV is a Worker binding/resource capability, not a standalone manager in the reviewed source.

| Existing surface | Observed implementation | Required incremental change |
|---|---|---|
| `src/app.rs`, `src/util.rs`, `src/model.rs` | Authenticated Dashboard, account selector, `AppCtx`, `Ctx`, `SessionInfo`, `AppError`; last account persisted | Account-aware readiness context, compact entry point; wait for account hydration; never require a zone globally |
| `src/pages/overview.rs`, `src/pages/settings.rs` | Existing account data, Overview resources and Settings | Reuse Getting Started; add optional Workspace setup details and refresh, no competing welcome card |
| `src/onboarding/{mod,state,registry,views,bridge}.rs` on feature branch | Opt-in tours, `Tracker`/`Receipt`, account-generation protection, preferences, guide catalog, inline help | Integrate prerequisite conditions and reuse help/manual guides, preserve all existing tours and preferences |
| Contextual Help (owner's latest branch) | Expected info popover and manual docs; exact files must be inspected | Reuse help IDs, UI primitives and manual instructions; no parallel popover system |
| `src/components/mod.rs`, `src/api.rs` | `ZonePicker`, `default_zone`, `ErrorState`, `EmptyState`, `ZoneHint`, preflight | Distinguish loading, empty, forbidden, pending and active; contextual prerequisites, preserve form values |
| `js/workers-studio.js`, `src/pages/workers.rs`, `src/server/workers.rs` | `setupSubdomain()`, list response `subdomain`, existing `account_subdomain` operation, per-worker endpoint and deployment | Show setup only for workflows requiring workers.dev; distinguish absent vs unknown/forbidden; read back and resume original task |
| `src/pages/drive.rs`, `src/drive.rs`, `src/server/drive.rs`, `public/js/drive.js` | R2 list; optional-scope gate, `DriveCapabilities`, CORS readiness, temporary credential provisioning, existing storage tab/action | Separate account activation, OAuth grant and bucket/origin configuration; improve recovery and readback; avoid token creation merely to inspect readiness |
| `src/server/auth.rs`, `src/server/config.rs`, `src/server/guard.rs`, login page | OAuth baseline + configured optional/workers scopes, account authorization, server guards | Reuse reconnect flows; distinguish granted scope, operator configuration and account role; preserve isolation and protect drafts |
| `src/pages/{applications,policies,remote_access,tunnels,deploy}.rs`, `src/server/ops/{access,remote_access,tunnels,preflight}.rs` | Access/networking/Publish and existing preflight | Show confirmed Zero Trust/zone/operator prerequisites only for dependent operations; no unsupported provisioning |
| `src/pages/{cloud_deploy,databases,mail,dns,rules,ssh,mcp}.rs` | Service-specific capabilities, forms, and existing instructions | Use shared readiness states and action patterns; no generic blocking gate |
| `src/i18n/locales/{en,vi}/`, Workers JS locale system on feature branch, styles | Bilingual app, existing theme/design tokens | Localize every user-facing readiness label, reason, button, and instruction; maintain locale parity |

Inspect actual R2 OAuth button and scope selection in current source; the owner's observed UI is `Enable R2 Cloud` → Sensitive scopes → Account API Tokens Write → Authorize. Do not invent a different OAuth query or hard-code a new scope name. `account-api-tokens.write` appears in reviewed server configuration tests; authoritative runtime config and returned grant decide availability. The source's `optional_scopes_granted` flag alone must not be treated as proof of a particular operation being authorized. Review R2 capabilities and relevant exact scope checks; change only necessary logic.

## 2. Product behavior — when guidance appears

### 2.1 Fresh account after login

1. User completes normal Cloudflare OAuth and sees the normal authenticated Dashboard. Do not intercept login with a mandatory wizard, modal, tour, domain purchase or permission escalation. Cloudflare account ownership/role is not assumed from login. An identity with no accessible account is a separate authentication/account-selection recovery, not a zero-zone account; retain the existing safe login path and give a link to create/join an account if applicable.
2. Use existing Overview Getting Started invitation if present. A compact section within it or a secondary `Workspace setup` link gives access to requirements. Existing invitation dismissal must still work. If dismissed, never reinsert another equivalent promotional card. Keep a stable Settings entry and contextual per-service help available.
3. Existing goal picker remains the primary path: Deploy website, Build API, Publish local service, Store files, Create database, Set up mail, Secure access, etc. Use plain language, not product jargon. For a new account offer Pages and D1 tasks without custom domain, and Workers via optional workers.dev; distinguish actual access from suggested availability. Do not show a blanket list of green services before checking permissions.
4. Do not automatically request permission for all services, activate subscriptions, create a bucket/worker/zone, create credentials, install connectors, publish endpoints, or launch a spotlight.
5. Opening a normal service page remains independent of guidance preferences. Setup blocker is functional feedback, not a promotional tip; turning off tutorials does not hide actual errors or the ability to fix them.

### 2.2 Just-in-time setup

When the user opens a service or initiates a task whose prerequisite is known missing, show a short, in-context readiness panel or inline notice. Title says what is missing; one line explains why; one primary action fixes it; a quieter secondary link gives manual steps or an alternative. Show only requirements relevant to the current operation. If task can proceed without it, show an optional recommendation, never a blocking gate. Keep list/read/export access usable even when create/edit/transfer is blocked. A completed requirement disappears from the blocker; do not repeat a success banner every visit.

Opening Cloudflare Dashboard is explicit, in a new tab, safe link with `noopener noreferrer`; returning to FlareArc offers `Check again`/`Refresh status` without automatic write. Browser focus may refresh a previously active setup if bounded/debounced and account still matches, but do not continuously poll or focus-steal; never auto-start tour. Preserve the user's form and scroll position where the existing security lifecycle permits. OAuth reconnect necessarily may clear volatile/secret drafts; warn before navigation, do not serialize sensitive inputs to preserve them. Return to a canonical safe page/goal only via an allowlist if existing auth flow permits; never accept arbitrary redirect URL. Re-select account only if granted. Read actual state before offering retry; do not replay a mutation on return.

### 2.3 Populated and multi-account workspaces

An account that already has resources should not be sent through setup again. Current provider evidence wins over stored guide history. Changing accounts invalidates status, cancels/ignores old responses and closes obsolete UI without violating dirty-draft guards. All pages and aliases refer to the same selected account. Reconnection may change grants; clear stale scope evidence. A service missing in one account is not missing globally. User's own custom domain is never needed simply to use the hosted FlareArc URL or authorize its OAuth app.

## 3. Workspace Setup Center — compact, optional, beautiful

Implement a lightweight read-only view, not another large dashboard. Preferred placement: Settings → Workspace setup, with a quiet link within the existing Overview Getting Started or adjacent account overview. Reuse existing Drawer or in-page section; no new main navigation item unless codebase convention genuinely requires it. A single design system surface is enough.

Suggested visual structure: header `Workspace setup` / `Thiết lập workspace`, current selected account, secondary `Check status`; one row per prerequisite group (Workers endpoint, R2 storage, Zero Trust, Domains), with icon, human-readable reason, muted status, single action. Pages/D1 and other services can be presented under `Start using` as goal links rather than fake verified readiness rows. Hide completed rows from the primary attention area or group as `Configured`; offer `Show all` on request. Avoid giant percentage, gamification, badges everywhere, red warning styling for optional products, and false urgency. A brand-new user should see the next useful action, not a wall of disabled services. R2 bucket-specific CORS must not appear as an account-wide yes/no: `Select a bucket to check transfers` or per-bucket status on the Drive page.

### UX acceptance contract

- Apply both existing skills; reuse brand accent, typography, icons, spacing, borders, shadows, theme variables and existing components. Do not ship a generic second dashboard or raw JSON. Distinguish calm setup notices from actual errors; use color plus text/icon, never color alone.
- Desktop: unobtrusive rows and contextual compact panels, readable short copy, stable layout. Mobile: natural wrapping, touch targets, no horizontal overflow or fixed panel that covers primary form actions. Ensure keyboard and screen reader focus order, visible focus, accessible labels, status announcements only for meaningful changes, reduced motion. EN/VI must fit both widths. No layout shift caused by hover help; reuse contextual popovers, don't force spotlight for setup.
- No auto popups, flashing icons, repeating invitation after dismissal, mandatory checklist, badge counters on every navigation item, timers or animation that distracts. No repeated OAuth prompts. Primary task remains visually dominant. Keep normal nav, including services that are currently unavailable; explain them on demand rather than hiding without explanation.
- Use direct actions (Set up workers.dev, Activate R2, Authorize access, Add domain, Check again) instead of generic `Fix`. Confirm costly/security-impacting mutations through existing UI. Loading skeleton/inline status only in affected region; no whole-app loading gate. No false green checkmarks.
- Taste Skill creative freedom is retained; sizes, colors and layout examples here describe behavior and hierarchy rather than rigid aesthetic constraints. No screenshot or browser tests by agent; owner evaluates the UX using section 11.

## 4. Shared readiness model and evidence

Introduce a small typed adapter/context, preferably within or adjacent to existing onboarding (e.g. `src/onboarding/readiness.rs` and a view component). Names illustrative; do not create duplicate state machines, a generic provider framework, or a new API gateway. Existing guide progress and readiness have distinct meanings: progress is a user's learning/task milestone; readiness is the *current verified prerequisite* of a specific operation. Reuse existing `Tracker`/`Receipt` generation discipline but do not mark a tutorial complete because a service is ready.

Suggested data shapes (not drop-in Rust):

```text
RequirementId = WorkersAccountSubdomain | R2Subscription | R2TokenGrant |
                R2BucketCors | ZeroTrustOrganization | ZonePresent | ZoneActive |
                GitHubConnection | ConnectorOnline | OperatorSsh | OperatorMcp | ...
Scope = Account(account) | Grant(account, session_generation) |
        Bucket(account, name, jurisdiction, app_origin) | Zone(account, zone) |
        Resource(account, kind, id) | Operator
Status = NotChecked | Checking | Satisfied | Missing | Pending |
         PermissionRequired | BillingRequired | OperatorRequired | Unsupported |
         Unavailable | Error
Evidence = observed_at + generation + requirement scope + safe reason code
Action = ExistingLocalAction | NavigateCanonicalPage | OpenOfficialDashboard |
         Refresh | OpenManualHelp | ReconnectExistingOAuth | None
```

`BillingRequired` only on documented/structured provider evidence, not every setup error. `PermissionRequired` may be grant missing, role denied, or scope unconfirmed; label precisely and do not claim that reconnect fixes role denial. `Unsupported` is feature-specific known limit, not generic 404. `NotChecked`/`Unavailable`/`Error` never become `Missing`. `Pending` reflects actual provider pending state; no fake progression. A satisfied subcondition does not make an entire product ready for all operations. For example R2 activation does not imply file transfers or write access, and existing zone does not imply proxy readiness. A `Read access confirmed` statement is not a write guarantee. For empty lists use separate resource empty state. Render `No resources yet` only after successful correct-account list; a filtered empty list is not an account empty list.

| Evidence | Interpretation |
|---|---|
| Successful applicable list/read with resource | Known resource / supported read; check task-specific conditions |
| Successful empty list | No visible resources in that scope; not necessarily disabled product |
| Documented explicit product-not-enabled code or structured capability | Missing activation, with source-specific reason |
| 401/session expired | Existing reconnect flow, invalidate all old evidence; no mutation retry |
| 403/insufficient scope | Permission required or role restriction; do not infer inactive product, empty zone or billing |
| 404 | Only absence when endpoint contract and provider code distinguish it from missing resource/permission/unsupported route |
| 429 | Rate limited, respect retry delay; retain last observed data as stale, no spam |
| Network, 5xx, parse failure, unsupported endpoint | Unknown/error with Retry and help; do not show setup-required by guess |
| Mutation accepted | Pending or result-specific state; confirm via readback before declaring ready where available |

Data flow: selected account + active goal/page → existing read-only resource result → adapter → readiness view → user action invokes existing real flow → readback → update current evidence. No background write probes, no fake requests, no credentials issued for discovery. Cache only minimal status in memory; no raw provider response, CSRF, OAuth token, R2 key, passwords, source, SQL, private hostnames or input data in localStorage. Persist only existing onboarding UI preferences and optional nonsensitive guide/goal IDs. Stable user subject absent in reviewed baseline: do not claim per-user cross-browser preference sync. Use current account ID + generation for memory/receipt; do not use CSRF as stable identifier. Clear/invalidate on logout/account/grant change, and disregard late results from old context.

### Request policy

Reuse page resources/overview reads, existing scope info, typed capability results. Opening Overview must not fan out to all services. Setup Center lazy loads only relevant/visible inexpensive reads with bounded concurrency (e.g. 2–3), deduplication and manual refresh; prefer showing Not checked for unvisited products over querying everything. No periodic account-wide discovery. Refresh only relevant status after user action/external return; honor rate limit, retries and cancellation. If one new read-only server function is necessary, verify documented endpoint and available permissions, use existing session/account/zone guard and return minimal typed status, not raw secrets; do not broaden baseline OAuth. Do not infer write permission by creating/deleting temporary resources. Preserve existing APIs and security controls. SSR renders neutral/loading state; hydrate only DOM/client-only work, no duplicate request due to restoring account. JS Workers receives minimal safe status/outcome through existing bridge and ignores disposed generation.

## 5. Workers — account workers.dev, only when needed

**User's tested flow:** Workers → Set up workers.dev → enter `my-workspace` → confirm. Existing `setupSubdomain()` and `account_subdomain` operation must be reused. Source currently can show the setup button when subdomain state is not available; distinguish forbidden/unknown from explicit absence rather than suggesting creation for every error.

- Read the current `subdomain` capability already returned by Studio; if a real subdomain exists, show it and allow normal workflow. Never rename or overwrite existing account subdomain. A permission error on reading is not a missing subdomain. If provider explicitly reports no subdomain, show CTA only for desired `workers.dev` endpoint, not for editing/exporting existing Worker, saving inactive version, or supported alternative custom-domain deployment. Don't force users who intentionally disable public endpoint to enable it.
- CTA opens existing name/confirmation flow with clear account, validated name, public DNS suffix and sample **proposed** URL `https://my-api.my-workspace.workers.dev`. Never suggest claimed uniqueness before provider response. Keep draft source/bindings/variables unchanged, no auto-deploy. Use existing server validation and API authorization. On conflict or failure provide meaningful retry; do not overwrite another resource.
- After user explicitly confirms, reuse existing `account_subdomain` operation (`PUT /accounts/{account}/workers/subdomain` in reviewed code). Re-read current subdomain through existing list/detail path. If readback unavailable, say saved/verification pending; do not label URL live. Update Workspace setup and current guide, without reloading/discarding editor draft. Per-Worker endpoint enabled and active deployment are separate conditions. Active production URL requires actual deployment + endpoint state; preview URL state separate. Endpoint enabled does not guarantee app health.
- Alternative manual path: Cloudflare Dashboard → correct account → Workers & Pages → account workers.dev settings (verify current menu against official docs) → choose/confirm subdomain → return to FlareArc → Check again. For existing worker endpoint use its Domains settings; do not confuse global subdomain with per-worker toggle. No domain purchase needed for workers.dev. Do not invent dashboard deep links or claim access/production SLA.

## 6. R2 — activation, grant, bucket, CORS and actual transfer

Treat requirements at distinct scopes. User observed setup involves Cloudflare activation, optional OAuth authorization, then bucket CORS. **Not all are once per account.** Existing R2 credential/token and CORS flow is authoritative; improve it, not duplicate it.

| Requirement | Scope | Satisfied when | UX action |
|---|---|---|---|
| R2 subscription | Account | Documented R2 capability/read confirms enabled, not simply OAuth grant | Activate on Cloudflare |
| R2 management access | Account + current grant/role | Relevant existing API succeeds or known permission; read vs write separately | Reconnect or ask account admin as appropriate |
| Account API Tokens Write | Current authorized grant and role/operator config | Required exact capability for temporary token provisioning, confirmed by supported grant/capability evidence | Enable R2 Cloud, existing sensitive scope flow |
| Bucket exists | Selected account, bucket and jurisdiction | Successful list/read | Select existing bucket or explicitly create bucket |
| Direct-transfer CORS | Bucket + jurisdiction + FlareArc origin | Existing `DriveCapabilities`/provider CORS read verifies necessary origin, methods/headers/exposed ETag | Enable direct transfers in Storage tab |
| Actual transfer | Specific operation | Existing final upload/download result, not CORS alone | Upload/download normally; handle network or credential errors |

### 6.1 Activate R2 on Cloudflare

Use existing server evidence for explicit R2-not-enabled errors; reviewed source `src/server/drive.rs` contains R2 activation error handling. Improve structured classification if needed, do not rely on localized string heuristics across all providers. Cloudflare subscription is required; free monthly included usage is not unlimited. User may need payment setup; do not collect card details in FlareArc. Show `Activate R2 on Cloudflare` only for confirmed missing subscription or a neutral `Check R2 setup` when unknown. Manual guide: Cloudflare dashboard → correct account → R2 Object Storage → Get started/activate subscription as displayed → review pricing and payment details on Cloudflare → confirm there → return → Check again. Create bucket only after activation and explicit user action (either existing FlareArc create flow or Cloudflare bucket creation). Never subscribe or choose a paid plan for the user. Cloudflare now also documents CLI/MCP subscription activation (2026-11-25) for eligible accounts; this update intentionally uses the official Dashboard rather than adding billing mutations or requiring a CLI/MCP client. No requirement to add domain.

### 6.2 Authorize transfers

Use the owner's tested existing flow: R2 Cloud → Enable R2 Cloud → Sensitive scopes → Account API Tokens Write → Authorize. Reuse configured optional scope route and existing OAuth session state/PKCE/CSRF guards. Use exact scope from current source/config, not arbitrary token scope from docs. If user declines, preserve access to other products and any permitted R2 list/manage functions. Explain the permission allows FlareArc to provision scoped temporary credentials for supported transfers; it is sensitive and not required to use unrelated services. If app operator has not configured the scope or role prevents issuance, show specific operator/admin guidance, not an infinite reconnect loop. Do not request new scopes silently, broaden existing scope set for convenience, ask user to paste an API key, or expose session token. Scope grant is not proof that all token operations work. Reconnect return should open R2 page via supported safe route; do not create a bucket or credential as a side effect of grant. Actual token provisioning only in existing explicit transfer/setup path, preserve least privilege, TTL/revocation and RAM storage; no credential in status events.

### 6.3 Select bucket and enable direct transfers

If R2 is active but no buckets, display `Create your first bucket` as normal empty state; offer existing create flow and clear ordinary bucket vs managed Drive semantics. Do not create a bucket automatically. If bucket selected, use existing Storage tab capabilities and `enable_cors` operation. Show exact configured application origin (safe display only), not a wildcard. Existing CORS must be preserved/merged safely; show review if existing policy cannot be preserved, refuse destructive overwrite, retain jurisdiction and account guards. Re-read CORS after action. Check CORS on every relevant bucket/origin change; no account-global success flag. Do not force public bucket access or `r2.dev`; private signed transfers are distinct. Avoid unnecessary token issuance merely to check CORS. Do not call upload/download until explicit action; real transfers may incur usage.

Manual path: Cloudflare R2 → selected bucket → Settings → CORS Policy → review/add exact FlareArc origin, required methods and headers using existing server policy as source of truth; expose ETag when required for multipart. Do not instruct users to replace rules with generic wildcard policy. Link to official docs. In the standalone manual guide explain Cloudflare's native S3 credential creation separately (for direct use outside FlareArc), not as a required credential paste into FlareArc. Credential secrets never included in copy help, URL or logs. If a transfer fails due to network/CORS/credential activation, retain existing resume/error path; don't label subscription disabled. For partial/multipart operation read final result and retry only safe steps.

## 7. Zero Trust — setup organization only for dependent tasks

User's observed prerequisite: Cloudflare → Zero Trust → Get started → team name and Free subscription + payment details. Cloudflare official docs state payment details are required even with Free, with no charge for the Free subscription itself; other products/paid usage may incur costs. Do not promise no possible bill. Team name is an account organization setting, not a custom domain. No automatic organization creation, plan change, payment form, billing API, or new OAuth permission solely for onboarding.

- Use existing Zero Trust/Access/remote capability results and documented explicit not-configured provider signals; if not sufficient, inspect documented read-only organization endpoint and permissions in actual source/docs. If it cannot be read with existing grant, show `Cannot verify setup` + official link + Refresh. Do not treat empty Access app/policy lists or forbidden as organization absent. Team name alone does not prove billing or authorization. An optional read endpoint must not require new baseline scopes; guard account as usual. Separate organization evidence, app/policy role permission and method-specific prerequisite. Do not invent a setup endpoint or parse undocumented provider strings as certain.
- Trigger panel in Applications/Policies when their operation requires organization setup; in Publish only if user enables Access; in Remote Access only for selected method and actual provider requirements. Tunnel-only/private routes must not be globally blocked on an unrelated Zero Trust organization check; use actual networking capability and method preflight. Existing tunnel/connector can be managed when accessible. Built-in operator SSH separate from Cloudflare browser/native SSH. Allow user to choose alternative supported approach without disabling desired security silently.
- User-controlled manual steps, verified against official docs: Cloudflare dashboard → correct account → Zero Trust / Cloudflare One → Get started → choose organization/team name → select appropriate subscription (Free if suitable) → review and enter requested payment details on Cloudflare → finish → return to FlareArc and Check again. UI may order plan/name differently; use current Cloudflare flow and link. Team name and billing details not entered in FlareArc. If user wants to skip, close instructions and keep unrelated services available. Once actual organization readback confirms configuration, remove activation notice, still validate Access permissions and individual workflows. Existing apps/policies should remain accessible without re-onboarding.

## 8. Domains, zero-zone behavior and other services

### 8.1 Domain setup

A Cloudflare account and a zone are different. No domain required globally. `list_zones` success empty means no visible zones under current account/grant; do not claim no owned domain anywhere. If forbidden, show permissions; if active zone exists, offer picker; if only pending/inactive zones, show state accurately. DNS records can sometimes be managed before activation; do not equate DNS record management with authoritative/public resolution or proxy readiness. Existing `ZonePicker`, `default_zone`, `ZoneHint` and server ownership guards remain; never require user to type Account ID/Zone ID. Zone detection must not create zone automatically.

When a zone-dependent task has no suitable zone, show compact `Add a domain` with short why, alternatives if available, and `Open Cloudflare` action. Do not build registrar/zone provisioning engine for this update; existing supported zone operations can be reused only if real and explicit. Manual steps for typical full DNS setup: choose correct account in Cloudflare → Domains/Add domain → enter existing registered domain (or register separately if wanted) → review plan and imported DNS records → review DNSSEC migration requirements and update nameservers at registrar per provider instructions → check zone status on Cloudflare → return to FlareArc and refresh. Never auto-change nameservers/DNSSEC, recommend domain purchase as mandatory, or promise instant propagation. Preserve DNS/MX records; partial/CNAME setup differs, link official instructions. Pending status remains pending, not successful public readiness. Choose a ready zone for public proxy/redirect/hostname workflows when required; zone creation doesn't prove endpoint/origin works. External Pages/custom-domain configurations may differ; use existing actual capability/preflight rather than enforcing blanket zone rules.

### 8.2 Task-specific coverage — all canonical pages

| Screen / route | Requirements and normal empty state | Next action / condition |
|---|---|---|
| Overview `/` | Account exists; no mandatory domain/product activation | Existing goal picker; optional Workspace setup; lazy status |
| Workers `/workers` | Account-level; optional workers.dev subdomain; selected bindings need relevant resource permissions | Existing setup, create Worker; public endpoint only if chosen; KV not separate nav |
| Pages `/pages`, `/deploy` alias | No own domain for default Pages URL; Git connection/repo permission for Git import; no universal billing gate | New project → public repo URL as supported → preflight; GitHub App access if required; no fake private repo discovery or unsupported Builds automation |
| D1 `/databases` | Account-level; database read/create grant; no domain for D1 | Create/select database, existing query; API Gateway has its own Workers/binding/endpoint requirements; no automatic SQL execution |
| R2 `/drive` | Account activation/grant, bucket/origin-specific CORS | Section 6; separate management from transfers |
| Tunnels `/tunnels` | Connector/tunnel management depends on real permission, not own domain; published hostname and private network requirements differ | Create/reuse tunnel, user runs connector command, read actual connector; public hostname requires suitable domain, private CIDR does not automatically require custom domain |
| Publish `/publish`, `/quick-deploy` alias | Suitable hostname/zone, tunnel, reachable origin; optional Access only if selected | Existing preflight and report; don't mark healthy based only on config; partial recovery not auto cleanup |
| Applications `/applications` | Zero Trust if required, chosen app type/target/zone and role | Section 7; existing app setup; unsupported app type routes to Dashboard |
| Policies `/policies` | Zero Trust if required; relevant rights, selectors/identity prerequisites | Existing policy UI; no automatic broad Allow or Bypass |
| Remote Access `/remote-access` | Method-specific Zero Trust, target/network/VNET, connector, DNS if applicable | Existing preview/confirm; browser/native differ; do not ask for domain when not required or silently change Gateway rules |
| SSH `/ssh` | Operator `SSH_ALLOWED_TARGETS`, network reachability and credentials/host key; not global domain prerequisite | Show operator guidance if disabled; normal secure connect; no private keys in help/preferences |
| DNS `/dns` | Correct visible zone; active vs pending; record permissions | Add domain/choose zone, edit records if supported; distinguish saving from propagation |
| Rules `/rules` | Suitable zone and proxied traffic for redirects; permissions | Zone and existing Single Redirect preflight; no claim all traffic redirected on save |
| Mail `/mail` | Appropriate sender/routing zone/domain, product activation and DNS/verification; sending and routing separate | Existing Overview/Setup; verify destination email or sender DNS as applicable; no automatic DNS/MX overwrite, send, or credential issuance |
| MCP `/mcp-server` | Operator `MCP_ENABLED`, actual session/grant/client permissions, optional zone by tools | Existing Integrations/client OAuth, read-only default; no auto approval or mutation; no equivalent native Cloudflare feature claim |
| Settings `/settings` | Current account/grant and safe operator information | Workspace setup, help/preferences, reconnect; reset guidance only (not resources/credentials) |

Pages and D1 were usable directly in owner's fresh-account test. Do not add a speculative mandatory activation step. Still respect actual API errors, permission, quota, and eligibility. KV only guide within supported binding flow; no separate manager. Mail product limits and verified destinations must use provider evidence. Operator requirements are distinct from things a Cloudflare end user can fix; give self-host operator docs or contact app administrator, do not instruct ordinary users to change server env they cannot access. Do not introduce unrelated provisioning features.

## 9. Integration with earlier onboarding and manual help

Update existing tour/goal definitions so setup prerequisites appear only when relevant, and skip verified satisfied ones. Preserve all 30 existing guides and 16-page coverage from the reviewed onboarding branch (reconcile if owner added more). For an unknown status offer safe check; for missing provide exact action; for confirmed ready continue guide without extra steps. Never mark a task completed on clicking Open Cloudflare, copying command, granting OAuth alone, pressing Next, dismissing, or manually ticking a box. Evidence stays current and separate from viewed/skipped/resume preferences. Existing manual setup docs/help IDs should be updated for all changed steps, not reauthored into a second registry. If preceding SPEC has not been merged into the working branch, do not copy from old main or silently implement all of it again; integrate with actual existing components where available, report integration constraint and avoid competing implementation.

Use Info Popover only for concise explanation (why domain/permission/payment required), not long workflow. Detailed manual setup in existing Drawer or help content; link GitHub independent docs so user can still read while FlareArc is offline. Update `docs/MANUAL-SETUP.md` and `.vi.md` if present (otherwise add focused setup sections to existing docs and ensure the contextual-help deliverable can reuse them), `docs/ONBOARDING.md`, `docs/FEATURES.md`, README links as needed. Add `Fresh Cloudflare account / No domain` entry with minimal start path and account vs grant vs bucket differences. Keep docs accurate for branch/deployed version, link official references and note provider labels may vary. Update existing `.agents/skills/flarearc-onboarding/SKILL.md` with operation-level readiness, no global domain gate, no new permission/billing auto-action, verified evidence, and docs parity. No second skill or engine.

Suggested EN/VI copy (use current terminology and translation keys, not hard-coded JS HTML):

| Key concept | English | Vietnamese |
|---|---|---|
| Optional setup | Set up only the services you need. | Chỉ thiết lập dịch vụ bạn cần dùng. |
| Zero zones | You can still deploy a website or create a database without a domain. | Bạn vẫn có thể triển khai website hoặc tạo cơ sở dữ liệu mà không cần tên miền riêng. |
| Workers | Set up a workers.dev address for your public API. | Thiết lập địa chỉ workers.dev cho API công khai của bạn. |
| R2 | Activate storage on Cloudflare, then return here. | Kích hoạt lưu trữ trên Cloudflare, sau đó quay lại đây. |
| R2 permissions | Authorize file transfers. Only workflows that need token provisioning require this permission. | Cấp quyền truyền file. Chỉ các luồng cần tạo token mới yêu cầu quyền này. |
| Bucket CORS | Enable direct transfers for this bucket. | Bật truyền file trực tiếp cho bucket này. |
| Zero Trust | Set up Zero Trust to use this access method. | Thiết lập Zero Trust để sử dụng phương thức truy cập này. |
| Unknown | We couldn't verify this setting. Check again. | Chưa xác minh được thiết lập này. Hãy kiểm tra lại. |
| Pending | Waiting for Cloudflare to confirm. | Đang chờ Cloudflare xác nhận. |
| Read only | You can view resources; creating or editing may require more access. | Bạn có thể xem tài nguyên; tạo hoặc sửa có thể cần thêm quyền. |

## 10. Security, performance and non-goals

Keep all existing server auth/CSRF/account+zone ownership checks, origin restrictions, token vault, credential lifecycle, action confirmations, safe error display and existing SSR/hydration security. Readiness is UX assistance, never authorization. All mutations go through existing guarded endpoints and validation. Client preference edits or JS events cannot grant permissions or forge verified status; receipt gating is for UI only, server remains authoritative. Do not store billing details, secrets or raw provider payloads; no external telemetry; no sensitive content in GitHub docs. Dashboard links use official host, static/safe path or validated granted account identifier; no arbitrary redirects or third-party OAuth. Preserve draft guards, terminal host verification, MCP approval, Mail DNS review, R2 CORS merge and Workers secret preservation. No auto-setup that creates cost, exposes service, alters security or deploys code. No paid onboarding SaaS, new auth provider, account-wide billing center, domain registrar engine, runtime AI or new database. No extra service APIs merely to turn all rows green. No rate-limited polling or unnecessary requests. Guidance fails open; actual security prerequisites fail closed through existing backend guards. No fixtures/mock success in production.

## 11. Owner acceptance checklist — agent must not execute

The owner runs asset pipeline, SSR/WASM builds and E2E; use a new Cloudflare account (no custom domain), an existing populated account, and a multi-account grant. Verify without enabling optional products until desired. Agent supplies checklist outcomes as **not run** until owner verifies.

| Scenario | Expected outcome |
|---|---|
| Fresh login, zero zones, no optional grants | Normal dashboard loads; no mandatory modal, no forced domain or OAuth escalation; goals visible if not dismissed |
| New user chooses Pages or D1 | Existing creation/import works with actual permissions; no Workers/R2/Zero Trust setup gate |
| Worker creation without subdomain | Contextual CTA; valid example URL marked proposed; cancellation leaves draft; explicit confirm + readback resolves blocker |
| Existing workers.dev / private Worker / permission error | No duplicate creation; private/inactive work stays available; forbidden/unknown never masquerades as missing |
| R2 not activated | Correct activation instructions; no phantom empty bucket list, no token provisioning or billing action |
| R2 activated externally | Return + Refresh reads real account status, existing buckets available if authorized |
| Decline optional scope / configured scope missing / role denied | Other services work, no reconnect loop, precise explanation and admin/operator next action |
| R2 active, empty bucket list | Normal Create bucket; no forced bucket creation; create explicitly and verify |
| Two R2 buckets, different CORS and jurisdiction | Only correct bucket/origin shown ready; no overwritten policies; actual failed transfer not reported successful |
| Zero Trust not initialized | Access-related action offers official setup; unrelated Pages/D1/R2/Worker use remains possible; no billing auto-action |
| Zero Trust Free activated externally | Return + readback reflects organization if available; unknown remains unknown; Access rights still checked |
| No zone / forbidden zones / pending zone / active zone | Distinct copy/actions; no blanket domain requirement; pending never treated as proxy ready |
| New domain activated outside app | Refresh updates actual list/status; picker updates safely; no automatic publish |
| Publish without Access vs with Access | Only requested capability gated; preview/confirm/report retained; partial result safe |
| Operator disabled SSH or MCP | Accurate operator requirement and docs; no user credential paste or fabricated Cloudflare feature |
| Account switch while asynchronous read/mutation pending | Old result ignored; no status or secret leakage; correct dirty-draft handling |
| Session expiry/reconnect / returning from external dashboard | Actual state refreshed, safe page return, no mutation replay or stale grant success |
| 403, 404, 429, offline, 5xx, malformed response | Correct status; retry bounded; no false inactive/empty/ready/billing claims |
| Previously dismissed Getting Started, repeat login | No repeated invite or tour; Settings/manual Help stays accessible |
| EN/VI, light/dark, phone 320px, keyboard, 200% zoom, reduced motion | Compact, unclipped, readable UI; focus/labels work; no unwanted overlay; primary controls always accessible |
| Existing manual help/tour and storage blocked | Both previous features work; fallback instructions readable; preference storage failure doesn't block workflow |
| FlareArc server unavailable | Independent GitHub manual guides contain real click-by-click Cloudflare setup and correct alternatives |
| Network requests on Overview | No account-wide service fan-out, no hidden token creation, no background mutation or excessive polling |

## 12. Completion requirements and authoritative references

Deliver the incremental working code, updated bilingual copy/help docs and skill, exact files changed, what was reused vs added, status-evidence mapping (especially Zero Trust and R2), any unsupported API/permission limit, and owner checklist. Explicitly report if contextual-help branch was unavailable, any setup state that cannot be safely verified, and no build/test performed. Do not assert that all plans, grants, or provider UI paths are verified at runtime. Do not create a standalone setup wizard replacing existing onboarding, nor add new Cloudflare management services as scope creep.

Official docs checked on 2026-12-05 for product prerequisites (recheck menu labels/API details during implementation):

- Workers account subdomain and routing: https://developers.cloudflare.com/workers/configuration/routing/workers-dev/
- Worker Domains tab: https://developers.cloudflare.com/changelog/post/2026-05-14-domains-tab/
- R2 activation/subscription: https://developers.cloudflare.com/r2/get-started/
- Subscription activation alternatives (out of scope for FlareArc mutations): https://developers.cloudflare.com/changelog/post/2026-11-25-activate-pay-as-you-go-cli-mcp/
- R2 CORS: https://developers.cloudflare.com/r2/buckets/cors/
- R2 S3 (native integration, not mandatory token paste): https://developers.cloudflare.com/r2/get-started/s3/
- Zero Trust onboarding: https://developers.cloudflare.com/cloudflare-one/setup/
- Domain onboarding: https://developers.cloudflare.com/fundamentals/manage-domains/add-site/
- Zone state: https://developers.cloudflare.com/dns/zone-setups/reference/domain-status/
- Full DNS setup: https://developers.cloudflare.com/dns/zone-setups/full-setup/setup/
- Pages: https://developers.cloudflare.com/pages/
- D1: https://developers.cloudflare.com/d1/
- OAuth authorization: https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/
- Source snapshot: https://github.com/NguyenMinhDuc163/FlareArc/tree/41c8f1fab9d1ca5719644455cb2a187ee825f880
- Guided onboarding source: https://github.com/NguyenMinhDuc163/FlareArc/tree/feat/guided-onboarding

**Final product principle:** Let a new account use what is available immediately; show exactly one helpful next action when a requirement genuinely blocks the task; never confuse “not checked” with “not configured”.

# Guided Experience

[Manual setup (EN)](MANUAL-SETUP.md) · [Thiết lập thủ công (VI)](MANUAL-SETUP.vi.md) · [Contextual help implementation and owner checklist](CONTEXTUAL-HELP.md)

Implementation follows [SPEC-ONBOARDING](specs/SPEC-ONBOARDING.md). The project skill is [flarearc-onboarding](../.agents/skills/flarearc-onboarding/SKILL.md).

## User experience

Login and service navigation keep their existing behavior. No tour opens automatically. The Overview invitation can be dismissed; goals and a compact checklist are optional. Help is available from the desktop rail, mobile topbar and page headers/empty states. Help searches English and Vietnamese local copy, with accent-insensitive matching, and offers page navigation separately from starting/replaying a guide. Settings includes guidance preferences and reset.

Guides use a small inline panel for normal work, with Driver.js spotlight on suitable explanatory steps after a user starts. Inputs, secrets, editors, dialogs, terminal and mobile use inline instructions. Missing targets, blocked storage and unavailable assets leave normal forms and Help usable. Business actions always use existing application controls and confirmations.

## Implementation map

- `src/onboarding/{mod,state,registry,views,bridge}.rs`: account-scoped context, preferences, static guide/goal catalogue, real-outcome receipts, reusable views and hydration bridge.
- `src/i18n/locales/{en,vi}/onboarding.rs`: all new guidance copy; existing app language controls remain authoritative.
- `public/js/onboarding-loader.js`, `js/onboarding.js`: self-hosted lazy loading and Driver renderer. They contain no provider context, credentials or business-action dispatcher.
- `Field tour="…"`: stable field anchor and accessible disclosure with `aria-describedby`, without rewriting field values or validation.
- Existing page/API results feed receipts; hydrated resource snapshots reuse already-loaded data. No extra write probes, OAuth scopes or account-wide discovery requests are added.
- Workers Studio anchors are in the authored JS workspace. Its loader emits only finite outcome names and an account-generation correlation value, after successful version upload or active-deployment readback. It does not send source, secrets or provider response bodies.

## Guide coverage

All sixteen canonical pages have Help/Guide access: Overview, Tunnels, Pages, Workers Studio, Quick Connect, SSH, Remote Access, MCP Server, R2 Cloud, Databases, Applications, Policies, DNS, Mail, Rules and Settings. `/deploy` shares Pages guidance; `/quick-deploy` shares Quick Connect guidance. Login has no authenticated guidance.

Thirty guides cover service selection, account switching, preferences, Tunnel connector/hostname/private routes, Pages import/existing project/custom domain, Workers API/binding/version/inspection, Quick Connect, R2 upload/share/application access, D1 query/application access, Mail routing/sending/integrations, Access app/policy, DNS, Redirects, Remote Access, SSH and MCP connection/approval.

Tasks use current readback or typed operation results, never Next or a successful toast. Query success is not table creation; a Worker version saved is not production deployment; a Mail send accepted is not delivery; a Tunnel route saved is not origin reachability. Unknown results remain unknown. The user can skip any step, including optional mutation steps, without manufacturing achievement.

## Dependency and packaging

The only new runtime dependency is `driver.js`, pinned to `1.14.0` (MIT), with `package-lock.json` updated. `npm ci` followed by the existing `npm run build:assets` also invokes `build:onboarding` through `scripts/build-onboarding.mjs`. Esbuild emits `public/js/onboarding.js`, its stylesheet and source maps; generated files are ignored. The tracked loader is present for wasm-bindgen imports. Existing public/site copies package the outputs without CI, CSP or Docker changes. No CDN or Node runtime server is introduced.

The owner runs that pipeline; no generated bundle has been fabricated or committed.

## Persistence and limits

Only whitelist-validated catalogue IDs and UI preferences are stored under `flarearc.onboarding.v1:<account-hash>`. Preferences are shared by users of the same Cloudflare account on the same browser because the authenticated session contract has no stable user subject. There is no cross-browser sync. Credentials, input, provider payloads, SQL, source and business evidence are not persisted.

Current provider evidence stays in memory and is invalidated when the account changes. An old asynchronous receipt cannot update another account. Mounted cached-resource observers are tied to their original generation; later requests carry independent receipts. Logout/reload clears volatile evidence; it is re-observed from actual service data, never restored as historical success.

Guidance does not establish new provider capabilities. Missing domain, operator configuration and forbidden results are shown from the corresponding actual source. Billing, product activation and eligibility continue to use the service's existing provider-backed UI; no subscription or write probe is performed. Some actions cannot be externally verified (installing a connector, receiving a verification email, an external native client connection); those remain instructions/unknown until existing readback provides evidence. A missing or hidden tab target falls back to inline instructions; the user opens the corresponding normal tab or form.

## Owner E2E checklist — not executed by the implementation agent

- Run the existing asset pipeline, SSR/WASM builds and chosen unit tests; verify the new JS/CSS modules are served from the same origin with asset-version cache keys.
- Login with new/zero-zone, populated and multi-account grants. Verify no tour opens or extra OAuth permissions are requested. Account-level tasks remain usable without a custom domain.
- Dismiss the invitation, reload, change goals, hide the checklist, disable tips and replay manually. Reset must preserve language, theme, Drive preferences, login and resources. Block/corrupt localStorage and verify memory-only behavior.
- Open Help on all 16 pages and both aliases; search EN/VI with and without accents, open a page separately from Start, and verify the correct visible anchor or inline fallback.
- Start each of the 30 guides voluntarily. Test Back, Next, Skip, Pause, Resume, close and ESC. Skipping or finishing a tour must not complete a business milestone or execute a mutation.
- Create/reuse a test Tunnel and verify connector readback; inspect a published/private route. Copying an install command alone must not count as a connection.
- Import a public Pages repository; verify project creation remains separate from production readiness. Check missing GitHub access and custom-domain setup fallbacks.
- In Workers Studio, test template, endpoint, binding and version guides; saved inactive versions must not count as deployed. Change language with an unsaved Monaco draft, dismiss guidance and test account/logout/navigation guards. Verify stale/disposed workspace events are ignored.
- D1: select an existing database, run a deliberate read-only query, trigger invalid SQL, inspect Connect/Gateway instructions. No SQL is auto-run by a guide.
- R2: test successful/failed and multipart uploads, explicit sharing and credential instructions. File selection and 100% byte progress before final confirmation must not count as success.
- Mail: verify destination, enabled forwarding rule and optional send outcomes. Acceptance and delivery remain distinct. No test mail, credential creation or DNS change is auto-triggered.
- Access/DNS/Rules/Quick Connect/Remote Access: verify actual success, invalid input, forbidden, stale/conflict and partial outcomes. Preserve existing confirmations and resource IDs.
- SSH: verify operator/no-target fallback, host-key prompt, credentials and terminal ready; guidance must never send a command or capture credentials.
- MCP: test disabled operator state, client guide/config copy, actual grant refresh and approval explanation. Copying config is not a grant; guidance must never approve or apply a plan.
- Switch accounts while a request is pending; verify the old receipt cannot advance the new guide. Check logout/reconnect and returning from external setup without an auto-opened overlay.
- Test missing target/bundle/CSS, a modal or native picker opening during a spotlight, locale/theme changes, 320px/mobile, keyboard, 200% zoom and reduced motion. Ensure no stuck overlay, hidden validation error, double focus trap or lost draft.

No compilation, project build, browser, screenshot, E2E or runtime acceptance check was performed by the agent. Visual layout, Driver behavior, provider-backed outcomes and packaging require the owner's verification.

[Service Setup & Readiness](SERVICE-SETUP.md) describes the optional account checks and the owner acceptance checklist.

# Interactive onboarding — implementation and owner handoff

Current UX contract: [SPEC-INTERACTIVE-ONBOARDING.md](specs/SPEC-INTERACTIVE-ONBOARDING.md). This supersedes the earlier text-first / Help-first / inline-for-input defaults. Security, permissions and real business validation are unchanged.

## Direct entry and visual behavior

- Service **Show me how** starts the matching task directly or opens a compact task chooser. Overview initially offers five useful tasks; more is opt-in. Existing invitation dismissal stays respected. Task rows offer direct resume, including across routes through native router anchors and existing Workers dirty guards.
- Interactive guides, contextual help, Smart Setup and reference manuals are separate. Help defaults to current-service topics; the manual index mounts only when requested. Preferences stay in Settings.
- Driver supplies suitable desktop spotlights; one positioned nonmodal coachmark supplies the instruction. Fields/dialogs use safe anchored rendering. Mobile uses the same real targets, with visual-viewport placement, touch controls and reduced-motion handling. The fixed fallback appears only when target/asset resolution fails.
- UI Open/Select/Commit transitions wait for the real mount/selection/valid deliberate commit. IME composition cannot complete an input step. Existing values can be explicitly confirmed without retyping. Mutations wait for their matching actual action result; ordinary inventories/snapshots cannot finish creation steps.
- Every callback carries account generation and run/step epoch. Back/Skip/Pause/retry/target replacement invalidate older tokens. Outcomes observed during a conflicting help/modal/native-picker surface can wait until the visual resumes. Programmatic renderer cleanup is not a user close.
- A native modal keeps ownership of focus. No second focus trap, auto input focus, content capture, synthetic business click or mutation is added. Coachmark placement avoids the active target; when keyboard space is too small the halo remains and trusted step text is announced accessibly.
- Preferences keep allowlisted task IDs and stable step hints (with old index compatibility). Evidence remains in memory. OAuth reload offers explicit resume; ordinary URL visits never start a tour. There is no user-identity or cross-browser sync claim.

## Evidence and setup

`Tracker::action` / `capture_action_for` opt actual operations into progression. `observe`, `capture_for` and `guidance_snapshot!` still record real read evidence, but do not complete a create-new step. Selected-resource explicit verification reads opt in deliberately. Receipt contents never include provider payload, SQL, source, credentials, terminal output or typed field text. Guide completion means the instruction sequence was viewed, not that every skipped operation succeeded.

Finite `SETUP_GUIDES` reuse this engine for workers.dev address, R2 activation/grant/ordinary bucket/CORS, account domains/specific hostname, Zero Trust and Pages Git. Missing/unknown/forbidden/operator states retain their original distinction. Current bucket capability/readback controls CORS; matching-zone lookup controls hostname verification. No new provider endpoint, OAuth scope, subscription, token probe, persistence service or dependency was added. Setup returns to the parent step without clearing forms or Monaco.

## Static coverage of all 30 original guide IDs

This table records source controls/hooks reviewed, not runtime acceptance. Repeated resource anchors resolve to their authored choice list; the guide never chooses its first resource. Legacy comparison comments are excluded from the marker audit.

| Guide | Real control path / targets | Outcome or deliberate limitation |
| --- | --- | --- |
| `overview.find-service` | `overview.task-launcher` → `overview.task-choices` | Choosing another task starts that real task; no business achievement. |
| `account.switch` | `shell.account` | Single-account entry is omitted; a real switch clears the old run and evidence. |
| `settings.guidance` | `settings.guidance` → `settings.guidance.reset` | Reset/tips are user actions; the tour never resets preferences automatically. |
| `tunnels.first-connector` | `tunnels.create` → `tunnels.name` → `tunnels.submit` → `tunnels.install` → `tunnels.tab.connectors` → `tunnels.connectors.refresh` | Readback: `tunnels.exists`, `tunnels.connected`. OS/server command runs externally; only selected-tunnel connector readback verifies connection. |
| `tunnels.published-hostname` | `tunnels.select` → `tunnels.tab.routes` → `tunnels.route.add` → `tunnels.hostname` → `tunnels.origin` → `tunnels.route.save` | Readback: `tunnels.route`. Local-managed/unsupported route editors use truthful fallback; saved route is not origin health. |
| `tunnels.private-route` | `tunnels.page.private` → `tunnels.private.add` → `tunnels.cidr` → `tunnels.private.save` | Readback: `tunnels.private`. No domain requirement. Client enrollment/private reachability remain external. |
| `pages.first-site` | `pages.new-project` → `pages.repo-url` → `pages.inspect` → `pages.detected-config` → `pages.review` → `pages.deploy` → `pages.tab.overview` → `pages.deploy-status` | Readback: `pages.created`. Git consent/build happens externally; project creation does not imply successful production. |
| `pages.existing-project` | `pages.project.select` → `pages.tab.deployments` → `pages.deployments` | Inspection only. User-triggered retry/rollback keeps its existing confirmation. |
| `pages.custom-domain` | `pages.project.select` → `pages.tab.settings` → `pages.tab.domains` → `pages.domain.name` → `pages.domain.save` → `pages.domain.status` | Readback: `pages.domain.added`. Added configuration and active domain are separate; pending verification stays pending. |
| `workers.first-api` | `workers.create` → `workers.name` → `workers.template` → `workers.endpoint` → `workers.deploy` → `workers.live-url` | Readback: `workers.deployed`. Proposed URL is not live; account address setup is only for a requested public endpoint. |
| `workers.bind-resource` | `workers.select` → `workers.tab.bindings` → `workers.binding.add` → `workers.binding.form` → `workers.binding.save` | Readback: `workers.saved`. Inactive version save and promotion remain separate; unsupported/readonly resources stay restricted. |
| `workers.edit-version` | `workers.select` → `workers.tab.code` → `workers.code-toolbar` → `workers.version.save` → `workers.tab.versions` | Readback: `workers.saved`. Only the toolbar is anchored; Monaco content is never inspected or edited by guidance. |
| `workers.inspect` | `workers.select` → `workers.tab.playground` → `workers.playground.send` → `workers.tab.logs` | Requests and log sessions are explicit. No events is not proof of application health. |
| `publish.first-service` | `publish.hostname` → `publish.origin` → `publish.access` → `publish.preflight` → `publish.deploy` → `publish.report` | Readback: `publish.checked`, `publish.configured`. The hostname drives the real ZoneHint, not an invented zone selector. Partial deploy stays partial. |
| `drive.first-file` | `drive.bucket-picker` → `drive.tab.storage` → `drive.cors.status` → `drive.tab.all` → `drive.upload` → `drive.tab.transfers` | Readback: `drive.uploaded`. Native picker suspends the visual; final upload verification differs from byte progress. CORS stays bucket/origin-scoped. |
| `drive.share-file` | `drive.object.select` → `drive.object.share` → `drive.share.expiry` → `drive.share` | Readback: `drive.shared`. User chooses a real object; no first-row selection. Signed link never enters events/preferences. |
| `drive.connect-app` | `drive.bucket-picker` → `drive.tab.api` → `drive.credential.form` → `drive.credential.create` | Readback: `drive.credential.created`. Real explicit creation outcome; one-time secret stays in existing credential UI only. |
| `d1.first-query` | `d1.create` → `d1.create.name` → `d1.create.submit` → `d1.database.select` → `d1.tab.sql` → `d1.query.run` → `d1.results` | Readback: `d1.database`, `d1.query`. SQL is user-written/user-run; successful query does not claim schema creation. |
| `d1.connect-app` | `d1.database.select` → `d1.tab.connect` → `d1.connect` | External runtime/ORM setup remains instructions. No fake TCP host/port or auto key creation. |
| `mail.first-route` | `mail.zone` → `mail.tab.routing` → `mail.destination` → `mail.destination.add` → `mail.rule.form` → `mail.rule.save` | Readback: `mail.routed`. Destination verification is external. New-rule forwarding status comes from the returned rule. |
| `mail.first-send` | `mail.tab.sending` → `mail.sending-dns` → `mail.composer` → `mail.send` | Readback: `mail.accepted`. DNS identity verification is external; send acceptance is not delivery. |
| `mail.connect-app` | `mail.tab.integrations` → `mail.integrations` → `mail.credential.create` | API/SMTP capability must exist; credentials/configuration are explicit and secrets remain private. |
| `access.first-app` | `access.create` → `access.name` → `access.hostname` → `access.policy` → `access.save` | Readback: `access.app.saved`. Saved app is separate from protected traffic. Actual policies/session still need review. |
| `access.first-policy` | `policies.create` → `policies.name` → `policies.action` → `policies.selectors` → `policies.save` | Readback: `policies.exists`. Selectors and shared impact remain visible; no automatic broad Allow/Bypass. |
| `dns.first-record` | `dns.zone` → `dns.create` → `dns.type` → `dns.name` → `dns.content` → `dns.proxy-ttl` → `dns.save` | Readback: `dns.saved`. No visible zone, pending activation and permission failure are distinct; propagation is separate. |
| `rules.first-redirect` | `rules.zone` → `rules.create` → `rules.name` → `rules.source` → `rules.destination` → `rules.save` | Readback: `rules.saved`. A successful save is distinct from any unrelated enabled redirect. No auto publish or destructive change. |
| `remote.first-device` | `remote.add` → `remote.name` → `remote.methods` → `remote.preview` → `remote.deploy` → `remote.instructions` | Readback: `remote.checked`, `remote.configured`. Native/browser prerequisites differ; Gateway consent stays explicit. Connector/client work is external. |
| `ssh.first-session` | `ssh.target` → `ssh.auth` → `ssh.connect` → `ssh.terminal-toolbar` | Readback: `ssh.connected`. Safe auth/tab and terminal-toolbar anchors only; host verification and credentials remain in real controls. |
| `mcp.first-client` | `mcp.tab.integrations` → `mcp.integrations` → `mcp.tab.agents` → `mcp.refresh` | Cross-origin client OAuth cannot be spotlighted. Actual grant entries need client/account review; config copy is not connection. |
| `mcp.approval-guide` | `mcp.tab.approvals` → `mcp.approval.list` → `mcp.tab.activity` | Only real plan list and Activity are shown. No plan auto-selection, approval or apply. |

## Owner acceptance checklist — not executed by the agent

- Fresh/no-domain account, existing resources, multiple accounts and disabled tips: normal actions remain available; no auto tour, docs wall, scope escalation or whole-account setup gate.
- Start each guide from its service and from an Overview task. Test same-route/cross-route start, dirty navigation cancel/confirm, missing target, unavailable assets, Back/Skip/Close/Resume and preferences migration/storage failure.
- Tunnel create dialog: Open → valid name → actual Create → external install → selected connector Refresh. Confirm errors and existing unrelated resources cannot finish creation.
- Workers: template/name/endpoint/deploy, inactive version vs active deployment, resource binding, editor toolbar, HTTP Playground and logs. Exercise account address setup/readback with unsaved source/bindings/secrets; locale/guide changes must not remount Monaco.
- R2: inactive/empty/forbidden/role/grant cases; ordinary vs managed bucket; two buckets/jurisdictions/origins with different CORS; explicit activation/consent cancel; native picker, multipart completion, link/credential privacy.
- D1/Pages/DNS/Access/Rules/Mail/Quick Connect/Remote: confirm real source controls and actual typed success, read-only states, validation, pending/partial failures and unchanged confirmations. External DNS/Git/email/client actions stay unverified until their relevant readback.
- SSH/MCP: operator-disabled recovery, host-key confirmation, safe toolbar focus, actual grant review and approval-vs-apply separation. No commands, credentials or plans are entered/executed by the guide.
- Race checks: account switch/logout/late response, target replacement, duplicate events, locale change, help opening during an operation, confirmation cancellation and external OAuth reload. Old receipts cannot advance the new step or context.
- Visual gate: one cue only, target/validation/CTA not obscured, no focus theft or scroll jerk; 320px, mobile keyboard, 200% zoom, EN/VI, light/dark and reduced motion. Evaluate typography, spacing and animation in the real app.

No build, compile, unit/integration/browser/UI/screenshot/E2E test, push, merge or CI trigger was performed for this update. Only source/syntax/catalog/marker review and the final formatting pass are agent-side validation. The owner must build the existing assets and SSR/WASM targets and run the above UX/E2E acceptance before release.

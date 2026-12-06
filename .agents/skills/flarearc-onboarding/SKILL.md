---
name: flarearc-onboarding
description: Add or update non-intrusive guided UX when changing FlareArc service pages, configuration forms, setup or permission flows, and guidance content.
---

Read `docs/specs/SPEC-ONBOARDING.md`, `docs/specs/SPEC-CONTEXTUAL-HELP.md`, `docs/ONBOARDING.md`, the affected service implementation and the installed `design-taste-frontend` skill. Respect the user's current validation restrictions; browser and build steps in design references do not override them.

Keep normal workflows unchanged. Never auto-start a tour, force a walkthrough or change Cloudflare permissions for guidance. Reuse `src/onboarding` and the existing Driver.js bridge, components, tokens and EN/VI catalogs. Do not add a second engine, storage service, analytics or React.

For a new service or meaningful workflow:

- Register a short opt-in guide in `registry.rs`, and a goal when it helps people choose a task. Use canonical routes; aliases share preferences.
- Add stable `data-tour` anchors to authored controls and section wrappers. Fields can use the existing `Field tour` prop. Never anchor a secret, editor surface or arbitrary first provider row. Use anchored coachmarks for inputs/dialogs and safe terminal toolbars; an evidence event is not an inline-presentation rule.
- Add titles, instructions, search terms and prerequisite/recovery help to both onboarding catalogs. Describe only implemented features and their real limits.
- Report outcomes through a `Tracker` captured in the component, then capture a `Receipt` before asynchronous work. With an explicit `Ctx`, use `capture_for(&ctx.account)` before moving it. Preserve the existing API call and error path. Report only successful typed outcomes or provider readback, distinguish partial/configured/saved/deployed/delivered, and ignore stale account generations. Reuse hydrated evidence with `guidance_snapshot!` instead of making extra requests.
- For Workers Studio, extend authored anchors and the finite evidence bridge. Retain disposal, account/logout/dirty guards and Monaco lifecycle. No sensitive payload belongs in a guidance event.

Tour navigation, skipped steps and viewed guides are independent from business achievements. Guidance never saves a form, uploads, sends mail, runs SQL or commands, creates credentials, approves MCP plans, publishes or bills on the user's behalf.

Support zero-zone and existing-resource accounts, account/browser preference isolation, dismissal, pause/replay, storage failure, keyboard/mobile/reduced motion and fail-open asset loading. Without verified user identity, do not claim per-user persistence. Keep provider data and drafts out of preference storage; reset only the current onboarding namespace.

Review both server and browser feature gates, module/catalog registration and owner asset packaging. Follow the task owner's current build/test/push restrictions and report unverified behavior honestly. Update the owner E2E checklist when a new workflow is added.

For contextual help, extend the existing `HelpDef`/`HELP`, `field_help` aliases and `manual::MANUALS`. Use `Field help` for a meaningful field topic and `HelpTrigger` beside authored section labels; retain `tour` anchors. No icon for trivial fields or unknown topics. Keep help buttons outside labels and secret/editor content. Hover is a non-interactive tooltip; click pins one nonmodal surface. Manual steps open only explicitly in the existing Help Drawer, or within the current business modal. Preserve Escape priority, focus return, merged descriptions, unique client IDs, viewport placement and fallback disclosures. Do not import Driver for reference help, add broad DOM observers or perform provider requests from help.

Author both EN/VI in the paired help catalogue. Verify exact menus against current official Cloudflare sources, record review date, and keep `docs/MANUAL-SETUP.md` and `docs/MANUAL-SETUP.vi.md` synchronized with the registry's stable anchors. Explain prerequisites, field values, save/readback, partial recovery and genuine native limitations. Expose FlareArc-only workflows truthfully; never imply that Dashboard bypasses permission, eligibility or an outage. Until new manuals are published, in-app links use verified official sources or already-published version-specific operator docs. Workers help uses the shared serialized public catalogue and explicit topic IDs through the existing loader; never copy provider context or drafts into help.

## Service setup and current readiness

Read `docs/specs/SPEC-SERVICE-SETUP.md` and `docs/SERVICE-SETUP.md` for service prerequisite changes. Reuse `ReadinessCtx` and `workspace_requirement`; do not turn tour completion into current authorization. Keep observations in account/generation-scoped memory, discard old responses, and honor Retry-After with stale evidence labeled. A successful read is not write access. Empty resources do not imply disabled subscriptions, 403 does not imply missing setup, and unrecognized 404 remains unverified. No Overview discovery fan-out or background mutations.

Only offer workers.dev creation for a requested public endpoint with confirmed absence. Keep drafts through explicit setup and readback. Separate R2 account activation, exact `account-api-tokens.write` grant, member role, and bucket/jurisdiction/application-origin CORS. Never provision credentials to inspect readiness. Reuse the existing explicit optional OAuth route; never expand baseline scopes. Zero Trust organization checks apply to Access-dependent tasks, not every tunnel, private network, Worker, Pages or D1 flow. Preserve existing manual help, tour preferences, security guards and mutation confirmations. The owner runs builds and UI/E2E when the task forbids them.

## Interactive UX — highest-priority product contract

Read `docs/specs/SPEC-INTERACTIVE-ONBOARDING.md` first. It supersedes older inline-by-default and Help-as-tour-entry rules. **Show, don't tell.** Keep normal app behavior unchanged; explicit task selection opens the real controls directly. Reference Help and manuals are separate, opt-in surfaces; preferences stay in Settings. Do not send users through a documentation list to start a tour.

Separate `StepDef.presentation` from `Advance`. Open/select steps observe the resulting real UI, inputs advance only after deliberate valid commit (including IME handling), and mutations wait for a matching action receipt. Ordinary inventories/snapshots update evidence but cannot complete creation steps. Capture `Tracker::action` / `capture_action_for` before actual user operations; keep account generation and run/epoch correlation. Use stable step IDs for resume hints. Back/Skip/Pause/target replacement invalidate old step tokens; viewed guides and business success remain different.

Use Driver for suitable toolbar/navigation spotlights and the existing anchored renderer for fields, dialog/drawer controls and safe editor/terminal toolbars. Never classify inputs, evidence, mobile or any open dialog as automatically inline. One visual coachmark only; fallback panel appears only when resolution/assets fail. Keep input focus, draft guards, viewport/keyboard space, reduced motion, Escape ownership, and cleanup. Don't anchor secret/editor/terminal contents or select a resource automatically.

Reuse `SETUP_GUIDES` as finite subtasks of the same engine. Only verified missing prerequisites offer setup; unknown/forbidden/role errors keep precise recovery. Return to the parent task without resetting forms. Native Cloudflare/OS/client steps stay short external handoffs with explicit readback. Recheck the complete 30-guide coverage table in `docs/ONBOARDING.md` when changing controls; a marker in a legacy source comment is not coverage. Follow the owner's current validation restrictions: no build/browser gates when prohibited, and never imply unrun UX checks passed.


## Navigation contract (applies from work/onboarding-fixes)

The guide coachmark uses a unified footer layout in `js/onboarding.js`:

- **Skip** (`btn--ghost`, `margin-right:auto`) is always present in the footer — it is an explicit user choice to skip a step, never a workaround for missing implementation.
- **Next** (`btn--primary`, `fa-guide-next`) is always present. Its disabled state reflects whether the current step's condition is met:
  - `Advance::Next` / `Advance::External`: always enabled.
  - `Advance::Commit`: disabled until `controlsValid(target)` is true; clicking when enabled reports `'ui'`.
  - `Advance::Select`: disabled until `selectReady()` is true; clicking when enabled reports `'ui'`.
  - `Advance::Open`: disabled until target is visible or `triggered`; clicking when enabled reports `'ui'`.
  - `Advance::Outcome`: always disabled — the evidence-driven auto-advance in `move_next` handles progression.
- **Back** (`btn--ghost`) appears from step 2 onward; it does not rollback mutations.
- `updateNextState()` refreshes Next's disabled state on every `place()` call without rebuilding the coachmark.
- The guide picker (`[data-guide-picker]`) closes when any `[data-guide-launch]` link is clicked, regardless of `event.defaultPrevented`. Same-route launch uses `event.preventDefault()` for the router; the picker still closes.
- Final step: Next shows label `step.done` (key: `onboarding.done`) instead of `step.next`.

Do not use Skip as a workaround for missing anchor, missing integration, or unfinished guide step. Never render the Next button conditionally based on step mode.


---
name: flarearc-onboarding
description: Add or update non-intrusive guided UX when changing FlareArc service pages, configuration forms, setup or permission flows, and guidance content.
---

Read `docs/specs/SPEC-ONBOARDING.md`, `docs/ONBOARDING.md`, the affected service implementation and the installed `design-taste-frontend` skill. Respect the user's current validation restrictions; browser and build steps in design references do not override them.

Keep normal workflows unchanged. Never auto-start a tour, force a walkthrough or change Cloudflare permissions for guidance. Reuse `src/onboarding` and the existing Driver.js bridge, components, tokens and EN/VI catalogs. Do not add a second engine, storage service, analytics or React.

For a new service or meaningful workflow:

- Register a short opt-in guide in `registry.rs`, and a goal when it helps people choose a task. Use canonical routes; aliases share preferences.
- Add stable `data-tour` anchors to authored controls and section wrappers. Fields can use the existing `Field tour` prop. Never anchor a secret, editor surface or arbitrary first provider row. Complex input, dialogs and terminal steps use inline guidance.
- Add titles, instructions, search terms and prerequisite/recovery help to both onboarding catalogs. Describe only implemented features and their real limits.
- Report outcomes through a `Tracker` captured in the component, then capture a `Receipt` before asynchronous work. With an explicit `Ctx`, use `capture_for(&ctx.account)` before moving it. Preserve the existing API call and error path. Report only successful typed outcomes or provider readback, distinguish partial/configured/saved/deployed/delivered, and ignore stale account generations. Reuse hydrated evidence with `guidance_snapshot!` instead of making extra requests.
- For Workers Studio, extend authored anchors and the finite evidence bridge. Retain disposal, account/logout/dirty guards and Monaco lifecycle. No sensitive payload belongs in a guidance event.

Tour navigation, skipped steps and viewed guides are independent from business achievements. Guidance never saves a form, uploads, sends mail, runs SQL or commands, creates credentials, approves MCP plans, publishes or bills on the user's behalf.

Support zero-zone and existing-resource accounts, account/browser preference isolation, dismissal, pause/replay, storage failure, keyboard/mobile/reduced motion and fail-open asset loading. Without verified user identity, do not claim per-user persistence. Keep provider data and drafts out of preference storage; reset only the current onboarding namespace.

Review both server and browser feature gates, module/catalog registration and owner asset packaging. Follow the task owner's current build/test/push restrictions and report unverified behavior honestly. Update the owner E2E checklist when a new workflow is added.

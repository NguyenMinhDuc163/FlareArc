# Contextual help and manual setup

Baseline: `feat/guided-onboarding`, `7eb1ea6`. Documentation reviewed against official Cloudflare pages on **2026-12-05**. This extends the existing thirty guides and their receipts, without replacing the onboarding engine.

[English manual](MANUAL-SETUP.md) · [Hướng dẫn tiếng Việt](MANUAL-SETUP.vi.md)

## Interactive separation

[SPEC-INTERACTIVE-ONBOARDING.md](specs/SPEC-INTERACTIVE-ONBOARDING.md) takes precedence over the earlier text-first tour UX. Service headers start task guides directly. This drawer is now **Help & documentation**, with current-service topics and an opt-in manual index, without a tour catalogue or preferences mixed into reference search. Preferences stay in Settings. Plain Name fields no longer inherit an information icon solely from a tour marker.

## Components and behavior

`HelpTrigger` progressively enhances a native reference disclosure into an explicit `type=button` information trigger. `Field help` accepts a topic independently of its stable `tour` anchor. `FieldHelp` retains its public API and uses the same renderer. Useful hints, field values, errors and validation remain in their original flow.

The small same-origin `public/js/contextual-help.js` controller owns one tooltip/popover across Rust forms and Workers Studio. Deliberate fine-pointer hover waits 350ms, with a leave grace period; keyboard focus offers the same non-interactive tip. Click pins the richer panel. Escape/outside click, route/account changes, logout, unmount, tour start and a new blocking dialog dismiss help without clearing inputs. An active coachmark suspends while contextual help is open and resumes after it closes. A matching operation outcome can wait for the visual to resume; reference help never completes a task. Explicit manual navigation pauses the guide.

Native top-layer popovers preserve dialog ancestry; a positioned fallback supports older browsers. Positioning uses the viewport/visual viewport and nearby field bounds, preferring adjacent space or the area outside the field. Geometry listeners and ResizeObserver exist only while open; no polling or broad DOM observer is added. Descriptions merge with existing IDs. Source disclosures and official links remain when the enhancement fails. The controller receives static translated reference text, never provider context, identifiers, credentials, code models or user values.

`ManualAction`, `ManualIndex` and `ManualDetail` reuse the existing Help Drawer and EN/VI search normalization. Inside a business modal, manual instructions stay in the same nonmodal help surface. Examples are selectable; full Drawer examples use the existing CopyBox. No command or business action runs from help. Returning from Dashboard never counts as success.

## Coverage

The registry contains **72 contextual topics** and **45 manual guides**, including the four service setup additions and all sixteen canonical pages and the Pages/Quick Connect aliases. Fields and authored sections cover:

| Area | Reference coverage |
| --- | --- |
| Overview / Settings | Account versus zone, authorization, preferences and truthful unknown state |
| Tunnels / Quick Connect | Management mode, connector installation, hostname, origin/TLS/port, ingress order, CIDR/VNET, preflight and partial configuration |
| Pages | Git permissions, build/root/output/branch, environment, bindings, hooks and custom domains |
| Workers Studio | Template/source, endpoint, binding/KV, entrypoint, compatibility, variables/secrets, saved versus deployed, traffic, routes, cron and logs/Playground |
| R2 | Bucket/mode, key/prefix, private access, scoped S3 credentials, CORS, expiring links, Trash and transfer completion |
| D1 | Database/location, schema/identity, SQL parameters, import, backup/restore, bindings/REST/Gateway policy and one-time keys |
| Mail | Routing versus Sending, verification, mail DNS, catch-all, credentials and accepted versus delivered |
| Access / Policies | Hostname/path, session/identity, actions/selectors and shared-policy effects |
| DNS / Rules | Record types/name/TTL/proxy, priority/import conflict, redirect matching/status/preservation |
| Remote / SSH / MCP | Method and target prerequisites, host-key/credentials, Infrastructure Target/Gateway scope, operator enablement and grant approvals |

The shared error component and preflight include a quiet manual reference; Quick Connect reports retain actual step results/IDs. Workers errors retain their message and existing permission action. This does not add read probes, billing checks, subscriptions, scopes or provider mutations.

## Documentation and limits

Both independent Markdown manuals contain a task index, stable anchors, prerequisites, ordered instructions, examples, verification, limits, sources and review date. They remain readable from GitHub after the owner publishes them, independent of the FlareArc host. App links use official sources and already-published commit-specific operator documentation; the implementation does not claim these new manuals exist on main.

Current official sources show different Worker creation variants and Tunnel final controls (`Add route` versus `Save`); the manuals name those documented variants. D1 Time Travel uses the verified Wrangler alternative when native controls cannot be established. Native VNC documentation uses a TCP service; this help change does not modify FlareArc's existing remote backend. Browser RDP and native SSH/RDP/VNC have separate guides, including an explicitly different private-network VNC alternative. FlareArc MCP grants, built-in SSH allowlists, managed Drive Trash and Gateway policies/keys have no identical native Dashboard screen.

No dependency, lockfile, CSP, OAuth, build script or API contract changed for this feature. The existing asset packaging serves the new tracked JS file; the owner builds the existing Workers bundle as usual. The base help catalog uses 570 paired locale keys; service setup adds its own paired catalog and four manual guides. Reference help does not persist open/hover state or alter onboarding preferences.

## Owner UX/E2E acceptance — not executed by the agent

- Check all sixteen pages and aliases with new/zero-zone and populated accounts. No automatic popup or tour, layout shift, credential prompt or background provider request may occur.
- Hover quickly versus deliberately, move onto the tip, pin by click/Enter/Space, repeat click, close, Escape and outside click. Tooltip has no actionable controls; only one contextual surface opens.
- Check DNS TTL/type, Tunnel origin/order, Pages Git setup, Workers binding/secret dialogs, R2 CORS, D1 import/restore, Mail DNS, Access policy, Remote/SSH and MCP native limitations.
- Switch EN/VI with a popover or manual open and with an unsaved Monaco draft/secret field. Text changes; values, selected tabs, editor and dirty guards remain intact.
- Check keyboard focus and return, screen-reader names/descriptions, unique repeated topic IDs, 320px, 200% zoom, mobile keyboard, nested scrolling/native dialogs, light/dark, high contrast and reduced motion. No nested modal trap or hidden primary action.
- Start/pause/resume the existing guides. Help never fabricates receipts, runs SQL, sends mail, creates a key, approves a plan or changes resources.
- Check generic/permission/provider errors, missing zone, partial/uncertain mutation, missing Git access, CORS and an unavailable help module. Original errors, retry and drafts must remain usable; inspect existing resources before retrying.
- Switch accounts/logout or remove the current anchor while open. No stale panel, listener, pending hover or old-account update may remain.
- Review manual/doc parity, source URLs and menu variants against the actual provider account. Verify examples only on dedicated resources after explicit review.
- Run the owner asset pipeline and SSR/WASM build, then the selected existing tests. None were run by the implementation agent; source review cannot certify rendering, compile correctness or provider outcomes.

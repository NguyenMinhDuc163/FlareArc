<div align="center">

[Manual setup (English)](docs/MANUAL-SETUP.md) · [Thiết lập thủ công](docs/MANUAL-SETUP.vi.md)

# FlareArc

**Connect. Control. Simplify.**

A self-hosted workspace for Cloudflare networking, applications, Workers, R2 storage, D1 databases and email.

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Leptos](https://img.shields.io/badge/Leptos-0.8-orange?style=flat-square)](https://leptos.dev/)
[![Docker](https://img.shields.io/badge/Docker-ready-2496ED?style=flat-square&logo=docker&logoColor=white)](docker-compose.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-22c55e?style=flat-square)](LICENSE)

[Live instance](https://flarearc.ndtech.io.vn) · [Features](#features) · [Quick start](#quick-start) · [Documentation](docs/README.md) · [Tiếng Việt](docs/README.vi.md)

</div>

<p align="center">
  <a href="https://flarearc.ndtech.io.vn"><img src="public/assets/flarearc-landing.webp" alt="FlareArc" width="100%" /></a>
</p>

## Overview

FlareArc connects to your Cloudflare account through OAuth and manages resources from one interface. Publish local services, deploy JavaScript Workers, connect databases and storage, configure email, and expose selected infrastructure operations to MCP clients.

One Rust application serves the UI and API. No application database, Redis or Node server is required. Cloudflare holds your deployed resources; FlareArc keeps login sessions and operational state in memory. The UI supports English and Vietnamese, with light and dark themes.

FlareArc is an independent project and is not affiliated with Cloudflare. Features depend on the OAuth grant, account permissions, Cloudflare product activation and provider plan.

## Features

Names below match the current navigation. The [feature guide](docs/FEATURES.md) includes routes, prerequisites, usage and limits.

| Screen | What you can do | Important boundary |
| --- | --- | --- |
| **Pages** | Import public GitHub repositories into Pages, inspect framework/build configuration, follow Pages and existing Workers builds, logs and deployments; manage supported domains, variables and hooks. | Private repository discovery and new Workers Builds connections have Dashboard/setup fallbacks. |
| **Workers** | Create JavaScript Workers from templates; edit modules in Monaco; import/export source; manage bindings, secrets, inactive versions, deploy/rollback/traffic split, endpoints, cron, tail and metrics. | Direct editing is guarded when Git, assets, migration state or other configuration cannot be preserved. |
| **R2 Cloud** | Browse buckets/files, upload directly with multipart support, download/share, copy/move/delete, inspect settings and create scoped S3 credentials. | Managed Drive Trash differs from permanent deletion in ordinary buckets. |
| **Databases** | Manage D1 data/schema, run SQL, import/export SQL and CSV, inspect relationships, use Time Travel, back up to R2 and deploy backend API Gateways. | D1 has no TCP connection string; Gateway keys belong in trusted backends. |
| **Mail** | Manage Email Routing destinations/rules/catch-all, Email Sending domains/DNS, composer, suppressions, credentials and activity. | This is email infrastructure management, not a mailbox/inbox. Sending depends on account eligibility. |
| **Tunnels** | Create/manage tunnels and connectors, install cloudflared, edit published ingress, manage private routes/VNETs and diagnose connectivity. | Local-config tunnel ingress remains read-only remotely. |
| **Quick Connect** | Quick Deploy a local origin with zone detection, permission preflight and optional Access protection. | Completed resources are retained after partial failure; no automatic rollback. |
| **Remote Access** | Preview/configure browser and native RDP/SSH/VNC, inspect existing devices, generate client instructions and remove managed configuration safely. | Browser RDP needs Cloudflare infrastructure/private-network setup and additional permissions. |
| **Applications / Policies** | Manage Access applications and reusable access policies. | Broad access/bypass choices require review; unsupported application types use Dashboard. |
| **DNS / Rules** | Edit/filter DNS, import/export FlareArc DNS JSON, and manage Single Redirect rules with previews/order controls. | Changes affect the selected account and zone. |
| **SSH** | Use an integrated terminal for operator-approved targets or open Cloudflare Browser SSH. | FlareArc must reach integrated-terminal targets; SSH credentials are separate from OAuth. |
| **MCP Server** | Grant MCP clients selected accounts/zones, infrastructure tools and read-only Workers, Pages, R2, D1 and Mail metadata; review mutation plans before applying. | Operator opt-in; new module reads require explicit grants. Source, object contents, database rows and mail content are excluded. |
| **Overview / Settings** | Inspect resource summaries, select an account, change language/theme, view the release version and disconnect. | Unknown/unavailable data is not proof of a healthy resource. |

### Choose the right workflow

| Your task | Start here |
| --- | --- |
| Publish a service running on your own machine | **Quick Connect** or **Tunnels** |
| Deploy a website from Git | **Pages** |
| Write an API, webhook or scheduled function | **Workers** → [Workers Studio guide](docs/WORKERS-STUDIO.md) |
| Store files or connect an S3-compatible application | **R2 Cloud** |
| Edit database data or connect a backend to D1 | **Databases** |
| Forward domain email or configure application email sending | **Mail** |
| Access a remote desktop/server | **Remote Access** or **SSH** |

## Quick start

### 1. Register Cloudflare OAuth

Create an OAuth client in Cloudflare **Manage Account → OAuth clients** with response type `code`, Authorization Code and Refresh Token grants, `client_secret_basic`, and callback:

```text
https://flarearc.example.com/auth/callback
```

Use the actual OAuth scope IDs registered for your client. Permission labels such as “Workers Scripts Write” are not scope strings. See the [OAuth and configuration guide](docs/README.vi.md#2-scopes).

### 2. Configure and start

```bash
git clone https://github.com/NguyenMinhDuc163/FlareArc.git
cd FlareArc
cp .env.example .env
chmod 600 .env
```

Fill in these five required values in `.env`:

```dotenv
APP_ORIGIN=https://flarearc.example.com
CF_OAUTH_CLIENT_ID=your-client-id
CF_OAUTH_CLIENT_SECRET=your-client-secret
CF_OAUTH_REDIRECT_URI=https://flarearc.example.com/auth/callback
CF_OAUTH_SCOPES=your-registered-scope-ids
```

No other variables are needed to start. Advanced settings (session policy, MCP, SSH, logging) have sensible defaults and can be added to `.env` later — see [`.env.advanced.example`](.env.advanced.example) for the full reference.

Then start the prebuilt image:

```bash
docker compose pull
docker compose up -d
docker compose logs -f flarearc
```

Compose uses `nguyenduc1603/flarearc:latest`, mapping host port **3334** to container port **8080**. Put an HTTPS reverse proxy or Cloudflare Tunnel in front of it. The callback must exactly match the registered URL. Cloudflare Tunnel is one deployment option; an existing HTTPS reverse proxy is also suitable.

### 3. Connect and select an account

Open your public HTTPS hostname, sign in with Cloudflare and choose the account. Workers, D1 and R2 do not require a zone just to list/manage account resources. Select a zone only for zone-dependent work such as DNS, Mail or routes/domains.

Start with the [feature guide](docs/FEATURES.md). Missing permission, setup required, empty data and provider errors need different recovery steps; see the [runbook](docs/RUNBOOK.md).

## How it works

```mermaid
flowchart LR
    Browser[Browser] --> App[FlareArc: UI and control API]
    Agent[MCP client] --> App
    App -->|Session OAuth| CF[Cloudflare APIs]
    CF --> Network[Tunnels / Access / DNS]
    CF --> Apps[Pages / Workers / D1 / R2 / Mail]
    Browser -->|Direct requests and transfers| Apps
    Network --> Connector[cloudflared on your network]
```

Cloudflare runs Workers and native Git builds; FlareArc does not execute uploaded Worker code or run repository builds on its server. Ordinary tunnel traffic does not pass through FlareArc. Deployed Workers, Pages projects, cron schedules, data and routing continue independently of a FlareArc login session.

The Workers HTTP Playground sends browser requests directly to verified Worker endpoints. R2 file transfers use direct signed requests. CORS and provider authentication still apply.

## Access and security

- Cloudflare OAuth with PKCE; access/refresh tokens stay in server memory.
- Session, CSRF, Origin and account/zone checks for authenticated operations.
- Secrets are write-only where supported; newly issued credentials must be copied when shown.
- Restarting clears server sessions, temporary operations and MCP grants; it does not delete Cloudflare resources or revoke external credentials. Browser-only drafts are not durable storage.
- Operator-approved Web SSH destinations and SSH host-key checks.
- MCP plans require human approval before supported mutations are applied.

The operator of a FlareArc instance can access credentials within an active OAuth grant. Self-host when that trust is required. Never put OAuth secrets, SSH private keys or integration credentials in issues or commits.

MCP is disabled by default. Set `MCP_ENABLED=true`, restart, then use **MCP Server → Integrations** for the endpoint and client-specific instructions. Tool coverage currently focuses on networking, Access, DNS, redirects, Quick Connect and Remote Access. The web UI's module list is not an MCP capability list.

## Build, version and releases

For a source build, see [BUILD.md](docs/BUILD.md). The stack includes Rust/Leptos SSR + WASM, Axum/Tokio, Tailwind, xterm.js, CodeMirror SQL editing and lazy-loaded Monaco.

Release controls live at the top of [ci.yml](.github/workflows/ci.yml):

```yaml
env:
  FLAREARC_VERSION: "1.0.0"
  CI_BUILD_ENABLED: "true"
  CI_TEST_ENABLED: "false"
  CI_RELEASE_ENABLED: "false"
```

Set the version manually in that file; it never increments automatically. Docker publishes `:<version>` and `:latest`. Enabling the release switch publishes GitHub Release `v<version>` with a Linux AMD64 archive and checksum from the same SSR/WASM build. Sidebar and Settings display that build version. Local builds without `FLAREARC_VERSION` display `dev`.

There is one CI workflow, no separate release workflow and no root `VERSION` configuration file. Keep Compose on `latest`, or pin an image tag when you need a specific version.

## Limits and Dashboard fallbacks

- Pages/Git workflows and Workers Studio serve different tasks. Git-managed Workers are not silently converted into direct-edit projects.
- Studio blocks edits it cannot round-trip safely; see [the supported workflows and limits](docs/WORKERS-STUDIO.md#limitations).
- R2 credentials, D1 Gateway deployment, Email Sending and analytics depend on their own permissions/activation/plan. A successful control-plane change is not an end-to-end service test.
- Browser RDP is implemented as a configuration workflow; availability and connection still depend on Cloudflare setup and the remote machine.
- No general remote build runner, generic request proxy, webmail inbox or local persistent log database is provided.
- Live **Workers** tail is separate from tunnel/connector diagnostics; this does not imply a live Tunnel Logs feature.

## Documentation

| Document | Use it for |
| --- | --- |
| [Documentation index](docs/README.md) | Find guides and all module specifications |
| [Feature guide](docs/FEATURES.md) | Current navigation, tasks and module prerequisites |
| [Hướng dẫn tiếng Việt](docs/README.vi.md) | Installation, OAuth scopes and instance configuration |
| [Workers Studio](docs/WORKERS-STUDIO.md) | Create/edit/deploy, versions, bindings, logs and limitations |
| [Operations runbook](docs/RUNBOOK.md) | Update, recover, diagnose and verify an installation |
| [Build and CI](docs/BUILD.md) | Local build, manual version, Docker and GitHub Releases |
| [Minimal configuration](.env.example) | The five required environment variables |
| [Advanced configuration](.env.advanced.example) | Optional variables with defaults and usage notes |

## Contributing and support

Report a problem with the affected module, reproduction steps, displayed error, release version and deployment method. Remove credentials and private payloads before sharing logs. Documentation describes the implementation; account-specific permissions and end-to-end behavior still need verification in your environment.

[Issues](https://github.com/NguyenMinhDuc163/FlareArc/issues) · [Sponsor](https://github.com/sponsors/NguyenMinhDuc163) · [Live instance](https://flarearc.ndtech.io.vn)

## License

[MIT](LICENSE).

[Service Setup & Readiness](docs/SERVICE-SETUP.md) describes the optional account checks and the owner acceptance checklist.

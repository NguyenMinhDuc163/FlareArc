<div align="center">

# FlareArc

**Connect. Control. Simplify.**

A self-hosted control plane for Cloudflare Tunnels, Zero Trust, DNS and AI-assisted infrastructure management.

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Leptos](https://img.shields.io/badge/Leptos-0.8-orange?style=flat-square)](https://leptos.dev/)
[![Docker](https://img.shields.io/badge/Docker-ready-2496ED?style=flat-square&logo=docker&logoColor=white)](docker-compose.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-22c55e?style=flat-square)](LICENSE)

[![Website](https://img.shields.io/badge/Website-FlareArc-ff4b22?style=flat-square&logo=cloudflare&logoColor=white)](https://flarearc.ndtech.io.vn)
[![Sponsor](https://img.shields.io/badge/Sponsor-GitHub%20Sponsors-ea4aaa?style=flat-square&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/NguyenMinhDuc163)

[Live Demo](https://flarearc.ndtech.io.vn) · [Features](#features) · [Quick start](#quick-start) · [MCP](#ai-agent-integration) · [Security](#security) · [Tiếng Việt](docs/README.vi.md)

</div>

<p align="center">
  <a href="https://flarearc.ndtech.io.vn">
    <img src="public/assets/flarearc-landing.webp" alt="FlareArc landing page — Cloudflare Tunnels, Access and DNS management" width="100%" />
  </a>
</p>

<p align="center">
  <sub>FlareArc in action · <a href="https://flarearc.ndtech.io.vn">Explore the live instance</a></sub>
</p>

## Overview

FlareArc brings the Cloudflare workflows that self-hosters and infrastructure operators use every day into one interface. Publish a local service, protect it with Zero Trust Access, configure DNS, and diagnose connectivity without switching between multiple dashboards.

- **One workflow:** coordinate tunnels, Access policies and DNS.
- **OAuth-first:** connect your Cloudflare account without pasting a long-lived API token.
- **Lightweight:** no database or Redis; sessions and tokens live in server memory.
- **Agent-ready:** expose scoped infrastructure tools through an optional MCP server.

Try the [hosted instance](https://flarearc.ndtech.io.vn) or follow the [self-hosting guide](#quick-start). Signing in requires Cloudflare authorization; availability of features depends on the permissions granted.

FlareArc is an independent project and is not affiliated with Cloudflare.

## Features

| Module | Capabilities |
| :--- | :--- |
| **Tunnels** | Manage connectors, published hostnames, private CIDR routes and ingress configuration; generate installation commands. |
| **Quick Deploy** | Publish a service with automatic zone detection, permission preflight and optional Access protection. |
| **Remote Access** | Configure SSH, RDP and VNC workflows with client instructions, previews and safe removal. |
| **Zero Trust** | Manage Access applications, reusable policies and identity-based access rules. |
| **DNS** | Create, edit, filter and delete DNS records; recognize tunnel CNAMEs. |
| **Redirects** | Configure Single Redirect rules, preview expressions and detect potential loops. |
| **Diagnostics** | Inspect tunnel, connector, ingress, DNS, HTTPS and permitted origin connectivity separately. |
| **Web SSH** | Browser terminal for operator-approved destinations, or launch Cloudflare Browser SSH. |
| **MCP Server** | Connect compatible AI agents with scoped grants and approval-based changes. |
| **Drive** | Browse Cloudflare R2, upload directly with multipart progress, share files and create bucket-scoped S3 credentials. |
| **Workers Studio** | Create JavaScript Workers, edit deployed modules, connect resources, manage versions/traffic, secrets, endpoints, cron, live tail and HTTP requests. [Setup and limitations](docs/WORKERS-STUDIO.md). |
| **Databases** | Manage D1 data and schema, run SQL, inspect relationships, import/export, restore Time Travel, back up to R2 and deploy independent API Gateways. |

## How it works

```mermaid
flowchart LR
    U[Browser] --> F[FlareArc]
    A[AI agent] -->|Optional MCP| F
    F -->|OAuth 2.0| C[Cloudflare API]
    C --> T[Tunnels / DNS / Access / R2 / D1 / Workers]
    T -. Configuration .-> D[cloudflared]
    D --> O[Your services]
```

FlareArc manages the Cloudflare control plane; it does not replace the cloudflared connector or proxy ordinary application traffic. For protected Quick Deploy workflows, Access is configured before publishing the route and DNS record.

## Quick start

### Prerequisites

- A Cloudflare account and permission to register an OAuth client.
- Docker and Docker Compose.
- An HTTPS hostname for the FlareArc instance, served through a reverse proxy or Cloudflare Tunnel.

### 1. Register a Cloudflare OAuth client

In the Cloudflare dashboard, navigate to **Manage Account → OAuth clients → Create client**.

| Setting | Value |
| --- | --- |
| Response type | `code` |
| Grant types | Authorization Code, Refresh Token |
| Token authentication | `client_secret_basic` |
| Redirect URL | `https://flarearc.example.com/auth/callback` |

Select the permissions required for the modules you intend to use. Retrieve the actual scope IDs as described in the [detailed configuration guide](docs/README.vi.md#2-scopes). New OAuth clients are private by default; external users require an appropriately configured public client.

### 2. Configure the instance

```bash
git clone https://github.com/NguyenMinhDuc163/FlareArc.git
cd FlareArc
cp .env.example .env
```

Edit `.env`:

```dotenv
APP_ORIGIN=https://flarearc.example.com
CF_OAUTH_REDIRECT_URI=https://flarearc.example.com/auth/callback
CF_OAUTH_CLIENT_ID=your-client-id
CF_OAUTH_CLIENT_SECRET=your-client-secret
CF_OAUTH_SCOPES=your-space-separated-scope-ids
CF_OAUTH_OPTIONAL_SCOPES=account_api_tokens:create
MCP_ENABLED=false
```

Keep the client secret private and grant only the permissions you need. The callback must exactly match the registered redirect URL.

R2 Cloud additionally requires R2 bucket read/write permissions. Keep the current account token provisioning scope (`account_api_tokens:create`) in `CF_OAUTH_OPTIONAL_SCOPES`: normal login does not request it, and the user grants it only when a credential flow needs it. Declining this optional permission never blocks the rest of FlareArc. FlareArc resolves the selectable R2 permission-group IDs from Cloudflare at runtime, creates only bucket-scoped expiring credentials, keeps transfer credentials in server memory, and never stores their secrets.

Existing buckets remain ordinary buckets: FlareArc does not add hidden metadata, enable public access, or simulate Trash. A Drive created in FlareArc is private and carries a `.flarearc/manifest.json`; its reserved namespace supports managed recovery metadata. R2 must already be activated for the account.

### Mail permissions

Mail reads Email Routing settings, rules, destinations, Email Sending domains, and DNS
records for the selected zone. Creating an address needs Email Routing Rules Write;
activating Routing needs its DNS write permission. Sending domain setup and the
composer need Email Sending permissions. Activity additionally needs Analytics Read.
Resolve OAuth scope IDs from Cloudflare's `GET /oauth/scopes` registry and register
them on the OAuth client; permission labels are not scope IDs. Creating account-owned
SMTP/API credentials requires account token provisioning. Cloudflare documents
`account_api_tokens:create` for eligible OAuth clients, but eligibility and granted
roles must be checked on the actual account. If unavailable, create the Email Sending
token in Cloudflare Dashboard. The OAuth redirect URI remains unchanged.

### D1 Databases and application connections

Enable the official OAuth scope IDs corresponding to D1 Read/Write, Workers Scripts Read/Write and Account Analytics Read for the Databases features you want. Database backup also needs the Drive permissions above. Resolve IDs from Cloudflare's OAuth scope registry; do not paste permission labels into `CF_OAUTH_SCOPES`. After changing a static OAuth client, existing users must disconnect and authorize again.

FlareArc offers three connection paths:

- **Backend API Gateway** is the default for an external production backend. FlareArc deploys a user-owned Worker with an explicit allowlist, a D1 binding and a one-time server key. Its runtime calls only Cloudflare D1 and continues when FlareArc is offline, logged out or uninstalled. Never embed its key in browser or mobile code.
- **Native Worker binding** is the shortest path for code already running on Cloudflare Workers. Merge the generated `d1_databases` binding into Wrangler rather than replacing existing configuration.
- **Cloudflare REST** is for trusted administration and low-volume scripts. Its token is account-scoped because Cloudflare does not provide a per-database D1 token boundary. It shares Cloudflare API rate limits and is not a browser data plane.

D1 is SQLite-compatible but does not expose a TCP host, port, user, password or production `DATABASE_URL`. The in-app guides provide verified configurations for Wrangler, Drizzle, Prisma's D1 adapter and TablePlus. Generated Gateways include OpenAPI, language-neutral curl examples and a self-contained project export without secrets. Custom domains, routes and account quotas remain under the user's Cloudflare Dashboard or Wrangler control.

SQL export/import follows Cloudflare's polling protocol. Direct Drive backup streams a completed D1 export into a private same-account R2 bucket, enforces jurisdiction compatibility and never makes the object public; large files fall back to Drive's multipart upload. Imports and Time Travel can execute or revert arbitrary writes, so the UI requires explicit confirmation. Workers, D1, R2 and API usage can be billed separately.

### Deploy: Pages, Workers and Git repositories

Enable the official OAuth scope IDs for **Pages Read/Write**, **Workers Scripts Read/Write**, and the Workers Builds permissions needed by the features you enable. Resolve the current IDs from Cloudflare's OAuth scope registry; permission labels are not scope strings. Existing sessions must reconnect after the OAuth client changes.

Deploy reads existing Pages projects and Workers, follows provider deployment/build history, retrieves redacted logs, and exposes only actions supported by the corresponding Cloudflare API. Pages projects can be imported from a public GitHub repository after FlareArc inspects a bounded configuration-file allowlist. Cloudflare's official GitHub App must already have access to the repository before native Git project creation succeeds. Private repository discovery requires an operator-managed GitHub App with Metadata and Contents read permission; until that connection is configured, use Cloudflare's official Git connection and refresh the resulting project in FlareArc. FlareArc never accepts a personal access token in the browser.

Workers Builds may require an existing Worker tag, repository connection, and a durable build token owned by the Cloudflare user. FlareArc does not substitute the short-lived login OAuth token, create a public placeholder Worker, or overwrite a complete Worker version to change one binding. When Cloudflare cannot authorize that contract through the current grant, the UI links to the matching Dashboard configuration and imports the real state on refresh.

Direct Upload accepts only already-built static artifacts. The Cloudflare assets manifest/upload-session protocol is not represented as a raw ZIP deployment; use the linked Workers Static Assets or Pages Direct Upload flow when the OAuth/API contract is unavailable. Custom-domain readiness always follows Cloudflare's DNS and certificate state, not DNS existence alone.

### 3. Start FlareArc

```bash
docker compose up -d
docker compose logs -f flarearc
```

The supplied Compose configuration uses a prebuilt image and publishes port **3334**, mapped to container port **8080**. Route your HTTPS hostname to that port, restrict direct access to it, and open the hostname in your browser.

Connect with Cloudflare, select an account and start managing resources.

## AI agent integration

FlareArc includes an optional Model Context Protocol (MCP) server over Streamable HTTP. It is disabled by default.

1. Set `MCP_ENABLED=true` and restart the instance.
2. Sign in and open **MCP Server** (`/mcp-server`).
3. Copy the integration instructions for your client.
4. Authorize only the required accounts, zones, tool groups and grant duration.

Supported integration instructions include Claude Code, Cursor, OpenCode, Codex, VS Code / GitHub Copilot and Claude Desktop. Client-version compatibility requires testing against an actual HTTPS deployment.

For example:

```bash
claude mcp add --transport http --scope user flarearc https://flarearc.example.com/mcp

codex mcp add flarearc --url https://flarearc.example.com/mcp
codex mcp login flarearc
```

The default grant is read-only. Mutations follow an explicit workflow:

```mermaid
flowchart LR
    R[Read / inspect] --> P[Create plan]
    P --> A{Human approval}
    A -->|Approved| X[Apply once]
    A -->|Rejected or expired| S[Stop]
```

MCP credentials are separate from Cloudflare credentials. Grants and approvals expire and can be revoked through the web interface.

## Security

- Cloudflare OAuth Authorization Code flow with PKCE S256.
- Server-side, in-memory token and session storage; no tokens in browser storage or session cookies.
- Session, CSRF, origin and account/zone validation for protected operations.
- Tunnel tokens fetched only on explicit request.
- Web SSH disabled by default, with operator-defined destinations and host-key verification.
- MCP scoped grants, expiring plans and explicit human approval for mutations.

**Trust model:** the instance operator can access Cloudflare credentials within the authorized grant while a session is active. Self-host if this trust relationship is unsuitable. Restarting the server clears local sessions but does not revoke credentials at Cloudflare.

Report suspected vulnerabilities privately to the maintainer; do not include credentials or sensitive infrastructure details in public issues.

## Development

Built with Rust, Leptos 0.8, Axum 0.8, WebAssembly, Tailwind CSS and xterm.js.

Install Rust stable, Node.js LTS and Binaryen, then:

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm ci
npm run build:assets
cargo leptos watch
```

Run the server-side tests and production build:

```bash
cargo test --locked --no-default-features --features ssr
cargo leptos build --release
```

Check the [detailed guide](docs/README.vi.md) for OAuth scopes, native deployment, SSH configuration and end-to-end test procedures.

## Known limitations

- Quick Deploy stops on failure and preserves completed resources; it does not automatically roll back.
- Diagnostics run from the FlareArc server and may not reach private origins.
- Locally managed tunnels cannot have their ingress edited remotely.
- Browser RDP implementation status requires verification; native RDP workflows are documented.
- Live tunnel logs, temporary routes, webhook inspection and a dedicated CLI are not currently documented as implemented.
- Server restarts invalidate in-memory sessions and MCP grants.

## Contributing

Bug reports, feature proposals and pull requests are welcome when repository access permits. Include reproduction steps, expected behavior and relevant environment details. For changes to infrastructure workflows, describe the permission requirements, failure behavior and any security implications.

Never commit OAuth secrets, tunnel tokens or real infrastructure credentials.

## Documentation

- [Vietnamese setup and operations guide](docs/README.vi.md)
- [Build and run](docs/BUILD.md)
- [Specifications](docs/README.md#specifications)
- [Environment configuration](.env.example)
- [Docker Compose configuration](docker-compose.yml)
- [Cloudflare developer documentation](https://developers.cloudflare.com/)

## Support the project

If FlareArc is useful to you, consider starring the repository, contributing improvements, or supporting its ongoing development through GitHub Sponsors. Sponsorship helps sustain maintenance, documentation, and future development.

[![Sponsor on GitHub](https://img.shields.io/badge/Sponsor%20on%20GitHub-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/NguyenMinhDuc163)

## License

FlareArc is licensed under the [MIT License](LICENSE).

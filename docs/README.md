# FlareArc documentation

[Manual setup (English)](MANUAL-SETUP.md) · [Thiết lập thủ công](MANUAL-SETUP.vi.md)

## Start here

| You need to… | Read |
| --- | --- |
| See what the application currently supports | [Project overview](../README.md) · [Feature guide](FEATURES.md) |
| Install and configure OAuth | [Vietnamese setup guide](README.vi.md) |
| Deploy, update or troubleshoot an instance | [Operations runbook](RUNBOOK.md) |
| Build from source or publish an image/release | [Build and CI](BUILD.md) |
| Create or maintain Cloudflare Workers | [Workers Studio](WORKERS-STUDIO.md) |
| Find configuration keys | [Environment example](../.env.example) |
| Run basic browser E2E | [E2E guide](../e2e/README.md) |

The feature guide follows the current navigation: Pages, Workers, Publish, Tunnels, Remote Access, SSH, R2 Cloud, Databases, Mail, Access applications/policies, DNS, Rules, MCP Server and Settings. The guides distinguish direct operations from provider-dependent features and Dashboard fallbacks.

## Specifications

Specifications are implementation references. For everyday use and current limitations, start with the guides above rather than treating every spec requirement as a verified capability.

| Area | Specification |
| --- | --- |
| General extensions | [SPEC-EXTENSIONS](specs/SPEC-EXTENSIONS.md) |
| Pages, Git and build/deployment management | [SPEC-DEPLOY](specs/SPEC-DEPLOY.md) |
| Direct Worker authoring and deployment | [SPEC-WORKERS](specs/SPEC-WORKERS.md) |
| R2 Cloud / Drive | [SPEC-R2-DRIVE](specs/SPEC-R2-DRIVE.md) |
| D1 databases and backend Gateways | [SPEC-D1-DATABASE](specs/SPEC-D1-DATABASE.md) |
| Email Routing and Email Sending | [SPEC-MAIL](specs/SPEC-MAIL.md) |
| Remote Access | [SPEC-REMOTE-ACCESS](specs/SPEC-REMOTE-ACCESS.md) |
| MCP server | [SPEC-MCP](specs/SPEC-MCP.md) |

## Release controls

The release version and build/test/release switches are configured manually in [ci.yml](../.github/workflows/ci.yml). UI, Docker tags and GitHub Release share that version. See [Build and CI](BUILD.md#ci-version-docker-và-github-release) for the workflow and switch combinations.

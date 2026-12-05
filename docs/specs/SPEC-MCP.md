# FlareArc — SPEC-MCP

**Connect. Control. Simplify.**  
Đặc tả triển khai MCP Server và AI Agent Integrations  
Phiên bản đặc tả: 1.0 · 30/11/2026

### Cập nhật triển khai 05/12/2026

Mở rộng catalog lên 39 tool với các quyền `workers:read`, `pages:read`, `r2:read`, `d1:read`, `mail:read`. Đây là quyền đọc metadata được consent riêng, không mở mutation hoặc data-plane access cho các module mới. Phạm vi và giới hạn thực tế được ghi trong [Features — MCP Server](../FEATURES.md#mcp-server).

Apply bổ sung đối chiếu trạng thái với preview, atomic claim trong RAM và trả lại kết quả/lỗi đã lưu khi retry cùng plan. Chưa có durable operation journal, tự thực thi giới hạn hoặc phục hồi sau restart; các yêu cầu tương ứng ở phần dưới vẫn là đặc tả, không phải tuyên bố đã triển khai.

## 1. Mục tiêu và phạm vi

Xây dựng **MCP Server** thành một chức năng độc lập của FlareArc. Người dùng có thể kết nối Claude Code, Cursor, OpenCode, Codex, VS Code/GitHub Copilot, Claude Desktop và các MCP client tương thích để quản trị hạ tầng Cloudflare bằng ngôn ngữ tự nhiên. FlareArc cung cấp công cụ thực thi có kiểu dữ liệu rõ ràng, không chạy AI model và không xử lý suy luận của agent.

Ba trải nghiệm trọng tâm:

- **AI Quick Deploy:** đưa một service lên hostname, tạo Tunnel/Access/DNS đúng thứ tự, bảo vệ trước khi public.
- **AI Remote Access:** thiết lập RDP, SSH, VNC cho Windows, Linux, macOS bằng orchestrator Remote Access hiện tại.
- **AI Diagnostics:** kiểm tra các lớp Cloudflare API, tunnel, connector, route, DNS, HTTPS, origin khi có quyền và đường mạng, trả kết quả có thể giải thích và lập phương án sửa.

Ngoài ba workflow này, hỗ trợ đầy đủ các nhóm quản trị tài nguyên hiện có: account, zone, tunnels, connectors, published routes, private networks, DNS, Access Applications/Policies, redirect rules. Phạm vi không bao gồm việc đưa toàn bộ Cloudflare API ra ngoài, lấy credential, terminal SSH qua MCP hay chạy shell tùy ý.

**Yêu cầu sản phẩm:** người mới có thể kết nối agent trong khoảng ba thao tác: chọn client → sao chép cấu hình/lệnh hoặc mở hướng dẫn → đăng nhập và cấp quyền. Sau đó chỉ cần nói mục tiêu với agent. Không yêu cầu nhập Cloudflare API Token, không cần tạo OAuth app Cloudflare riêng cho từng agent, không cần cài MCP server local.

Module này không thay thế Web Dashboard, Quick Deploy, Remote Access hay SSH. Tài nguyên tạo qua agent xuất hiện trong các module cũ từ dữ liệu Cloudflare khi refresh. Không giả lập trạng thái hoặc kết quả thành công.

## 2. Nền tảng và kiến trúc bắt buộc

Trước khi code, đọc [README](../../README.md), [SPEC-EXTENSIONS](SPEC-EXTENSIONS.md), [SPEC-REMOTE-ACCESS](SPEC-REMOTE-ACCESS.md), Cargo.toml, Cargo.lock, .env.example, hệ thống i18n, Taste Skill và các source thực tế trên **nhánh đang đứng**. Bản đọc repository phục vụ spec này cho thấy đã có:

- `src/api.rs`: server functions cho toàn bộ chức năng, bao gồm `remote_devices`, `remote_preview`, `remote_deploy`, `remote_import`, `remote_edit_input`, `remote_remove_preview`, `remote_remove`.
- `src/server/ops/remote_access.rs`: `preview`, `deploy`, `list`, `edit_input`, `remove_preview`, `remove`; có cơ chế mutation guard. Không dựng lại workflow Remote Access.
- `src/server/ops/{tunnels,access,dns,redirects,deploy,preflight,diagnose}.rs`, `src/logic/*`: tái sử dụng validation, orchestration, Cloudflare client và parsing hiện có.
- `src/server/{auth,vault,guard,routes}.rs`: OAuth Cloudflare, RAM vault, kiểm tra session/CSRF/account/zone và Axum routing. Hiện `guard(ctx)` dựa vào browser session; MCP cần cơ chế xác thực khác nhưng vẫn kiểm tra tài nguyên như web.
- `src/i18n/mod.rs`, `src/i18n/locales/{en,vi}`: bản dịch tập trung. Dùng đúng convention hiện tại.

Kiến trúc:

```text
Claude Code / Cursor / OpenCode / Codex / VS Code / Claude Desktop
                 | HTTPS / MCP Streamable HTTP + Bearer (FlareArc)
                 v
Axum /mcp --> MCP auth + grant enforcement --> rmcp tool registry
                 |                              |
                 |                     Plan / Approval / Apply
                 |                              |
Leptos /mcp-server --> web session + CSRF --> shared operation services
                                                |
                                        guard / Cloudflare client
                                                |
                                           Cloudflare API
```

- Giữ một Rust crate/app, một server, một container, một port; Rust + Leptos SSR/WASM + Axum + Tokio + reqwest + Tailwind hiện tại. Không thêm database, Redis, Node runtime, AI SDK/model, microservice hay sidecar.
- Dùng SDK Rust chính thức `rmcp`, bản ổn định tương thích Cargo.lock, Axum/Tokio và toolchain thực tế. Chọn feature tối thiểu phục vụ server và Streamable HTTP, khai báo optional trong feature `ssr`; không đưa SDK/auth server code vào WASM. Không tự viết JSON-RPC/MCP protocol từ đầu. Pin version và cập nhật Cargo.lock hợp lệ theo quy trình dự án, không sửa lockfile bằng tay để giả dependency resolution.
- `/mcp-server`: dashboard đăng nhập; `/mcp`: endpoint máy-máy; các OAuth endpoints tách namespace, không đụng `/auth/login`, `/auth/callback`, `/auth/logout` của Cloudflare.
- Tách phần transport, grant/auth, tool registry, approval/plan và business operations. Chỉ refactor phần xác thực nội bộ thật sự cần để dùng chung; không đổi contract/hành vi của web server functions cũ.
- Cấu trúc gợi ý (điều chỉnh theo repository): `src/server/mcp/{mod,transport,auth,grants,tools,plans,audit}.rs`, `src/pages/mcp_server.rs`, shared DTOs nhỏ trong `model.rs` hoặc module riêng, i18n locales en/vi và CSS theo convention. Không tạo framework/plugin engine tổng quát.
- Cloudflare là source of truth cho tài nguyên. MCP grants, đăng ký client động, code, token, pending approvals, operations và audit chỉ nằm RAM, có TTL và giới hạn. Không ghi token/log nhạy cảm vào file, cookie, localStorage hoặc Docker image. Không dùng DNS metadata để lưu MCP token.
- GitHub Actions/Docker deployment hiện tại phải tiếp tục hoạt động; không sửa CI/CD trừ khi thay đổi kỹ thuật thực sự bắt buộc và được giải thích. Không thêm port hoặc domain bắt buộc. Endpoint lấy từ `APP_ORIGIN`, không hardcode domain của chủ dự án.

## 3. MCP protocol và HTTP routing

- Streamable HTTP theo bản MCP protocol SDK hỗ trợ; ưu tiên bản ổn định mới và tương thích các client mục 10. Tại thời điểm đặc tả, có revision 2026-07-28 và các client cũ có thể dùng 2025-11-25/2025-06-18; negotiate bằng SDK, không tự khai version chưa hỗ trợ. Kiểm tra đặc tả revision thực tế trước khi implement, bao gồm các protocol headers cần thiết.
- Implement initialize, capabilities, tools/list, tools/call, cancellation và lifecycle theo SDK. Chỉ quảng bá capabilities thực sự có. Không cần sampling, roots, prompt execution, server-initiated agent tasks hay legacy SSE endpoint. GET/POST/DELETE và JSON/SSE response tuân theo transport đã chọn; SDK quyết định khi nào 405 hợp lệ. Không dùng WebSocket SSH cho MCP.
- Ưu tiên stateless transport nếu tương thích hoàn toàn client và workflow (approval/operation state riêng trong RAM); nếu dùng stateful MCP session, bind session ID với grant/client/owner, kiểm tra bearer ở **mọi** request và dọn session khi hết hạn/revoke. MCP session ID không phải credential.
- Mọi request `/mcp` yêu cầu bearer hợp lệ cho FlareArc; kể cả initialize/tools/list. 401/403 chuẩn MCP/OAuth, không redirect sang trang login HTML. OAuth metadata công khai không chứa dữ liệu account. Không nhận token trong URL, query string, body tùy ý hoặc cookie để thay bearer.
- Router hiện có `origin_check`, `page_guard`, session middleware, cache headers, compression, tracing. Tách route máy-máy có chủ đích: native clients có thể không gửi Origin; nếu có Origin phải validate theo MCP transport và allowlist chính xác, từ chối origin lạ/null. Không nới CSRF hay page guard cho web app. Consent/approve/revoke trên browser vẫn kiểm tra session, CSRF, Origin. Token endpoint dùng kiểm tra OAuth, không dùng browser cookie để cấp token. Không bật CORS wildcard với credentials; chỉ mở nếu client browser thật sự cần và theo policy cụ thể.
- HTTPS bắt buộc ở production, ngoại lệ loopback cho dev theo config hiện có. Canonical resource = `APP_ORIGIN` + `/mcp`, kiểm tra Host/proxy trust, không sinh URL từ Host/X-Forwarded-* không tin cậy. OAuth/MCP responses `Cache-Control: no-store`, không cache qua Cloudflare; giữ streaming nếu dùng SSE, không buffer hoặc compress SSE làm hỏng luồng. Không tắt bảo mật toàn app để client kết nối được.
- Nếu FlareArc nằm sau Access Application bảo vệ toàn domain, hướng dẫn operator xử lý đường `/mcp` và OAuth discovery/callback đúng cách để client không nhận HTML login của outer proxy; không tự tạo Bypass hoặc mở toàn bộ web app. MCP vẫn phải tự xác thực, consent vẫn dùng web OAuth. Kiểm tra proxy thực tế.

## 4. Authentication — hai lớp OAuth độc lập

### 4.1 Mô hình tin cậy

FlareArc tiếp tục là OAuth client của Cloudflare. Đồng thời, với MCP client, FlareArc vận hành một OAuth authorization server chuyên biệt và resource server `/mcp`. Hai vai trò/tập token độc lập. Dùng thư viện/primitive OAuth đã được kiểm chứng; `oauth2` client library đang có không tự biến thành authorization server. Nếu cần thêm thư viện server-side nhỏ, đánh giá khả năng bảo mật, tương thích và pin version. Không tự viết crypto hoặc dựng IdP tổng quát.

Không chuyển tiếp Cloudflare bearer/cookie/refresh token cho agent; không chấp nhận Cloudflare access token ở `/mcp`. MCP token chỉ là quyền nội bộ được ủy quyền từ phiên người dùng, không cấp thêm Cloudflare scope. Không dùng một token global cho toàn bộ user. Không đưa `CF_OAUTH_CLIENT_SECRET` vào client config.

Luồng:

1. Người dùng copy URL hoặc config không chứa secret từ dashboard vào client.
2. Client gửi request đến `/mcp`, nhận 401 với `WWW-Authenticate` và discovery metadata.
3. Client tìm OAuth authorization server của FlareArc, đăng ký client theo cơ chế hỗ trợ, tạo PKCE S256, state và resource indicator.
4. Client mở trang consent FlareArc trong browser. Nếu chưa có web session, đăng nhập Cloudflare bằng luồng hiện có rồi quay lại pending consent **nội bộ**, không dùng URL next tùy ý, không thay OAuth state upstream bằng state MCP. Pending request phải giữ integrity, TTL và ràng buộc browser flow.
5. Consent hiển thị client name (self-reported nếu chưa xác minh), redirect host, account, zone scope, nhóm quyền, mode và thời hạn. User chọn account được grant, cấp quyền hoặc từ chối. Không tự consent từ tool hoặc callback.
6. Authorization server trả code ngắn hạn vào redirect URI chính xác đã đăng ký, giữ nguyên state của client. Client đổi code bằng PKCE + resource; nhận token FlareArc riêng. Agent gọi `/mcp` bằng token này.
7. Backend resolve grant → owner vault entry đang sống → refresh Cloudflare token bằng cơ chế hiện có nếu cần → kiểm tra account/zone/scope hiện hành → thực thi tool nếu được phép.

### 4.2 Discovery và registration

- Dùng issuer canonical (đề xuất `APP_ORIGIN`), công bố RFC 9728 protected-resource metadata ở `/.well-known/oauth-protected-resource/mcp` (thêm root fallback nếu đặc tả/client yêu cầu), `resource`, `authorization_servers`, `scopes_supported`. 401 dùng `WWW-Authenticate: Bearer resource_metadata="<canonical metadata URL>"`, thông tin scope/error đúng chuẩn. Công bố RFC 8414 AS metadata `/.well-known/oauth-authorization-server` với issuer, authorization_endpoint, token_endpoint, revocation_endpoint nếu hỗ trợ, response_types, grant_types, code_challenge_methods_supported=[S256], token_endpoint_auth_methods và registration capabilities thực tế.
- Gợi ý các route nội bộ `/mcp/oauth/authorize`, `/mcp/oauth/token`, `/mcp/oauth/revoke`, `/mcp/oauth/register` (nếu hỗ trợ DCR). Không trùng `/mcp` transport hay callback Cloudflare.
- Authorization Code + PKCE S256 bắt buộc cho public clients; không implicit/password grant, không cấp client_credentials quyền truy cập tài khoản user. Validate `resource` theo RFC 8707, issuer, audience, client_id, redirect_uri, scope và code_verifier. Theo revision tương ứng, xử lý issuer in auth response nếu quảng bá. Code single-use atomic, TTL 60–120 giây; sai verifier không cấp token. Dùng random cryptographic tối thiểu 256 bit cho opaque bearer/refresh, hash tại kho RAM, so sánh constant-time khi phù hợp; không log giá trị raw. `state` của client được echo, server vẫn có CSRF riêng cho consent.
- Ưu tiên **OAuth Client ID Metadata Documents (CIMD)** khi SDK/client mới hỗ trợ, có kiểm tra URL, HTTPS, client_id khớp document, giới hạn kích thước/timeout, chống SSRF và DNS rebinding, không follow redirect không an toàn, không truy cập loopback/private/link-local/metadata hoặc tài nguyên nội bộ. Tái dùng HTTP hardening của diagnostics khi phù hợp. Nếu giới hạn issuer/host metadata theo operator allowlist, nói rõ, không đánh dấu mọi CIMD client là tương thích. Không quảng bá hỗ trợ CIMD nếu chưa implement đầy đủ.
- Để tương thích client cũ, hỗ trợ **DCR giới hạn** RFC 7591 khi cần (revision 2026-07-28 đã thay đổi mức ưu tiên/deprecate DCR; xác minh theo revision và client). Chỉ public client auth method `none` nếu không có confidential client implementation; giới hạn rate, quota, metadata, TTL, callback count; DCR không cấp quyền Cloudflare. Không server-side fetch logo/client_uri từ DCR. Client name/logo do client cung cấp không là bằng chứng danh tính. Có phương án **pre-registration** cho client không hỗ trợ discovery registration; operator đăng ký callback đúng theo docs và cấu hình thực tế, không hardcode wildcard. Không yêu cầu người dùng tạo OAuth Cloudflare client mới.
- Redirect URI so khớp chính xác với đăng ký; chỉ ngoại lệ port loopback đúng RFC 8252 nếu cần, kiểm tra scheme/host/path, không wildcard domain, không `localhost.evil`, userinfo, fragment, open redirect. HTTPS callback của cloud clients phải được xác minh trước khi cho phép; không fetch callback URL. Không cho client đổi callback sau khi user consent. Có giới hạn đăng ký, cleanup và chống resource exhaustion.
- Không advertise flow/client đã hỗ trợ nếu chưa test handshake. Nếu SDK chưa hỗ trợ revision mới, dùng revision tương thích đã xác nhận và ghi rõ, không tự implement phỏng đoán.

### 4.3 Grant lifecycle và session RAM

Một grant thuộc đúng một owner session/vault entry và một account; nếu muốn nhiều account, tạo kết nối/consent riêng. Có thể chọn tất cả zone thuộc account hoặc allowlist zone, tùy quyền người dùng; private resources không có zone vẫn phải thuộc account/tunnel đúng.

Grant metadata: `grant_id`, `client_id`, display name, owner reference nội bộ không trả ra ngoài, account_id, allowed zone IDs, allowed tunnel/device constraints (nếu thiết lập), permission groups, mode, created_at, expires_at, revoked_at, last_used_at, token hashes, generation, protocol/client info thực tế. Không đưa Cloudflare token vào grant. Chỉ `McpGrant` service tạo sau consent. Agent không thể tự cấp thêm scope, sửa mode, tự approve, đổi account hoặc tạo grant khác.

- Access token mặc định 15 phút; refresh token nếu hỗ trợ là rotating, single-use, kiểm tra replay và revoke family khi có reuse trái phép; chỉ cho grant còn sống. Xử lý race refresh bằng atomic update/lock, không nhân bản Cloudflare refresh logic. Lifetime grant mặc định tối đa 8 giờ, tùy chỉnh 1/8/24 giờ nhưng không vượt parent session absolute/idle validity. Các con số là mặc định đề xuất, có thể chỉnh hợp lý và document. Không infinite refresh.
- MCP **không giữ sống** browser session bằng cách gia hạn idle khi agent gọi; kiểm tra session expiry trước tool và trước mutation. Reuse cơ chế authorize/refresh cho một owner entry đã xác thực qua MCP grant; không giả cookie hoặc gọi web function bằng CSRF giả. Không tạo bypass method public nhận sid từ client. Nếu web auth hiện `touch()` mỗi lần authorize, tách nội bộ phần refresh/validation và quyết định touch rõ ràng, có test hồi quy. Kiểm tra membership hiện hành theo policy API và xử lý upstream 401/403; không coi cache là vĩnh viễn.
- Logout web, session hết hạn, revoke Cloudflare, vault kill, operator disable MCP hoặc restart: revoke/invalidate grant và pending approvals, đóng/cancel MCP sessions/operations liên quan. Token riêng MCP không thể dùng lại sau restart; revoke một agent không logout web hoặc agent khác. Không lưu bản sao upstream token để kéo dài grant. Khi API call đã gửi trước revoke/cancel, kết quả có thể đã thay đổi Cloudflare; ghi trạng thái partial/unknown, không hứa rollback.
- RAM cleanup định kỳ dùng cơ chế hiện có, không giữ Arc owner sống mãi. Giới hạn ví dụ 10 grants/owner, 32 pending plans/owner, 500 audit records/owner, global cap phù hợp vault. Expire code, registration, grants, plans, token hash, transport sessions và operations. Rate limit theo client/grant/owner/IP hợp lý, IP chỉ lấy từ trusted proxy nếu cấu hình đúng.

## 5. Authorization, consent và chế độ thực thi

Mọi tool áp dụng giao của bốn lớp: Cloudflare OAuth grant/permission hiện có ∩ owner/account/zone/resource scope ∩ MCP permission group ∩ mode/approval policy. Agent/client annotations không phải enforcement. `tools/list` chỉ hiển thị tool phù hợp grant (hoặc giải thích unavailable có chủ đích); `tools/call` luôn kiểm tra lại, kể cả tool không có trong list. Không trả dữ liệu nhạy cảm khi từ chối.

| Nhóm quyền UI | Scope ID gợi ý | Ý nghĩa |
|---|---|---|
| View infrastructure | `infra:read` | Account/zone/tunnel/routes/DNS/Access/redirect read trong phạm vi grant |
| Diagnose | `infra:diagnose` | Chạy kiểm tra an toàn hiện có; không arbitrary network probe |
| Deploy services | `deploy:write` | Quick Deploy và tạo/sửa service theo plan |
| Remote devices | `remote:write` | Remote Access deploy/edit theo plan |
| Manage tunnels & networks | `tunnel:write` | Tạo/đổi tên tunnel, ingress, private route, không tự động xóa |
| Manage DNS & redirects | `dns:write` | Tạo/sửa record, redirect; giới hạn zone |
| Manage Access | `access:write` | Thao tác app/policy có approval, không tự cấp quyền rộng |
| Delete resources | `infra:delete` | Quyền bổ sung cho delete; vẫn cần group tương ứng và approval |

Tên scope do FlareArc định nghĩa, không nhầm với Cloudflare OAuth scopes. Read cần cho planning, diagnose cần read phù hợp. Composite deploy/remote phải kiểm tra từng permission cần thiết của plan; consent nêu rõ workflow có thể tạo Tunnel/DNS/Access/Target/private route, không cho composite tool vượt hạn chế zone, security policy hoặc nhóm quyền được user tắt. Có thể cấp bundle quyền rõ ràng cho Remote/Quick trong UI, không mặc nhiên mở toàn bộ raw CRUD. `check_permissions` là read-only, ghi quyền chưa xác minh thành `write_not_verified` theo logic hiện có; API trả 403 là sự thật, không thử ghi để dò.

Ba mode:

- **Read only (default):** đọc, diagnose nếu được cấp; có thể xem plan read-only, không apply.
- **Approval required:** plan mọi mutation, user approve trong dashboard FlareArc. Đây là mode khuyến nghị cho phần lớn người dùng. Agent không thể tự approve qua MCP.
- **Auto execute (opt-in):** chỉ cho phép thao tác rủi ro thấp được user chọn trước, như tạo tunnel chưa public, tạo DNS record không xung đột trong zone cho phép, hoặc deploy bảo vệ theo template đã phê duyệt và phạm vi chặt. Nếu chưa đủ cơ chế kiểm tra policy chính xác, giới hạn auto ở các thao tác an toàn và mô tả đúng. Không auto delete, overwrite, repoint DNS hiện hữu, remove protection, mở public service, sửa Access/Gateway rule hiện có, wildcard/broad CIDR hoặc thay đổi security settings. Các trường hợp này cần explicit approval; một số thao tác nguy hiểm bị cấm tuyệt đối ở MCP.

Không cho MCP tạo `Everyone`, `Bypass`, mở rộng policy trống/không rõ, tắt TLS verification, thay đổi global identity provider hoặc Gateway rules ngoài workflow có guard. Không xóa policy bảo vệ hostname đang active nếu có nguy cơ public service; yêu cầu plan thay thế an toàn hoặc từ chối. Không expose tunnel token, service token secret, OAuth secret, SSH private key/password. Có thể trả instruction URL/lệnh native không chứa token; cài cloudflared cần lấy token trực tiếp ở UI Tunnel theo cơ chế cũ. Không phát hành hoặc reveal credential qua tool kể cả auto mode.

## 6. MCP Tools — catalog typed và phạm vi thực thi

Dùng tên snake_case ổn định, JSON Schema sinh từ typed structs (serde/schemars theo SDK), `additionalProperties: false` hoặc reject unknown fields ở runtime. Giới hạn chuỗi, danh sách, page size, selector. Không nhận raw URL API endpoint, HTTP method/body tùy ý, shell command, SQL, file path hoặc arbitrary expression thực thi. Redirect expression nếu có là Cloudflare DSL đã validate theo module cũ; không chạy local. Tool descriptions bằng tiếng Anh rõ tác dụng, rủi ro, điều kiện, input/output; UI dịch EN/VI, tên tool và enum value không dịch. Cung cấp `readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint` trung thực theo MCP SDK; chỉ metadata, không thay thế guard.

### 6.1 Read / discovery / diagnose

| Tool | Input chính | Kết quả |
|---|---|---|
| `get_context` | không | account đang được grant, zone scope, mode, capabilities, expiration không chứa secret |
| `list_accounts` | không | account duy nhất được grant; không liệt kê account ngoài phạm vi |
| `list_zones` | filter, pagination | zone thuộc account và grant |
| `detect_zone` | hostname | normalized hostname, matching zones, suggested zone |
| `check_permissions` | workflow/operation, resource selectors | preflight không ghi, missing/conflict/unverified |
| `list_tunnels` | search, pagination | ID, name, status, config_src |
| `list_connectors` | tunnel_id | connector status/last seen thông tin an toàn |
| `list_published_routes` | tunnel_id | ingress đã lọc secret, zone grant |
| `list_private_routes` | tunnel filter, pagination | CIDR, virtual network và tunnel scope |
| `list_virtual_networks` | pagination | mạng hợp lệ trong account |
| `list_dns_records` | zone_id, filters, pagination | record summary; redaction sensitive content |
| `list_applications` | filters, pagination | app type, hostname, policy references đã lọc |
| `list_policies` | filters, pagination | policy summary, decision, selector hợp lệ trong quyền |
| `get_application_policies` | app_id | policy attachment/order và coverage |
| `list_redirect_rules` | zone_id | rule, action, enabled, order |
| `remote_access_list` | filters | thiết bị và kết nối theo inventory Cloudflare hiện có |
| `remote_access_edit_input` | device/group_id | dữ liệu cần edit đã lọc, không credential |
| `diagnose_connection` | tunnel_id, route selector | layers, status, evidence, timing, suggestions |
| `operation_status` | operation_id | trạng thái job được grant phép xem |
| `plan_status` | plan_id | pending/approved/denied/expired/stale/consumed, approval URL an toàn |

Không trả raw Cloudflare response toàn phần. Nếu dữ liệu chứa secret hoặc TXT/token validation, redact theo loại và context; DNS TXT không mặc nhiên an toàn. Không expose credentials từ raw origin URL/config, Access service token, log hoặc error envelope. Thông tin nội bộ (IP/email/hostname) cần thiết cho tác vụ có thể trả trong scope đã consent; audit không giữ toàn bộ payload. Diagnostics không được nhận host/port tùy ý để quét mạng, chỉ dùng target đã xác minh và allowlist hiện tại.

### 6.2 Mutation catalog và plan/apply

Mọi thay đổi đi qua một plan typed. Để tránh nhân đôi hàng chục tool, dùng `resource_change_preview` nhận discriminated union `operation` + input cụ thể, và `resource_change_apply` nhận **chỉ** `plan_id` (không nhận lại payload). JSON Schema liệt kê union có description theo loại; nếu client thực tế khó xử lý oneOf, tách các preview tool typed nhỏ và dùng chung apply, không giảm phạm vi hoặc dùng payload JSON tự do.

| `operation` trong resource_change_preview | Dữ liệu đầu vào theo DTO hiện có |
|---|---|
| `tunnel_create`, `tunnel_rename`, `tunnel_delete` | name, tunnel ID; delete có dependency analysis |
| `published_route_create`, `published_route_update`, `published_route_delete`, `published_route_reorder` | tunnel ID, ingress rule/version, zone, DNS impact |
| `private_route_create`, `private_route_update`, `private_route_delete` | CIDR, tunnel, virtual network, route ID |
| `dns_create`, `dns_update`, `dns_delete` | zone ID, record ID, validated record |
| `access_app_create`, `access_app_update`, `access_app_delete` | app ID, typed application, destination, protection impact |
| `access_policy_create`, `access_policy_update`, `access_policy_delete` | policy ID, selectors/decision, dependency impact |
| `app_policy_attach`, `app_policy_update`, `app_policy_detach`, `app_policy_reorder` | app/policy ID, per-app policy hoặc shared ref, ordering |
| `redirect_create`, `redirect_update`, `redirect_delete`, `redirect_enable`, `redirect_reorder` | zone ID, rule ID, redirect config |

Chỉ implement operation mà backend/Cloudflare API thực sự hỗ trợ; các loại app locally unsupported giữ giới hạn hiện có. Không thêm rotation token, delete connector, create virtual network hay endpoint không có cơ sở. Nếu API hiện tại dùng replace-list/version, bảo toàn unknown fields và rule order; detect stale. Các thao tác nguy hiểm không an toàn bị từ chối, có lý do. Không dùng trực tiếp `confirm: true` do agent gửi để xóa.

### 6.3 Workflow cấp cao (bắt buộc có tool riêng)

| Tool | Input | Output |
|---|---|---|
| `quick_deploy_preview` | service name, hostname, protocol, origin, existing/new tunnel, allow emails/policy, protection options | plan + permission/conflicts + ordered steps |
| `quick_deploy_apply` | plan_id | operation_id hoặc report có trạng thái từng bước |
| `remote_access_preview` | device name, OS, IP/origin, methods, zone/hostname, tunnel, emails, advanced options tùy chọn | plan theo đúng Browser RDP/native/SSH/VNC hiện có |
| `remote_access_apply` | plan_id | deploy report, connection links và hướng dẫn không chứa credential |
| `remote_access_remove_preview` | device/group ID | plan và dependency/ownership impact |
| `remote_access_remove_apply` | plan_id | safe cleanup report, giữ tài nguyên shared/unknown |

Remote edit/reconcile dùng `remote_access_edit_input` rồi `remote_access_preview/apply` theo khả năng backend hiện có. Import là đọc inventory, không claim ownership hoặc tạo tài nguyên. Quick Deploy plan dùng preflight và dữ liệu thực, không gọi mutation để tạo plan. Nếu hiện tại `quick_deploy` chỉ có run và preflight, thêm planning adapter read-only chặt, dùng chung validation. Access trước route và DNS; nếu không xác minh bảo vệ được, block public deployment, không tự sửa policy hoặc tạo Everyone. Không biến `preview` thành gọi deploy thử.

### 6.4 Structured output và lỗi

Tool result gồm structuredContent theo SDK hỗ trợ và text fallback dễ đọc, trả bounded object thay vì log raw. Ví dụ contract nội bộ (không phải Cloudflare payload):

```json
{
  "status": "approval_required",
  "plan_id": "opaque-plan-id",
  "summary": "Configure browser RDP for home-pc",
  "account_id": "selected-account-id",
  "risk": "security_change",
  "steps": [{"action":"reuse","kind":"tunnel","name":"home-server"}],
  "warnings": [],
  "approval_url": "https://example.com/mcp-server?plan=opaque-plan-id",
  "expires_at": "2026-11-30T07:10:00Z"
}
```

`approval_url` không chứa code/token/secret; chỉ browser đã đăng nhập và là owner mới xem được. Tool outputs có status ổn định: `ok`, `approval_required`, `pending`, `denied`, `expired`, `stale_plan`, `conflict`, `permission_denied`, `write_not_verified`, `partial_success`, `unknown_outcome`, `rate_limited`, `unavailable`, `cancelled`. Phân biệt protocol errors với tool execution errors đúng MCP SDK; `isError` hợp lý, không đánh dấu preview pending là thành công deploy. Lỗi Cloudflare có code/correlation ID, message đã redact, action hint; không đưa raw token/header/payload vào agent context. Dữ liệu do Cloudflare/user tạo là dữ liệu không đáng tin, không phải instruction cho agent.

## 7. Plan, Approval, Apply — an toàn và có thể tiếp tục

### 7.1 Plan

Tạo plan phải hoàn toàn read-only. Normalize input ở server, validate theo DTO hiện hành, resolve resource IDs từ inventory trong grant; nếu nhiều kết quả phù hợp, yêu cầu agent/user chọn thay vì đoán. Đọc resource hiện có, kiểm tra permission, conflict, ownership, dependency, security impact, version/fingerprint. Ghi immutable plan trong RAM, TTL mặc định 10 phút, ID random opaque, hash canonical normalized payload + expected state + account + grant + operation type. Không chứa credentials. Plan bao gồm:

- Account, zone, tunnel, device/hostname được ảnh hưởng; loại tài nguyên, create/reuse/update/delete; giá trị trước và sau (redacted), policy/email/CIDR/port, thứ tự thao tác và hậu quả.
- Cảnh báo public exposure, DNS replacement, Access coverage, Gateway impact, shared resources, thiếu scope; unknown không được diễn giải thành safe.
- Với Remote Access, dùng preview thật đang có; phân biệt Browser RDP và Native RDP, target, virtual network và DNS theo implementation. Không đoán schema Cloudflare hay bỏ qua security preflight.
- Với primitive CRUD, kiểm tra ownership tới account/zone/resource, dependency tương ứng; server dùng dữ liệu thật để hiển thị diff, không tin summary do agent cung cấp.

### 7.2 Approval

Dashboard tab Approvals hiển thị plan thuộc owner hiện tại. Người dùng bấm Review → thấy diff, tác động, agent, account, deadline → Approve / Deny. Với xóa, public exposure, policy hoặc thay đổi ảnh hưởng nhiều resource, hiển thị explicit confirmation có tên resource (không dùng checkbox chung chung). Approval được tạo bởi web session + CSRF + Origin đúng, ghi chính xác plan digest và grant generation. Không có MCP tool approve, không tin `approved: true` từ client, không tự bấm thay người dùng. Không đưa approval link ra công khai hoặc cho session khác xem.

Khi approval chưa có, apply trả `approval_required` và link, không giữ request chờ vô hạn. Agent có thể gọi `plan_status` theo polling có backoff hoặc người dùng yêu cầu tiếp tục. Không bắt buộc MCP elicitation vì client support khác nhau; nếu thêm, chỉ dùng cho thông tin không nhạy cảm và không thay approval server. Plan denied/expired không dùng lại; không tự tạo plan mới lặp đi lặp lại để ép user.

### 7.3 Apply và cancellation

- Apply chỉ nhận plan_id, verify owner/grant/client/account/generation, mode, expiry, scope, digest và approval; re-read Cloudflare live state trước khi ghi. Nếu state thay đổi, scope giảm, resource moved hoặc fingerprint khác: trả stale/conflict, yêu cầu preview mới. Không âm thầm thay đổi kế hoạch đã duyệt.
- Atomic claim plan trước mutation; single-use approval. Concurrent retries cùng plan trả operation_id/report hiện tại thay vì tạo trùng. Lock theo resource/account cần thiết, tái sử dụng Remote Access mutation guard; lock có giới hạn và tránh deadlock. Guard lại trước mỗi mutating API call, kiểm tra revocation/cancellation. Chú ý Cloudflare thay đổi từ bên ngoài không thể khóa hoàn toàn; xử lý best-effort và re-read thay vì hứa atomic transaction.
- Workflow nhanh trả kết quả ngay; workflow dài có thể trả operation_id và `operation_status` với bounded task trong RAM, chỉ tồn tại trong grant/session, cancellation có hiệu lực với bước chưa gửi. Không phụ thuộc khả năng async tasks của MCP client. Không chạy nền 24/7 hay tự deploy ngoài grant. Hạn chế concurrency, timeout API, backoff 429 theo client hiện tại. Không blind retry mutation sau timeout; đọc lại để xác định trạng thái.
- Dừng khi bước thất bại; report từng bước planned/running/succeeded/reused/skipped/failed/unknown và IDs đã tạo. Nếu timeout/cancel/revoke giữa chừng, giữ tài nguyên an toàn đã được tạo, không báo completed. Không rollback tự động tài nguyên dùng chung, không xóa policy bảo vệ dịch vụ để dọn dẹp.
- Resume bằng preview mới trên live state, phân biệt resource đã khớp, conflict, cần tiếp tục và ownership không xác minh. Nếu Quick Deploy hiện có chưa hỗ trợ resume đúng sau khi Access app đã tạo, block hoặc hướng dẫn người dùng xử lý; chỉ cải thiện orchestration khi có kiểm thử và không thay đổi hành vi web ngoài phạm vi được giải thích.
- Chỉ báo thành công sau khi Cloudflare xác nhận. Khi connector offline, origin không kiểm tra được hoặc cần cài cloudflared, trả configuration applied nhưng connection not verified, kèm hướng dẫn cụ thể. Không claim bật RDP/SSH/VNC trên máy từ API Cloudflare.

## 8. Dashboard — thiết kế UI/UX phải là tính năng hoàn chỉnh

### 8.1 Visual direction

Bắt buộc đọc và áp dụng **Taste Skill** đã cài đặt (`.agents/skills/...` hoặc vị trí thực tế; kiểm tra `skills-lock.json`), không chỉ đọc README của skill. Giữ design system, theme, font Host Grotesk/JetBrains Mono hoặc font hiện có, icon style, spacing, animation và component của FlareArc. Không redesign các trang cũ, không tạo UI tách biệt như template AI dashboard. Sử dụng Tailwind/CSS/Leptos hiện có; nếu hiệu ứng hoặc animation cần thiết, áp dụng taste theo nguyên bản nhưng không thêm runtime JS framework chỉ để trang trí.

MCP Server phải cảm giác như integration hub cao cấp, có phân cấp thị giác rõ và thao tác nhanh. Tránh card lồng card, dashboard toàn số liệu vô nghĩa, badge nhiều màu, gradient rực, typography quá lớn, toggle giả, lặp lại trạng thái. Dùng accent Cloudflare/FlareArc hiện tại cho CTA quan trọng, màu trạng thái có nghĩa, surface và border tinh tế. Dark/light đều đẹp, mobile không tràn ngang, không mất dấu tiếng Việt. Motion tinh tế khi chuyển tab, mở drawer, update status, tôn trọng `prefers-reduced-motion`; không gây layout shift. Có keyboard navigation, focus visible, contrast, labels, screen reader, dialog focus trap.

### 8.2 Navigation và cấu trúc trang

Sidebar thêm `MCP Server` / `Máy chủ MCP` (icon plug hoặc icon MCP nhất quán), route `/mcp-server`. Đặt gần Remote Access, Quick Deploy hoặc nhóm integrations theo cấu trúc thực tế. Không thay URL hiện có. Header title + mô tả ngắn “Connect AI agents to your infrastructure” / “Kết nối AI Agent với hạ tầng của bạn”. Status MCP khả dụng/tắt có chú thích nếu operator disable, không dùng trạng thái global để lộ account khác.

Tabs hoặc segmented navigation:

1. **Overview / Tổng quan:** endpoint, trạng thái, số grant còn hiệu lực, pending approvals, tool groups available, CTA Connect an agent; last activity ngắn. Số liệu thực, không hardcode 128 calls hoặc giả connected.
2. **Integrations / Tích hợp:** client cards với logo hợp lệ nếu có asset phù hợp hoặc icon chung (không remote-load logo từ metadata), tên, loại desktop/CLI, nút Setup. Có search nếu danh sách dài. Chọn card mở guide drawer hoặc panel bên phải; giữ selection khi đổi ngôn ngữ.
3. **Agents / Agent:** danh sách grants thuộc owner, account/zone scope, permission summary, mode, granted/last used/expires, revoke. Status `Authorized`, `Recently active`, `Expired`, `Revoked`, `Needs reconnect`; không nói “Connected” nếu chỉ có grant mà không có transport hiện tại. Detail drawer có quyền hiệu lực, client info, activity và nút Revoke. Không tự sửa scope của token cũ; đổi quyền = re-consent hoặc revoke/reissue an toàn.
4. **Approvals / Phê duyệt:** pending count, plan cards, diff before/after, ordered steps, security warnings, countdown; Approve/Deny có confirmation phù hợp. Auto refresh có giới hạn, không reload toàn app; trạng thái stale/expired/revoked rõ ràng.
5. **Tools / Công cụ:** search, filter Read/Deploy/Write/Delete, nhóm và trạng thái permission; mô tả, input schema expandable, example prompt; không hiển thị tool có credential. Catalog từ registry thật và effective permissions. Không có nút tùy ý execute destructive tool trên UI.
6. **Activity / Hoạt động:** timeline/table filter theo agent, action, result, thời gian, correlation ID. Show success, failed, pending, partial, denied; detail redacted. Không chứa raw tool prompts, authorization headers, secret hoặc dữ liệu ngoài scope. RAM retention hiển thị rõ; nếu không có dữ liệu, empty state đẹp, không fake log.

Settings/control có user-level disable/revoke all thuộc owner, không cho user thường tắt MCP toàn instance. Operator-level `MCP_ENABLED` mặc định false nếu public rollout cần opt-in; UI giải thích cách bật qua config, không biến user setting thành global env edit. Nếu feature bật, default grant mode vẫn Read only. Không yêu cầu thêm env cho người dùng thông thường.

### 8.3 Bố cục gợi ý (desktop; không phải template pixel-fixed)

```text
MCP Server                                             [Connect an agent]
Connect AI agents to your infrastructure.              Available • Read only default

Endpoint                                      Access overview
https://your-domain/mcp        [Copy URL]      2 authorized  ·  1 pending approval
Streamable HTTP · OAuth                        RAM sessions · Expiration explained

Overview | Integrations | Agents | Approvals (1) | Tools | Activity

Connect your preferred agent
[ Claude Code ]   [ Cursor ]    [ OpenCode ]
[ Codex       ]   [ VS Code ]   [ Claude Desktop ]

Recent activity                                Security & permissions
Remote access plan      Pending                Review changes before applying
DNS inventory           Success                [Manage access]
```

Ví dụ số liệu trên chỉ để định hướng bố cục. Trên mobile, endpoint copy được, cards 1–2 cột, tab cuộn có accessibility, dialog full-width hợp lý; code block scroll nội bộ, không làm overflow body. Không giấu action quan trọng sau hover. Giữ line-height và độ dài label tiếng Việt hợp lý.

### 8.4 Connect an agent — hướng dẫn từng bước

Khi click CTA mở dialog/panel 3 bước hoặc wizard ngắn:

- Chọn client (6 client bắt buộc ở mục 10, thêm Generic MCP); chọn phiên bản nếu cấu hình khác nhau. Guide tự dùng endpoint canonical theo deployment. Không yêu cầu copy token.
- Hiển thị lệnh hoặc config theo client, syntax highlight an toàn, Copy command / Copy config / Copy URL, copy feedback, chỉ rõ đường dẫn file và cách **merge** entry, không ghi đè file config người dùng. Lệnh ưu tiên user/global scope theo client khi hợp lý; project config phải không chứa secret.
- “Open client and authorize” hướng dẫn mở browser, chọn account, grant quyền, xong. UI có Check connection (chỉ đọc grant/event thực, không tự kết nối thay client) và hiển thị last authorization mới nếu có. Không nói đã kết nối chỉ vì copy thành công. Nếu client không có OAuth support phiên bản đang dùng, hướng dẫn upgrade hoặc pre-registration theo docs; không fallback sang API token Cloudflare.

Consent page riêng thân thiện, client name, account dropdown, zone scope, quyền theo nhóm, default Read only, mode, expiration, warning cho Auto execute và delete. Tóm tắt “Agent can / cannot” trước Allow. Có Cancel/Deny và link giải thích bảo mật, không yêu cầu mật khẩu Cloudflare trong FlareArc. Đọc trực tiếp Cloudflare grant hiện tại để không hiển thị permission sai. Consent vẫn đẹp trên mobile và cả khi đi qua login.

### 8.5 i18n

Bổ sung đầy đủ EN/VI cho title, guide, tab, scope labels, consent, plan/approval, validation, error, empty/loading/success states, accessibility. Tái sử dụng `t`, `ts`, `tf`, `tn`, `srv` và các convention hiện tại. Không dịch tool IDs, protocol, paths, commands, JSON keys, enums hay raw upstream errors. Kiểm tra SSR/hydrate, language switch, Vietnamese font subset, responsive. UI language không làm thay MCP protocol contract; tool errors stable code + readable summary.

## 9. Audit, vận hành và privacy

- Audit events owner-scoped, ring buffer trong RAM: timestamp, client/grant display ID, account/zone refs, tool/operation, risk, plan/approval status, result, duration, correlation ID, resource refs an toàn. Không lưu full prompt, full input/output, cookie, authorization code, PKCE verifier, token hash công khai, secret hoặc full sensitive DNS content. Tracing không ghi body hoặc headers; path logs không ghi query callback chứa code/state. Không log raw SDK error nếu có secret.
- UI hiển thị retention: lịch sử phiên mất sau restart, không phải compliance audit log dài hạn. Không hiển thị “permanent history” hay uptime giả. Metrics thực có thể chỉ đếm grant/activity từ RAM, không thêm Prometheus bắt buộc.
- Rate limits cho auth/register/token, list/diagnose/mutations; body/JSON depth/page limits; bounded plans/operations/sessions/audit; timeout và cancellation. Dùng CSP/no-store/Referrer-Policy trên consent page, không external scripts/analytics trong flow auth. Đặc biệt đề phòng prompt injection từ hostname, DNS TXT, Access names, logs, metadata document; render text escaped, không inject HTML.
- Operator deployment: `MCP_ENABLED` (mặc định false; ghi rõ README), optional config giới hạn thời hạn/quota/allowed metadata hosts nếu thật sự cần; không tạo secret env riêng cho mỗi agent. Giữ APP_ORIGIN, CF_OAUTH_* hiện tại. Không yêu cầu persistent volume. Nếu thêm config, validate startup và cập nhật `.env.example`, README, build docs liên quan. Secrets upstream không bao giờ hiển thị ở UI MCP.
- Cloudflare OAuth scopes: MCP không tự tăng scope. Các thao tác mới chỉ dùng những API được backend hiện có và scope tương ứng; kiểm tra scope registry/tài liệu chính thức nếu cần mở rộng. Nếu thiếu, hướng dẫn reconnect Cloudflare với quyền cần thiết, không tự thêm quyền rộng vào consent. MCP OAuth scope nội bộ và Cloudflare OAuth scope là hai khái niệm khác nhau.
- Self-host/public hosting: mỗi user isolation nghiêm ngặt; operator có thể access RAM theo threat model cũ. Nếu instance nhiều replica, RAM auth/grant không share; spec này hỗ trợ single instance, không giả hỗ trợ HA. Đừng thêm DB để giải quyết ngoài phạm vi.

## 10. Client integration guides — bắt buộc trong UI và README

Tất cả ví dụ dùng `https://flarearc.example.com/mcp` làm placeholder trong tài liệu; UI phải render từ `APP_ORIGIN` (ví dụ deployment của chủ dự án có thể là `https://flarearc.ndtech.io.vn/mcp`). Không hardcode domain. Các snippet là cấu hình đề xuất dựa trên docs, **chỉ công bố tương thích sau khi smoke test thực tế**. Kiểm tra lại docs phiên bản client trước khi ship. Mỗi guide có 3 bước, nút Copy, tài liệu chính thức, cách kiểm tra, cách disconnect. Không yêu cầu npm/npx bridge khi client hỗ trợ remote HTTP native.

### 10.1 Claude Code (CLI)

```bash
claude mcp add --transport http --scope user flarearc https://flarearc.example.com/mcp
```

Mở Claude Code, chạy `/mcp`, chọn flarearc và hoàn tất OAuth browser. Kiểm tra `claude mcp list` hoặc `/mcp` và thử yêu cầu đọc. Nếu muốn project scope, giải thích thay `--scope project` và `.mcp.json` (không secret); mặc định user scope cho dùng nhiều project. Remove: `claude mcp remove flarearc --scope user` nếu version hỗ trợ đúng option; revoke trong dashboard để thu hồi server-side. Có thể thêm hướng dẫn `claude mcp login` theo docs phiên bản hiện tại, không ép client cũ dùng command chưa có.

Docs: https://code.claude.com/docs/en/mcp

### 10.2 Cursor

Mở Settings/Customize → MCP (tên menu có thể thay đổi), Add custom MCP server hoặc mở `~/.cursor/mcp.json` (global) / `.cursor/mcp.json` (workspace). Merge entry:

```json
{
  "mcpServers": {
    "flarearc": {
      "url": "https://flarearc.example.com/mcp"
    }
  }
}
```

Save, mở MCP settings, connect/authenticate flarearc qua browser. Kiểm tra tools đã xuất hiện và thử prompt đọc. Có thể cung cấp one-click deeplink nếu tài liệu chính thức xác nhận đúng format hiện hành; không bắt buộc, không truyền token trong deeplink. Nếu pre-registered OAuth cần auth config, hướng dẫn đúng field theo docs, không đặt Cloudflare client secret. Disconnect/remove entry và revoke trên dashboard.

Docs: https://cursor.com/docs/mcp

### 10.3 OpenCode

**Quan trọng:** tài liệu OpenCode hiện có V2 (`mcp.servers`) và V1 (`mcp.<name>`). UI có lựa chọn phiên bản, không đưa hai cấu trúc trộn vào một file.

V2 (theo docs hiện tại): merge vào `opencode.json`/`opencode.jsonc` hoặc config global đúng phiên bản:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "flarearc": {
        "type": "remote",
        "url": "https://flarearc.example.com/mcp"
      }
    }
  }
}
```

CLI nếu version hỗ trợ:

```bash
opencode mcp add flarearc --url https://flarearc.example.com/mcp
opencode mcp auth flarearc
opencode mcp list
```

V1 (legacy) merge entry:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "flarearc": {
      "type": "remote",
      "url": "https://flarearc.example.com/mcp",
      "enabled": true
    }
  }
}
```

OAuth mặc định cho remote; không set `oauth: false`. Dùng `opencode mcp auth flarearc` hoặc UI command (`/mcps` ở V2, kiểm tra bản V1). Nếu agent chạy trên SSH/dev container, loopback callback cần hướng dẫn đúng official browser-on-another-machine flow, không yêu cầu paste OAuth callback vào FlareArc dashboard hoặc chat. Logout theo docs (`opencode mcp logout flarearc` ở version hỗ trợ) và revoke grant server-side.

Docs: https://opencode.ai/docs/mcp-servers/ ; V1: https://opencode.ai/docs/v1/mcp-servers/ (xác minh URL phiên bản khi triển khai).

### 10.4 OpenAI Codex (CLI / local client có HTTP MCP)

```bash
codex mcp add flarearc --url https://flarearc.example.com/mcp
codex mcp login flarearc
codex mcp list
```

Hoặc merge `~/.codex/config.toml`:

```toml
[mcp_servers.flarearc]
url = "https://flarearc.example.com/mcp"
```

Hoàn tất browser OAuth, kiểm tra `/mcp` nếu phiên bản TUI hỗ trợ và thử read-only prompt. Nếu client yêu cầu CIMD/DCR/pre-registration, chỉ đưa hướng dẫn flow đã implement và test; không dùng OpenAI API key hoặc Cloudflare API token. Scope/callback override chỉ hiển thị khi cần, không hardcode port. Local Codex khác với remote/cloud executor; không đảm bảo mọi surface có cùng OAuth support. Revoke tại dashboard và logout/remove client theo docs.

Docs: https://developers.openai.com/codex/mcp (có thể redirect tới docs mới).

### 10.5 VS Code / GitHub Copilot

Command Palette → MCP: Open User Configuration (hoặc workspace `.vscode/mcp.json` nếu muốn) và merge:

```json
{
  "servers": {
    "flarearc": {
      "type": "http",
      "url": "https://flarearc.example.com/mcp"
    }
  }
}
```

Dùng MCP: List Servers hoặc UI tương ứng để Start/Authenticate và trust theo client; browser mở consent FlareArc. Dùng agent mode và kiểm tra tool availability. Nếu cần client ID pre-registration, chỉ hướng dẫn `oauth.clientId` đúng docs; không ghi secret vào workspace. Disconnect/stop/remove và revoke server-side.

Docs: https://code.visualstudio.com/docs/agent-customization/mcp-servers ; https://code.visualstudio.com/docs/agents/reference/mcp-configuration

### 10.6 Claude Desktop / Claude web custom connector

Không sử dụng cấu hình local stdio `claude_desktop_config.json` để giả remote connector. Mở phần Customize/Connectors hoặc Settings tương ứng phiên bản và account → Add custom connector → Name `FlareArc`, Remote MCP URL `https://flarearc.example.com/mcp` → Connect/Authorize. Claude cloud kết nối từ hạ tầng Anthropic, nên endpoint HTTPS phải reachable từ bên ngoài và OAuth callback phù hợp; kiểm tra plan/workspace admin policy và connector availability. Không đánh dấu hỗ trợ private LAN-only URL nếu client cloud không tới được. Sau consent bật connector trong cuộc trò chuyện, thử read-only. Disconnect connector và revoke grant tại FlareArc.

Docs: https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp

### 10.7 Generic client / Troubleshooting

Hiển thị canonical MCP URL, transport Streamable HTTP, auth OAuth, protocol revisions thực tế, OAuth issuer/discovery URL, link docs. Không hiển thị token. Có thể thêm guide ChatGPT developer/connector hoặc Cline, Windsurf, Zed sau khi xác minh client/surface hiện hành, nhưng không ghi “supported” khi chưa smoke test. Không thêm connector registry hay marketplace riêng.

Troubleshooting theo lỗi thực: feature disabled, endpoint không reachable, reverse proxy trả HTML, 401 cần authenticate/reconnect, 403 insufficient permissions, callback mismatch, discovery/registration unsupported, grant expired/restart, OAuth scope Cloudflare thiếu, rate limit, tool approval pending, wrong account/zone, connector offline. Hướng dẫn copy đúng endpoint, kiểm tra HTTPS, proxy, client version, revoke/reconnect. Không khuyên disable TLS, dùng wildcard callbacks, share browser cookie, bypass Access toàn domain hoặc paste secrets vào chat.

Mỗi guide có nút Copy example prompt (chỉ đọc): `List my authorized Cloudflare zones and tunnels, and report their status. Do not change anything.` / `Liệt kê các zone và Tunnel tôi được phép truy cập, báo cáo trạng thái, không thay đổi gì.`

## 11. Prompt examples và hành vi mong muốn của agent

UI tích hợp gallery gọn 3–5 ví dụ, có Copy và dịch EN/VI. Không cần AI chat trong FlareArc.

- **Quick Deploy:** “Đưa service http://localhost:3000 trên tunnel home-server lên app.example.com, chỉ cho phép admin@example.com truy cập. Hãy lập kế hoạch trước.” Agent get_context → list/detect/check → quick_deploy_preview → chờ approve → quick_deploy_apply → status. Nếu localhost không phải máy connector, hỏi lại origin, không đoán.
- **Remote Access:** “Cấu hình Windows PC 192.168.1.100 để dùng Browser RDP và SSH, chỉ cho phép admin@example.com. Dùng tunnel hiện có nếu phù hợp.” Agent remote_access_preview → user review target/CIDR/Access/DNS/Gateway → apply → hướng dẫn kết nối/cài đặt nếu cần. Không tự suy ra email từ OAuth nếu không được trả hoặc user chưa xác nhận.
- **Diagnostics:** “Tại sao nas.example.com không truy cập được? Kiểm tra nguyên nhân, chưa thay đổi cấu hình.” Agent read inventory và diagnose_connection, phân biệt tunnel healthy với origin reachable. Nếu cần sửa, lập plan mới, không tự sửa từ diagnostic.
- **DNS:** “Tạo CNAME docs.example.com trỏ đến host đã chỉ định, không thay đổi bản ghi đang có.” Agent detect_zone, list_dns_records, resource_change_preview, apply theo policy; conflict → báo rõ.
- **Cleanup:** “Xóa cấu hình remote của máy cũ nhưng giữ tunnel dùng chung.” Agent remote_access_remove_preview, review dependencies và explicit approval, remove_apply; không xóa tài nguyên ownership không chắc.

## 12. Kiểm thử và tiêu chí nghiệm thu

Viết unit/integration tests theo convention dự án, mock Cloudflare API/fixture có giới hạn và không dùng production credential. Không tự chạy E2E mutation trên account thật nếu chủ dự án chưa đồng ý. Build/test theo quy trình GitHub Actions hiện có; không tự bật lại job test nếu chủ dự án đang chủ động comment hoặc thay đổi pipeline. Việc verify runtime thực tế cần test client và account sandbox riêng.

### 12.1 Protocol và auth

- Initialize/tools/list/tools/call qua transport thực với SDK; JSON schema đúng; unsupported method/version/header trả lỗi chuẩn; client không auth nhận 401 metadata, không redirect HTML; GET/POST/DELETE theo revision.
- Browser OAuth login rồi quay lại consent, deny, exact callback, code single-use, S256 đúng/sai, resource mismatch, audience mismatch, expired/replayed code/token, refresh rotation/reuse, invalid state/CSRF, client registration metadata/redirect spoofing, rate/body limits, SSRF/CIMD nếu hỗ trợ. Client khác không đổi code/token/grant của nhau.
- Reject Cloudflare token/browser cookie ở /mcp; reject unknown origin; native client không Origin hợp lệ với bearer; web CSRF và Origin vẫn nguyên. Owner A không thấy grant/plan/operation/audit của B; account/zone/tunnel selector injection bị chặn. Session refresh concurrency, logout/restart/revoke/expiry đóng grant, không kéo dài idle; token revoked giữa plan/apply.
- Kiểm tra proxy HTTPS/no-store/streaming thực tế, không lộ callback code hoặc credential trong logs, browser HTML, audit, tool output, errors, SSR, WASM bundle.

### 12.2 Workflow và permissions

- Read-only tool không mutate Cloudflare; unknown scope báo unverified, không nói ready giả. `tools/list` theo grant, gọi tool ẩn vẫn bị từ chối. Composite workflow không vượt scope hoặc allowlist; auto mode chỉ subset đã chọn.
- Preview không POST/PUT/PATCH/DELETE tài nguyên; approval bound digest, owner, grant generation, TTL; payload không sửa được, không tự approve qua MCP. Apply stale, duplicate, concurrent, denied, cancelled, expired, partial failure, timeout unknown outcome. Không duplicate DNS/tunnel/policy sau retry; verify live inventory.
- Mock integration Quick Deploy, Remote Access Browser RDP/native/SSH/VNC, DNS CRUD, private routes, Access policy attachment, redirects. Bảo vệ trước public; không Everyone/Bypass, không tắt TLS, không xóa shared/unknown. Diagnostics không arbitrary egress; redaction sensitive TXT/URL/secret; list pagination giới hạn.
- Regression web OAuth, logout, guard, SSH, Quick Deploy, Remote Access và i18n; native SSR và browser hydrate compile với Cargo.lock, production Docker output/hash assets không hỏng. Không thay đổi UX cũ.

### 12.3 UI và client smoke tests

- EN/VI đầy đủ, dark/light, desktop/tablet/mobile, keyboard/screen reader, responsive code blocks, loading/empty/error/expired/revoked; copy snippet đúng canonical URL, consent hiển thị scope rõ; activity/metrics thực, no fake statuses.
- Dùng MCP Inspector hoặc SDK client kiểm tra protocol/discovery/authorization, không coi Inspector pass là tất cả client pass.
- Lập compatibility matrix: client + version/OS/surface + registration method + transport + auth + tools/list + read + preview + approved apply (sandbox) + revoke/expiry. Tối thiểu Claude Code, Cursor, OpenCode V2 (V1 nếu công bố), Codex, VS Code, Claude Desktop custom connector. Nếu chưa thể chạy client, ghi `Not verified`, không gắn “Works with” hoặc “Verified” sai. Client cloud cần kiểm tra public reachability và admin restrictions.
- E2E do chủ dự án xác nhận trên account sandbox: tạo grant read-only, agent list zones/tunnels, tạo grant approval mode, preview remote/DNS, approve trên UI, apply đúng plan, kiểm tra dashboard Cloudflare, revoke agent và thử gọi lại phải fail. Kiểm tra restart mất grant nhưng tài nguyên Cloudflare vẫn giữ.

**Definition of done:** module /mcp-server + endpoint /mcp hoạt động thực, OAuth riêng không lộ upstream credential, scopes/approval/plan enforced, catalog read và mutation/workflow theo backend support, 6 hướng dẫn client có config copy, bilingual UI theo Taste Skill, documentation và tests đầy đủ. Không placeholder/skeleton/mock để thay chức năng production; không tuyên bố test thành công khi chưa chạy. Mọi giới hạn còn tồn tại phải hiển thị rõ trên UI và báo cáo bàn giao.

## 13. Tài liệu tham chiếu và việc bàn giao

Tài liệu đọc trước khi triển khai (kiểm tra revision/version thực tế):

- MCP authorization: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization ; https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization
- MCP transports: https://modelcontextprotocol.io/specification/2025-11-25/basic/transports ; chọn revision tương ứng SDK.
- Rust SDK: https://github.com/modelcontextprotocol/rust-sdk ; https://rust.sdk.modelcontextprotocol.io/
- RFC 9700 OAuth Security BCP: https://www.rfc-editor.org/rfc/rfc9700 ; RFC 9728: https://www.rfc-editor.org/rfc/rfc9728 ; RFC 8414: https://www.rfc-editor.org/rfc/rfc8414 ; RFC 8707: https://www.rfc-editor.org/rfc/rfc8707 ; RFC 8252: https://www.rfc-editor.org/rfc/rfc8252 ; RFC 7591: https://www.rfc-editor.org/rfc/rfc7591
- Cloudflare MCP (tham khảo, không sao chép generic API execution): https://developers.cloudflare.com/agents/model-context-protocol/cloudflare/servers-for-cloudflare/
- FlareDeck (tham khảo typed tools và bounded scope, không bê stdio/local storage): https://github.com/milzamsz/flaredeck
- FlareArc hiện tại: https://github.com/NguyenMinhDuc163/FlareArc (private; đọc local working tree khi triển khai).
- Taste Skill: https://github.com/Leonxlnx/taste-skill
- Client docs: xem từng guide mục 10. Tài liệu nghiên cứu tại thời điểm 30/11/2026; không cam kết phiên bản mới tương thích tự động.

### Chỉ dẫn cho implementation agent

Đọc spec và code trước, triển khai liên tục toàn bộ phạm vi, không chia thành nhiều phase hoặc chỉ làm skeleton. Tận dụng tối đa code hiện có, không overengineering. Không đổi nhánh Git, không tạo branch/worktree, không commit/push, không ghi đè thay đổi của người dùng. Giữ CI/CD hiện tại. Chỉnh sửa những file cần thiết, viết tests cùng code. Không tự mở port, deploy, đổi OAuth scope, Cloudflare config hoặc thực hiện mutation production trong quá trình phát triển. Đừng gắn thêm giới hạn build local ngoài yêu cầu thực tế của chủ dự án; GitHub Actions vẫn là pipeline chính.

Báo cáo bàn giao ngắn gọn: kiến trúc, files changed, dependencies/lockfile, endpoint/discovery, permission matrix, catalog đã triển khai, screens và client guides, cách bật config, test thực hiện/chưa thực hiện, compatibility matrix, giới hạn auth/RAM, security review, thay đổi code chung và lý do. Nêu rõ những thao tác agent không được thực hiện, những client chưa xác minh, mọi quyết định khác spec. Không báo hoàn thành nếu chỉ có UI hoặc tools giả.

---

**Quyết định thiết kế của spec:** MCP mặc định tắt ở instance cho rollout an toàn; grant mặc định read-only, một account/grant, thời hạn hữu hạn, approval trên FlareArc cho thay đổi, auto-execute có giới hạn. Đây là các default đề xuất, không phải tính năng Cloudflare có sẵn. OAuth authorization server dành riêng cho MCP và compatibility của client là phần cần kiểm thử kỹ nhất. Không database đồng nghĩa grant, approval, operation state và activity history mất khi server restart; không có unattended agent 24/7 xuyên restart. Không lấy credential qua MCP, không xây terminal/shell riêng. Những lựa chọn này giữ đúng kiến trúc FlareArc và tránh làm yếu bảo mật ứng dụng.

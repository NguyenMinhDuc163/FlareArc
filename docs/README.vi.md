# FlareArc — cài đặt và cấu hình

[Thiết lập trực tiếp trên Cloudflare](MANUAL-SETUP.vi.md) · [English](MANUAL-SETUP.md)

**Connect. Control. Simplify.**

FlareArc là workspace tự host để quản lý Cloudflare: networking/Zero Trust, Pages, Workers Studio, R2 Cloud, D1 Databases và Mail. Ứng dụng dùng Rust + Leptos SSR/WASM + Axum; không cần database ứng dụng, Redis hay Node server trong production.

[Chức năng hiện tại](FEATURES.md) · [Workers Studio](WORKERS-STUDIO.md) · [Vận hành](RUNBOOK.md) · [Build/CI](BUILD.md) · [English](../README.md)

## Bắt đầu theo nhu cầu

| Bạn muốn | Mở màn hình |
| --- | --- |
| Deploy website từ Git, theo dõi build/deployment | Pages |
| Viết/deploy API, webhook hoặc cron bằng JavaScript | Workers |
| Quản lý file/bucket, signed links và S3 credentials | R2 Cloud |
| Quản lý dữ liệu/schema D1 hoặc tạo API Gateway | Databases |
| Chuyển tiếp email theo domain, cấu hình gửi mail | Mail |
| Đưa dịch vụ local ra hostname | Publish / Xuất bản, Tunnels |
| Bảo vệ hostname | Applications, Policies |
| Truy cập RDP/SSH/VNC | Remote Access, SSH |
| DNS và redirect | DNS, Rules |
| Cho MCP client thao tác hạ tầng theo grant | MCP Server |

Xem [hướng dẫn tính năng](FEATURES.md) để biết route, các bước sử dụng và giới hạn của từng module. Tên **Drive** trong source/SPEC tương ứng **R2 Cloud** trên navigation. **Publish** là Quick Deploy cho origin local; **Pages** là luồng Git/build/hosting.

## 1. Chuẩn bị và tạo OAuth client

Cần account Cloudflare, Docker/Compose và một hostname HTTPS cho FlareArc. Có thể dùng reverse proxy hiện có hoặc Cloudflare Tunnel. Tài nguyên cấp account như Workers/D1/R2 không yêu cầu account có zone; DNS, Mail và cấu hình domain/routes cần zone phù hợp.

Trong Cloudflare, mở **Manage Account → OAuth clients → Create client**, cấu hình:

| Trường | Giá trị |
| --- | --- |
| Response type | `code` |
| Grant types | Authorization Code, Refresh Token |
| Token authentication | `client_secret_basic` |
| Redirect URL | `https://flarearc.example.com/auth/callback` |

Lưu client ID/secret vào secret manager. Client secret là credential của operator; người dùng đăng nhập bằng OAuth, không paste Global API Key vào ứng dụng. Nếu client cần phục vụ người dùng ngoài phạm vi account đăng ký, kiểm tra chế độ public/private và điều kiện client trong Cloudflare.

## 2. Scopes

Dùng **scope ID thực tế** từ registry `GET /client/v4/oauth/scopes` và cấu hình OAuth client đã đăng ký. Có thể đối chiếu client qua `GET /client/v4/accounts/{account_id}/oauth_clients/{client_id}` với credential quản trị phù hợp. Đây là thao tác setup của operator; không thêm token quản trị toàn cục vào FlareArc.

Bảng dưới mô tả nhóm quyền cần đối chiếu, không phải chuỗi để copy nguyên vào `.env`. Chỉ cấp các tính năng dự định dùng; có scope không thay thế quyền thực tế của user/account hay điều kiện plan.

| Module | Nhóm quyền liên quan |
| --- | --- |
| Account/zone selection | Account/zone metadata theo grant |
| Tunnels, Publish | Tunnel/connector read/write; DNS và Access khi publish/bảo vệ hostname |
| Private network, Browser RDP | Networks/VNET/private routes, Infrastructure Target và Zero Trust/Gateway tương ứng |
| Applications / Policies | Access applications/policies; identity providers/groups/service tokens khi sử dụng |
| DNS / Rules | DNS read/write; Single Redirect/Dynamic URL Redirects |
| Pages / Git builds | Pages, Workers metadata/scripts và Workers Builds theo thao tác |
| Workers Studio | Script/content/settings/version/deployment, account/worker subdomain; tail và analytics khi dùng |
| R2 Cloud | R2 bucket/config read/write; account token provisioning cho các luồng credential đủ điều kiện |
| Databases | D1 read/write; Workers để deploy Gateway; Analytics và R2 khi dùng metrics/backup |
| Mail | Email Routing destinations/rules/settings, Email Sending; DNS khi setup; Analytics cho Activity; token provisioning khi cấp credential |

### Ba biến scope

| Biến | Dùng cho |
| --- | --- |
| `CF_OAUTH_SCOPES` | Scope ID thông thường, cách nhau bằng dấu cách; `offline_access` được thêm tự động |
| `CF_OAUTH_OPTIONAL_SCOPES` | Scope tùy chọn đăng ký trên client; không xin trong đăng nhập thường |
| `CF_OAUTH_WORKERS_SCOPES` | Subset đăng ký trong base/optional scopes, chỉ thêm khi dùng luồng Grant permissions của Studio |

`.env.example` hiện dùng `account_api_tokens:create` làm ví dụ scope cấp account-owned credential trên client đủ điều kiện. Dùng đúng ID đã đăng ký trên client; không tự đổi qua lại với `account-api-tokens.write`. Workers upload không cần quyền quản trị token; không đưa scope cấp token vào subset Studio chỉ để deploy JavaScript.

Các scope Mail cần đối chiếu với client trước khi cấu hình `CF_OAUTH_SCOPES`:

```text
email-routing-address.read email-routing-address.write
email-routing-rule.read email-routing-rule.write
email-sending.read email-sending.write
zone-settings.read zone-settings.write
analytics.read
```

Các ID này được đối chiếu với danh sách scope trong gói [Wrangler 4.171.0 chính thức](https://www.npmjs.com/package/wrangler/v/4.171.0); vẫn phải được đăng ký trên OAuth client cụ thể và được user/account cấp quyền. Cập nhật `.env` không tự cập nhật container đang chạy hoặc grant đã cấp. Không thay client ID/secret hay xóa scope đang hoạt động để thêm Mail.

Workers Admin không tự bảo đảm quyền KV. Chỉ thêm `workers-kv-storage.read`/`workers-kv-storage.write` khi OAuth client đã đăng ký nhóm quyền đó. Resource picker yêu cầu quyền tương ứng với tài nguyên được chọn.

Mail Activity dùng Analytics Read theo zone (`analytics.read`); Account Analytics Read (`account-analytics.read`) dùng cho analytics theo account. Giữ cả hai nếu dùng các chức năng tương ứng. Các ID Analytics/KV có trong [danh sách scope chính thức của Cloudflare](https://github.com/cloudflare/mcp/blob/main/src/auth/derived-oauth-scopes.json).

Luồng cấp quyền R2 Cloud/Mail hiện dùng nhóm optional đã cấu hình; Studio dùng subset riêng. Nếu quyền Workers đã nằm trong base scopes, để `CF_OAUTH_WORKERS_SCOPES` trống. Khi thay đăng ký client/base scopes, người dùng cần disconnect/reconnect; nếu có nút Grant permissions thì dùng đúng luồng của module. API 403 không được coi là tài nguyên không tồn tại.

## 3. Cấu hình và chạy Docker

```bash
git clone https://github.com/NguyenMinhDuc163/FlareArc.git
cd FlareArc
cp .env.example .env
chmod 600 .env
```

Chỉ copy mẫu khi tạo cấu hình mới; không ghi đè `.env` đang vận hành. Điền 5 giá trị bắt buộc:

```dotenv
APP_ORIGIN=https://flarearc.example.com
CF_OAUTH_CLIENT_ID=your-client-id
CF_OAUTH_CLIENT_SECRET=your-client-secret
CF_OAUTH_REDIRECT_URI=https://flarearc.example.com/auth/callback
CF_OAUTH_SCOPES=your-registered-scope-ids
```

Không cần khai báo thêm biến nào khác để khởi động. Các cấu hình nâng cao đều có giá trị mặc định phù hợp và có thể thêm vào `.env` sau khi cần — xem [`.env.advanced.example`](../.env.advanced.example) để tra cứu đầy đủ.

| Biến | Ý nghĩa |
| --- | --- |
| `APP_ORIGIN` | Origin public HTTPS, không có path; HTTP chỉ dành cho loopback khi phát triển |
| `CF_OAUTH_REDIRECT_URI` | Callback đăng ký chính xác, bằng origin + `/auth/callback` |
| `CF_OAUTH_CLIENT_ID`, `CF_OAUTH_CLIENT_SECRET` | Credential OAuth client của instance |
| Ba biến scope | Xem mục Scopes; danh sách ID cách nhau bằng dấu cách |
| `SESSION_IDLE_HOURS`, `SESSION_ABSOLUTE_HOURS` | TTL phiên — mặc định 24 giờ idle và 168 giờ tuyệt đối (nâng cao) |
| `MCP_ENABLED` | Mặc định `true`; đặt `false` nếu không dùng MCP (nâng cao) |
| `SSH_ALLOWED_TARGETS`, `SSH_KNOWN_HOSTS` | Allowlist và xác minh host key cho terminal tích hợp (nâng cao) |
| `LEPTOS_SITE_ADDR` | Địa chỉ HTTP trong container là `0.0.0.0:8080` theo Compose |
| `LEPTOS_SITE_ROOT` | Native dùng `target/site`; Compose ghi đè thành `/app/site` |
| `RUST_LOG` | Mức log — mặc định `info,flarearc=info` (nâng cao) |

Danh sách đầy đủ nằm trong [`.env.advanced.example`](../.env.advanced.example). Không dùng `.env` runtime để đổi version image/UI; version được nhúng trong build từ biến CI.

```bash
docker compose pull
docker compose up -d
docker compose logs -f flarearc
```

Compose dùng image `nguyenduc1603/flarearc:latest`, ánh xạ host **3334** → container **8080**. Trỏ HTTPS reverse proxy/tunnel về cổng host đó. Nếu cloudflared chạy trong container khác, `localhost` là container cloudflared; dùng địa chỉ/service có thể truy cập FlareArc.

Mở hostname public → Connect with Cloudflare → cấp consent → chọn account. Đổi ngôn ngữ trong **Settings** và giao diện sáng/tối ở sidebar. Các thao tác yêu cầu zone có picker riêng; account không có zone không làm account-level resources biến mất.

## 4. Bật các luồng bổ sung

### R2 Cloud, D1 và Mail

Không cần database hay service riêng cho các module này. Tài nguyên nằm tại Cloudflare:

- **R2 Cloud:** bật R2 trên account, cấp quyền bucket. Direct transfer cần credential/CORS đúng origin; API Access là credential riêng có hạn dùng/phạm vi được chọn.
- **Databases:** chọn D1 database. Dữ liệu/schema/SQL cần quyền tương ứng; Time Travel/import/restore là thao tác thay đổi dữ liệu. Backup sang R2 và deploy Gateway có thêm quyền R2/Workers.
- **Mail:** chọn zone. Xác minh destinations cho Routing; hoàn tất domain/DNS/plan trước Email Sending. Account token creation/composer có thể cần capability bổ sung và có Dashboard fallback.

Không suy ra một module đã ready chỉ vì OAuth đăng nhập thành công. Xem trạng thái/thông báo của chính module và [hướng dẫn chức năng](FEATURES.md).

### Workers Studio

Mở **Workers** để tạo từ template hoặc chỉnh module hiện có. Setup workers.dev subdomain khi cần; chọn binding/secret thật theo template. Save version khác Deploy. Xem [WORKERS-STUDIO.md](WORKERS-STUDIO.md) cho source import, version/traffic, logs, domain/cron và các trường hợp read-only.

### Remote Access và Web SSH

Remote Access có hướng dẫn connector/client cho browser/native RDP/SSH/VNC; Browser RDP cần hạ tầng private network/Access phù hợp. Việc cấu hình đã được provider xác nhận chưa chứng minh máy đích có thể đăng nhập.

Để bật terminal SSH tích hợp, operator khai báo các đích theo account:

```dotenv
SSH_ALLOWED_TARGETS=0123456789abcdef0123456789abcdef@192.168.1.20:22
SSH_KNOWN_HOSTS=/run/known_hosts
```

Nhiều đích cách nhau bằng `;`. Mount `known_hosts` read-only khi chạy Docker; mẫu Compose có vị trí cấu hình tùy chọn. Server phải tới được đích qua LAN/VPN/đường mạng đã chuẩn bị. OAuth không cung cấp credential SSH. Host key đã biết phải khớp; host chưa biết cần xác minh fingerprint từ nguồn tin cậy. Terminal/credential SSH không được dùng làm lịch sử log bền vững.

### MCP

Mặc định đã bật. Mở **MCP Server → Integrations** để lấy endpoint và cấu hình client. Dùng endpoint/cấu hình client được UI sinh từ `APP_ORIGIN`; không dán credential Cloudflare vào client. Đặt `MCP_ENABLED=false` nếu muốn tắt hoàn toàn.

Grant có giới hạn account/zone/tool groups/thời hạn và read-only mặc định. Mutation được hỗ trợ đi qua plan → web approval → apply một lần. Grant/approval có thể thu hồi; phiên chủ sở hữu hết hạn thì MCP dừng theo. Xem [phạm vi tool hiện tại](FEATURES.md#mcp-server) trước khi giả định một module web có tool MCP tương ứng.

## 5. Vòng đời và vận hành

- Cloudflare giữ Worker/Pages deployments, dữ liệu D1/R2, routes và cron. Chúng không phụ thuộc phiên đăng nhập FlareArc để tiếp tục hoạt động.
- Server giữ phiên OAuth, cache, transfer/job context và MCP grants trong RAM. Restart cần đăng nhập lại; đang import/upload/deploy thì đọc lại trạng thái Cloudflare trước khi retry.
- Draft Studio nằm trong memory tab; export chủ động nếu cần giữ. Secret mới cấp thường chỉ hiển thị một lần.
- Logout xóa phiên local và thực hiện revoke theo luồng auth; restart không tự revoke token ngoài Cloudflare. Credential Gateway/S3/SMTP của ứng dụng có vòng đời riêng.

Cập nhật, rollback image, dữ liệu cần sao lưu, lỗi theo module và checklist sau deploy nằm trong [RUNBOOK.md](RUNBOOK.md). Build source, version thủ công tại `ci.yml` và switch GitHub Release nằm trong [BUILD.md](BUILD.md).

## Giấy phép

[MIT](../LICENSE).

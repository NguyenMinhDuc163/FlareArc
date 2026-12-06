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

## 2. Scopes — chọn cái gì trong Cloudflare

Khi tạo OAuth client, Cloudflare hiển thị danh sách permission để chọn, chia theo nhóm. Dưới đây là **toàn bộ những gì cần tick** để FlareArc hoạt động đầy đủ. Bỏ qua nhóm nào nếu không dùng tính năng liên quan.

### Developer Platform
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | D1 Read | `d1.read` |
| ✅ | D1 Write | `d1.write` |
| ✅ | Pages Read | `page.read` |
| ✅ | Pages Write | `page.write` |
| ✅ | Workers Admin | `workers-scripts.admin` |
| ✅ | Workers KV Storage Read | `workers-kv-storage.read` |
| ✅ | Workers KV Storage Write | `workers-kv-storage.write` |
| ✅ | Workers R2 Storage Bucket Item Read | `workers-r2-bucket-item.read` |
| ✅ | Workers R2 Storage Bucket Item Write | `workers-r2-bucket-item.write` |
| ✅ | Workers R2 Storage Read | `workers-r2.read` |
| ✅ | Workers R2 Storage Write | `workers-r2.write` |

### DNS & Zones
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | DNS Read | `dns.read` |
| ✅ | DNS Write | `dns.write` |
| ✅ | Zone Read | `zone.read` |
| ✅ | Zone Settings Read | `zone-settings.read` |
| ✅ | Zone Settings Write | `zone-settings.write` |

### Rules & Configuration
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | Dynamic URL Redirects Read | `dynamic-redirect.read` |
| ✅ | Dynamic URL Redirects Write | `dynamic-redirect.write` |

### Cloudflare One / Zero Trust
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | Access: Apps and Policies Read | `access.read` |
| ✅ | Access: Apps and Policies Read | `zone-access.read` |
| ✅ | Access: Apps and Policies Write | `access.write` |
| ✅ | Access: Apps and Policies Write | `zone-access.write` |
| ✅ | Access: Organizations, Identity Providers, and Groups Read | `access-acct.read` |
| ✅ | Access: Service Tokens Read | `access-service-token.read` |
| ✅ | Cloudflare One Networks Read | `teams-networks.read` |
| ✅ | Cloudflare One Networks Write | `teams-networks.write` |
| ✅ | Cloudflare Tunnel Read | `argotunnel.read` |
| ✅ | Cloudflare Tunnel Write | `argotunnel.write` |

### Analytics & Logs
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | Account Analytics Read | `account-analytics.read` |
| ✅ | Analytics Read | `analytics.read` |

### Email & Messaging
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | Email Routing Addresses Read | `email-routing-address.read` |
| ✅ | Email Routing Addresses Write | `email-routing-address.write` |
| ✅ | Email Routing Rules Read | `email-routing-rule.read` |
| ✅ | Email Routing Rules Write | `email-routing-rule.write` |
| ✅ | Email Sending Read | `email-sending.read` |
| ✅ | Email Sending Write | `email-sending.write` |

### Account & Billing
| Tick | Tên hiển thị | Scope ID |
| --- | --- | --- |
| ✅ | Account Settings Read | `account-settings.read` |
| ⚙️ | Account API Tokens Write | `account-api-tokens.write` |

> ⚙️ **Account API Tokens Write** là scope tùy chọn — cần đăng ký riêng trên client. FlareArc dùng nó cho luồng cấp credential R2/Mail. Đây là giá trị mặc định của `CF_OAUTH_OPTIONAL_SCOPES`; nếu account/client không hỗ trợ, bỏ qua hoặc đặt `CF_OAUTH_OPTIONAL_SCOPES=` để tắt.

### Other
**`offline_access`** — FlareArc tự thêm vào, **không cần tick thủ công**.

---

### Giá trị CF_OAUTH_SCOPES cần điền vào `.env`

Sau khi tick xong, copy nguyên dòng này vào `.env`:

```dotenv
CF_OAUTH_SCOPES=dns.read dns.write zone.read dynamic-redirect.read dynamic-redirect.write access.read zone-access.read access.write zone-access.write access-acct.read access-service-token.read teams-networks.read teams-networks.write argotunnel.read argotunnel.write account-settings.read workers-r2-bucket-item.read workers-r2-bucket-item.write workers-r2.read workers-r2.write d1.read d1.write workers-scripts.admin account-analytics.read page.read page.write email-routing-address.read email-routing-address.write email-routing-rule.read email-routing-rule.write email-sending.read email-sending.write zone-settings.read zone-settings.write analytics.read workers-kv-storage.read workers-kv-storage.write
```

`CF_OAUTH_OPTIONAL_SCOPES` mặc định đã là `account-api-tokens.write` — không cần khai báo thêm.

---

### Ba biến scope

| Biến | Mặc định | Dùng cho |
| --- | --- | --- |
| `CF_OAUTH_SCOPES` | *(bắt buộc điền)* | Toàn bộ scope thông thường ở trên, cách nhau bằng dấu cách; `offline_access` tự thêm |
| `CF_OAUTH_OPTIONAL_SCOPES` | `account-api-tokens.write` | Scope nhạy cảm chỉ dùng trong luồng R2/Mail; đặt rỗng để tắt |
| `CF_OAUTH_WORKERS_SCOPES` | *(trống)* | Subset cho Workers Studio Grant permissions — để trống nếu Workers scopes đã nằm trong `CF_OAUTH_SCOPES` |

Khi thay đổi scope đã đăng ký, người dùng cần disconnect và đăng nhập lại để cấp consent mới. API 403 không phải tài nguyên không tồn tại — kiểm tra grant thực tế trước khi kết luận.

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

# FlareArc

**Connect. Control. Simplify.**

FlareArc là một web app để quản lý hạ tầng Cloudflare từ một giao diện: Tunnel và connector, published hostname, private route, Access Applications và Policies, DNS, Single Redirect, Quick Deploy và terminal SSH trong trình duyệt.

- Rust + Leptos 0.8 + Axum 0.8, SSR và hydrate bằng WebAssembly.
- Đăng nhập duy nhất bằng Cloudflare OAuth 2.0 (Authorization Code, PKCE S256, `client_secret_basic`).
- Token và session chỉ nằm trong RAM của server. Không database, không Redis, không lưu token vào cookie, đĩa hay localStorage.
- Không có form nhập API Token, không có biến `CF_API_TOKEN` hay `CF_ACCOUNT_ID` toàn cục.

## Chạy nhanh

### 1. Đăng ký OAuth client trên Cloudflare

Dashboard → **Manage Account → OAuth clients → Create client** (cần vai trò Super Administrator, Administrator hoặc OAuth Client Write).

| Trường | Giá trị |
|---|---|
| Response type | `code` |
| Grant type | Authorization Code, Refresh Token |
| Token authentication method | `client_secret_basic` |
| Redirect URL | `https://<domain-của-bạn>/auth/callback` (khớp từng ký tự với `CF_OAUTH_REDIRECT_URI`) |
| Client URL, logo, privacy policy | điền khi muốn chuyển sang Public |
| Scopes | xem bảng bên dưới |

Cloudflare chỉ hiển thị Client Secret một lần. Lưu vào `.env` hoặc Docker secret.

Client mới ở chế độ **private**: chỉ thành viên của account tạo client mới cấp quyền được. Muốn người ngoài dùng, xác minh domain của Client URL bằng bản ghi TXT `cloudflare_oauth_client_publisher=...` rồi đổi sang **Public**. Thao tác đổi sang Public **không đảo ngược** được. Quản trị viên account có thể tắt "Public OAuth App access" trong Members → Settings.

Callback chạy local: tài liệu Cloudflare chỉ nói rõ redirect `http://127.0.0.1:<port>/callback` cho ứng dụng desktop và CLI. Hãy tự kiểm tra Cloudflare có chấp nhận URL loopback cho client của bạn. Nếu không, dùng một domain HTTPS (ví dụ qua Cloudflare Tunnel) ngay cả khi phát triển.

### 2. Scopes

Tên scope tương ứng tên permission của API Token và dùng dạng dấu chấm (ví dụ `account.read`). **Tôi không tự đoán ID scope.** Lấy danh sách chính thức bằng một API token có quyền `OAuth Clients Write`:

```bash
curl https://api.cloudflare.com/client/v4/oauth/scopes -H "Authorization: Bearer $API_TOKEN"
```

Chọn các scope tương ứng với permission dưới đây (theo schema OpenAPI chính thức của Cloudflare). Sau khi tạo client, đọc lại danh sách ID bằng `GET /accounts/{account_id}/oauth_clients/{client_id}` (trường `scopes`) và dán vào `CF_OAUTH_SCOPES`, cách nhau bằng dấu cách. `offline_access` được app thêm tự động.

| Chức năng | Permission group cần (đọc / ghi) |
|---|---|
| Liệt kê account | không cần permission riêng (`GET /accounts`) |
| Liệt kê zone | Zone Read |
| Tunnel, connector, danh sách | Cloudflare Tunnel Read / Write |
| Lấy tunnel token, sửa ingress | Cloudflare Tunnel Write |
| Private routes, virtual networks | Cloudflare One Networks Read / Write (hoặc Cloudflare Tunnel) |
| Access Applications và Policies | Access: Apps and Policies Read / Write |
| Identity providers, groups | Access: Organizations, Identity Providers, and Groups Read |
| Service tokens | Access: Service Tokens Read |
| DNS | DNS Read / Write |
| Single Redirects | Dynamic URL Redirects Read / Write |

Scope bị từ chối hoặc API trả 403: màn hình tương ứng báo thiếu quyền, app không dùng token nào khác thay thế. Muốn thêm quyền thì **Disconnect** rồi kết nối lại để thấy màn hình consent mới.

### 3. Cấu hình

```bash
cp .env.example .env   # rồi điền CF_OAUTH_CLIENT_ID, CF_OAUTH_CLIENT_SECRET, CF_OAUTH_SCOPES, APP_ORIGIN, CF_OAUTH_REDIRECT_URI
```

| Biến | Ý nghĩa |
|---|---|
| `CF_OAUTH_CLIENT_ID`, `CF_OAUTH_CLIENT_SECRET` | thông tin của OAuth app do bạn đăng ký |
| `CF_OAUTH_REDIRECT_URI` | phải bằng `APP_ORIGIN` + `/auth/callback` |
| `CF_OAUTH_SCOPES` | danh sách scope ID, cách nhau bằng dấu cách |
| `APP_ORIGIN` | origin công khai, dùng để kiểm tra header `Origin` của mọi thao tác ghi và WebSocket. Phải là `https://...` (chỉ `http://localhost` hoặc `127.0.0.1` được phép khi phát triển) |
| `LEPTOS_SITE_ADDR` | địa chỉ lắng nghe, mặc định `0.0.0.0:8080` trong Docker |
| `SESSION_IDLE_HOURS` / `SESSION_ABSOLUTE_HOURS` | mặc định 24 giờ không hoạt động, tối đa 168 giờ |
| `SSH_ALLOWED_TARGETS`, `SSH_KNOWN_HOSTS` | xem mục Web SSH |

Cookie phiên: `HttpOnly`, `Secure` (khi HTTPS, tên `__Host-flarearc`), `SameSite=Lax`, chỉ chứa session ID ngẫu nhiên.

### 4. Chạy bằng Docker

```bash
docker compose up -d --build
```

Container nghe cổng 8080 và được publish ở `127.0.0.1:8080`. Đặt `cloudflared` hoặc reverse proxy HTTPS phía trước; origin không được mở trực tiếp ra Internet. Image runtime chỉ có binary và thư mục `site`, chạy bằng user không phải root, filesystem chỉ đọc.

### 5. Chạy native

Yêu cầu: Rust stable (có target `wasm32-unknown-unknown`), `cargo-leptos`, `wasm-bindgen-cli` đúng bản trong `Cargo.lock` (0.2.130), Node.js LTS, `binaryen`.

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm ci
npm run build:assets          # Tailwind, bundle xterm.js, font, public/vendor/xterm.css
cargo leptos watch            # phát triển
cargo leptos build --release  # bản production vào target/
```

Chạy bản release: đặt `LEPTOS_OUTPUT_NAME=flarearc LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_PKG_DIR=pkg LEPTOS_ENV=PROD` rồi `./target/release/flarearc`.

Kiểm thử: `cargo test --locked --no-default-features --features ssr`.

## Web SSH

Terminal dùng xterm.js, Axum WebSocket và `russh`. Nó **mặc định tắt**. Trình duyệt chỉ gửi *id đích*, không bao giờ gửi tên host. Operator khai báo đích trong `.env`:

```dotenv
# <cloudflare_account_id>@<host-hoặc-ip>:<port>, cách nhau bằng dấu chấm phẩy
SSH_ALLOWED_TARGETS=0123456789abcdef0123456789abcdef@192.168.1.20:22
SSH_KNOWN_HOSTS=/run/known_hosts
```

- Mỗi đích gắn với một account Cloudflare; chỉ session đã được cấp account đó mới thấy.
- Server resolve host một lần, từ chối loopback, link-local (gồm 169.254.169.254), multicast, unspecified, rồi kết nối đúng địa chỉ đã kiểm tra (chống DNS rebinding). Dải mạng riêng (LAN, VPN) được phép vì do operator liệt kê.
- Host key: nếu có trong `SSH_KNOWN_HOSTS` thì phải khớp (key đổi thì bị từ chối). Host chưa biết: giao diện hiển thị fingerprint SHA256 để bạn xác nhận với nguồn tin cậy, và chỉ ghim cho kết nối đó. Không có chế độ chấp nhận mọi key.
- Mật khẩu và private key đi qua WebSocket (WSS ở production) tới server, được dùng một lần rồi xóa khỏi bộ nhớ; không ghi log, không lưu. Output của terminal không được ghi lại.
- Giới hạn: 3 terminal mỗi session, 8 terminal toàn server, 30 phút không hoạt động, 8 giờ mỗi phiên.
- **OAuth token của Cloudflare không phải credential SSH và không tạo đường mạng.** Backend phải tự tới được đích (LAN, VPN, hoặc một `cloudflared access tcp` chạy sẵn trên đường đi và được liệt kê làm đích). Với hostname SSH công khai qua Access, hãy tạo Application loại **SSH** và dùng nút *Open browser SSH* (Cloudflare Browser SSH); đó là đường dùng đúng khi backend không có đường mạng.

## Bảo mật

- Mọi server function kiểm tra: session hợp lệ, CSRF token của session, và account nằm trong grant. Zone được xác minh thuộc account qua Cloudflare trước mỗi thao tác ghi.
- Mọi request ghi và WebSocket phải có `Origin` đúng `APP_ORIGIN`.
- Tunnel token chỉ được lấy khi bấm *Reveal token* hoặc *Copy*, trả về đúng người gọi, không nằm trong HTML SSR và không được cache (`Cache-Control: private, no-store`).
- CSP có nonce theo request, `frame-ancestors 'none'`, `X-Content-Type-Options`, `Referrer-Policy`.
- Logout gọi `/oauth2/revoke` cho access và refresh token, đóng các terminal đang mở, xóa phiên. Nếu revoke thất bại, phiên vẫn bị xóa tại server và bạn được hướng dẫn gỡ quyền trong *Manage OAuth authorizations*.
- Restart server xóa mọi phiên nhưng **không** thu hồi token tại Cloudflare.
- Người vận hành server có thể dùng token trong phạm vi grant khi bạn đang kết nối. Tự host nếu điều đó không chấp nhận được.

## Giới hạn đã biết

- Cloudflare không có API xoay tunnel token. FlareArc không giả lập chức năng này.
- Browser RDP không được triển khai (tùy chọn theo spec).
- Quick Deploy không tự rollback. Nó dừng ở bước lỗi, giữ nguyên ID tài nguyên đã tạo, và chạy lại sẽ nhận ra các bước đã khớp.
- Tunnel quản lý cục bộ (local config) chỉ xem, đổi tên, xóa; không sửa ingress từ xa.
- Application loại SaaS, bookmark, infrastructure... chỉ đọc và xóa; sửa trong dashboard.

## Chế độ fixture (chỉ để xem giao diện khi phát triển)

Feature `dev-fixture` (không bao giờ nằm trong bản build thường) dựng một API Cloudflare giả cục bộ và route `/dev/login`. Chỉ chạy khi `FLAREARC_DEV_FIXTURE=1` và `APP_ORIGIN` là loopback. Không dùng cho production.

## Kiểm thử E2E dành cho chủ dự án

1. Đăng ký client, điền `.env`, mở app, cấp quyền. Thử từ chối consent, chọn account, đóng/mở trình duyệt, logout (kiểm tra authorization biến mất trong Cloudflare), restart server phải đăng nhập lại. Thử hai tài khoản trên hai trình duyệt.
2. Tạo tunnel thử, bấm *Reveal token*, chạy lệnh cài trên máy thử, xem connector. Thêm/sửa/xóa route và private route, đối chiếu dashboard.
3. Tạo Application và Policy, thử người được phép và người bị chặn; chạy Quick Deploy với dịch vụ có bảo vệ.
4. Tạo/sửa/xóa DNS record và Redirect Rule thử, mở URL thật kiểm tra status, path, query.
5. Khai báo một đích SSH, kết nối, đổi kích thước cửa sổ, ngắt; thử host key lạ và key đã đổi.

## Giấy phép

Xem `LICENSE`.

# FlareArc

**Connect. Control. Simplify.**

FlareArc là một web app để quản lý hạ tầng Cloudflare từ một giao diện: Tunnel và connector, published hostname, private route, Access Applications và Policies, DNS, Single Redirect, Quick Deploy và terminal SSH trong trình duyệt.

- Rust + Leptos 0.8 + Axum 0.8, SSR và hydrate bằng WebAssembly.
- Đăng nhập duy nhất bằng Cloudflare OAuth 2.0 (Authorization Code, PKCE S256, `client_secret_basic`).
- Token và session chỉ nằm trong RAM của server. Không database, không Redis, không lưu token vào cookie, đĩa hay localStorage.
- Không có form nhập API Token, không có biến `CF_API_TOKEN` hay `CF_ACCOUNT_ID` toàn cục.

## Chức năng

Chọn account ở góc trên bên trái; mọi màn hình làm việc trên account đó. Tất cả dữ liệu lấy trực tiếp từ Cloudflare, thay đổi chỉ được báo thành công sau khi Cloudflare xác nhận.

| Màn hình | Bạn làm được gì |
|---|---|
| **Overview** | Trạng thái kết nối, số tunnel (và bao nhiêu đang healthy), ứng dụng Access, policy, zone; lối tắt tạo mới. Một module lỗi chỉ hiện lỗi ở khung của nó. |
| **Tunnels** | Xem, tìm, tạo, đổi tên, xóa tunnel (hiện trước các hostname, private route, connector sẽ bị ảnh hưởng). Tab **Install**: lệnh cài `cloudflared` cho Debian/Ubuntu, RHEL/Fedora, Windows, macOS, Docker, Docker Compose, chọn kiến trúc CPU, hiện hoặc copy token khi bạn yêu cầu. **Published routes**: thêm, sửa, xóa, đổi thứ tự hostname → origin (HTTP, HTTPS, SSH, RDP, TCP, VNC), tùy chọn origin nâng cao, xem cấu hình thô, tự tạo CNAME proxied. **Connectors**, **Diagnose**, **Manage**. Tab **Private routes**: CIDR và virtual network. |
| **Quick Deploy** | Một form: chọn hoặc tạo tunnel, nhập hostname và origin, tùy chọn bảo vệ bằng Access. Thứ tự luôn là tunnel → Access → route → DNS, nên dịch vụ được bảo vệ không bao giờ public trước khi có Access. Có bước kiểm tra trước và báo cáo từng bước. |
| **Remote Access** | Cấu hình RDP, SSH và VNC cho Windows, Linux hoặc macOS bằng một form. Hỗ trợ browser/native, preview chỉ đọc, tạo Access trước khi publish, hướng dẫn connector/client, nhận diện cấu hình hiện có, chẩn đoán và gỡ an toàn. |
| **MCP Server** | Kết nối Claude Code, Cursor, OpenCode, Codex, VS Code/GitHub Copilot, Claude Desktop và MCP client tương thích qua Streamable HTTP. OAuth DCR + PKCE, grant theo account/zone/tool, read-only mặc định và plan/approval/apply cho thay đổi. |
| **SSH** | Terminal trong trình duyệt tới các đích operator đã cho phép; hoặc mở Browser SSH của Cloudflare. |
| **Applications** | Access Applications (web, SSH, VNC trong trình duyệt): hostname/đường dẫn, thời hạn phiên, identity provider, App Launcher, gắn policy dùng chung theo thứ tự và policy riêng của app. |
| **Policies** | Policy dùng chung: Allow, Block, Bypass, Service Auth với Include, Require, Exclude (email, domain email, group, service token, IP, quốc gia). Rule lạ được giữ nguyên. Policy cho phép mọi người hoặc bypass đòi bạn xác nhận. |
| **DNS** | A, AAAA, CNAME, TXT, MX, SRV, CAA, NS: tìm, lọc, phân trang, thêm, sửa, xóa đúng bản ghi bạn chọn. CNAME trỏ tới tunnel được nhận diện. |
| **Rules** | Single Redirect: form đơn giản (host, path, đích, giữ path và query, 301/302/307/308) có xem trước và cảnh báo vòng lặp, hoặc chế độ expression; bật/tắt, đổi thứ tự, xóa. |
| **Settings** | Account và quyền đang được cấp, làm mới, ngắt kết nối và thu hồi token, đường dẫn tới Manage OAuth authorizations. |

### Tự tìm zone (Automatic Zone Detection)

Khi bạn nhập hostname ở Published route, Quick Deploy, DNS, Access Application hay Redirect, FlareArc tự tìm zone trong account hiện tại và hiện ngay dưới ô nhập. Bạn không cần nhập Zone ID.

- `ssh.home.example.com` chọn `home.example.com` nếu account có zone đó, ngược lại chọn `example.com`. `badexample.com` không thuộc `example.com`.
- Hỗ trợ chữ hoa, dấu chấm cuối, tên miền quốc tế (IDN), wildcard `*.example.com`; từ chối IP và URL sai.
- Nếu có nhiều zone phù hợp thì bạn chọn lại được; nếu không có zone nào thì hiện hướng dẫn kiểm tra account hoặc quyền, và không có gì được tạo.
- Chỉ đọc: gõ hostname không tạo thay đổi nào. Khi bấm lưu, server kiểm tra lại zone thuộc account của bạn.

### Kiểm tra quyền trước khi làm (Permission Preflight)

Trước khi Deploy (và khi bấm **Run checks**), FlareArc kiểm tra: phiên đăng nhập, account, zone, quyền ghi cho tunnel, DNS và Access, trạng thái tunnel, route trùng, bản ghi DNS xung đột, Access đã phủ hostname chưa. Mỗi mục là một trong: **Ready**, **Read only**, **Write not verified**, **Missing permission**, **Conflict**, **Not found**, **Session ended**, **Rate limited**, **Unavailable**, **Not required**.

- Chỉ đọc, không tạo thử tài nguyên nào. Đây là ảnh chụp tại thời điểm kiểm tra, không đảm bảo thao tác ghi sau đó chắc chắn thành công.
- Quyền chỉ đọc không được coi là quyền ghi. Nếu Cloudflare không liệt kê scope, mục đó là **Write not verified** và không chặn bạn tiếp tục.
- Conflict, thiếu quyền, hết phiên chặn Deploy; lỗi mạng hoặc rate limit chỉ cảnh báo.

### Chẩn đoán kết nối (Connection Diagnostics)

Trong chi tiết tunnel có tab **Diagnose** (kiểm tra cả tunnel), và mỗi route có nút **Diagnose** (kiểm tra một hostname từ đầu đến cuối). Kết quả theo từng lớp, có thời gian và gợi ý: **Cloudflare API**, **Tunnel và connector**, **Route (ingress)**, **DNS**, **HTTPS**, **Origin**. Mỗi bước là OK, Warning, Failed, Skipped hoặc Unknown.

- Tunnel online không có nghĩa dịch vụ online: hai kết quả được báo riêng. Hostname được Access bảo vệ trả 401/403 hoặc chuyển hướng tới trang đăng nhập cũng không bị báo là hỏng.
- HTTPS chỉ được thử với hostname mà dữ liệu Cloudflare chứng minh là CNAME proxied của chính tunnel đó và phân giải ra địa chỉ công khai. Kết nối vào đúng IP đã kiểm tra, chứng chỉ được xác minh, không theo redirect, không gửi cookie hay token, đọc tối đa 16 KiB, timeout ngắn.
- Origin chỉ được thử TCP khi operator đã liệt kê đúng account, host và port trong `SSH_ALLOWED_TARGETS`. Ngoài đó là **Not testable from FlareArc**, vì origin thường chỉ `cloudflared` mới tới được.
- Mỗi phiên chạy một lần kiểm tra tại một thời điểm; kiểm tra dừng khi bạn đăng xuất.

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
| Remote Access published RDP/SSH/VNC | Cloudflare Tunnel Read / Write, Zone Read, DNS Read / Write, Access: Apps and Policies Read / Write, Access: Organizations, Identity Providers, and Groups Read |
| Remote Access Browser RDP | Cloudflare One Networks Read / Write và Zero Trust Read / Write cho Infrastructure Targets cùng Gateway Rules |

Remote Access dùng chính OAuth grant của phiên. Sau khi thêm các permission trên vào OAuth client, người dùng hiện tại cần **Disconnect** rồi kết nối lại để consent grant mới. Lấy scope ID thật từ `GET /oauth/scopes` và lưu chúng trong `CF_OAUTH_SCOPES`; không dùng tên permission làm scope ID nếu Cloudflare trả ID khác.

### Remote Access: connector, client và giới hạn

- Nếu tunnel chưa có connector, mở **Manage → Install the connector**, chọn OS/CPU rồi Reveal/Copy lệnh. Token chỉ được lấy theo yêu cầu, không đi qua SSR HTML, log hoặc cache; lệnh phải chạy trên máy có thể truy cập dịch vụ RDP/SSH/VNC.
- Browser RDP cần Windows, IPv4 LAN thật, VNET/private route, Infrastructure Target và có thể cần Gateway Network rule toàn account (FlareArc luôn preview và yêu cầu xác nhận). Browser SSH/VNC dùng renderer và đăng nhập Access của Cloudflare.
- Native RDP/SSH/VNC cần `cloudflared` trên máy client; FlareArc sinh lệnh loopback/ProxyCommand nhưng không thu thập credential hệ điều hành.
- `Configured` chỉ xác nhận cấu hình Cloudflare đã được đọc lại; tunnel healthy không chứng minh dịch vụ từ xa đang online. Dùng **Recheck** và thử **Connect** để kiểm tra end-to-end.
- Cấu hình nhận diện nhưng không có marker ownership chỉ được hiển thị độc lập; FlareArc không tự sửa hoặc xóa. Khi gỡ thiết bị do FlareArc quản lý, tunnel/connector, VNET, private route, Infrastructure Target và Gateway rule dùng chung được giữ lại mặc định.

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
| `MCP_ENABLED` | `false` mặc định. Đặt `true` ở cấp operator để bật metadata, OAuth và Streamable HTTP tại `${APP_ORIGIN}/mcp`. |
| `SSH_ALLOWED_TARGETS`, `SSH_KNOWN_HOSTS` | xem mục Web SSH |

Cookie phiên: `HttpOnly`, `Secure` (khi HTTPS, tên `__Host-flarearc`), `SameSite=Lax`, chỉ chứa session ID ngẫu nhiên.

### Kết nối MCP client

Sau khi đặt `MCP_ENABLED=true`, đăng nhập FlareArc và mở `/mcp-server`. UI tự sinh endpoint từ `APP_ORIGIN`, không chứa secret. Ví dụ dưới đây dùng `https://flarearc.example.com/mcp`; thay bằng endpoint hiển thị trong instance của bạn.

```bash
# Claude Code
claude mcp add --transport http --scope user flarearc https://flarearc.example.com/mcp

# OpenCode
opencode mcp add flarearc --url https://flarearc.example.com/mcp
opencode mcp auth flarearc

# Codex
codex mcp add flarearc --url https://flarearc.example.com/mcp
codex mcp login flarearc
```

Cursor dùng `mcpServers.flarearc.url`; VS Code/GitHub Copilot dùng `servers.flarearc` với `type: "http"`; Claude Desktop/web dùng **Settings → Connectors → Add custom connector**, không dùng cấu hình stdio để giả remote connector. OpenCode V2 dùng `mcp.servers.flarearc` với `type: "remote"`. Các snippet đầy đủ và nút sao chép nằm trong tab Integrations.

Mọi client hoàn tất OAuth trong browser. Người dùng chọn đúng account, zone, nhóm quyền, chế độ read-only/approval và thời hạn. Discovery được công bố tại `/.well-known/oauth-protected-resource/mcp` và `/.well-known/oauth-authorization-server`; token MCP không phải Cloudflare token. Thu hồi quyền trong tab Agents. Grant, approval và activity chỉ nằm trong RAM nên mất khi server restart. Khả năng tương thích từng phiên bản client cần được xác minh bằng E2E trên deployment HTTPS thực tế; repository không tuyên bố client đã được smoke-test chỉ từ build/unit test.

### 4. Chạy bằng Docker

```bash
docker compose up -d --build
```

Container nghe cổng 8080 và được publish ở cổng `3334`. Đặt `cloudflared` hoặc reverse proxy HTTPS phía trước; origin không được mở trực tiếp ra Internet. Image runtime chỉ có binary và thư mục `site`, chạy bằng user không phải root, filesystem chỉ đọc.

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
- MCP dùng public-client OAuth Authorization Code + PKCE S256 và Dynamic Client Registration giới hạn. Access/refresh token ngẫu nhiên chỉ lưu dạng SHA-256 trong RAM, refresh token xoay một lần; replay sẽ thu hồi cả grant. MCP không nhận Cloudflare credential và hoạt động MCP không kéo dài idle TTL của phiên web sở hữu.
- Mutation MCP luôn dùng immutable plan có TTL, phê duyệt bằng web session + CSRF + Origin và apply một lần. Grant bị giới hạn theo account, zone, nhóm tool và thời hạn 1/8/24 giờ; phiên Cloudflare sở hữu hết hạn thì MCP dừng theo.
- Tunnel token chỉ được lấy khi bấm *Reveal token* hoặc *Copy*, trả về đúng người gọi, không nằm trong HTML SSR và không được cache (`Cache-Control: private, no-store`).
- CSP có nonce theo request, `frame-ancestors 'none'`, `X-Content-Type-Options`, `Referrer-Policy`.
- Logout gọi `/oauth2/revoke` cho access và refresh token, đóng các terminal đang mở, xóa phiên. Nếu revoke thất bại, phiên vẫn bị xóa tại server và bạn được hướng dẫn gỡ quyền trong *Manage OAuth authorizations*.
- Restart server xóa mọi phiên nhưng **không** thu hồi token tại Cloudflare.
- Người vận hành server có thể dùng token trong phạm vi grant khi bạn đang kết nối. Tự host nếu điều đó không chấp nhận được.

## Giới hạn đã biết

- Cloudflare không có API xoay tunnel token. FlareArc không giả lập chức năng này.
- Browser RDP không được triển khai (tùy chọn theo spec).
- Chẩn đoán không chạm mạng nội bộ của bạn: nó chạy từ máy chủ FlareArc, nên lỗi mạng giữa `cloudflared` và origin không thấy được.
- Chưa có Live Tunnel Logs, Temporary Routes, Webhook Inspector và CLI.
- Quick Deploy không tự rollback. Nó dừng ở bước lỗi, giữ nguyên ID tài nguyên đã tạo, và chạy lại sẽ nhận ra các bước đã khớp.
- Tunnel quản lý cục bộ (local config) chỉ xem, đổi tên, xóa; không sửa ingress từ xa.
- Application loại SaaS, bookmark, infrastructure... chỉ đọc và xóa; sửa trong dashboard.

## Kiểm thử E2E dành cho chủ dự án

1. Đăng ký client, điền `.env`, mở app, cấp quyền. Thử từ chối consent, chọn account, đóng/mở trình duyệt, logout (kiểm tra authorization biến mất trong Cloudflare), restart server phải đăng nhập lại. Thử hai tài khoản trên hai trình duyệt.
2. Tạo tunnel thử, bấm *Reveal token*, chạy lệnh cài trên máy thử, xem connector. Thêm/sửa/xóa route và private route, đối chiếu dashboard.
3. Tạo Application và Policy, thử người được phép và người bị chặn; chạy Quick Deploy với dịch vụ có bảo vệ.
4. Tạo/sửa/xóa DNS record và Redirect Rule thử, mở URL thật kiểm tra status, path, query.
5. Nhập hostname ở Quick Deploy, kiểm tra zone tự nhận đúng, bấm **Run checks**, rồi dùng **Diagnose** trên một route thật (thử cả hostname có Access và không có).
6. Khai báo một đích SSH, kết nối, đổi kích thước cửa sổ, ngắt; thử host key lạ và key đã đổi.

## Giấy phép

Xem [LICENSE](../LICENSE).

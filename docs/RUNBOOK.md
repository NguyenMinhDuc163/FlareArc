# Runbook: setup, deploy và sửa lỗi

Tài liệu này là bản tóm tắt để làm lại từ đầu hoặc dựng cho dự án khác. Chi tiết từng phần nằm ở [README.vi.md](README.vi.md) và [BUILD.md](BUILD.md).

## 1. Tổng quan luồng

```
Trình duyệt → Cloudflare (HTTPS) → Cloudflare Tunnel (cloudflared) → http://localhost:<cổng host> → container FlareArc
```

- App chạy HTTP thường. HTTPS do Cloudflare đảm nhiệm.
- Token Cloudflare chỉ nằm trong RAM của server, không có database.
- Cấu hình nằm trong `.env`. File này không được commit.

## 2. Tạo lại `.env`

Bắt đầu từ file mẫu, không viết đè `.env` đang dùng:

```bash
cp .env.example .env
chmod 600 .env
```

### 2.1. Tạo Cloudflare OAuth client

Dashboard → **Manage Account → OAuth clients → Create client**. Tài khoản cần vai trò Super Administrator, Administrator hoặc OAuth Client Write.

| Mục | Giá trị |
| --- | --- |
| Response type | `code` |
| Grant types | Authorization Code, Refresh Token |
| Token authentication | `client_secret_basic` |
| Redirect URL | `https://<domain>/auth/callback` |

Sau khi tạo:

| Biến `.env` | Lấy ở đâu |
| --- | --- |
| `CF_OAUTH_CLIENT_ID` | Trang chi tiết OAuth client |
| `CF_OAUTH_CLIENT_SECRET` | Cloudflare chỉ hiện khi tạo hoặc rotate secret; lưu ngay vào password manager |
| `CF_OAUTH_REDIRECT_URI` | Chính xác bằng Redirect URL đã đăng ký |
| `CF_OAUTH_SCOPES` | Các scope ID của client, nối bằng một dấu cách |
| `CF_OAUTH_OPTIONAL_SCOPES` | Scope nhạy cảm chỉ xin khi bật tính năng; R2 Cloud dùng `account-api-tokens.write` |

Nếu mất Client Secret, dùng **Rotate secret** trong OAuth client rồi cập nhật `.env`. Không cần tạo client mới.

Account ID nằm trong URL Dashboard sau khi chọn account và trong trang Account Overview. OAuth client mới là private, chỉ thành viên account tạo client sử dụng được; nếu cho tài khoản Cloudflare bên ngoài dùng, cần hoàn tất xác minh domain rồi chuyển client sang public.

### 2.2. Lấy scope ID

Không tự đoán scope ID từ tên permission. Tạo một API token tạm thời tại **My Profile → API Tokens**, rồi chạy:

```bash
export API_TOKEN='<temporary-api-token>'
curl -sS https://api.cloudflare.com/client/v4/oauth/scopes \
  -H "Authorization: Bearer $API_TOKEN"
unset API_TOKEN
```

Endpoint liệt kê scope chỉ cần một API token hợp lệ. Nếu muốn đọc lại chi tiết OAuth client bằng API, token cần quyền **OAuth Client Read**:

```text
GET /accounts/<account_id>/oauth_clients/<client_id>
```

Lấy mảng `scopes` trong phản hồi và đặt các quyền thông thường vào `CF_OAUTH_SCOPES`. Đặt `account-api-tokens.write` vào `CF_OAUTH_OPTIONAL_SCOPES` để đăng nhập thường không yêu cầu quyền nhạy cảm. `offline_access` được ứng dụng tự thêm.

Chọn permission theo chức năng thực sự sử dụng:

| Chức năng | Permission cần có |
| --- | --- |
| Zone | Zone Read |
| Tunnel và connector | Cloudflare Tunnel Read / Write |
| Private route, virtual network | Cloudflare One Networks Read / Write |
| Access application và policy | Access: Apps and Policies Read / Write |
| Access identity provider, group | Access: Organizations, Identity Providers, and Groups Read |
| Access service token | Access: Service Tokens Read |
| DNS | DNS Read / Write |
| Single Redirects | Dynamic URL Redirects Read / Write |
| Remote Access RDP/SSH/VNC | Tunnel Read / Write, Zone Read, DNS Read / Write và các quyền Access ở trên |
| Browser RDP | Thêm Cloudflare One Networks Read / Write và Zero Trust Read / Write |
| R2 Cloud: bucket và cấu hình | R2 Storage Read / Write |
| R2 Cloud: truyền trực tiếp và API Access | `CF_OAUTH_OPTIONAL_SCOPES=account-api-tokens.write` và role cho phép tạo account-owned token |

Quyền thông thường thay đổi thì người dùng cần **Disconnect** rồi kết nối lại. Quyền tùy chọn R2 Cloud được xin riêng khi người dùng nhấn **Bật R2 Cloud**.

Drive không cần biến môi trường riêng. `APP_ORIGIN` được dùng để tạo quy tắc CORS chính xác cho upload/download trực tiếp. R2 phải được bật trên tài khoản; credential S3 tạm của Drive chỉ tồn tại trong RAM và mất khi server restart. Credential tích hợp do người dùng chủ động tạo tiếp tục tồn tại tại Cloudflare đến khi hết hạn hoặc bị thu hồi.

### 2.3. Biến bắt buộc

| Biến | Cách đặt |
| --- | --- |
| `APP_ORIGIN` | Origin public, ví dụ `https://flarearc.example.com`; không có path hoặc dấu `/` cuối |
| `CF_OAUTH_REDIRECT_URI` | Luôn bằng `${APP_ORIGIN}/auth/callback` |
| `CF_OAUTH_CLIENT_ID` | Lấy từ OAuth client |
| `CF_OAUTH_CLIENT_SECRET` | Lấy khi tạo hoặc rotate secret |
| `CF_OAUTH_SCOPES` | Danh sách scope ID, cách nhau bằng dấu cách |

Production bắt buộc dùng HTTPS. HTTP chỉ được chấp nhận với `localhost` hoặc `127.0.0.1` khi phát triển.

### 2.4. Biến tùy chọn

| Biến | Mặc định / cách đặt |
| --- | --- |
| `LEPTOS_SITE_ADDR` | `0.0.0.0:8080`; native local có thể dùng `127.0.0.1:3333` |
| `SESSION_IDLE_HOURS` | `24`; số nguyên từ 1 đến 720 |
| `SESSION_ABSOLUTE_HOURS` | `168`; số nguyên từ 1 đến 720 |
| `MCP_ENABLED` | `false`; đặt `true` để bật MCP và khởi động lại app |
| `SSH_ALLOWED_TARGETS` | `<account_id>@<host>:<port>`, nhiều đích cách nhau bằng `;`; để trống thì tắt Web SSH |
| `SSH_KNOWN_HOSTS` | Đường dẫn file OpenSSH `known_hosts`; Docker cần mount file này read-only |
| `RUST_LOG` | `info,flarearc=info` |

Các biến Leptos dưới đây giữ nguyên như `.env.example` khi chạy native. Docker image đã đặt giá trị phù hợp và `docker-compose.yml` ghi đè `LEPTOS_SITE_ROOT=/app/site`:

```dotenv
LEPTOS_OUTPUT_NAME=flarearc
LEPTOS_SITE_ROOT=target/site
LEPTOS_SITE_PKG_DIR=pkg
LEPTOS_ENV=PROD
LEPTOS_HASH_FILES=true
LEPTOS_HASH_FILE_NAME=hash.txt
```

### 2.5. Thông tin cần lưu để khôi phục

Lưu trong password manager hoặc secret manager, không ghi giá trị thật vào repository:

- Domain public và `APP_ORIGIN`.
- Cloudflare account ID.
- OAuth client ID và client secret.
- Danh sách scope ID đang dùng.
- Vị trí file `known_hosts` nếu bật Web SSH.
- Docker Hub account và nơi lưu GitHub Actions secrets.

Sau khi tạo `.env`, liệt kê tên biến mà không in giá trị:

```bash
sed -n 's/=.*$/=<set>/p' .env
```

## 3. Cloudflare Tunnel

Tunnel trỏ hostname về cổng host của app (`http://localhost:3333` khi chạy native, `http://localhost:3334` khi chạy Docker). Đổi cổng thì phải đổi cả ở tunnel.

## 4. Chạy

Dev (tự build lại khi lưu file):

```bash
export PATH=$HOME/.cargo/bin:$PATH
cargo leptos watch
```

Native release:

```bash
npm run build:assets && cargo leptos build --release
./target/release/flarearc
```

Docker (image từ Docker Hub):

```bash
docker compose pull && docker compose up -d
```

Compose map `3334:8080`. Mở cổng cho cả mạng, nên chỉ cho các máy tin cậy truy cập (firewall).

## 5. CI/CD (GitHub Actions)

### Build và test

File `.github/workflows/ci.yml`:

- Secrets cần có: `DOCKERHUB_USERNAME`, `DOCKERHUB_TOKEN`.
- Version là `FLAREARC_VERSION` trong khối `env:` đầu `ci.yml`. Anh sửa tay số này khi muốn đổi bản phát hành; không tự tăng và không cần sửa Compose đang dùng `latest`.
- Image được push với đúng hai tag `<FLAREARC_VERSION>` và `latest`; UI dùng cùng version lúc biên dịch.
- `CI_BUILD_ENABLED="true"` bật build/push Docker image; `"false"` bỏ qua.
- `CI_TEST_ENABLED="true"` bật fmt, unit test và kiểm tra WASM; `"false"` bỏ qua. Test được bật mà thất bại sẽ chặn publish.
- `CI_RELEASE_ENABLED="true"` bật đóng gói và đăng GitHub Release; `"false"` bỏ qua. Nếu bật cùng Docker, chỉ build SSR/WASM một lần.
- Backend build với `lto = "off"`, `codegen-units = 16` để nhanh hơn. WASM giữ `opt-level = "z"`, LTO đầy đủ.
- Chạy local trước khi push để khỏi fail CI: `cargo fmt --all -- --check`.

### GitHub Release

Không còn workflow release riêng. Trong `.github/workflows/ci.yml`, đặt `FLAREARC_VERSION` bằng số anh muốn (ví dụ `1.0.1`) và đổi `CI_RELEASE_ENABLED` thành `"true"`, rồi push `main` hoặc chạy workflow tay. CI đăng release `v1.0.1` kèm archive Linux AMD64 và SHA-256 từ cùng artifact với Docker; không cần push tag thủ công. Release-only được hỗ trợ khi tắt `CI_BUILD_ENABLED`.

Tag có sẵn ở commit khác sẽ bị từ chối, không tự tăng version hoặc chuyển tag. Nếu chạy lại cùng commit, release assets được cập nhật. Xem [BUILD.md](BUILD.md#ci-version-docker-và-github-release) để biết các tổ hợp switch.

## 6. Dùng cho dự án khác

1. Copy `Dockerfile.ci`, `.github/workflows/ci.yml`, các script validate/publish release trong `scripts/`, `docker-compose.yml`, `.env.example`.
2. Đổi `IMAGE`, `FLAREARC_VERSION` và các switch trong `ci.yml`; đổi tên repository image trong compose nếu cần.
3. Đổi `LEPTOS_OUTPUT_NAME` cho đúng tên crate.
4. Tạo OAuth client mới, redirect URL theo domain mới, điền `.env`.
5. Tạo secrets Docker Hub trong repo mới.
6. Trỏ Cloudflare Tunnel về cổng host mới.

## 7. Lỗi đã gặp và cách xử lý

| Triệu chứng | Nguyên nhân | Cách xử lý |
| --- | --- | --- |
| Console: `... is not a function` hoặc `LinkError ... function import requires a callable` | File JS và WASM thuộc hai bản build khác nhau (do cache) | Giữ `hash-files = true` và `LEPTOS_HASH_FILES=true`. Không tắt khi dev. Purge cache Cloudflare |
| Bấm nút không phản hồi | WASM không khởi tạo được nên không có handler | Xem lỗi Console. Thường là lỗi ở dòng trên |
| Trang hiện chữ trần, mất CSS, `/app.css` và `/pkg/*` trả 404 trong Docker | `env_file: .env` ghi đè `LEPTOS_SITE_ROOT` của image bằng `target/site` | Compose đặt `LEPTOS_SITE_ROOT: /app/site` trong `environment:` |
| Nhấn Connect ra "Page not found" | Router client bắt link `/auth/login` | Link đó phải có `rel="external"` |
| Console chặn `beacon.min.js` của cloudflareinsights | Cloudflare tự chèn Web Analytics, bị CSP chặn | Vô hại. Tắt Web Analytics auto-inject nếu muốn hết lỗi |
| Console chặn `wss://...:3001/live_reload` | Live reload của `cargo leptos watch` không đi qua tunnel | Chỉ có khi dev. Test dev tại `localhost` |
| `cargo fmt --check` fail trên CI | Chưa format | `cargo fmt --all` rồi commit |
| Public không giống localhost | Cloudflare cache theo đuôi file, hoặc Rocket Loader | Purge Everything. Tắt Rocket Loader. Test bằng localhost trước |

### Cache và deploy

- File `/pkg/*` có hash trong tên, nên bản mới luôn có URL mới.
- `app.css`, `/vendor`, `/js` gắn `?v=<hash nội dung>` (xem `src/assets.rs`), nên đổi nội dung thì URL đổi.
- HTML trả `Cache-Control: private, no-store`.
- Nếu vẫn thấy UI cũ sau khi deploy: Purge Everything trên Cloudflare, rồi Ctrl+Shift+R.

## 8. Kiểm tra nhanh sau khi deploy

```bash
curl -s -o /dev/null -w "%{http_code}\n" http://localhost:3334/login
curl -s -o /dev/null -w "%{http_code}\n" http://localhost:3334/app.css
curl -s http://localhost:3334/login | grep -o '/pkg/[^"]*' | sort -u
```

Hai lệnh đầu phải trả `200`; lệnh cuối phải liệt kê các file `/pkg/` có hash trong tên. Sau đó mở URL public, F12 → Console không được có lỗi đỏ ngoài hai lỗi vô hại ở mục 7.

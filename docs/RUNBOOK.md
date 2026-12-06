# Runbook: triển khai, cập nhật và khắc phục lỗi

[Tính năng và cách dùng](FEATURES.md) · [OAuth/cấu hình](README.vi.md) · [Build/CI](BUILD.md) · [Workers Studio](WORKERS-STUDIO.md)

## 1. Mô hình vận hành

```text
Browser → HTTPS reverse proxy / Cloudflare Tunnel → HTTP FlareArc → Cloudflare APIs
Browser / ứng dụng ngoài → R2 / Worker / Gateway theo credential và CORS riêng
```

FlareArc là control plane, không cần database ứng dụng hay Redis. HTTPS public có thể do reverse proxy hoặc Tunnel cung cấp. OAuth callback phải về đúng instance, không cache HTML/auth/API hoặc sửa Origin của request.

| Dữ liệu | Nơi giữ | Khi FlareArc restart |
| --- | --- | --- |
| Worker/Pages deployment, D1/R2 data, DNS, routes, cron và Mail config | Cloudflare | Tiếp tục tồn tại/hoạt động theo provider |
| OAuth session, cache, transfer context, operation journal, MCP grants/approval | RAM server | Mất trạng thái local; đăng nhập lại và đọc lại provider trước khi retry |
| Draft source/pending edits Studio | Memory của tab browser | Không phải backup; export trước khi rời tab, logout hoặc cập nhật |
| OAuth client secret, origin/scopes, SSH allowlist/known_hosts | `.env`, file mount và secret manager của operator | Phải bảo quản để dựng lại instance |
| S3/SMTP/Gateway credential đã cấp cho ứng dụng ngoài | Provider và secret store của ứng dụng đó | Không bị thu hồi chỉ vì FlareArc restart/logout |

Không suy ra tác vụ Cloudflare đã bị hủy khi mất kết nối hoặc session. Worker/Pages versions, D1 import/restore và R2 multipart cần kiểm tra ID/trạng thái trước khi chạy lại.

## 2. Chuẩn bị cấu hình

Chỉ tạo `.env` khi setup instance mới; khi cập nhật, giữ file đang dùng và đối chiếu biến mới trong [`.env.example`](../.env.example) và [`.env.advanced.example`](../.env.advanced.example).

```bash
cp .env.example .env
chmod 600 .env
```

Cấu hình OAuth client, scope registry và consent theo [setup guide](README.vi.md#2-scopes). Các trường bắt buộc là `APP_ORIGIN`, `CF_OAUTH_REDIRECT_URI`, `CF_OAUTH_CLIENT_ID`, `CF_OAUTH_CLIENT_SECRET`, `CF_OAUTH_SCOPES`. Origin production dùng HTTPS; callback bằng origin + `/auth/callback` và khớp đăng ký client.

Các biến nâng cao có giá trị mặc định — không cần khai báo nếu mặc định phù hợp:

| Nhóm cấu hình | Quy tắc vận hành |
| --- | --- |
| `CF_OAUTH_SCOPES` | Scope thông thường đã đăng ký; thay scope cần reconnect |
| `CF_OAUTH_OPTIONAL_SCOPES` | Scope nhạy cảm chỉ xin qua luồng R2/Mail; ví dụ hiện tại `account_api_tokens:create` phải được registry/client hỗ trợ. Mặc định: trống |
| `CF_OAUTH_WORKERS_SCOPES` | Subset của base/optional cho Studio; để trống nếu base đã đủ, không thêm token-admin chỉ để upload Worker. Mặc định: trống |
| Session | Mặc định idle 24 giờ, absolute 168 giờ; restart không giữ session |
| MCP | `MCP_ENABLED=true` mặc định; đặt `false` nếu không muốn expose MCP transport |
| Web SSH | Allowlist theo account/host/port; mount `SSH_KNOWN_HOSTS` read-only, server có đường mạng tới đích. Mặc định: tắt |
| Logging | `RUST_LOG=info,flarearc=info` mặc định |

Xem [`.env.advanced.example`](../.env.advanced.example) để tra cứu đầy đủ các biến nâng cao và giá trị mặc định.

Sao lưu cấu hình bằng secret manager, gồm OAuth client secret, scope IDs, origin/callback, account ID và SSH host keys đã xác minh. Không lưu token, `.env` thật hoặc dữ liệu người dùng vào Git/log hỗ trợ. Backup dữ liệu D1/R2 là công việc riêng; sao lưu `.env` không sao lưu Cloudflare resources.

## 3. Khởi động và kiểm tra instance

```bash
docker compose pull
docker compose up -d
docker compose ps
docker compose logs --tail=100 flarearc
```

Compose ánh xạ **host 3334 → container 8080**, ghi đè `LEPTOS_SITE_ADDR=0.0.0.0:8080` và `LEPTOS_SITE_ROOT=/app/site`. Giữ các giá trị này khi dùng `.env` dành cho native. Hạn chế truy cập cổng HTTP theo mô hình mạng của instance.

Tunnel/proxy trên host trỏ về `http://127.0.0.1:3334`. Nếu cloudflared/proxy ở container khác, `localhost` là container đó: dùng tên service trên shared network hoặc địa chỉ host truy cập được. Native chạy ở cổng cấu hình trong `LEPTOS_SITE_ADDR`; xem [BUILD.md](BUILD.md).

Kiểm tra HTTP và version mà không thay đổi tài nguyên:

```bash
curl --fail --silent --show-error http://127.0.0.1:3334/healthz
curl --silent --output /dev/null --write-out '%{http_code}\n' http://127.0.0.1:3334/login
docker compose exec flarearc cat /app/VERSION
```

`/healthz` phản ánh tiến trình HTTP, không chứng minh OAuth/API/module đã sẵn sàng. `/login` phải trả 200. Image mới có `/app/VERSION`; image cũ có thể chưa có file. Đối chiếu version này với **Sidebar/Settings** và version CI dự định deploy. Nếu khác nhau, kiểm tra image container thực chạy và assets/cache trước khi đổi cấu hình.

Sau đó mở hostname HTTPS, login và kiểm tra account/zone picker. Settings không phải danh sách tất cả OAuth scopes; Studio có Inspect OAuth permissions riêng. Đăng nhập được không đồng nghĩa mọi sản phẩm Cloudflare đã được bật.

## 4. Cập nhật và rollback

Trước cập nhật, ghi lại image ID/digest hoặc tag version đang chạy, lưu cấu hình cần thiết và kết thúc/export các công việc chưa hoàn tất. `latest` là tag có thể thay đổi, không phải mốc rollback cố định.

```bash
docker compose images
docker compose pull
docker compose up -d
docker compose ps
docker compose logs --tail=100 flarearc
```

Compose dùng `pull_policy: if_not_present`, vì vậy phải pull chủ động để lấy `latest` mới. Sau khi recreate container, kiểm tra health, UI version và đăng nhập lại. Không copy binary hoặc WASM riêng lẻ vào container đang chạy.

Rollback: chọn tag version/digest **đã tồn tại và đã xác minh**, pin trường `image` của deployment/Compose đang dùng về bản đó, pull và recreate, rồi thực hiện cùng kiểm tra health/login/version. Không xóa `.env` hoặc host key mounts. Nếu quay lại dùng `latest`, đổi lại image và pull chủ động.

Rollback image không rollback schema/data D1, object R2, Worker traffic, DNS hay Mail config đã thay đổi. Khôi phục dữ liệu/provider cần thao tác riêng, đúng backup/bookmark/version và được review trước khi áp dụng.

## 5. Readiness theo module

Các kiểm tra dưới đây dành cho operator sau deploy; tài liệu không chứng nhận E2E trên account của bạn. Bắt đầu bằng read-only; mutation, gửi mail, restore hoặc request tới production chỉ thực hiện chủ động trên tài nguyên phù hợp.

| Module | Kiểm tra trước khi sử dụng |
| --- | --- |
| Tunnels / Publish | Account, connector health, origin truy cập được, DNS/Access đúng hostname |
| Pages | Danh sách project/deployment; repo/build settings đúng; tạo mới hiện dành cho Pages, Workers Builds có preflight riêng |
| Workers | Source/version/deployment đọc được; binding/secret đúng; public endpoint/cron được review, Logs chỉ bật khi cần |
| R2 Cloud | R2 đã bật; bucket list được; direct transfers có CORS đúng origin và credential còn hạn |
| Databases | Database/schema đọc được; import/export/backup/Time Travel/Gateway có quyền và trạng thái riêng |
| Mail | Zone đúng; Routing destination verified; Sending domain/DNS/plan đủ điều kiện; Routing và Sending là hai khả năng riêng |
| Remote Access / SSH | Connector và private routes/VNET/target đúng; máy đích thực hoạt động; native client hoặc browser policy phù hợp |
| Applications / Policies / DNS / Rules | Đúng zone/account, grant có read/write tương ứng, không ghi đè cấu hình dùng chung ngoài ý muốn |
| MCP | Feature enabled, owner session còn hiệu lực, grant/tool groups đúng; module trên web không đồng nghĩa có MCP tool |

Account không có zone vẫn dùng account-level Workers/R2/D1 nếu đủ quyền. Với Mail/domain/routes/DNS, phải có zone phù hợp. Chi phí, quota, product activation và eligibility do Cloudflare quản lý, không được suy ra từ login thành công.

## 6. Chẩn đoán lỗi

### Instance, OAuth và assets

| Triệu chứng | Kiểm tra / xử lý |
| --- | --- |
| OAuth callback lỗi hoặc vòng lặp login | Đối chiếu origin/callback chính xác, client secret, consent/scopes và HTTPS proxy; sau thay cấu hình restart/reconnect |
| 403 hoặc thiếu chức năng | Đọc thông báo module, grant/role/account/product eligibility; không coi permission error là danh sách rỗng |
| Mutation bị Origin/CSRF chặn | Public origin phải trùng `APP_ORIGIN`; tránh proxy rewrite Origin; không tắt validation |
| CSS hoặc `/pkg/*` 404 trong Docker | Container phải dùng `/app/site`; kiểm tra Compose overrides và bộ site assets cùng binary |
| `LinkError`, JS/WASM không khớp hoặc nút không phản hồi | Kiểm tra tải WASM/JS/CSP, deploy cùng bộ build, giữ hash assets; không chỉ thay một file |
| UI/version cũ sau deploy | Kiểm tra container image và `/app/VERSION`, sau đó hard refresh; kiểm tra proxy cache HTML/asset URLs cũ và purge đúng URL nếu cần |
| Live reload WebSocket lỗi | Chỉ liên quan dev; cấu hình proxy dev hoặc truy cập loopback, không dùng live reload làm health production |
| Web Analytics bị CSP chặn | Phân biệt script analytics được proxy chèn với app assets; không bỏ CSP để xử lý một script ngoài |
| Web SSH không kết nối | Allowlist account/host/port, known_hosts, firewall và đường mạng từ server; OAuth không phải SSH credential |

HTML dùng `Cache-Control: private, no-store`. `/pkg/*` dùng tên hash; CSS/vendor/JS có content-version URL theo asset helper. Proxy/CDN cần giữ cơ chế này, không ép cache HTML/auth/API. Chỉ purge theo phạm vi lỗi đã xác định; không mặc định xóa cache toàn zone.

### Cloudflare resources và tác vụ dở dang

| Triệu chứng | Cách tiếp tục |
| --- | --- |
| Pages tạo Worker/Git build bị chặn | Luồng tạo hiện hỗ trợ Pages; Worker Builds cần Worker tag/repo connection/build token theo preflight. Dùng Dashboard fallback, không tạo token trong form source |
| Worker source read-only | Review Git/provenance, assets/complex bindings/config, active split và latest version; không strip cấu hình để ép upload |
| Worker upload xong nhưng deploy/endpoint lỗi | Giữ version/script ID, đọc Deployments/Triggers; retry promote/config còn thiếu. Recover recent operations chỉ giữ journal RAM tối đa 30 phút |
| Tail không có log hoặc không hỗ trợ protocol | Kiểm tra Start, traffic, quyền/expiry; dùng Dashboard Real-time logs khi relay không hỗ trợ. Không có event không chứng minh không có lỗi |
| Analytics rỗng/chậm | Đối chiếu account/script/time range, scope, sampling/lag; không coi missing data là quota bằng 0 |
| R2 upload/download lỗi | Kiểm tra origin/CORS, credential expiry, bucket/jurisdiction và network browser→R2. Restart mất transfer context; đọc object/multipart trước khi retry |
| Không thấy R2 Trash | Trash chỉ cho managed Drive bucket có marker/metadata; ordinary bucket delete không tự có Trash |
| D1 import/export/restore gián đoạn | Giữ operation/bookmark ID, đọc provider status trước khi tạo lại; đừng chạy import/restore trùng khi chưa rõ kết quả |
| D1 app không kết nối được | D1 không phải TCP database/standard DATABASE_URL. Dùng hướng dẫn integration hoặc Gateway allowlist; kiểm tra key/backend policy và endpoint |
| Mail Routing hoạt động nhưng không gửi được | Kiểm tra Sending domain/DNS/plan/credential riêng; Routing không tự bật Sending, API accepted chưa chứng minh delivered |
| Mail credential creation bị từ chối | Kiểm tra optional consent, scope registry và account eligibility; dùng Dashboard nếu provider không cho OAuth client cấp token |
| Browser RDP configured nhưng không vào máy được | Kiểm tra IPv4 máy Windows, connector, private route/VNET, Infrastructure Target và Gateway/Access; configured không phải E2E verified |
| MCP bị từ chối hoặc grant mất | Kiểm tra `MCP_ENABLED`, owner session/expiry/account/zone/tool group; restart mất grants/approval, tạo lại qua UI |

Remote Access có thể tham chiếu tài nguyên dùng chung. Khi xóa cấu hình, review ownership và tài nguyên giữ lại; không xóa route/policy chung chỉ để xử lý một endpoint lỗi. Logs/redaction của Studio là best-effort; đọc và làm sạch trước khi chia sẻ.

## 7. Version, CI và GitHub Release

Nguồn cấu hình duy nhất là khối `env` đầu [ci.yml](../.github/workflows/ci.yml):

```yaml
env:
  FLAREARC_VERSION: "1.0.0"
  CI_BUILD_ENABLED: "true"
  CI_TEST_ENABLED: "false"
  CI_RELEASE_ENABLED: "false"
```

Sửa **tay** `FLAREARC_VERSION` khi muốn đổi bản, ví dụ `1.0.1`; không tự tăng. Build bật thì publish image `:<version>` và `:latest`. Release bật thì đăng GitHub Release `v<version>` cùng archive/checksum. Hai output dùng chung một lần build SSR/WASM; có thể bật release và tắt Docker. Test được bật mà lỗi sẽ chặn publish.

Push `main` hoặc workflow_dispatch chạy CI theo các switch; push chỉ sửa Markdown bị `paths-ignore` bỏ qua. Pull request không publish. Docker Hub cần `DOCKERHUB_USERNAME`/`DOCKERHUB_TOKEN`; release dùng quyền `contents: write` của job. Không cần tạo tag trước. Tag đã thuộc commit khác bị từ chối; đổi version thủ công thay vì chuyển tag.

Runtime `.env` không đổi version binary/WASM. `/app/VERSION` và `VERSION` trong archive là artifact được sinh, không phải file cấu hình. Xem [BUILD.md](BUILD.md#ci-version-docker-và-github-release) để biết ma trận switch và build local.

## 8. Checklist sau deploy và thông tin hỗ trợ

1. Container healthy, HTTPS/callback đúng, login mới thành công.
2. Sidebar/Settings và version image khớp bản dự định; assets JS/WASM/CSS tải đúng bộ build.
3. Đọc account/zone và tài nguyên của các module đang dùng; kiểm tra missing-permission/product-setup thật.
4. Nếu cần xác minh mutation, dùng tài nguyên thử được chọn chủ động, review tác động và kiểm tra lại provider; không coi HTTP health là E2E.
5. Kết thúc tail, transfer hoặc phiên thử; review credential/grant nào phải revoke riêng.

Khi báo lỗi, cung cấp version/image digest, module, thao tác, thời điểm, account/zone đã làm mờ, HTTP status/provider request ID và phase/resource ID của tác vụ. Không gửi `.env`, OAuth/cookie, signed URL, capability URL hoặc secret ứng dụng. Nếu secret đã lộ, rotate/revoke tại nơi cấp; restart FlareArc không thay thế thao tác đó.

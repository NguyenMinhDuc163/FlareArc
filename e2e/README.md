# E2E cơ bản theo luồng người dùng

Bộ Playwright chạy Chromium trên instance đã deploy. Không chạy unit test, không tự build/khởi động FlareArc, không kích hoạt CI/CD. Mục tiêu là phát hiện màn hình không tải, tương tác không hoạt động và lỗi luồng chính; không kiểm tra mọi tổ hợp cấu hình.

## Chạy lại

```bash
cp e2e/.env.example .env.e2e
```

Điền URL và phạm vi test trong `.env.e2e`, sau đó export cấu hình trong terminal hiện tại:

```bash
set -a
. ./.env.e2e
set +a
npm run e2e:login
npm run e2e
```

Login mở browser riêng để người dùng hoàn tất Cloudflare/Google và consent. Giữ cửa sổ mở khi đã vào FlareArc; công cụ chụp state của domain FlareArc rồi đóng browser. Không nhập password/token vào test script. Google có thể chặn browser tự động; không dùng stealth hoặc bypass. State được tái sử dụng và cập nhật sau ca còn đăng nhập, không chủ động logout. Phiên test mất hiệu lực khi session trên server hết hạn/restart/revoke; file auth tồn tại không chứng minh session còn dùng được.

Mặc định `E2E_ALLOW_MUTATIONS=false`: chỉ kiểm tra đọc, form chưa submit, tab, language/theme local. Việc mở một module có thể khiến ứng dụng tự lấy credential tạm theo cơ chế của module; bộ test không chủ động cấp/revoke credential tích hợp, gửi mail hoặc đổi hạ tầng.

```bash
npm run e2e -- --grep 'Mail'
npm run e2e -- --grep 'Workers'
npm run e2e -- --list
npm run e2e:report
```

Report tổng hợp được lưu local tại `docs/reports/E2E-REPORT.md` sau mỗi lần chạy và không được theo dõi trong Git. Một lần chạy lọc chỉ báo cáo nhóm đã chọn; chạy không có `--grep` để có báo cáo toàn bộ bộ test.

## Cấu hình

| Biến | Ý nghĩa |
| --- | --- |
| `E2E_BASE_URL` | Origin của instance đã deploy; thiếu thì test BLOCKED, không tự chọn production |
| `E2E_AUTH_STATE` | File state local, mặc định `playwright/.auth/user.json` |
| `E2E_ACCOUNT_ID` | Account được phép test; bắt buộc cho CRUD, không tự dùng account đầu tiên để mutation |
| `E2E_ZONE_ID` | Zone dành cho DNS thử; không tự chọn zone để ghi |
| `E2E_ALLOW_MUTATIONS` | Chỉ đặt `true` khi cho phép chạy các ca tạo/xóa tài nguyên thử |
| `E2E_R2_BUCKET` | Bucket thử đã có và được phép ghi/xóa object; cần credential/CORS sẵn sàng |
| `E2E_BROWSER_EXECUTABLE` | Tùy chọn executable browser hỗ trợ Chromium/CDP cho bước login thủ công |
| `E2E_LOGIN_PORT` | CDP loopback của browser login riêng, mặc định 9337; không public cổng này |
| `E2E_LOGIN_ACCESS` | Cấp thêm quyền tùy chọn `r2`, `mail` hoặc `workers` khi cần |

Runner dùng lại file phiên đã lưu. `npm run e2e:login` kiểm tra phiên hiện có trước và chỉ mở browser đăng nhập nếu phiên không còn dùng được. Khi đặt `E2E_LOGIN_ACCESS`, công cụ mở luồng cấp quyền tương ứng. Phiên có thể mất hiệu lực sau khi server khởi động lại, logout/revoke hoặc hết hạn; không lưu mật khẩu để tự vượt qua các bước đó.

Không source `.env` production của ứng dụng vào runner. Bộ test không cần OAuth client secret hay Global API Key. Profile login, auth state, trace, screenshot và HTML report đều ở thư mục gitignore; chúng có thể chứa dữ liệu nhạy cảm, không tự đăng lên Git/CI artifacts.

## Ma trận ngưỡng kiểm tra

| Module | Tự động hiện có | Phần chưa được chứng nhận bởi kiểm tra giao diện |
| --- | --- | --- |
| Login | Render, đổi ngôn ngữ, reload giữ lựa chọn; trang bảo vệ yêu cầu login | Google/Cloudflare login/consent cần người dùng cấp phiên ban đầu |
| Overview | Mở navigation, tải summary và không có lỗi JS chưa xử lý | Tính đúng/sai của mọi metric/quota |
| Settings | Account/version UI, version sidebar khớp Settings, theme và reload | Disconnect/revoke không chạy trong suite để không phá phiên của các ca khác |
| Tunnels | Đọc danh sách, mở/hủy form; tạo tunnel riêng, xem các tab, đổi tên, reload, xóa | Connector thực, ingress/private routes/VNET CRUD và origin connectivity |
| Pages | Đọc projects, mở Git import | Deploy repo, logs/retry/rollback/domain/variables/hooks cần project/repo thử riêng |
| Workers | Đọc danh sách, chọn đủ 13 templates; CRUD tùy chọn deploy Hello World → HTTP health → Code/Deployments → delete | Save inactive version, promote/rollback/split, secret/binding changes, cron thực thi, tail events và custom domains cần các ca tích hợp riêng |
| Publish | Mở form origin và các nút kiểm tra/deploy | Deploy tunnel/Access/DNS và gọi dịch vụ origin thật |
| SSH | Mở màn hình/capability | Login và chạy lệnh trên máy SSH cần allowlist/host key/credential/mạng riêng |
| Remote Access | Đọc inventory và mở/chọn phương thức trong wizard | Deploy device và đăng nhập thực qua RDP/SSH/VNC cần máy đích/client/network |
| MCP Server | Sáu tab; OAuth browser consent → PKCE → initialize/tools metadata → refresh/revoke | Các bước sau consent bị chặn nếu consent lỗi; plan/approve/apply mutation chưa được chứng nhận |
| R2 Cloud | Màn hình và bảy tab khi đủ capability; CRUD tùy chọn upload → download đúng byte → delete | CORS/onboarding chưa sẵn sàng làm ca BLOCKED; managed Trash có thể giữ bản đã xóa; multipart/share/credential rotation chưa kiểm tra đầy đủ |
| Databases | Đọc danh sách, mở/hủy tạo; CRUD tùy chọn database riêng → SQL create/insert/select/update → delete database | Grid row editor, CSV/SQL import/export, Time Travel, R2 backup, Gateway và integration ngoài chưa được chứng nhận |
| Applications | Đọc danh sách, mở/hủy form tạo | Runtime Access login và policy enforcement cần hostname/app thử |
| Policies | Đọc danh sách, mở/hủy form; tạo Block policy riêng, đổi tên, reload, xóa | Attach policy và kiểm tra Allow/Block thực tế |
| DNS | Đọc danh sách, mở/hủy form; CRUD tùy chọn TXT riêng → read → update → reload → delete | Import/export và DNS propagation bên ngoài |
| Mail | Sáu tab và dữ liệu provider UI | Routing delivery, composer/send, SMTP/REST và credential lifecycle cần recipient/domain thử được chỉ định |
| Rules | Đọc danh sách, mở/hủy form; tạo redirect tắt riêng, sửa đích, reload, xóa | Enable/order và HTTP redirect thật cần hostname/path thử |

PASS chỉ áp dụng cho assertions trong từng ca, không đồng nghĩa toàn bộ module đã được E2E. Không test quota cực hạn, tải lớn, mọi browser, mọi account role hoặc visual regression trong bộ cơ bản này.

## Ca có ghi dữ liệu

Các ca trong `lifecycle.spec.ts` bị chặn mặc định. Chỉ chạy sau khi xác định account/zone/bucket thử và đặt `E2E_ALLOW_MUTATIONS=true`. Tên tài nguyên mới có prefix `fa-e2e-`, DNS dùng TXT, Worker chỉ Hello World, D1 dùng database mới riêng và R2 chỉ ghi file tên duy nhất vào bucket đã chọn. Không đặt credential thật trong payload.

Các ca có `finally` dọn đúng tài nguyên vừa tạo khi UI/provider còn hoạt động. Timeout/network error không bảo đảm mutation bị hủy hoặc cleanup đã thành công. Khi ca CRUD lỗi, tra tên resource trong report và provider trước khi retry; không chạy xóa hàng loạt theo prefix. R2 managed bucket có thể chuyển file sang Trash thay vì xóa vật lý.

## Đọc báo cáo

- **PASS:** hành vi được assert đã đạt trên target trong lần chạy.
- **FAIL:** assertion/time limit hoặc lỗi browser; cần phân biệt lỗi ứng dụng, môi trường và kịch bản trước khi sửa.
- **BLOCKED:** không chạy được vì thiếu auth/capability/tài nguyên hoặc mutation chưa được cho phép; không tính là đạt.

Chạy tuần tự một worker, không retry tự động để không lặp mutation hoặc che lỗi. Chờ hydration trước khi click và chờ loading tối đa 30 giây. Trace/screenshot chỉ giữ khi fail; video tắt để giảm chi phí. Chi tiết lỗi trong Markdown được lược thông tin nhạy cảm, điều tra bằng artifact local khi cần.

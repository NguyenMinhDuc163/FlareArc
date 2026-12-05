# Hướng dẫn tính năng

[Hướng dẫn thiết lập trực tiếp trên Cloudflare](MANUAL-SETUP.vi.md) · [English](MANUAL-SETUP.md)

[Trang chủ](../README.md) · [Cài đặt](README.vi.md) · [Vận hành](RUNBOOK.md) · [Build/CI](BUILD.md)

Hướng dẫn này mô tả các màn hình và luồng hiện có trong source. Quyền OAuth, trạng thái kích hoạt sản phẩm và gói Cloudflare quyết định thao tác nào dùng được trên account của bạn. Tên nút có thể thay đổi theo ngôn ngữ đang chọn.

## Hướng dẫn theo công việc

Overview có Getting Started và checklist tùy chọn. Mở **Help / Trợ giúp** từ thanh điều hướng, hoặc **Guide / Hướng dẫn** trên màn hình để tìm và chủ động mở hướng dẫn. Không có tour tự bật sau login. Có thể bỏ qua, tạm dừng, xem lại hoặc tắt lời mời trong Settings. Hướng dẫn không tự lưu form, tạo tài nguyên, gửi mail, chạy SQL/lệnh hoặc xin thêm quyền OAuth. Xem [Guided Experience và checklist E2E](ONBOARDING.md).

## Chọn màn hình theo công việc

| Công việc | Màn hình | Đường dẫn |
| --- | --- | --- |
| Xem tổng quan tài nguyên/kết nối | Overview | `/` |
| Deploy website từ Git, xem Pages/Workers builds | [Pages](#pages) | `/pages` |
| Viết và deploy API/function JavaScript | [Workers](#workers-studio) | `/workers` |
| Xuất bản dịch vụ đang chạy trên máy của bạn | [Quick Connect / Kết nối nhanh](#tunnels-và-kết-nối-nhanh) | `/publish` |
| Quản lý tunnel, connector, ingress, mạng riêng | [Tunnels](#tunnels-và-publish) | `/tunnels` |
| Cấu hình RDP, SSH, VNC | [Remote Access](#remote-access-và-ssh) | `/remote-access` |
| Mở terminal cho đích được operator cho phép | [SSH](#remote-access-và-ssh) | `/ssh` |
| Quản lý bucket/file R2 | [R2 Cloud](#r2-cloud) | `/drive` |
| Quản lý database D1 và kết nối backend | [Databases](#databases) | `/databases` |
| Quản lý chuyển tiếp và gửi email | [Mail](#mail) | `/mail` |
| Bảo vệ hostname bằng Cloudflare Access | [Applications, Policies](#access-dns-và-rules) | `/applications`, `/policies` |
| Quản lý DNS và nhập/xuất bản ghi | [DNS](#access-dns-và-rules) | `/dns` |
| Quản lý Single Redirects | [Rules / Quy tắc](#access-dns-và-rules) | `/rules` |
| Kết nối MCP client, duyệt plan và quản lý grant | [MCP Server](#mcp-server) | `/mcp-server` |
| Đổi ngôn ngữ, xem account/version, ngắt kết nối | Settings | `/settings` |

Account selector áp dụng cho các màn hình trên. Một account chưa có zone vẫn có thể dùng các tài nguyên cấp account như Workers, D1 và R2. Công việc DNS, Mail và cấu hình hostname cần zone/quyền tương ứng.

## Pages

Dùng **Pages** khi source nằm trong Git repository hoặc khi cần quản lý dự án/build/deployment hiện có. Dùng **Workers** khi muốn sửa trực tiếp JavaScript module hoặc tạo từ template.

1. Mở **Pages → New project** và nhập URL GitHub repository công khai.
2. Xem framework/cấu hình được phát hiện, branch, root, build command và output directory. Advanced settings cho phép điều chỉnh phần phù hợp.
3. Xem preflight rồi tạo Pages project. Cloudflare GitHub App phải có quyền với repository; Cloudflare thực hiện Git build.
4. Theo dõi deployment/build logs, URL production/preview và thao tác retry/rollback/cancel được màn hình hỗ trợ.
5. Dùng Settings của project để quản lý những mục có capability như domains, variables/secrets, bindings hoặc hooks.

Danh sách có cả Pages và Worker hiện có; Workers Studio không tạo một bản sao của Worker đó. Private GitHub discovery và tạo mới Workers Builds chưa phải luồng tự động đầy đủ: UI chỉ dẫn Cloudflare Dashboard khi thiếu repository connection, Worker tag hoặc durable build token. Static source/artifact chưa được build không trở thành deployment chỉ vì upload một ZIP. FlareArc không clone repository hoặc chạy npm/build script trên server của mình.

## Workers Studio

Luồng đơn giản: **Workers → Create Worker → Hello World → Deploy**. Chỉ cần thêm account `workers.dev` subdomain nếu account chưa có. Xem [hướng dẫn Workers Studio](WORKERS-STUDIO.md) cho chi tiết.

| Nhóm | Có thể thực hiện |
| --- | --- |
| Source | Monaco, nhiều module JS/MJS, thêm/đổi/xóa file, import file/folder/ZIP, export source/config |
| Configuration | D1/KV/R2/Service/Mail bindings, variables, secrets write-only |
| Lifecycle | Save inactive version, deploy, promote, rollback, chia traffic hai version |
| Endpoints/triggers | Bật/tắt workers.dev và preview riêng, custom domains/routes, cron UTC |
| Inspection | HTTP Playground, snippets, real-time tail, GraphQL analytics và diagnostics |

**Save version** không đổi production traffic. **Deploy draft** upload trước rồi promote; nếu promote lỗi, version đã lưu vẫn tồn tại để retry. Source được tải từ provider có thể là bundle, không phải source Git gốc. Worker Git-managed hoặc có cấu hình không bảo toàn được sẽ ở chế độ đọc/xuất hoặc chuyển Dashboard.

## R2 Cloud

Trong source và các SPEC, module này còn mang tên **Drive**; tên trên navigation là **R2 Cloud**.

1. Mở **R2 Cloud**, chọn bucket hiện có hoặc tạo bucket/Drive theo lựa chọn trong UI.
2. Nếu thiếu quyền truyền file, dùng luồng cấp quyền R2 Cloud. Việc cấp credential phụ thuộc OAuth client và vai trò account; thiếu capability sẽ hiện hướng dẫn.
3. Duyệt/tìm file, upload file hoặc folder, download, copy/move/rename/delete và thao tác nhiều mục.
4. Tạo signed download/share link với thời hạn. File transfer đi trực tiếp giữa browser và R2; cấu hình CORS đúng origin FlareArc khi được yêu cầu.
5. **API Access** cho phép tạo credential S3 có phạm vi bucket, quyền và hạn dùng; copy secret lúc được cấp.

| Loại bucket | Hành vi cần phân biệt |
| --- | --- |
| Bucket thông thường | Không tự thêm metadata quản lý hay giả lập Trash; xóa có thể là vĩnh viễn |
| Drive do FlareArc quản lý | Có namespace `.flarearc/`; hỗ trợ metadata khôi phục/Trash theo thao tác quản lý |

Signed link là quyền truy cập có thời hạn, không phải bật public access toàn bucket. Không xóa namespace `.flarearc/` nếu đang cần khả năng khôi phục của Drive. Credential tạm phục vụ transfer nằm trong RAM; credential tích hợp do bạn tạo có vòng đời riêng tại Cloudflare.

## Databases

Chọn hoặc tạo database D1 rồi mở các phần dữ liệu, schema, SQL và kết nối ứng dụng.

- Duyệt/phân trang dữ liệu, thêm/sửa/xóa row và bulk delete.
- Xem table, column, index, relationship; preview/apply thay đổi schema được hỗ trợ.
- SQL editor có params, explain, thông tin rows read/written và kết quả truy vấn.
- Import/export SQL theo job/polling của provider; CSV có bước preview/map dữ liệu. Đọc lại trạng thái job nếu mất kết nối, không gửi lại import một cách mù quáng.
- Time Travel dùng timestamp/bookmark và yêu cầu review trước khi restore. Backup sang R2 cần bucket cùng account và điều kiện jurisdiction phù hợp.

### Kết nối ứng dụng với D1

| Nhu cầu | Chọn |
| --- | --- |
| Code đang chạy trên Workers | Native D1 binding; merge cấu hình vào project hiện có |
| Backend ngoài Cloudflare | Backend API Gateway với allowlist table/column/query và server key |
| Quản trị hoặc script lưu lượng nhỏ | Cloudflare REST và credential đủ quyền |

D1 không cung cấp TCP host/port, user/password hoặc `DATABASE_URL` kiểu Postgres/MySQL. Các hướng dẫn kết nối nằm trong module, gồm Wrangler, Drizzle, Prisma D1 adapter và công cụ tương thích.

Backend API Gateway là Worker trong account của bạn, có D1 binding, chính sách rõ ràng, OpenAPI và project export. Gateway có quản lý disable/enable, delete, fixed read query và key rotation theo luồng được hỗ trợ. Key chỉ dùng ở backend tin cậy, không nhúng vào browser/mobile. Gateway tiếp tục chạy khi FlareArc tắt; rollback code không khôi phục dữ liệu D1.

## Mail

Mail quản lý **Email Routing** và **Email Sending**, không lưu hộp thư hay cung cấp giao diện đọc inbox.

| Tab | Nội dung |
| --- | --- |
| Overview | Trạng thái nhận/gửi của zone và các bước setup còn thiếu |
| Routing | Destination verification, địa chỉ/rule, catch-all, plus addressing; enable/disable routing |
| Sending | Domain gửi, DNS/verification, preferences, composer và suppressions |
| Activity | Sự kiện và metrics theo dữ liệu provider/quyền/retention |
| Integrations | Thông tin SMTP/REST, credential và hướng dẫn kết nối ứng dụng |
| Settings | Cấu hình/chẩn đoán và thao tác quản lý hiện có |

Nhận mail: chọn zone → thêm destination → xác minh destination qua email → review DNS/routing → tạo rule hoặc catch-all. Gửi mail: cấu hình domain gửi → hoàn tất DNS/verification → tạo/chọn credential theo capability → chủ động gửi từ composer hoặc tích hợp ứng dụng.

Routing không tự cho quyền Email Sending. Một yêu cầu gửi được chấp nhận chưa có nghĩa thư đã được giao; kiểm tra kết quả trong Activity nếu provider cung cấp. Token cấp cho ứng dụng ngoài là credential riêng; copy khi được tạo và quản lý hạn dùng/thu hồi. Nếu account/OAuth không đủ điều kiện cấp token hoặc gửi, UI hướng sang Cloudflare Dashboard.

## Tunnels và Kết nối nhanh

**Tunnels** phù hợp khi cần quản lý connector và ingress lâu dài: tạo/đổi tên/xóa tunnel, xem connector, lấy lệnh cài cloudflared, quản lý published hostname và private CIDR/VNET. DNS CNAME liên quan được nhận diện; tunnel dùng local config không được sửa ingress từ xa.

**Kết nối nhanh (Quick Connect)** là quy trình thiết lập cho một origin đã chạy:

1. Chọn hoặc tạo tunnel, nhập hostname và origin.
2. Chọn Access nếu cần bảo vệ truy cập.
3. Review zone được phát hiện, quyền và conflict trong preflight.
4. Deploy và đọc báo cáo từng bước. Luồng có bảo vệ cấu hình Access trước published route/DNS.

Nếu một bước lỗi, các tài nguyên đã tạo không bị tự xóa. Dùng ID/trạng thái trong báo cáo để tiếp tục. Tunnel healthy chỉ cho biết connector; nó không chứng minh origin hoặc ứng dụng hoạt động.

## Remote Access và SSH

**Remote Access** có luồng browser/native RDP, SSH và VNC: khai báo thiết bị → preview tài nguyên/quyền → xác nhận những thay đổi liên quan → cấu hình → cài connector/client theo hướng dẫn → kiểm tra kết nối.

Browser RDP cần thông tin máy Windows, IPv4/VNET/private network, Infrastructure Target và quyền Zero Trust/Networks phù hợp. Gateway rule toàn account chỉ được thay đổi khi người dùng xác nhận. Browser SSH/VNC dùng khả năng Access của Cloudflare; native flow cung cấp hướng dẫn client. Tài nguyên dùng chung không bị tự xóa khi gỡ một thiết bị.

**SSH** còn có terminal tích hợp riêng. Operator phải cấu hình `SSH_ALLOWED_TARGETS`; FlareArc phải có đường mạng tới đích. Người dùng cung cấp SSH credential và xác minh host key; Cloudflare OAuth không phải mật khẩu/private key SSH. Khi backend không có đường mạng, dùng luồng Browser SSH/native phù hợp thay vì thêm một hostname bất kỳ vào terminal.

## Access, DNS và Rules

- **Applications** quản lý Access application và gắn policy. **Policies** quản lý Allow/Block/Bypass/Service Auth với selector tương ứng. Review kỹ policy quá rộng; app type không hỗ trợ đầy đủ được chuyển Dashboard.
- **DNS** hỗ trợ tìm/lọc/phân trang, CRUD và import/export JSON theo định dạng FlareArc. Import có thể thành công một phần; kiểm tra kết quả từng bản ghi trước khi nhập lại.
- **Rules** quản lý Single Redirect ở dạng form hoặc expression, preview, thứ tự và enable/disable. Kiểm tra đích, path/query và loop trước khi áp dụng.

Nhận diện zone chỉ là thao tác đọc khi nhập hostname; server kiểm tra lại ownership trước mutation. Không cần tự nhập Zone ID cho các picker hiện có.

## MCP Server

Operator bật `MCP_ENABLED=true` và restart. Sau đó vào **MCP Server**, tạo grant với account/zone/tool groups/thời hạn cần thiết, rồi dùng tab Integrations để lấy cấu hình client hiện có.

Read-only là mặc định. Với mutation được hỗ trợ: client tạo plan → người dùng duyệt trên web → client apply một lần. Grant/plan có TTL và có thể thu hồi. Networking, DNS, Access, redirects, Kết nối nhanh qua tunnel và Remote Access có các tool đọc và mutation theo quyền được cấp.

MCP có tổng cộng 39 tool; client chỉ thấy những tool phù hợp với grant. Năm nhóm đọc bổ sung phải được người dùng chọn riêng khi cấp quyền; grant cũ không tự nhận quyền mới:

| Quyền | Tool | Phạm vi |
| --- | --- | --- |
| `workers:read` | `workers_list`, `worker_inspect` | Worker, nguồn quản lý, compatibility và tên/loại binding; không có source hoặc giá trị binding |
| `pages:read` | `pages_list`, `pages_inspect` | Project, trạng thái deployment/domain; không có biến môi trường, verification TXT hoặc build log |
| `r2:read` | `r2_list_buckets`, `r2_bucket_inspect` | Bucket, jurisdiction, khả năng đọc control plane, managed public endpoint; không tạo credential S3 hoặc đọc object |
| `d1:read` | `d1_list_databases`, `d1_inspect_database`, `d1_database_schema` | Database và schema; không đọc row, chạy SQL tùy ý hoặc trả SQL definition/default |
| `mail:read` | `mail_status`, `mail_list_rules`, `mail_diagnose` | Routing/Sending readiness, tên/trạng thái/loại action của rule; không trả địa chỉ đích, DNS verification value hoặc nội dung mail |

`mail_diagnose` cần thêm `infra:diagnose`. Các tool list có `offset` và `limit` (mặc định 50, tối đa 100); `mail_list_rules` giới hạn 100 rule và báo `total`/`truncated`. Kết quả được giới hạn 128 KiB. Inspect Pages trả tối đa 20 deployment và 100 domain. Quyền ghi Cloudflare không được suy ra từ việc đọc thành công. Tắt managed endpoint R2 không chứng minh bucket private vì custom domain chưa được kiểm tra. Chưa có mutation cho năm nhóm mới này.

Plan kiểm tra lại trạng thái trước apply; khi khác snapshot đã duyệt, tạo preview mới. So sánh snapshot có thể từ chối cả khi tài nguyên liên quan trong cùng inventory thay đổi; đây là kiểm tra best-effort, không phải transaction với Cloudflare. Retry cùng plan đang chạy trả `pending`; sau khi kết thúc trả lại kết quả/lỗi đã lưu, không thực thi lần hai. Kết quả chỉ giữ trong RAM đến khi plan hết hạn (10 phút), grant bị thu hồi/hết hạn hoặc server restart. Nếu request bị ngắt và plan còn `pending`, đọc lại Cloudflare trước khi tạo plan mới. Workflow trả report chưa hoàn tất được đánh dấu `partial_success` thay vì `ok`.

## Đọc trạng thái và khôi phục

| Trạng thái | Hành động |
| --- | --- |
| Empty/no data | Kiểm tra account/filter/time range; không mặc định là lỗi hoặc healthy |
| Missing permission / 403 | Operator kiểm tra scope client + quyền account; grant/reconnect theo UI |
| Session ended / 401 | Kết nối OAuth lại; đọc lại trạng thái provider trước khi retry mutation |
| Setup/billing/unsupported | Hoàn tất onboarding hoặc dùng Dashboard theo hướng dẫn của module |
| Conflict / stale base | Refresh/compare trước khi lưu; không ghi đè thay đổi bên ngoài |
| Partial success / timeout | Giữ ID thành công, đọc Cloudflare và retry đúng bước còn thiếu |
| CORS/network trong Playground hoặc R2 | Kiểm tra origin/provider auth/CORS; không coi lỗi browser là upload/deploy thất bại |

Xem [runbook](RUNBOOK.md) cho nâng cấp image, khôi phục cấu hình, xử lý cache và checklist sau deploy.

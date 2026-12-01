# FlareArc Databases — Đặc tả triển khai Cloudflare D1

> File: `SPEC-D1-DATABASE.md` · Dành cho coding agent triển khai trực tiếp repository FlareArc. Bổ sung cho `SPEC.md`, `SPEC-EXTENSIONS.md` và `SPEC-R2-DRIVE.md`; không viết lại hệ thống. Mục tiêu: trải nghiệm quản lý database trực quan như TablePlus/Supabase Studio, SQL Editor chuyên nghiệp và kết nối ứng dụng bên ngoài với ít thao tác nhất.

## 0. Chỉ thị thực thi — bắt buộc

**Sửa code hoàn chỉnh, đúng nghiệp vụ, format chuẩn, UI/UX xuất sắc. Không overthinking, không biến nhiệm vụ thành nghiên cứu hoặc roadmap.**

1. Đọc các SPEC liên quan, AGENTS.md, source, Cargo.toml/lockfile, router, auth/session/account selector, Cloudflare client, error handling, UI components, README, Dockerfile và Taste Skill đã cài local. Tái sử dụng phần đang hoạt động; giữ nguyên thay đổi của chủ dự án. Không thực hiện các extension ngoài phạm vi chỉ vì đã đọc spec.
2. Setup một lần trước khi code: xác định toolchain, dependency, SQL parser SQLite dialect, editor JS interop, API contracts và OAuth scopes thực tế. Chỉ cài phần thiếu, khóa phiên bản, không nâng cấp hàng loạt. Tra tài liệu chính thức ở mục 16, không đoán trường request hoặc SDK. Chọn cách đơn giản nhất phù hợp repository.
3. Code liên tục toàn bộ phạm vi yêu cầu trong một lượt. Không chia phase/sprint, không dừng xin duyệt từng file, không refactor ngoài phạm vi, không giao skeleton/prototype hoặc nút không có nghiệp vụ. Tự quyết định chi tiết nhỏ theo convention. Chỉ hỏi nếu thực sự không thể tiến hành an toàn.
4. Viết unit test cùng logic nghiệp vụ; đọc source, rà type, API contracts và convention ngay khi viết. **Không chạy cargo check/test/build/lint/formatter toàn repo, Docker build hoặc test JS lặp lại sau mỗi file/tính năng.** Các lệnh setup/dependency/lockfile không tính là test. Chẩn đoán tĩnh của editor được phép.
5. Chỉ khi code xong toàn bộ, chạy một lượt format, unit test Rust/Worker JS và production build theo mục 14. Nếu lỗi, sửa tập trung rồi chạy lại đúng phần bị ảnh hưởng. Không che lỗi, bỏ test, báo PASS giả hoặc chạy lại toàn bộ vô lý.
6. **Không mở browser để kiểm thử, không screenshot review, Playwright/Cypress/Selenium, automated UI test hoặc E2E, kể cả khi Taste Skill đề xuất.** Không tự login Cloudflare thật, tạo/sửa/xóa tài nguyên thật, deploy Gateway thật hoặc benchmark live. Chủ dự án tự thực hiện UI/E2E trên tài khoản thật. Yêu cầu này chỉ giới hạn quy trình kiểm thử của agent, không cấm tính năng Test connection cho người dùng cuối.
7. Bàn giao source hoàn chỉnh, README/hướng dẫn kết nối, cấu hình cần thiết, kết quả lệnh kiểm tra thật và checklist E2E ngắn. Ghi rõ API/capability chưa xác minh live, điều kiện tài khoản và giới hạn chưa hỗ trợ; không nói đã chạy production khi chưa có bằng chứng. Không commit/push nếu không được yêu cầu, không xin secret qua chat.

## 1. Mục tiêu, phạm vi và định nghĩa hoàn thành

Tên module: **Databases** (FlareArc Databases), cùng brand Connect. Control. Simplify. Năm nguyên tắc: **UX First · OAuth First · Minimal Setup · Native Cloudflare · Zero FlareArc Runtime Dependency**. Người dùng phổ thông quản lý bảng như spreadsheet; developer chạy SQL, xem kết quả và kết nối app mà không phải dò Account ID, Database ID, token, binding hoặc tự viết Worker từ đầu.

Các chức năng bắt buộc trong lần triển khai này:

- Onboarding, danh sách D1 database hiện có, tạo database, xem chi tiết, cấu hình được provider hỗ trợ, xóa có xác nhận; quản lý theo account.
- Visual Table Editor, schema designer, introspection, row CRUD, filter/sort/pagination, bulk actions, indexes/views/triggers explorer và ER diagram theo FK thật.
- SQL Editor đa tab, autocomplete, parameters, result grid, metadata/EXPLAIN QUERY PLAN, history, saved queries, download kết quả.
- SQL import/export chính thức, CSV import/export, JSON export kết quả, Time Travel, backup thủ công sang R2 Drive nếu module/permission có sẵn.
- Connect: Cloudflare REST API chính thức (admin/script nhỏ), native Worker Binding (không key cho runtime), One-click API Gateway (cho backend external production). Hướng dẫn kết nối theo ngôn ngữ, copy config/snippet, kiểm tra kết nối không sửa dữ liệu.
- Gateway: deploy Worker của chính người dùng, CRUD có bảng/cột/operation allowlist, Query to API có SQL cố định và tham số khai báo, API key riêng, rotate/revoke, quản lý update/disable/delete, endpoint docs và OpenAPI. Gateway chạy độc lập FlareArc; xuất project Worker đầy đủ để người dùng tự bảo trì, deploy, rotate/revoke key bằng công cụ Cloudflare mà không cần FlareArc.
- Client & ORM Integration trong Connect: hướng dẫn Drizzle ORM/Kit, Prisma ORM D1 adapter, TablePlus D1 driver và Wrangler CLI theo runtime/phiên bản hỗ trợ thật. Không xây driver/ORM mới; không biến Gateway CRUD thành generic SQL proxy.
- Export Gateway Project: ZIP self-contained chứa Worker runtime thật, manifest/policy, Wrangler config, OpenAPI, README và helper quản lý key không chứa secret, kể cả khi cần manual deploy do thiếu OAuth permission.

- Usage/analytics thực tế, quota/cost warnings, capability detection và fallback có hướng dẫn thật.

Không bao gồm PostgreSQL/MySQL TCP proxy, Supabase Auth/RLS/realtime, multi-tenant SaaS auth cho app khách, arbitrary SQL gateway, ORM riêng, GraphQL, tự động migration engine phức tạp, backup scheduler/Workflows, Workers for Platforms, KV/Durable Objects bắt buộc, billing riêng, desktop sync. Không dùng D1 làm database nội bộ FlareArc. Không hứa mọi tính năng SQLite, kiểu dữ liệu, ORM hoặc transaction đều tương thích D1.

## 2. Kiến trúc và dữ liệu

Giữ Rust + Leptos SSR/WASM + Axum/Tokio + Tailwind/CSS + Lucide + reqwest/Serde, một app/package/container/port, OAuth server-side, session/token RAM, không database nội bộ/Redis/Node production server. Dùng editor đã có hoặc chọn CodeMirror 6/Monaco phù hợp nhất với repo; lazy-load SQL editor và schema graph, JS interop nhỏ, không chuyển framework. SQL parser dùng thư viện SQLite dialect có sẵn/phù hợp, không tự viết SQL parser toàn diện. Không kéo server-only deps vào WASM.

```text
Browser -> FlareArc (authenticated session, server-side OAuth)
                   -> Cloudflare REST API -> D1 management/query/backup
                   -> Cloudflare Workers API -> create/manage user-owned Gateway
                   -> R2 Drive service (optional backup)
External trusted backend -> Gateway Worker (API key) -> env.DB (D1 binding)
External admin script    -> Cloudflare REST API (own scoped token) -> D1
User's own Worker        -> env.DB (native binding) -> D1
```

Gateway là module ES JavaScript nhỏ, versioned template nằm trong source FlareArc, triển khai vào account người dùng **chỉ sau xác nhận của họ**, không cần Node server, không bắt user tự chạy Wrangler trong đường happy path. Có thể có unit test JS bằng công cụ build/test sẵn có hoặc `node --test`; Node chỉ là công cụ phát triển/build, không runtime của FlareArc. Không triển khai Worker trung gian chung dùng chung credentials cho tất cả khách. Không phụ thuộc FlareArc khi Gateway đang chạy; chi phí thuộc account sở hữu Worker/D1.

Identity của mọi resource `(account_id, database_uuid)` và `(account_id, worker_id/script_name)`; verify account ownership/quyền server-side trên mọi request, không tin ID từ client. Cache ngắn hạn theo user/session/account/database, invalidation sau mutation hoặc account switch. Cloudflare là source of truth; không đánh dấu thành công trước khi upstream xác nhận. Không thêm bảng metadata vào database nghiệp vụ của người dùng. Gateway manifest được lưu trong cấu hình/bundle Worker (mục 9), không cần DB quản lý riêng. History/saved queries có thể opt-in lưu IndexedDB theo user/account/database trên thiết bị; mặc định history RAM, không lưu result/param values/token; xóa history, export/import saved SQL. Ghi rõ không đồng bộ cross-device; session restart không ảnh hưởng dữ liệu D1 hoặc Gateway đã deploy.

### 2.1. Zero FlareArc Runtime Dependency — invariant bắt buộc

Phân biệt control plane (FlareArc: setup, deploy, config, SQL Editor, quản trị) và data plane (Cloudflare: Worker, D1, REST API). Sau khi provisioning thành công, cả ba phương thức kết nối phải chạy độc lập với FlareArc. Không được thiết kế `External App -> FlareArc API -> D1` làm đường production, kể cả fallback. Gateway không gọi FlareArc để verify key, resolve policy, đọc config, refresh token, telemetry bắt buộc, lấy license, thực thi query hoặc heartbeat; không cần session/cookie/OAuth token FlareArc, domain/Tunnel của FlareArc hay service chung của operator. Auth verifier, manifest, policy, runtime code và DB binding phải nằm hoàn toàn trong Worker của account người dùng. Direct REST dùng token riêng của người dùng; Native Binding dùng quyền do Cloudflare cấp trực tiếp.

- Stop/restart/uninstall container, logout, OAuth hết hạn/thu hồi riêng quyền của FlareArc, đổi/mất domain FlareArc, mất cache/session/local history không làm hỏng runtime đã deploy. Không revoke credentials bên ngoài hoặc xóa Worker/D1 khi logout/uninstall/session cleanup. Nếu token bên ngoài bị hết hạn/thu hồi, Worker/D1 bị xóa, tài khoản bị đình chỉ, Cloudflare outage/quota hoặc người dùng đổi route/key thì có thể gián đoạn; không hứa uptime tuyệt đối.
- Mọi Gateway và D1 thuộc account của người dùng; không dùng Cloudflare account/Worker/token của chủ FlareArc. Endpoint mặc định là workers.dev của user; custom domain nếu có phải thuộc user, không dùng hostname dưới domain FlareArc. Người dùng quản lý qua Cloudflare Dashboard, Wrangler và project export ở mục 9.4. Không yêu cầu FlareArc để rotate/revoke key, sửa code, redeploy hay xóa Gateway. Sau sửa ngoài app, có thể trở thành Unmanaged theo mục 9.1; runtime vẫn độc lập, không cố ép người dùng quay lại app.
- Không gọi nguyên tắc này là tương thích mọi database hoặc hoàn toàn không phụ thuộc nhà cung cấp: vẫn phụ thuộc Cloudflare D1/Workers, giao thức API đã chọn và giới hạn tương ứng. UI quản trị FlareArc đương nhiên không dùng được khi web tắt; dữ liệu và ứng dụng external vẫn có thể hoạt động. Đây là acceptance criterion ở mục 15, không chỉ là định hướng.

## 3. UI/UX — tiêu chí nghiệm thu ngang với nghiệp vụ

Áp dụng đầy đủ [Taste Skill](https://github.com/Leonxlnx/taste-skill) local, dùng design system, light/dark theme và convention hiện có. Không cấm animation/shader/3D/micro-interaction nếu phù hợp; dùng motion phục vụ hiểu trạng thái, tôn trọng reduced-motion. Không dùng bảng CRUD mặc định thô sơ, không dựng dashboard chỉ gồm card rỗng; tối ưu luồng làm việc thực tế, typography, spacing, hierarchy, độ tương phản, keyboard focus, hit targets và density. Không hy sinh khả năng đọc SQL/bảng dữ liệu vì trang trí. Không cần agent tự mở browser kiểm thử.

### 3.1. Information architecture

- Sidebar global: Databases cạnh Drive, không nhân bản account selector. Trang overview database: search, sort, storage, created date, region/jurisdiction, action New database, refresh, Connect. Data thật; không có thì empty state với CTA tạo database, ví dụ nghiệp vụ và hướng dẫn ngắn.
- Database workspace: sidebar tree Tables, Views, Indexes, Triggers, Saved queries; breadcrumb account/database/table; header Connect luôn dễ thấy. Main area có Data, Structure, SQL, Relationships, Backups, Usage, API Access. Tránh quá nhiều menu lồng; dùng workspace tabs hoặc split pane phù hợp app hiện tại.
- Table Data: toolbar Add row, filter builder, sort, columns, export, refresh; sticky header, row selection, resize/reorder/hide columns, density, horizontal scroll, copy cell/row, context menu, pagination; row detail drawer cho JSON/text/BLOB lớn. Inline edit với trạng thái dirty, Save/Cancel; không ghi server mỗi keystroke. Phân biệt NULL, empty string, zero, false, default; hiển thị exact integer dưới dạng text khi cần. Loading/saving/error/conflict theo cell/row, giữ form khi lỗi. Bulk toolbar xuất hiện khi chọn.
- Schema designer: trực quan tên cột/type/null/default/PK/unique/FK/index, preview SQL và tác động trước apply. Advanced SQL cho constraint phức tạp; không tự rebuild bảng ẩn. Graph ER từ FK metadata, zoom/pan, chọn bảng mở structure, hỗ trợ bàn phím bằng list relationships tương đương.
- SQL workspace: editor syntax highlighting, autocomplete schema, gutter/line numbers, tab/multi-tab, run selected statement/run current/run all có xác nhận, parameter drawer, formatting SQLite dialect nếu hỗ trợ, split resize results, result tabs cho từng statement, error line/offset khi API có, copy/download, explain, history, save, Publish as API. `Ctrl/Cmd+Enter` chạy selection/current; shortcut không xung đột editor, có tooltip. Không tự chạy truy vấn trên mỗi keystroke.
- Connect hub: ba lựa chọn rõ ràng theo use case: **Backend API (recommended for external production)**, **Cloudflare REST (admin/low-volume)**, **Worker Binding (native)**. Không bắt hiểu Workers trước khi kết nối. Wizard Gateway: database mặc định đang chọn → tables/operations (read-only mặc định, không chọn toàn bộ bảng nhạy cảm) → review/deploy → endpoint + key one-time + code. Hiển thị bước đang chạy, lỗi và retry đúng phần, không buộc setup thủ công nếu có thể tự động. Advanced options ẩn dưới disclosure. Copy `.env`, curl, JS/TS, Python, Rust, PHP, Go; Worker Binding có Wrangler TOML/JSONC. API Explorer có form tham số, request/response, copy curl, nút Test connection, OpenAPI download. Connect hub có nhóm riêng Client & ORM (Drizzle, Prisma, TablePlus, Wrangler), phân biệt runtime/administration, compatibility badge chỉ khi tài liệu xác nhận; mỗi guide có prerequisites, install, config tự điền, code, smoke query, troubleshooting. Không lẫn Gateway key với Cloudflare token. Gateway detail có Export Gateway Project, link Dashboard và Independent deployment note; không giấu export dưới menu khó tìm. Không dùng key thật trong demo hoặc screenshot.
- Backups/Time Travel: timeline theo thời gian thật/bookmark, timezone rõ, cảnh báo ảnh hưởng ứng dụng, typed confirmation. Backup to Drive chọn private bucket, tên/path tự điền, progress có stage thật.
- Responsive: desktop là workspace chính, tablet drawer, mobile table scroll/detail card và toolbar gọn; không thu nhỏ chữ vô lý. Giữ filter/tab/selection phù hợp khi refresh, không trộn state khi đổi DB. Query draft dirty phải được cảnh báo khi rời trang. Không lưu sensitive drafts ngoài session nếu chưa opt-in.

### 3.2. Chất lượng tương tác và hiệu năng

Mọi màn hình có skeleton/empty/error/no-permission/quota-exceeded/offline/stale/retry states. Không spinner toàn màn hình cho một ô, không reset editor khi request lỗi. Toast ngắn cho success, lỗi có lý do + hành động khắc phục, raw provider error đã redact trong details. Optimistic update chỉ khi có thể rollback và không đánh dấu committed trước upstream. Debounce search/schema suggestions, lazy load tree, chỉ fetch page cần thiết, hủy fetch cũ khi đổi context, bounded query concurrency. Grid virtualization nếu hữu ích; không render hàng chục nghìn row/DOM. Query timing là số liệu thực; tách network wall time và SQL duration. Không chạy COUNT(*) liên tục để trang trí. Kết quả bị truncate phải ghi rõ, không giả tổng số row.

Accessibility: semantic labels, keyboard navigation trong grid/editor, visible focus, screen-reader status, dialog focus restoration, không chỉ dùng màu biểu thị status. Error states của API Gateway cho phép copy error code/request ID (không secrets). UI English hoặc ngôn ngữ hiện tại của app, nhất quán terminology; README/hướng dẫn kết nối dễ đọc.

## 4. OAuth, permission và onboarding

- Đăng nhập duy nhất bằng Cloudflare OAuth server-side. Thêm scope D1 read/write, Workers script read/write, Account API Token create và analytics/R2 nếu dùng tương ứng. Tên scope thực tế lấy từ registry/provider docs và OAuth client hiện tại; không đoán scope từ label. Không thay scope cũ một cách phá vỡ chức năng, không đòi Workers quyền để chỉ xem D1. Nếu client dùng scope tĩnh, cập nhật cấu hình + hướng dẫn operator re-consent/đăng nhập lại; nếu hỗ trợ incremental consent mới dùng. Không tự thay OAuth client của chủ dự án.
- Capability tách `list_db`, `query_read`, `query_write`, `manage_db`, `export`, `import`, `restore`, `worker_read`, `worker_deploy`, `token_create`, `analytics`, `r2_backup`. Check non-mutating qua metadata/API read có sẵn; không chạy mutation thử quyền. Có `unknown`, `available`, `denied`, `requires_consent`, `unsupported`, `quota_exceeded`; không coi read thành công là write được. Với permission chưa rõ, giải thích và dùng phản hồi thật của hành động user chủ động yêu cầu.
- Account list từ session, lựa chọn account rõ ràng, resource enumeration pagination. 401 refresh theo core spec nếu được hỗ trợ; 403 không retry vô hạn; 429 respect Retry-After; bounded backoff GET/poll; không retry mutation/query write mù quáng khi outcome unknown. Không dùng operator token chung, Global API Key hoặc nhập API token làm login fallback.
- D1 API Token cấp qua Account Token API chỉ nếu quyền OAuth/client/role cho phép (`account_api_tokens:create` là scope được Cloudflare công bố; đối chiếu registry mới nhất). Resolve permission groups thực tế, scope đúng account, read mặc định; expiration do user chọn nếu provider hỗ trợ. D1 Read/Write ở cấp account theo permission registry, **không tuyên bố token giới hạn một database khi provider chưa hỗ trợ**. Nếu thiếu quyền tạo token: vẫn quản lý D1 bằng OAuth nếu được; cung cấp link hướng dẫn Cloudflare Dashboard, copy Account/DB ID và snippet, không yêu cầu token đó nhập vào FlareArc.
- External credentials do user chủ động tạo là ngoại lệ scoped cho module D1, không phải credential auth nội bộ. Hiện secret một lần, copy/download `.env` theo thao tác rõ ràng, no-store, không lưu RAM lâu hơn cần thiết, không log/SSR hydration/browser persistence. Liệt kê/revoke token do FlareArc tạo nếu có quyền và xác minh ownership/provenance; không xóa token không liên quan. Token Cloudflare có thể tiếp tục hoạt động sau logout; nói rõ trước khi tạo.
- Worker Gateway key không phải Cloudflare token, chỉ cấp quyền endpoint của Gateway. Tạo bằng CSPRNG, lưu digest/key verifier trong Worker Secret, không lưu raw dài hạn ở FlareArc. Không cấp OAuth token ra external app. Không tự kích hoạt gói trả phí, không đổi account-wide workers.dev subdomain hay policy nếu chưa consent.

## 5. Database Manager và hợp đồng D1 API

Base: `https://api.cloudflare.com/client/v4/accounts/{account_id}/d1/database` (server-side). Dùng Cloudflare envelope `success/errors/messages/result/result_info` và HTTP status; từng query batch có success/meta riêng. Deserialize tolerant với optional fields nhưng fail safe khi thiếu trường thiết yếu. API contract chính thức thắng ví dụ trong spec; đọc docs ở setup.

| Nghiệp vụ | Method/path (relative base) | Yêu cầu |
|---|---|---|
| List / detail | GET `/`, GET `/{database_id}` | pagination thực, UUID thật; không tin `num_tables` deprecated |
| Create | POST `/` | name, location/jurisdiction, replication nếu hỗ trợ; phân biệt location hint với residency |
| Settings | PUT/PATCH `/{database_id}` | chỉ trường được request schema hỗ trợ, hiện read replication; không nhầm response `name` là khả năng rename |
| Delete | DELETE `/{database_id}` | typed confirmation + cảnh báo binding/backup, không cascade Worker ngầm |
| Query | POST `/{database_id}/query` | SQL và params theo schema chính thức, single/batch đúng contract |
| Raw query | POST `/{database_id}/raw` | ordered columns/rows, duplicate column labels giữ nguyên |
| Export / Import | POST `/{database_id}/export`, `/import` | protocol polling/upload chính thức |
| Time Travel | GET `/{database_id}/time_travel/bookmark`, POST `/{database_id}/time_travel/restore` | timestamp/bookmark validation và xác nhận |

- Create name validation theo provider, optional location hint/region và jurisdiction advanced, show quota. Không tự đổi jurisdiction hay migrate database. Không fake rename nếu API không hỗ trợ: thông báo rõ và hướng dẫn export/import tạo database mới, không tự tạo/xóa. Không giả undelete/restore guarantee; chỉ hiện khi API/capability hợp lệ và đúng retention, không cần xây trash riêng cho D1.
- Detail: name, ID, creation, file_size, replication state, jurisdiction, real tables from schema, permissions, link Dashboard. Copy ID, refresh. Quản lý database tồn tại ngoài FlareArc bình thường, không bắt import/migrate.
- Delete confirmation hiển thị tên/UUID, backup optional, affected Gateway do FlareArc quản lý nếu phát hiện; không khẳng định phát hiện mọi Worker/binding. Nếu delete DB có Gateway managed active, mặc định block và hướng dẫn disable/delete Gateway trước, recheck; với resource ngoài hệ thống cảnh báo dependency unknown. Không tự xóa Worker/backup/token. Timeout write => unknown outcome, refresh/reconcile không tự gửi lại.

## 6. Schema Explorer, Table Editor và tính đúng dữ liệu

### 6.1. Introspection và identifiers

Dùng `sqlite_schema` / `PRAGMA table_xinfo`, `table_list`, `index_list`, `index_xinfo`, `foreign_key_list` hoặc table-valued PRAGMA functions được D1 hỗ trợ. Dùng bind khi function nhận tên; nếu phải quote identifier, double quote và escape `"` thành `""`, reject NUL/control không hợp lệ. Không interpolate raw user identifier/operator vào SQL. Table/column names phải resolve theo schema server-side; không cấm vô cớ tên Unicode, dấu cách, reserved words. Bảo vệ internal/managed SQLite/D1 objects, không cho sửa system tables. Views/virtual tables/read-only/generated columns hiển thị đúng capability; không suy đoán writable. Không sửa view/virtual/shadow table bằng generated CRUD nếu chưa có logic chắc chắn.

- Metadata: declared type và SQLite affinity, notnull/default, PK order, generated/hidden, indexes (unique/partial/expression), triggers, FK composite + actions, STRICT/WITHOUT ROWID nếu có. Không suy đoán FK qua tên cột. Refresh schema sau DDL hoặc schema mismatch; schema fingerprint canonical theo table/columns/keys/constraints liên quan, không cần DB riêng.
- Schema designer hỗ trợ CREATE TABLE với INTEGER/TEXT/REAL/BLOB/NUMERIC theo SQLite semantics, PK đơn/composite, NOT NULL, UNIQUE, DEFAULT, FK; BOOLEAN/DATE/JSON là semantic UI/SQLite storage, không giả D1 là PostgreSQL native types. Tạo/drop index, add/rename column, rename/drop table khi SQLite/D1 hỗ trợ. Default literal có kiểu và validation; expression advanced chỉ dành admin có SQL preview. DDL destructive cần typed confirmation, dependency warning và optional export. Không tự rewrite bảng để đổi kiểu/drop constraint nếu chưa hỗ trợ an toàn; đưa SQL Editor/hướng dẫn migration thủ công. Không chia SQL bằng `split(';')` (strings/comments/triggers).
- ER diagram FK thực, kể cả composite; relation direction và on-delete/on-update nếu có. Orphan refs/missing tables rõ trạng thái. Index suggestions dùng EXPLAIN hoặc provider insights thật; không tự tạo index gây phí.

### 6.2. Table Data và CRUD

- Default page 50, cho chọn 25/50/100/200 trong giới hạn app; server enforce max. Fetch `LIMIT n+1` để xác định has_more; deterministic ORDER BY PK hoặc accessible rowid; tie-breaker PK, keyset khi đơn giản, offset fallback có cảnh báo dữ liệu thay đổi. Bảng không identity ổn định: read-only grid hoặc unstable pagination có label, không pretend order. COUNT(*) chỉ theo yêu cầu, báo cost. Search/filter server-side typed operators (`eq`, `ne`, comparison, `contains`, `is_null`, etc.), allowlist sort directions, escape LIKE wildcard khi muốn literal; không chạy full table scan mỗi keystroke. Column projection cho data grid, lazy large cell.
- Row identity: ưu tiên PK tuple không NULL và duy nhất (kể cả composite); nếu rowid table không có identity an toàn, dùng alias rowid thực không bị column shadow, không áp dụng cho WITHOUT ROWID/views. SQLite legacy PK có thể NULL; không dùng key NULL để target hàng loạt. Không có identity xác định thì disable inline edit/delete/bulk và hướng dẫn tạo PK hoặc SQL Editor. Primary key edit không mặc định; nếu hỗ trợ thì explicit form + optimistic concurrency với original key.
- Insert phân biệt field absent/default và explicit NULL/empty; không gửi generated/hidden columns; không tự điền id sai; `INSERT ... DEFAULT VALUES` khi phù hợp. Update chỉ changed fields; delete exact row identity. Dùng bound values và validated identifiers; không ghép raw strings. Mutation có conditional original values/fingerprint (NULL-safe `IS` và type-aware) cho các editable fields/row gốc để tránh lost update; nếu không thể compare row đầy đủ, hiện rõ conflict limitation và require refresh/explicit admin SQL, không giả optimistic lock. Kiểm tra affected rows/RETURNING nếu provider hỗ trợ; 0 => stale/deleted/conflict, >1 => unexpected, không hiển thị thành công. Không retry tự động ghi khi timeout. Reload row để thấy trigger/default/generated values. Bulk action giới hạn số row và parameter count, confirm số lượng cụ thể, report theo batch và từng phần lỗi; không hứa atomic across requests. Chỉ dùng batch transaction theo guarantee D1 API thực tế; không gửi BEGIN/COMMIT nhiều HTTP request rồi gọi là transaction.
- REST `/query` và `/raw` hiện công bố `params` array of strings: thiết kế adapter typed rõ ràng, không giả gửi JSON arbitrary types được. Text bind nguyên giá trị; integer/real parse/validate ở Rust rồi dùng cast/bind phù hợp SQLite; NULL dùng biểu thức SQL do server sinh `NULL` (không biến string "null" thành NULL); BLOB nếu provider/SQLite function được xác minh thì bind hex + conversion an toàn, nếu không hỗ trợ thì read/export hoặc báo unsupported; không tự chuyển sang TEXT làm hỏng dữ liệu. Có unit test cho distinction NULL/empty/0, quoted text, numeric, BLOB và integer 64-bit. UI dùng string/typed tagged representation cho int vượt JS safe range; nếu upstream đã làm mất precision, cảnh báo/disable edit hoặc select cast-to-text trong generated query, không claim round-trip exact cho SQL arbitrary. NaN/Infinity reject. Dates giữ ISO/text hoặc integer theo schema/user, không tự đổi timezone trong stored values.
- Row CRUD admin có thể tác động triggers/FK; hiển thị cảnh báo cho cascade. Không đánh đồng `changes` (có thể tính cả side effects) với số row trực tiếp. Dùng return/identity kiểm tra khi có; không tuyên bố undo sau commit nếu không có cơ chế thật.

## 7. SQL Editor — truy vấn quản trị

- SQL editor chỉ dành session user có quyền D1 thật. Query không đi qua Gateway. Tách run selection/current/run all; statement boundaries bằng parser hoặc contract provider, không split bằng semicolon. Dùng `/raw` để giữ thứ tự và duplicate column names (result grid dùng column index), `/query` cho object results hoặc batch khi cần. Nếu API không trả column type hoặc rows đọc, hiện unknown; không fabricated metadata.
- Chạy query admin arbitrary hợp lệ theo D1, gồm DDL/DML khi đủ quyền; confirmation cho destructive/unbounded mutation, schema changes, batch/unknown statement. Parser chỉ phục vụ UX/recognize và safety preflight, không dùng regex làm security boundary. Unknown syntax không tự đánh dấu read-only; admin write được chạy qua explicit confirmation theo provider; read-only mode nếu OAuth có quyền write nhưng UI toggle read-only thì enforce allowlisted read AST hoặc disable unsafe statements; không hứa database-enforced read-only khi token có write. Cloudflare permission thực là authority. Không gửi SQL nội dung vào telemetry/log.
- Parameter drawer support documented placeholders (`?`, `?N` nếu provider support); hiển thị binding order và exact param type capability, missing/extra reject; nếu REST chỉ string params thì báo rõ, không tự đổi raw SQL typed params bằng substitution thiếu parser. SQL editor text là do admin chủ động gửi, không ghép user data vào SQL. Run selected statements không silently chạy phần khác. Batch nếu provider hỗ trợ thì show per-statement status, metadata, transactional guarantees thật, partial outcome nếu không rõ.
- Kết quả có row count returned, rows_read, rows_written, changes, last_row_id, duration, wall time, served_by_colo/region/primary nếu có. Giới hạn kích thước request/result, concurrency, timeout. Không silently append LIMIT vào arbitrary SQL làm đổi semantics; nếu select chưa có limit, cảnh báo/đề xuất limit và explicit run, cap response stream/result memory. Hủy UI request/abort fetch không đồng nghĩa cancel SQL trên D1; mutation may have committed, hiển thị `Outcome unknown — refresh`. Không tự retry writes. Query history bounded (ví dụ 100 entries), saved query name/SQL, opt-in local persistence và delete/export; no result/param secrets persistence. EXPLAIN QUERY PLAN chỉ chạy cho supported statement và không auto execute query gốc.
- CSV/JSON export current results giữ tên cột trùng (CSV header order, JSON dạng columns+rows khi cần); escape CSV quotes/newlines, UTF-8, null vs empty rõ format, optional spreadsheet formula-safe export default nếu mở Excel (không phá raw export nếu user chọn). Không claim export toàn bộ DB khi chỉ current page/result.

## 8. Connect — ba phương thức và hướng dẫn tối thiểu thao tác

### 8.1. REST API trực tiếp — admin/script tần suất thấp

UI chọn read hoặc write (read mặc định), expiration nếu có, hiển thị scope account-wide rõ ràng, create token khi được quyền hoặc link dashboard manual. Auto-fill Account ID, DB UUID, endpoint. Secret chỉ hiện sau create, copy riêng/Copy `.env`/download opt-in, không đưa vào browser source. Token không dùng cho frontend/mobile app không tin cậy. REST chịu global Cloudflare rate limit (tài liệu hiện tại 1.200 requests/5 phút theo user/account token và các giới hạn khác); không đề xuất làm data plane production traffic cao. Không proxy traffic ứng dụng qua FlareArc.

```dotenv
CLOUDFLARE_ACCOUNT_ID=<ACCOUNT_ID>
CLOUDFLARE_DATABASE_ID=<DATABASE_UUID>
CLOUDFLARE_API_TOKEN=<SECRET>
```

```bash
curl --fail-with-body -X POST \
  "https://api.cloudflare.com/client/v4/accounts/${CLOUDFLARE_ACCOUNT_ID}/d1/database/${CLOUDFLARE_DATABASE_ID}/query" \
  -H "Authorization: Bearer ${CLOUDFLARE_API_TOKEN}" \
  -H 'Content-Type: application/json' \
  --data '{"sql":"SELECT 1 AS ok","params":[]}'
```

Snippet JS server-side (Node 18+ fetch hoặc runtime tương thích):

```js
const { CLOUDFLARE_ACCOUNT_ID: account, CLOUDFLARE_DATABASE_ID: db,
        CLOUDFLARE_API_TOKEN: token } = process.env;
const response = await fetch(`https://api.cloudflare.com/client/v4/accounts/${account}/d1/database/${db}/query`, {
  method: 'POST',
  headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
  body: JSON.stringify({ sql: 'SELECT 1 AS ok', params: [] })
});
const body = await response.json();
if (!response.ok || !body.success || !Array.isArray(body.result) || body.result.some(r => !r.success)) {
  throw new Error('D1 query failed');
}
console.log(body.result[0].results);
```

Test connection trong FlareArc dùng OAuth hiện tại (ghi label rõ), token mới chỉ test nếu raw secret còn trong request/session one-time và user bấm; `SELECT 1 AS ok`, không CREATE/INSERT, không đưa token vào URL. External token có thể hoạt động khi FlareArc logout/tắt; revoke ở Cloudflare/FlareArc nếu permission.

### 8.2. Native Worker Binding — khuyến nghị cho app Cloudflare Workers

Auto-fill snippet `wrangler.toml` và `wrangler.jsonc`, copy config merge hướng dẫn không overwrite file hiện có, binding name default `DB` chỉnh được, validate JS identifier và collision. Không cấp API key runtime cho binding. Developer tự deploy Worker của họ bằng Wrangler (không bắt làm nếu chọn Gateway). Hướng dẫn local D1 khác remote D1; chỉ remote binding trỏ database thật; đừng thử mutation trên production. Ví dụ:

```toml
[[d1_databases]]
binding = "DB"
database_name = "<DATABASE_NAME>"
database_id = "<DATABASE_UUID>"
```

```ts
interface Env { DB: D1Database }
export default {
  async fetch(_request: Request, env: Env): Promise<Response> {
    const row = await env.DB.prepare('SELECT 1 AS ok').first();
    return Response.json(row);
  }
};
```

Show binding example with `prepare(...).bind(...).all()`; `npx wrangler login`, `npx wrangler dev` for local and `npx wrangler deploy` for actual app per docs. The above worker is a minimal smoke example; any public endpoint returning actual data must add auth/authorization. Never suggest exposing all database rows without auth. If user already has Worker, provide snippet rather than overwrite or deploy their code. Provide mandatory Client & ORM guides in section 8.4; no generic TCP connection string.

### 8.3. Backend API Gateway — mặc định cho external production

Auto-deploy Worker có D1 binding vào DB đang chọn, auth key riêng, endpoints chọn trước. Output `FLAREARC_D1_API_URL` + `FLAREARC_D1_API_KEY`; không gọi `DATABASE_URL` gây hiểu nhầm TCP/ORM. Gateway không nhận SQL tùy ý từ client. Chi tiết security, deploy, contract ở mục 9–10. Hướng dẫn cho người dùng: chọn DB → Connect → Backend API → chọn bảng/cột/thao tác → Deploy → copy env + snippet vào server app → chạy GET `/v1/health` có key → gọi endpoint thực. Không bắt nhập account ID/database ID, setup CLI, viết Worker hay tìm Cloudflare token. Hiển thị Workers usage/quota và chi phí có thể phát sinh trước deploy. Nếu OAuth thiếu quyền: vẫn dùng REST/Binding, cung cấp export Worker source/config template cho manual deploy với secret placeholder và hướng dẫn Wrangler, không đánh dấu deployed.

```dotenv
FLAREARC_D1_API_URL=https://<GATEWAY>.<SUBDOMAIN>.workers.dev
FLAREARC_D1_API_KEY=<ONE_TIME_SECRET>
```

```bash
curl --fail-with-body "${FLAREARC_D1_API_URL}/v1/health" \
  -H "Authorization: Bearer ${FLAREARC_D1_API_KEY}"
# Ví dụ chỉ khi đã publish alias products
curl --fail-with-body "${FLAREARC_D1_API_URL}/v1/tables/products?limit=20" \
  -H "Authorization: Bearer ${FLAREARC_D1_API_KEY}"
```

```js
// Node.js backend, never in a browser/client bundle
const response = await fetch(`${process.env.FLAREARC_D1_API_URL}/v1/tables/products?limit=20`, {
  headers: { Authorization: `Bearer ${process.env.FLAREARC_D1_API_KEY}` }
});
const body = await response.json();
if (!response.ok || !body.ok) throw new Error(`Gateway request failed: ${response.status}`);
console.log(body.data);
```

```python
import os, requests
base = os.environ['FLAREARC_D1_API_URL'].rstrip('/')
headers = {'Authorization': 'Bearer ' + os.environ['FLAREARC_D1_API_KEY']}
r = requests.get(f'{base}/v1/tables/products', headers=headers,
                 params={'limit': 20}, timeout=15)
r.raise_for_status()
print(r.json()['data'])
```

UI generates working snippets for actual deployed aliases/allowed columns/types, not hardcoded products when absent; curl, JS/TS, Python (`pip install requests`), Rust reqwest, Go net/http, PHP cURL at minimum, with imports/dependencies, env, auth, HTTP/envelope checks, timeout and safe parameter encoding. Generated examples default to read-only health/list; write examples clearly labelled and only for granted endpoint. Explain 401/403/409/429, quota, token rotate, production custom domain options. No raw secret embedded in snippets, OpenAPI, URL, history, analytics, README, public JS, mobile package or generated frontend env. User may explicitly copy one-time `.env` with secret; show `.gitignore` advice. Developer's own server must implement end-user auth/authorization and call Gateway server-to-server; Gateway key is not user identity or row-level security.

### 8.4. Client & ORM Integration — hướng dẫn trong app, không tạo runtime mới

D1 là relational SQL theo SQLite semantics, không phải MySQL/PostgreSQL/NoSQL; không có native TCP host/port/user/password và không dùng connection string `mysql://`/`postgresql://` hay SQLite local file driver để truy cập D1 remote. Gateway URL là HTTP API, không dùng trực tiếp thay `DATABASE_URL` của ORM. Hiển thị rõ các môi trường hỗ trợ và giới hạn transaction/kiểu dữ liệu theo tài liệu. Không hứa tương thích mọi ORM/client/version. Các hướng dẫn này là tính năng bắt buộc của Connect, không cài Prisma/Drizzle/TablePlus vào server FlareArc.

**UX tối giản:** chọn tool → tự điền database/account/binding đang chọn → chọn existing project hoặc new project → copy từng bước/config → chạy smoke test đọc không sửa dữ liệu trong chính app/CLI của developer. Chỉ hiện thao tác cần thiết cho tool đó. Hướng dẫn phiên bản package tương thích, môi trường runtime, link official docs và cách sửa lỗi phổ biến. Không yêu cầu nhập lại Account ID/DB ID; dùng placeholder cho secret, copy one-time token theo mục 4 nếu cần. Không tự tạo table, migrate, đổi schema hoặc cài package vào project người dùng. Không ghi secret vào config public/git. Nếu thiếu quyền cấp token, cung cấp manual Dashboard fallback. Nếu tính năng tool chưa hỗ trợ trên version/platform user chọn, ghi rõ thay vì sinh config giả.

#### Drizzle ORM (Workers) và Drizzle Kit (CLI)

- Runtime Workers: cài `drizzle-orm`, dùng `drizzle-orm/d1` với native `env.DB`; sinh Wrangler binding config theo mục 8.2. Snippet tối thiểu `import { drizzle } from 'drizzle-orm/d1'; const db = drizzle(env.DB);` và truy vấn đọc dùng schema SQLite thực tế hoặc `db.run`/`db.all` với `sql` theo version đã xác minh. Nếu chưa có schema local, hướng dẫn define table bằng `sqliteTable` hoặc introspection theo Drizzle Kit; không giả sinh mapping đầy đủ mọi kiểu/constraint. Không đưa credentials quản trị vào runtime Worker.
- Drizzle Kit quản trị/migrations: cài `drizzle-kit` phiên bản tương thích, dùng SQLite dialect và `d1-http` theo official guide. Tách rõ đây là Cloudflare REST API cho tooling, không phải generic HTTP ORM driver production hoặc Gateway. Ví dụ cấu hình (đường dẫn theo project của user):

```ts
import { defineConfig } from 'drizzle-kit';
export default defineConfig({
  schema: './src/schema.ts',
  out: './migrations',
  dialect: 'sqlite',
  driver: 'd1-http',
  dbCredentials: {
    accountId: process.env.CLOUDFLARE_ACCOUNT_ID!,
    databaseId: process.env.CLOUDFLARE_DATABASE_ID!,
    token: process.env.CLOUDFLARE_D1_TOKEN!,
  },
});
```

- Sinh `.env.example` và hướng dẫn load env theo toolchain (ví dụ `dotenv/config` nếu dùng dotenv), token quyền theo docs của tool, scope account disclosure. Với DB hiện hữu, hướng dẫn introspect/pull trước và review file sinh ra; với DB mới, generate migration rồi review. Không auto `push`/`migrate` remote; chỉ đưa lệnh tương ứng phiên bản, cảnh báo có thể đổi/xóa dữ liệu, backup và kiểm tra target. Không tự động ghi đè schema hiện có.

#### Prisma ORM (Workers)

- Hướng dẫn Prisma version tương thích (chọn một version được official guide hỗ trợ, ghi rõ), cài `prisma`, `@prisma/client`, `@prisma/adapter-d1` và dependencies theo version. Dùng datasource `provider = "sqlite"`, generator/output path và Prisma config tương ứng phiên bản; không dùng MySQL/Postgres connector. Hướng dẫn schema đã có hoặc mapping bảng thực, `prisma generate`, Wrangler binding và runtime adapter. Ví dụ runtime sau generate (import path lấy từ config đã sinh):

```ts
import { PrismaClient } from './generated/prisma/client';
import { PrismaD1 } from '@prisma/adapter-d1';
const prisma = new PrismaClient({ adapter: new PrismaD1(env.DB) });
try {
  const result = await prisma.$queryRaw`SELECT 1 AS ok`;
  // Use result in the trusted backend; apply auth before returning real data.
} finally {
  await prisma.$disconnect();
}
```

- Nếu phiên bản được chọn yêu cầu local SQLite URL cho migration config, giải thích đó chỉ là local tooling, không phải URL kết nối D1 production. D1 migration theo official Prisma + Wrangler workflow (generate SQL bằng `prisma migrate diff`, apply local trước, remote chỉ khi user chủ động review). Không áp dụng `prisma migrate dev`/`db push` trực tiếp lên D1 nếu không được version hỗ trợ. Với DB hiện hữu không dùng `--from-empty` để apply lên schema đang có. Nêu rõ hạn chế transaction/adapter và runtime hỗ trợ. Không suy diễn adapter `env.DB` hoạt động trong Node VPS thông thường. External production ngoài Workers dùng Gateway HTTP hoặc native tool được tài liệu xác nhận, không chuyển Gateway thành SQL proxy.

#### TablePlus (desktop database client)

- Hướng dẫn mở TablePlus → New Connection → chọn driver **Cloudflare D1** trên phiên bản/platform hỗ trợ; nhập Account ID, Database ID và Cloudflare API Token theo trường thực tế của driver, không dùng Gateway key. FlareArc auto-fill/copy từng thông tin, link tài liệu TablePlus, token scope/expiry/fallback theo mục 4. Token chỉ đọc nếu client và operation hỗ trợ; nếu cần D1 Edit cho chức năng cụ thể, giải thích quyền rộng và yêu cầu user xác nhận. Không giả định mọi bản TablePlus có cùng form hoặc mọi CRUD được hỗ trợ.
- Test Connection và `SELECT 1 AS ok` do người dùng tự chạy. Không mở deep link chứa raw secret, không lưu token trong connection export mặc định; hướng dẫn credential store của client. Không quảng cáo MySQL Workbench/pgAdmin hoặc DBeaver/DataGrip dùng driver MySQL/PostgreSQL kết nối D1; chỉ hướng dẫn driver D1 riêng nếu có tài liệu xác minh. Đây là tool quản trị trực tiếp qua Cloudflare, không phụ thuộc FlareArc.

#### Wrangler CLI

- Hướng dẫn cài Wrangler theo toolchain, `npx wrangler login` hoặc auth chính thức của CI với token riêng least-privilege; không tái sử dụng session OAuth FlareArc. Chọn đúng account, copy binding/config theo database hiện tại. Ví dụ lệnh đọc (thay tên DB bằng tên thực đã quote shell-safe):

```bash
npx wrangler d1 list
npx wrangler d1 execute "<DATABASE_NAME>" --remote --command "SELECT 1 AS ok"
```

- Hướng dẫn local vs remote, export, migrations list/apply theo docs; ghi rõ thao tác remote mutation cần review/backup, không tự chạy. CLI quản lý Gateway Worker, deploy/rotate/revoke/delete không cần FlareArc theo mục 9.4. Nếu copy config vào repo hiện có, hướng dẫn merge không overwrite binding/route/script khác.

### 8.5. Connection readiness và lỗi

Connect phải phân biệt `Configured`/`Deployed`/`Connection verified`/`Permission required`/`Unsupported`. Sau provisioning, hiển thị endpoint/credential one-time, snippet, nút copy và bước smoke test thực tế; không ép deploy Worker nếu chọn REST/Binding/ORM. Verify key Gateway bằng authenticated GET `/v1/health` chỉ khi user chủ động bấm, sử dụng endpoint đã xác minh, không gửi secret tới arbitrary URL; không phụ thuộc FlareArc để ứng dụng external thực hiện cùng test. Với ORM/client hướng dẫn test tại môi trường của họ, không tuyên bố đã connect chỉ vì config được copy. Giải thích 401 (key/token), 403 (scope/operation), 404 (DB/route), 409 (schema drift), 429 (quota/rate), local vs remote, thiếu binding, secret hết hạn/đã rotate, Worker deployment chưa active. Mọi hướng dẫn độc lập ghi rõ FlareArc tắt không ảnh hưởng runtime đã cấu hình hợp lệ.

## 9. One-click Gateway — lifecycle, deployment và ownership

### 9.1. Configuration model (không database riêng)

Một Gateway = một Worker managed bởi FlareArc, binding tới đúng một D1 UUID trong cùng account. Nhiều Gateway cho cùng DB nếu muốn phân quyền khác nhau. Giữ mô hình đơn giản: một active API key mỗi Gateway, rotate/revoke theo Gateway; không xây user management/RBAC enterprise. Key khác nhau cho app khác nhau bằng cách tạo Gateway riêng. Default read-only và không tự expose bảng/cột nào. User chọn bảng, column read allowlist, writable column allowlist, từng operation, public API alias (slug), allowed filters/sort, max page size. Preview endpoint và dữ liệu có thể bị lộ trước confirm. Cột nhạy cảm (password/hash/token/secret/email...) có cảnh báo heuristic, không tự chọn; heuristic không phải bảo mật thay cho allowlist.

Manifest JSON versioned (mô hình logic, đặt tên field theo codebase): `format_version, template_version, gateway_id, account_id, database_id, display_name, tables[{alias, actual_table, identity_columns, read_columns, insert_columns, update_columns, operations, filters, sorts, schema_fingerprint}], queries[{alias, statement, parameters, output_columns, dependencies, limit, enabled}], limits, revision`. Không lưu raw API key hoặc OAuth token. Query SQL là source code do admin chủ động publish, phải cảnh báo không nhúng secret vào SQL. Manifest có thể embed như JSON module hoặc plain_text binding phù hợp API size; encode bằng serializer, tuyệt đối không chèn SQL/JSON vào JS source bằng nối chuỗi không escape, không eval. Worker template đọc config tin cậy của deployment, không nhận config từ request.

Provider Worker metadata/bindings/source là source of truth. Gateway ID ngẫu nhiên, script name prefix `flarearc-d1-` + suffix unique phù hợp provider, tag/annotation ownership nếu API hỗ trợ. Tìm lại sau logout/restart thông qua list scripts và inspect settings/content/manifest (pagination; chỉ inspect candidates, lazy), validate template/version và D1 binding cùng account/UUID. Không tin prefix/tag/localStorage một mình để update/delete. Chỉ quản lý khi đọc lại được manifest hợp lệ và template integrity (canonical template + manifest/version hoặc hash được tái tính, không tin hash tự khai). Đây là nhận diện resource do app quản lý, không phải chữ ký chống chính Cloudflare account admin. Nếu code bị chỉnh ngoài app, binding thay đổi, manifest không đọc được hoặc version chưa hỗ trợ: hiện Externally modified/Unmanaged, không overwrite/delete; link dashboard/manual management. Không lưu secret trong metadata, không thêm bảng `_flarearc` vào D1, không thêm KV. Nếu provider không cho đọc metadata cần thiết, báo capability blocked thay vì fake persistence.

### 9.2. Deployment flow

1. Xác minh session, account, DB, Worker scopes/capabilities, tên available, account workers.dev subdomain và plan/quota. Nếu chưa có subdomain, cho chọn/confirm đăng ký subdomain bằng API nếu đủ quyền; không đổi account subdomain hiện có. Nếu account-wide policy chặn public Worker, không tự tắt Cloudflare Access hoặc security controls; hướng dẫn chính thức. Hiển thị cost/data exposure trước tạo.
2. Validate manifest và schema mới nhất; check aliases collision, real base tables/columns, identity, operations, filters/sort and query definitions. Chỉ deploy sau confirm explicit. Build small deterministic ESM Worker module + metadata, CSPRNG key ít nhất 256 bit entropy, format URL-safe, prefix nhận diện không chứa secret. SHA-256 verifier của high-entropy key lưu secret binding (`GATEWAY_KEY_DIGEST`); compare constant-time bằng platform crypto hoặc fixed-length constant-work comparator phù hợp, không log key/digest. Không lưu key plaintext trong script/config. Missing/malformed secret => fail closed.
3. Dùng official Workers Script Upload/Version Upload API hoặc Workers API mới nếu phù hợp repository. **Chọn một flow hỗ trợ đầy đủ create/update/read settings/version/deploy/route/secret management**, không trộn contract. Ví dụ script upload legacy supported `PUT /accounts/{account_id}/workers/scripts/{script_name}` multipart `metadata` + `main.js` ES module, `main_module: main.js`, pinned `compatibility_date`, D1 binding `type: d1, name: DB, id: <UUID>` theo multipart docs, `secret_text` cho digest trong cùng deployment. Nếu API version upload dùng trường khác, theo schema hiện hành. Version upload chưa đồng nghĩa deploy: tạo deployment 100% version nếu API yêu cầu, kiểm tra active version. Không dùng wrangler subprocess với OAuth token ở runtime FlareArc.
4. Đảm bảo auth fail-closed và secret đã có trong active version trước enable public route; disable preview URLs nếu API hỗ trợ. `GET /accounts/{account_id}/workers/subdomain`, `GET/POST /accounts/{account_id}/workers/scripts/{script_name}/subdomain` theo API method thực tế. Build endpoint từ actual script name + provider subdomain/route đã xác minh; không nhận arbitrary URL để gọi server. Không động DNS/custom domain của user khi chưa confirm. Default workers.dev nhanh; production custom domain hướng dẫn hoặc cấu hình nếu quyền/API và zone verified, explicit opt-in, không thay DNS record người khác.
5. Đọc lại deployment/version, binding, route, manifest. UI ghi rõ trạng thái `Deployed` nếu upstream xác nhận, `Connection verified` chỉ khi user bấm test và authenticated `/v1/health` thành công. Runtime có thể propagation delay; không claim endpoint usable trước verification. Không agent tự deploy/test live trong quá trình code. Nếu deploy thất bại giữa chừng, ghi trạng thái từng step và resource ID, cleanup chỉ resource vừa tạo và chắc chắn thuộc operation này, có confirm nếu cần; không rollback/overwrite Worker khác. Reconcile after timeout trước retry; không tạo thêm Worker vô hạn. Nếu không thể hiển thị raw key sau retry/restart thì rotate, không giả retrieve.

### 9.3. Update, rotate, revoke, disable, delete

- Update policy/queries: re-read current managed resource + active revision, fresh schema check, preview diff (especially expanded access), confirmation, deploy with same existing verifier/secret preserved bằng documented inherited binding/secret mechanism. Không đọc lại raw secret hoặc overwrite secret bằng empty value. Nếu API không preserve được secret an toàn, yêu cầu rotate kèm update và show once; không silent key reset. Không ghi đè outside changes; lock operation per gateway trong RAM, compare revision/version trước mutation, conflict => reload. Nếu upstream không có CAS, ghi rõ best-effort và không claim cross-client atomicity. Không activate stale config after newer revision.
- Rotate: user confirm old key mất hiệu lực, tạo key mới, cập nhật digest bằng API secret/version supported, activate version nếu cần, verify active version config, show one-time key, note edge propagation. Không tự rollback về version chứa verifier cũ vì sẽ làm key bị revoke hoạt động lại. Không expose key trên provider errors. Nếu state unknown, báo chưa xác nhận và reconcile, hướng dẫn rotate lại nếu mất key.
- Revoke: deploy disabled auth config hoặc replace digest bằng verifier của key random bị hủy, không bỏ auth; old key không còn được chấp nhận sau propagation. Disable route nếu user chọn stop public access, đảm bảo preview/custom domain cũng không bypass auth; `disabled` flag runtime trả 403/503 fail closed khi route còn. Enable lại chỉ sau review, key mới nếu revoked. Không hứa immediate global revoke trong lúc edge propagation.
- Delete: confirm exact Gateway, read ownership/version/binding, xóa Worker do FlareArc quản lý (và route riêng chỉ khi ownership chắc chắn), không xóa D1/table/token/R2. Nếu partial route cleanup thất bại, hiển thị remediation. Không xóa external Worker, không xóa account subdomain. Read status after action, no fake success.
- List API Access: name, target DB, endpoint, allowed operations, deployment/version, created/updated nếu provider trả, status, last key rotation nếu manifest/provider có. Không bịa key last-used; không hiển thị digest/secret. Endpoint và OpenAPI truy cập qua authenticated FlareArc, không public schema docs mặc định. Gateway hoạt động sau FlareArc logout/restart, key vẫn valid tới revoke/rotate/expiry nếu có. API docs ghi điều này rõ.

### 9.4. Export Gateway Project — self-contained, independent maintenance

Bắt buộc có action Export Gateway Project tại Gateway detail/Connect. Xuất ZIP từ managed Gateway đã đọc lại active manifest/template/version và binding thật, hoặc từ validated draft khi chưa deploy/thiếu Workers OAuth (gắn nhãn `Undeployed template`, không có endpoint live). Với managed Gateway hiện hữu không xuất nhầm draft/stale policy; nếu không đọc được hoặc externally modified thì báo không thể tái tạo chính xác và hướng dẫn lấy source bằng Cloudflare, không giả export active. Không fetch arbitrary code URL. Không tạo database/Worker/token hoặc đổi key khi export. Dùng cùng runtime generator với deployment, không xây một bản demo thứ hai. Mô hình file (có thể điều chỉnh đường dẫn theo codebase):

```text
my-d1-gateway.zip
└── my-d1-gateway/
    ├── src/index.js            # runtime thật, hoặc ESM modules tương ứng
    ├── src/manifest.json       # policy/version, không secrets
    ├── wrangler.toml           # account, script, binding, compatibility, routes
    ├── package.json            # pinned Wrangler và scripts dev/deploy/key helper
    ├── package-lock.json       # nếu dùng npm ci, lockfile phù hợp dependency thật
    ├── scripts/manage-key.mjs  # CSPRNG/digest, local only, không gọi FlareArc
    ├── openapi.json            # contract đúng manifest/version
    ├── .env.example            # client URL/key placeholders
    ├── .gitignore              # .env/.dev.vars/local secret files
    └── README.md              # deploy, connect, rotate, revoke, delete, recovery
```

- Export chứa toàn bộ module runtime, manifest và policy được dùng khi deploy, đúng D1 UUID/account/script name/compatibility date, config bindings/limits/optional provider rate limit đã hỗ trợ. Manifest serialization và Wrangler TOML/JSONC quoting an toàn; paths/ZIP entries sanitize và không path traversal. Nếu package manager/lockfile không thể sinh đúng, dùng dependency đã pin + `npm install` có hướng dẫn, không fake lockfile. Không xuất node_modules, binary, DB dump, OAuth token, raw key, verifier/digest, account API token, cookies, runtime logs, signed URLs, .env thật. Query SQL được admin publish nằm trong manifest; cảnh báo export có schema/SQL nhạy cảm, no-store, explicit download, không coi archive là public.
- README self-contained: prerequisites Node/Wrangler version, login Cloudflare trực tiếp, xác minh account/DB, install dependencies, xem config và policy, hướng dẫn deploy existing vs new, key setup/rotate/revoke, authenticated health/list, lỗi, quota, custom domain/routes, Dashboard link và OpenAPI. Không cần gọi flarearc.ndtech.io.vn hoặc bất kỳ host FlareArc nào để build/deploy/runtime. Không yêu cầu database nội bộ, Worker chung, FlareArc OAuth/session, license hoặc service của operator. External dependencies chỉ toolchain/provider cần thiết và đã khai báo.
- Existing Gateway: giữ đúng script name/DB binding và route nếu mục tiêu redeploy tại chỗ, hiển thị endpoint hiện tại; không đổi/xóa route/custom domain/preview settings một cách ngầm. README yêu cầu kiểm tra active version và diff trước deploy để tránh overwrite thay đổi ngoài app; chỉ chọn preserve secret khi Wrangler flow được docs xác nhận giữ binding/verifier hiện hữu, nếu không phải rotate rõ ràng. Không tự khôi phục key cũ sau revoke. Nếu user muốn deploy bản mới, yêu cầu tên script mới, review account/DB/route và tạo key mới, không tái dùng endpoint giả.
- Key helper local dùng CSPRNG ≥256 bit, cùng encoding/hash/verifier format chính xác của runtime, hiển thị raw key một lần để user lưu vào backend secret store; chỉ truyền digest vào Worker Secret `GATEWAY_KEY_DIGEST`. Không dùng online key generator, không gửi secret tới FlareArc, không hardcode demo key, không in digest vào log. Nếu cần temp secrets file dùng exclusive creation, permission hạn chế, file ngoài git, cleanup cả khi thất bại; không đặt secret vào shell history/argv. Hướng dẫn sử dụng official Wrangler secret/deployment command đúng version (`wrangler secret put GATEWAY_KEY_DIGEST` với input digest hoặc deployment `--secrets-file` nếu flow được hỗ trợ), secret có hiệu lực trong active deployment. New deployment phải fail closed nếu thiếu verifier; route không được phục vụ dữ liệu trước khi auth hợp lệ. Không đưa raw key vào secret binding nếu runtime dùng digest. Manual revoke bằng rotate tới random discarded key hoặc disable route/delete Worker có xác nhận; đảm bảo mọi route/preview không bypass auth. Ghi propagation delay, không rollback về verifier bị revoke. Nếu mất key, rotate thay vì retrieve.
- Manual maintenance: document edit manifest/code rồi review policy, validate schema, update version/deploy, rotate/revoke, inspect logs không secret, remove Gateway không xóa D1. Khi sửa ngoài app, ownership/integrity check có thể đánh dấu Unmanaged; không ngăn runtime hoặc đòi FlareArc để tiếp tục. Export không hứa bảo toàn mọi third-party custom config không đọc được; trường nào chưa xác minh thì ghi rõ trong UI/README và không tạo deploy config có thể overwrite nhầm. Không auto-import/deploy project đã sửa.
- UI: nút Export rõ ràng, chọn deployed snapshot hoặc draft nếu có, preview DB/Worker/account/version, giải thích không chứa secrets và cách tự deploy; ZIP tải một lần, dễ mở trên mọi OS. Sau Deploy hiển thị `Runs on your Cloudflare account — no FlareArc runtime required`. Không bắt export để dùng API; happy path vẫn chọn DB → quyền → Deploy → copy env/snippet. Nếu thiếu OAuth Workers permission, export manual là fallback thực tế chứ không giả deploy thành công.
- Unit tests mục 14 kiểm tra ZIP entries/config/manifest/runtime parity, no secrets, path safety và manual key helper digest tương thích runtime. Owner tự thử redeploy export bằng Wrangler tại mục 15; agent không chạy live deploy.

## 10. Gateway runtime — API contract và security boundary

### 10.1. HTTP contract ổn định, versioned

Base path `/v1`, HTTPS only. Bearer key bắt buộc trên tất cả endpoints, kể cả `/v1/health`; không query-string key, không auth qua cookie. API server-to-server, CORS disabled mặc định; không wildcard CORS cho secret-bearing calls. Không publish public data endpoint hoặc allow unauthenticated OPTIONS dẫn tới bypass. Không route generic `/query` nhận SQL. Unknown methods/routes/aliases reject. URL alias slug, decode exactly once, reject malformed encoding/traversal; không map arbitrary path segment thành SQL identifier.

| Method / path | Nghiệp vụ |
|---|---|
| GET `/v1/health` | authenticated `SELECT 1 AS ok`, response minimal, không schema/data |
| GET `/v1/tables/{alias}` | list allowed read columns, bounded pagination, optional allowed filter/sort |
| GET `/v1/tables/{alias}/row` | exact identity qua query params khai báo theo manifest, kể cả composite PK |
| POST `/v1/tables/{alias}` | insert only allowed columns, explicit validation/defaults |
| PATCH `/v1/tables/{alias}/row` | update exact identity, allowlisted changed fields |
| DELETE `/v1/tables/{alias}/row` | delete exact identity, never bulk/unbounded |
| POST `/v1/queries/{alias}` | fixed published query, JSON `params` only, no SQL text |
| GET `/v1/queries/{alias}` | optional only read query với scalar params, if explicitly enabled; POST preferred for sensitive inputs |

Endpoints chỉ tồn tại nếu operation được phép; read-only Gateway không nhận insert/update/delete, không suy đoán từ HTTP method để bypass policy. Tables aliases và column names lấy manifest; generated SQL uses safe quote + binds. List default limit 20/50, max 100 hoặc cấu hình <=200, cursor hoặc validated offset với max hợp lý; deterministic identity order, no arbitrary ORDER BY. Filter params ví dụ `filter[category][eq]=laptop` chỉ parse known grammar và allowlisted fields/operators, enforce max count. No freeform `where`, `select=*`, arbitrary join/order, `sql` parameter. Unknown params/duplicate JSON keys nếu ambiguous reject. Single row identity yêu cầu đủ PK fields, non-null, actual uniqueness; chỉ expose write endpoints cho base table có stable explicit PK, không rowid fallback ở Gateway v1. Composite PK query keys rõ trong OpenAPI; nếu không support trong runtime thì disable those operations, không giả support. Column names/aliases không allow prototype pollution keys or unsafe object merges (use Map/null prototype). Query value conversion validated, 64-bit precision limitation documented; do not silently truncate. For BLOB support either documented base64 conversion with bounds or explicitly excluded; never emit private extra fields from `SELECT *` or trigger metadata.

Response shape (example):

```json
{"ok":true,"data":[{"id":1,"name":"Keyboard"}],"meta":{"limit":20,"has_more":false,"next_cursor":null}}
```

```json
{"ok":false,"error":{"code":"INVALID_INPUT","message":"limit must be between 1 and 100","request_id":"<ID>"}}
```

Status: 200 read/patch/delete with JSON, 201 insert, 400 malformed/validation, 401 missing/invalid key, 403 operation denied/disabled, 404 unknown authorized route or row, 409 constraint/schema conflict, 413 request too large, 429 rate/quota limit, 503 temporary provider unavailable/disabled, 500 generic internal error. No raw SQL/provider errors, stack traces, DB IDs, tokens in external responses. `Cache-Control: no-store`, `Content-Type: application/json`, `X-Content-Type-Options: nosniff`. Use HTTP status + JSON envelope consistently. Do not return full inserted/updated row unless read permission explicitly allows columns; otherwise minimal mutation success/affected count, not data. No last row ID or hidden PK leak unless granted. Error code for upstream unknown mutation outcome; client should reconcile not retry blindly. No idempotency promise without actual persistence.

### 10.2. Security and correctness runtime

- Verify Authorization header format and digest before any D1 query/manifest disclosure; constant-time compare, no logging credentials; malformed/missing config => deny. All route dispatch keyed by known aliases/operations. No dynamic SQL supplied by external app, no `eval`, no raw header forwarding. Fixed template + prepared SQL, binds for values only. Only safe server-generated identifiers from schema and manifest. Explicit projection, no `SELECT *` even after schema evolution. Insert/update deny read-only/generated/unknown columns; PK edits disabled in Gateway v1; avoid returning confidential columns on write. For filter/sort, require readable and explicit allowlist to avoid data side channels from hidden columns. Bound number of params, body bytes (default 256 KiB app policy, check streamed bytes even missing Content-Length), string size, request complexity, result rows, result bytes (default <=2 MiB), timeout, query fanout. Large response => clear error, no partial JSON mislabeled. No unlimited exports via Gateway. Do not rely on JS abort to cancel D1 query.
- Schema drift: validate policy during deployment; runtime check actual table identity/type and relevant schema fingerprint before executing published operations, bounded introspection (include dependencies for fixed SQL; cache only short lifetime if appropriate, never claim instant). Missing/changed column/table/PK/trigger/FK => fail closed `SCHEMA_CHANGED`, require admin review/republish. Do not expose tables replaced with views under same name. Cloudflare account admin can change D1 schema/Worker; model trust account admin and explicitly state checks are defense against accidental drift, not an isolation boundary against malicious account owner; no claim atomic schema checks unless verified. Warn about legitimate triggers/FK cascades: generated write operations on tables with unreviewed side effects disabled by default; explicit admin review/consent for known side effects, invalidate on schema change; no claim table allowlist prevents all cascade/trigger writes. Use known safe identity and exact row predicates. No arbitrary DDL or bulk write endpoint. Do not use D1 as multi-user RLS; key holders have access to all rows of allowed endpoints, and DB admin can modify policy. No row-level isolation unless explicitly implemented in fixed queries by trusted backend.
- Rate limiting: use provider rate limiting binding if supported and clearly document actual semantics (per-location/eventual limits, not global hard quota), configure reasonable per-key/IP abuse limits without adding storage. If unavailable, enforce per-request hard bounds, show warning and recommend Cloudflare rate limiting/WAF for production where plan supports. Never advertise global rate limit based on Worker in-memory counter. Key auth, bounded calls and provider quotas always enforced; no caching private responses. No bypass via alternate methods/route/preview.
- External clients are trusted backends only, API key not for browser/mobile; developer app provides authentication and per-user authorization. CORS not a security boundary. No default public anonymous API, no wildcard table allowlist; credential compromise rotate/revoke. Use minimal errors; D1/Worker usage billed to user. Logs only request ID/method/known endpoint/status/duration, no body/params/auth/result, no full query strings. Provider observability may collect separately; guide user to review settings, never silently enable verbose request logging.

### 10.3. Query to API (publish fixed SQL)

Business flow: admin opens SQL Editor → writes and runs SELECT → Publish as API → choose existing/new Gateway → endpoint alias, param names/types/required/default/max length, output preview, affected tables/columns, read-only permission and limits → review diff → deploy new version → generated docs/snippets. Preview run is explicit, never mutation test. Existing query editor can run arbitrary admin SQL but **publishable subset deliberately stricter**.

V1 Query to API supports single read-only SELECT, fixed output columns, bounded result, scalar bound parameters. Support common WHERE, comparisons, joins and aggregate only if parser/validator can prove all referenced base tables/columns and safe expressions; otherwise fail closed with explanation. Simplicity over full SQLite parser: require explicit projection (no star/hidden columns), known alias resolution, approved functions/operators, no PRAGMA/DDL/DML/RETURNING, no multi-statement/ATTACH, no arbitrary subqueries/CTE/views/virtual tables/table-valued functions unless full allowlist traversal is implemented (default reject). Reject unsupported syntax rather than regex-based allow. Trusted admin authors fixed query; external clients cannot pass identifiers, operator, SQL fragments, limit bypass or SQL body. Validate AST in Rust at publish and again when importing/editing policy; runtime only executes fixed compiled SQL in managed bundle, verifies param schema and dependency fingerprint. Do not accept externally modified bundle as managed. SQL strings/comments safely parsed; comments cannot hide second statement. Use numbered placeholders `?1`, `?2` with clear ordered mapping, validate gaps/duplicates supported by binding API; parameter value type exact (text, boolean as 0/1, safe integer, finite real, null if declared), no arbitrary arrays/objects. Query must have fixed bounded LIMIT for row-returning results or safe server wrapper `SELECT ... FROM (<validated query>) LIMIT ...` verified semantics; no claim LIMIT bounds rows scanned. Reject oversized result and warn expensive queries. No publish write SQL in v1; writes via generated CRUD. Explain this intentional restriction rather than pretend general stored procedures.

Example authored query (when products schema and allowed columns exist):

```sql
SELECT id, name, price
FROM products
WHERE category = ?1 AND price <= ?2
ORDER BY price ASC, id ASC
LIMIT 100;
```

Example request:

```http
POST /v1/queries/search-products
Authorization: Bearer <GATEWAY_KEY>
Content-Type: application/json

{"params":{"category":"laptop","max_price":1000}}
```

Return only fixed allowed output columns. Publish confirms all used columns (including filter/join columns), author must explicitly approve; no privilege extension via aggregate/filter of disallowed data. Result shape stable and OpenAPI generated from parameter/output schema. Update/unpublish uses same lifecycle as Gateway (new version, schema check, diff, confirmation); unpublish removes route. Existing endpoints must not silently change names or access. Export manifest without secrets if user needs manual migration, import only validated config with confirmation; no automatic deploy from uploaded manifest.

## 11. Import, export, Time Travel và Backup to Drive

### 11.1. SQL export/import

- SQL export uses D1 `/export` with `output_format: polling`, optional `dump_options` (all/schema-only/data-only/table selection), default D1-importable compatibility. Initial request returns bookmark; poll with `current_bookmark` according to docs, track `at_bookmark`, messages, status, result signed_url only when complete. Export can block database query service while running; warn before start, poll responsibly with deadlines/backoff respecting provider required interval, cancellation may require stop polling (document exact behavior), no fake percentage. Signed URL expires (docs currently one hour); do not put in logs, use only authenticated job flow, no OAuth header on signed download. SQLite CLI-only dump if offered is explicitly non-importable by D1. Empty table filter means all per provider; UI must not confuse none selected with all. Do not create full dump by SELECT loop.
- SQL import official `/import`: compute documented ETag/checksum for SQL file (MD5 if required by protocol, not security hash); init with `action: init`, receive presigned upload URL/filename, PUT content with required headers/checksum per docs, `action: ingest` with provider contract, poll `action: poll` + bookmark until terminal status. Follow official exact state machine, don't guess fields. Signed upload from browser if CORS supports; otherwise use bounded server stream/multipart with strict limits and progress. No whole-file unbounded RAM, no permanent file on server; if bounded temp file is genuinely required for checksum/stream, use secure temporary storage + cleanup and document reason, do not require persistent volume. For large files not supported by app transport, offer official Wrangler import commands, no silent truncation. Validate file type/size, show target DB and risk, explicit confirm SQL import can execute arbitrary SQL as admin; suggest export first. No split(';') or blind retries. Poll state in RAM, timeout/reconnect outcome unknown, show reconciliation; no claim rollback/atomicity beyond docs. SQL upload progress real bytes, ingest indeterminate/status messages.
- CSV import: choose target existing table, header mapping, preview first rows, per-column type/null/default handling, UTF-8/BOM/quoted newline proper CSV parser; user chooses explicit null marker (empty string not auto NULL), validate required/PK, batch inserts bounded by D1 parameter/statement length limits. Default insert-only, no overwrite/upsert unless explicit supported policy and unique target. Show row errors, inserted/failed/skipped counters, no full-file transaction claim, stop/retry only known failed rows; unknown write outcome requires reconciliation. CSV export current filtered data or selected table with explicit row/page limits, stream pages bounded (not snapshot unless guaranteed), warn cost and concurrent changes; label result scope. JSON export query/table result same. No XLSX/native SQLite file import requirement; link official conversion instructions.

### 11.2. Time Travel

- UI shows actual retention by plan/capability (Free 7 days, Paid 30 days per current docs), no fake timeline of backups. User selects timestamp in local time with explicit timezone → convert UTC ISO8601 → get bookmark via API (or supplied bookmark validation) → preview database and restore target → typed confirmation. Show impact to all apps/Gateways and loss of newer changes; recommend pause writes and export before restore. Don't auto-disable Worker without user confirmation, don't claim exact point if provider resolves nearest bookmark; show actual provider response. Restore via documented `POST .../time_travel/restore` with timestamp/bookmark mutually exclusive as API requires. Record previous bookmark if returned, offer user-directed undo only within valid provider window, not promise guaranteed undo. Rate limits, expiry, unknown outcome handling. Refresh schema, table data, usage and Gateway compatibility after restore; gateway schema drift checks may block old endpoints. No auto replay writes.

### 11.3. Backup to FlareArc Drive

- Optional dependency on existing R2 Drive service (required feature when Drive capability exists, no new R2 architecture). User selects same-account private bucket and destination `Database Backups/<safe-display-name>-<uuid-short>/<UTC timestamp>-<unique suffix>.sql`, exact database identity, confirm export downtime and R2 costs. Preserve jurisdiction/residency: verify compatible storage jurisdiction, do not silently export restricted DB across region; warn data export moves data. Never public backup. Use D1 SQL export default importable, then copy signed download stream to R2 via existing server-side S3 service with bounded streaming/multipart/backpressure, no full buffering. This is explicit backup job exception to Drive browser direct-transfer rule; no new persistent disk/Worker. For large backup if cannot stream safely or credential missing, offer download + upload manually via Drive, explain blocker. No arbitrary URL fetching: only provider signed URL from job, strict HTTPS/approved provider host/path per actual docs, SSRF prevention (resolve public addresses/pin if needed, no private/loopback, no redirect unless revalidated), no bearer or cookies to signed URL. R2 secret server-side only; abort incomplete multipart on failure, unique key/no overwrite, verify object/head size if available, only report saved after provider confirmation. User can navigate to file in Drive. Metadata optional safe info (db UUID/export time/bookmark) no secret or SQL contents in logs. Restore from Drive via explicit import flow with same authorization and warning; do not auto restore. If R2 module missing/disabled, core D1 still fully works; show setup link/SQL download. No scheduler in this spec; manual backup only.

## 12. Usage, limits, performance và cost

- Use D1 metadata file_size + official GraphQL/analytics API if supported and OAuth granted. Fetch aggregate per-account/per-db for selected time ranges (24h/7d/30d if available), rows read/written, query counts, latency, storage; display source/window/timezone and sampling/lag if provider. Avoid expensive queries for dashboard counts; do not estimate usage by counting grid rows. No analytics permission => unavailable with explanation, still show query meta and DB size. No hardcode plan detection; unknown plan shows usage without percent. Plan quota constants documented and centrally configurable, not presented as guaranteed. Distinguish account aggregate vs single DB, included allowance vs hard limit, Free daily reset UTC, paid usage/Workers charges.
- Current docs (reference 2026-11-30, recheck on implementation): Free 10 DB/account, 500 MB/DB, 5 GB/account, 7d Time Travel; Paid 10 GB/DB, 30d Time Travel; SQL statement max 100 KB, bound parameters max 100, table/result columns max 100, string/BLOB/row max ~2 MB. D1 query result provider cap currently 50 MB; FlareArc/Gateway choose smaller practical limits. Keep policy constants centralized; provider may change. D1 pricing read/write rows scanned/modified not returned, index maintenance can add writes; `SELECT ... LIMIT` does not ensure low read count. See official pricing for free included daily reads/writes and paid monthly allowances, do not invent costs. Workers gateway requests/CPU and D1 billed separately, R2 backup costs separate. Cloudflare API global rate 1,200/5 min currently; share budget with other app modules, bounded concurrency and backoff; don't poll analytics every second. No auto upgrade.
- SQL result limit app (e.g. display 1,000 rows, bounded bytes <=8 MiB or repo appropriate), result cap visible and export scope explicit; raw admin SQL cannot be silently modified. Server reqwest streaming read limit, per-session/query concurrency, timeouts. Long import/export controlled asynchronous task within existing app RAM, cancellation and cleanup, job TTL and max active jobs; no durable scheduling. No need new job queue service. Use paginated UI and lazy load; stale cache labels. Do not run repeated validation queries on every rendering.

## 13. Backend implementation boundaries và lỗi

Reuse authenticated server functions/Axum router convention. Do not expose Cloudflare OAuth bearer or Worker management token to WASM. Suggested logical service boundaries (not mandated file tree): `d1_client` (Cloudflare DTOs/API), `d1_schema` (introspection/typed SQL generation), `d1_queries` (admin/editor and results), `d1_transfer` (import/export/backup), `d1_gateway` (manifest validation/template/deploy/lifecycle), `d1_connect` (credential provisioning/snippets), `d1_analytics`, Leptos pages/components. Keep single package, avoid over-abstraction. Use existing account/permission preflight/CSRF/middleware. All mutations POST/PUT/PATCH/DELETE, session ownership, CSRF origin/token protection per existing scheme, no auth based only on URL IDs. Never trust browser-provided capability flag, SQL generated by visual editor must be generated/validated server-side. Admin raw SQL intentionally privileged, never expose to external client.

Logical backend actions: list/get/create/settings/delete database; schema introspection; page rows; insert/update/delete/bulk; schema preview/apply; execute SQL/raw/batch; export/import start/poll/cancel/download; backup/restore; analytics; connection details/token create/revoke; gateway list/preview/deploy/update/rotate/revoke/disable/delete/test/export project; generate docs/Client & ORM guides. Use actual routes/server functions as repository convention, not necessarily duplicate REST APIs. For long tasks server-generated unguessable job ID bound to session/account/db, bounded concurrency and TTL, no raw signed URL in logs. Token provisioning endpoint non-cache, no replay secret; client state clear when close/account switch/logout. All errors map provider codes and meaningful action, no hidden failure. 401 reconnect, 403 missing permission with re-consent/manual alternative, 404 stale resource refresh, 409 conflict/schema mismatch, 429 wait, quota separate, network timeout unknown writes, unsupported explicit. Use sanitized error messages in UI, provider request ID if available. No credentials in logs/panic, no sensitive SQL/params/results in telemetry. Cache control no-store for sensitive response/SSR; do not serialize secret in HTML/hydration. Prevent XSS in SQL/result display (render text, not HTML), CSV formula injection safe mode, filenames/path sanitization. No arbitrary upstream URLs or user-controlled fetch host.

## 14. Unit tests và final validation — một lượt cuối

Write tests alongside code, **do not run them until implementation complete**. Prefer pure function unit tests and mocked provider transport fixtures (no actual network or Cloudflare resource changes). Relevant minimum:

- D1 API envelope, pagination, HTTP 200 with nested query failure, optional metadata, permission/capability/429/unknown outcome, account/DB ownership boundaries and session cache key.
- SQL identifiers with quote/Unicode/reserved words, value binding/injection, NULL/empty/zero/default, numeric precision, BLOB unsupported/allowed conversion, filter LIKE, pagination limits and stable identity; composite/nullable PK, shadowed rowid, read-only view/generated cols; optimistic conflict, affected rows, bulk partial failure, destructive confirmation.
- Schema DDL generation, FK composite metadata, unsupported operation detection, statement parsing quotes/comments/trigger bodies; read-only validation, EXPLAIN, ordered raw duplicate columns, response byte limits and history isolation.
- Import/export protocol initial/poll/complete/error/timeout, signed URL allowlist/SSRF, CSV parser quoting/empty/null/partial results, backup abort/cleanup/no overwrite, Time Travel timestamp UTC/confirmation.
- Token policy least privilege/account scope, one-time secret redaction, permission fallback, connection snippet quoting and placeholder correctness.
- Gateway manifest serialization/escaping, aliases collision, allowlisted tables/columns/operations, stable identity, schema drift, ownership/read-back, stale revisions, deployment partial failure, preserve secret/update/rotate/revoke, no real Cloudflare deploy. Query to API parser reject multi-statement/DDL/DML/PRAGMA/hidden references/unsupported AST, safe binds, fixed limit, parameter type/missing/extra, no external SQL.
- Worker JS runtime unit tests (mock env.DB/prepared statements and request/response): missing/wrong/revoked key, unknown routes, read-only mutation deny, forbidden column/identity/filter/sort, malformed/oversized body, exact SQL binds, no secret/extra row output, result caps, schema drift, error redaction, health, policy/rotation fail closed. Test template in actual source, not duplicate mock implementation. No browser, UI snapshot, E2E or live Worker tests.

- Independent runtime: unit test actual Worker template với chỉ `env.DB`, manifest và verifier (cùng optional Cloudflare binding nếu cấu hình), không FlareArc URL/session/token; mock external fetch để fail nếu runtime gọi mạng ngoài D1 binding/được phép theo provider. Kiểm tra auth/query/health hoạt động không có FlareArc state; kiểm tra logout/session cleanup không revoke external credentials hoặc delete resources. Đây là unit test, không chạy E2E hoặc live Cloudflare.
- Client/ORM guides: config đúng SQLite/D1 dialect, DB/account/binding context, package/runtime mode, placeholder và shell-safe quoting; phân biệt REST token/Gateway key/native binding; không generic TCP URL, không secret vào generated config. Test generator cho Drizzle Kit, Prisma version đã chọn, TablePlus fields được docs xác minh, Wrangler và existing-project merge instructions. Không cài/chạy ORM/client thật chỉ để test UI.
- Export Gateway Project: ZIP path traversal, deterministic runtime/manifest parity với deployment, actual account/db/binding/route/version, stale/modified resource fallback, OpenAPI contract, no raw secret/digest/OAuth/session in archive, `.gitignore`, helper digest + auth compatibility, no FlareArc runtime URLs/dependencies. Test manual draft vs deployed snapshot và preserved/rekey flow logic. Không chạy Wrangler deploy thật, không browser test.

After code complete, run one consolidated pass, using actual repo commands/features:

```bash
cargo fmt --all
cargo test --locked --features ssr
# If Worker template has pure JS tests, run the repository's JS unit test command
# e.g. node --test <actual-test-path> (or existing npm test script, no browser)
cargo leptos build --release
```

If repo needs explicit no-default-features/target or npm build steps, use documented commands. Production build must cover SSR + WASM/assets and Worker template inclusion; no new Node runtime. If failure, fix causes and rerun only relevant command(s), no repeated suites by habit. Report actual PASS/FAIL/not run with reason. No UI/browser testing or deployment. Unit tests should be sufficient for business logic, not chase 100% coverage or overengineer mocks. Do not run test during code implementation. Do not generate actual credentials or create actual DB as part of validation.

## 15. Acceptance criteria và bàn giao cho chủ dự án

Done when code is real, not mock, module works under verified provider contracts, capability-limited actions show honest state with actionable fallback, existing core and R2 remain unchanged in behavior. Document changes to OAuth scope configuration in `.env.example`/README if needed, exact operator re-consent steps, no actual secrets. Add in-app Connect guide and README section/link, one-click copy env/snippets, instructions for custom domain/Workers quota/revoke, manual fallback. README should explain REST vs Gateway vs Binding, no TCP ORM connection, server-side key use, user-owned data, independent deployment, permissions, costs and backup caveats. Include sample requests matching implemented contract, OpenAPI download, Client & ORM guides (mục 8.4) và Export Gateway Project (mục 9.4). Zero FlareArc Runtime Dependency (mục 2.1) là điều kiện bắt buộc để hoàn thành: runtime không có network/auth/config dependency vào FlareArc, resources thuộc account user, manual maintenance không cần FlareArc. No need separate docs website.

Checklist E2E **for owner only — agent does not execute**:

1. Login/re-consent real account, switch accounts; verify existing resources list and no cross-account access; missing D1/Workers/token scopes show proper state. Create test D1 database, check list/details/settings only supported fields.
2. Create table `products` with id INTEGER PRIMARY KEY, name TEXT NOT NULL, price REAL, category TEXT; insert NULL/empty/numeric/default cases, edit/refresh, filter/sort/pagination, delete, composite PK/view handling, destructive confirmation. SQL run selected, parameters, error, result export, EXPLAIN/history/saved query and ER FK relation. Confirm UI responsive/light-dark/keyboard/states visually.
3. Connect REST: copy token/env and run `SELECT 1`, no secret in logs, revoke if created; confirm account-scope disclosure and 403 fallback. Connect native binding snippet points right DB, test own Worker if desired. No direct production user token on frontend.
4. Deploy read-only Gateway into test account with products selected (read only some columns), copy env, curl health/list, invalid key 401, forbidden operation/column denied. Publish read SELECT query with params and check output, reject invalid parameters/SQL injection/unauthorized alias. Explicitly enable CRUD on disposable test table, verify insert/update/delete exact identity and no hidden columns. Change schema to test drift, republish. Rotate key, old fails after propagation, revoke/disable, new status, delete Gateway without deleting DB. Verify FlareArc logout/restart can rediscover Gateway and API continues independently while enabled.
5. Export SQL, import to disposable new DB, CSV import/export, Time Travel restore only disposable DB (confirm affected writes), Backup to private R2 and download/import, no public access. Check limits and errors without deliberately exhausting quota. Verify generated snippets/API docs match actual endpoints. Remove test resources manually when done.
6. Independent-runtime E2E (chỉ owner): trước khi revoke/delete Gateway thử nghiệm, lưu endpoint/key vào trusted test backend, xác nhận health/list/query; tắt container FlareArc hoàn toàn và gọi lại trực tiếp từ external backend, không qua browser FlareArc. Restart/logout, xóa session, OAuth hết hạn hoặc revoke riêng OAuth authorization nếu an toàn, đổi domain hoặc uninstall/mất local state trong môi trường disposable nếu phù hợp; API Gateway, REST token riêng và native binding vẫn hoạt động khi Cloudflare resources/credentials/quota hợp lệ. Không thu hồi nhầm external token để kiểm tra OAuth. Xác minh Gateway không gọi FlareArc và không dùng domain/operator account của app. Không bắt buộc phá hủy production để test; ghi lại điều kiện nào chưa thử.
7. Connect guides: tự thử một supported version Drizzle ORM/Kit, Prisma D1 adapter, TablePlus D1 driver và Wrangler với test DB; verify config/account/DB/binding, token scope, smoke read, local vs remote, missing permissions. Không dùng secret trong frontend. Kiểm tra UX số thao tác tối thiểu, copy đúng config, lỗi actionable.
8. Export Gateway Project: tải ZIP, mở kiểm tra không có secrets/digest/OAuth, runtime/manifest/OpenAPI đúng active deployment; trên môi trường disposable dùng README và Wrangler độc lập để deploy mới hoặc redeploy existing đúng script/route, preserve/rotate key theo hướng dẫn, gọi health/CRUD được phép khi FlareArc tắt, revoke key và kiểm tra old key bị từ chối sau propagation. Xác minh sửa ngoài app không bị FlareArc overwrite; quản lý qua Dashboard/CLI, xóa Gateway không xóa D1. Không yêu cầu agent thực hiện các bước này.
9. Review final lệnh format/unit tests/build agent reported, smoke existing Tunnels/DNS/Drive. No live test required from agent.

Bàn giao: list files/modules changed; implemented functionality, intentional restrictions/capability fallback, exact OAuth scope/permission changes, dependency/build changes, actual test/build outputs, owner checklist. If provider blocks feature because actual client permissions are unknown, implement safe path and explain precisely what user needs to enable; no fake success. No claims of production performance/verified OAuth/deploy before owner test.

## 16. Official references — đọc trong setup, ưu tiên contract hiện hành

Public documentation references (base spec dated 2026-11-30; Client & ORM and independent-deploy references bổ sung đã đối chiếu; API contracts can evolve). Do not use example token values from provider docs.

- D1 REST resource list and query/raw: https://developers.cloudflare.com/api/resources/d1/subresources/database/ ; https://developers.cloudflare.com/api/resources/d1/subresources/database/methods/query/ ; https://developers.cloudflare.com/api/resources/d1/subresources/database/methods/raw/
- D1 Workers binding, types and prepared statements: https://developers.cloudflare.com/d1/worker-api/ ; https://developers.cloudflare.com/d1/worker-api/prepared-statements/ ; https://developers.cloudflare.com/d1/worker-api/d1-database/
- Recommended external API architecture: https://developers.cloudflare.com/d1/tutorials/build-an-api-to-access-d1/
- D1 import/export: https://developers.cloudflare.com/d1/best-practices/import-export-data/ ; https://developers.cloudflare.com/d1/tutorials/import-to-d1-with-rest-api/ ; https://developers.cloudflare.com/api/resources/d1/subresources/database/methods/export/ ; https://developers.cloudflare.com/api/resources/d1/subresources/database/methods/import/
- Time Travel: https://developers.cloudflare.com/d1/reference/time-travel/
- Limits/pricing/analytics: https://developers.cloudflare.com/d1/platform/limits/ ; https://developers.cloudflare.com/d1/platform/pricing/ ; https://developers.cloudflare.com/d1/observability/metrics-analytics/ ; https://developers.cloudflare.com/d1/observability/debug-d1/ ; https://developers.cloudflare.com/fundamentals/api/reference/limits/
- OAuth client and token provisioning: https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/ ; https://developers.cloudflare.com/changelog/post/2026-10-01-account-api-token-provisioning/ ; https://developers.cloudflare.com/fundamentals/api/how-to/create-via-api/ ; https://developers.cloudflare.com/fundamentals/api/reference/permissions/ ; https://developers.cloudflare.com/fundamentals/api/get-started/account-owned-tokens/
- Worker upload metadata/API, versions and routes: https://developers.cloudflare.com/workers/configuration/multipart-upload-metadata/ ; https://developers.cloudflare.com/workers/platform/infrastructure-as-code/ ; https://developers.cloudflare.com/api/resources/workers/subresources/scripts/ ; https://developers.cloudflare.com/workers/versions-and-deployments/ ; https://developers.cloudflare.com/api/resources/workers/subresources/subdomains/ ; https://developers.cloudflare.com/workers/configuration/routing/workers-dev/ ; https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/secrets/
- SQLite syntax/schema semantics: https://www.sqlite.org/lang.html ; https://www.sqlite.org/pragma.html
- Drizzle D1 native runtime and Kit HTTP tooling: https://orm.drizzle.team/docs/sqlite/connect-cloudflare-d1 ; https://orm.drizzle.team/docs/guides/d1-http-with-drizzle-kit ; https://orm.drizzle.team/docs/get-started/d1-existing
- Prisma D1 v7 and Cloudflare example: https://www.prisma.io/docs/guides/v7/deployment/cloudflare-d1 ; https://developers.cloudflare.com/d1/tutorials/d1-and-prisma-orm/
- TablePlus supported drivers and connection docs (verify installed driver version/field labels): https://tableplus.com/docs/overview ; https://tableplus.com/docs/gui-tools/manage-connections
- Wrangler standalone D1 commands, migrations and Worker deployment configuration/secrets: https://developers.cloudflare.com/d1/wrangler-commands/ ; https://developers.cloudflare.com/d1/reference/migrations/ ; https://developers.cloudflare.com/workers/wrangler/configuration/ ; https://developers.cloudflare.com/workers/configuration/secrets/

- Taste Skill local: https://github.com/Leonxlnx/taste-skill

**End of SPEC. Implement in one continuous pass, final validation only, owner performs E2E.**

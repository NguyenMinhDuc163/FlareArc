# Workers Studio

[Hướng dẫn tính năng](FEATURES.md) · [Cấu hình OAuth](README.vi.md#2-scopes) · [Vận hành](RUNBOOK.md)

Workers Studio (`/workers`, mục **Workers**) dùng để viết, kết nối tài nguyên và deploy JavaScript trực tiếp lên account Cloudflare. Không cần zone/domain riêng cho luồng workers.dev. **Pages** là luồng repository/Git builds; một Worker xuất hiện ở cả hai module vẫn là cùng một tài nguyên.

## Tạo Worker đầu tiên

1. Chọn account ở sidebar, mở **Workers → Create Worker**.
2. Giữ tên gợi ý hoặc nhập tên khác, chọn **Hello World**.
3. Nếu account chưa có workers.dev subdomain, dùng **Set up workers.dev** và xác nhận tên. Studio không đổi subdomain account đã có.
4. Bấm **Deploy**, review public exposure rồi xác nhận.
5. Mở detail để đọc active deployment và endpoint được bật. Copy/open URL hoặc chủ động thử trong Playground.

Endpoint đề xuất lúc tạo chưa phải URL live. Nếu upload thành công nhưng cấu hình endpoint/cron lỗi, Worker đã có trên Cloudflare; retry bước còn thiếu trong **Triggers & Domains**, không tạo lại Worker cùng tên.

## Chọn template

| Template | Tài nguyên/secret chính | Mục đích |
| --- | --- | --- |
| Hello World / Blank | Không bắt buộc binding | JSON/health read-only hoặc source khởi đầu |
| REST API | `API_KEY` | Health và JSON echo có bảo vệ mutation |
| D1 CRUD | `DB`, `API_KEY`, schema ví dụ | API dữ liệu có prepared statements và pagination |
| R2 File API | `BUCKET`, `API_KEY` | Đọc/ghi/xóa object riêng, upload giới hạn, chặn overwrite mặc định |
| KV Cache API | `CACHE`, `API_KEY` | Key/value API, TTL và eventual consistency |
| Webhook Handler | `WEBHOOK_SECRET` | HMAC raw body, timestamp window; durable dedup cần ứng dụng tự triển khai |
| URL Shortener | `CACHE`, `API_KEY` | Tạo link có auth, public redirect theo chủ đích |
| Scheduled Job | Cron UTC | Scheduled handler nguyên bản không có public fetch |
| Health Check | Không bắt buộc binding | Trạng thái của chính Worker |
| Email Sender | `EMAIL`, `API_KEY`, sender/recipient đã xác minh | Gửi qua Email Service sau khi Mail setup hoàn tất |
| API Gateway | `SERVICE`, `API_KEY` | Gọi đường cố định của Worker service cùng account |
| Authenticated API | `API_KEY` | API có bearer authentication mặc định |

Chọn resource từ picker của account. Create new D1/KV/R2 cần xác nhận riêng; resource vẫn được giữ nếu Worker deploy lỗi. Với D1 CRUD, xem và xác nhận khởi tạo bảng mẫu, hoặc xác nhận bảng đã tồn tại. Source người dùng không được tự thực thi để khởi tạo schema.

Secret nằm ở input write-only; có thể generate bằng CSPRNG rồi chủ động reveal/copy giá trị mới. OAuth của FlareArc không bảo vệ runtime API cho client của bạn; review authentication trước khi public một endpoint.

## Các tab trong Worker detail

| Tab | Dùng để |
| --- | --- |
| Overview | Phân biệt production version, latest upload, draft; Playground và metrics theo time range |
| Code | Deployed modules/bundle, Monaco, file tree, source export, Save version và Deploy draft |
| Bindings | Xem binding, chọn resource, stage attach/detach vào version |
| Variables & Secrets | Stage plain variables; add/replace/delete secret với review tác động production |
| Deployments | Version/deployment history, promote, rollback và traffic split |
| Logs | Chủ động start/stop tail, filter/search/pause/copy output đã sanitize |
| Triggers & Domains | workers.dev/previews, cron UTC, custom domains/routes và liên kết Access |
| Settings | Diagnostics, cấu hình provider, OAuth permissions, limits tham khảo và delete |

Management source có thể là Git hoặc Unknown; nguồn lần upload không chứng minh account không có Git trigger. Khi có liên kết repository, giữ source of truth của Git và dùng Pages/Dashboard theo hướng dẫn.

## Source, draft, import và export

Monaco được tự host, lazy-load khi mở Code; hỗ trợ JS completion, search, format khi có formatter, undo/redo, nhiều module, thêm/đổi/xóa file, fullscreen và Playground cạnh editor. Đổi tên file không tự refactor import.

Source download từ Cloudflare là modules/bundle do provider trả, không phải project Git/TypeScript gốc. Draft ở memory của tab; không lưu source hay pending secret vào localStorage hoặc database. Rời tab/logout/đổi account có thể làm mất draft; dùng Export draft nếu cần giữ.

Import file/folder/ZIP dành cho artifact sẵn runtime:

- JavaScript ES modules `.js`/`.mjs`, relative imports có module tương ứng, kèm text/JSON/WASM/binary khi phù hợp.
- Wrangler TOML/JSON/JSONC chỉ map field được hỗ trợ; config build/assets/routes/field lạ bị từ chối kèm lý do.
- Chặn path traversal, hidden credential files, symlink, duplicate, node_modules, package/remote/nonliteral imports chưa hỗ trợ. README và `.dev.vars.example` chỉ được bỏ qua có thông báo.
- Guardrails: ZIP/input 16 MiB, expanded modules 32 MiB, một file 8 MiB, tối đa 256 entries/module files; Cloudflare áp dụng bundle/plan limits riêng.

Không deploy raw TypeScript/framework/npm project như thể đã bundle. Dùng Pages/Git hoặc artifact đã build bên ngoài. Guard import server mang tính bảo thủ; import-like text trong comment/string có thể cần chỉnh source hoặc dùng artifact/Git flow.

Export chứa source hiện có, config biểu diễn được, README giới hạn và secret-name placeholders. Secret input, OAuth token và tail capability không được đưa vào export. Với bundle/complex config, review cấu hình trước khi deploy bên ngoài; không coi export là bản sao đầy đủ của repository.

## Save version, deploy và rollback

| Thao tác | Tác động |
| --- | --- |
| Save version | Upload một version chưa đổi production traffic |
| Deploy draft | Upload rồi promote ID version trả về tới 100% |
| Deploy version / rollback | Đổi production traffic sang version đã có |
| Gradual deployment | Tối đa hai version, tỷ lệ dương, tổng 100% |
| Secret write/delete | Có thể tạo deployment production ngay; UI yêu cầu review riêng |

Studio đọc lại snapshot trước mutation để phát hiện thay đổi bên ngoài. Strict binding inheritance chỉ dùng khi active là một version 100% trùng latest upload. Sau khi lưu inactive version, có thể cần promote bản phù hợp trước khi tiếp tục chỉnh source. Compatibility date/flags của Worker cũ được giữ nguyên trong direct edit.

Upload thành công nhưng promote lỗi: giữ version ID, mở Deployments và retry promote; không upload lại bản trùng. Khi timeout/chưa rõ kết quả, dùng **Recover recent operations** và đọc trạng thái Cloudflare. Journal chỉ giữ phase/ID trong RAM tối đa 30 phút; restart/relogin có thể mất journal, không làm mất version tại Cloudflare.

Rollback chỉ đổi code/version traffic; không khôi phục D1/KV/R2 data, domain hoặc cron. Delete cần nhập đúng tên, không force mặc định và không cascade xóa resource được binding.

## Endpoints, cron và Playground

workers.dev production và preview URL được bật/tắt riêng. Tắt workers.dev không chứng minh toàn bộ Worker private: custom domain/route còn có thể truy cập. Custom Domain làm Worker thành origin; Route yêu cầu origin DNS proxied phù hợp. Studio không tự ghi đè DNS/Tunnel/Pages/route đang thuộc tài nguyên khác.

Cron dùng UTC và chạy trên Cloudflare ngay cả khi FlareArc tắt. Update đọc/merge lại danh sách, không tự xóa lịch khác. Không có nút giả Run now; source tùy ý cần tự có scheduled handler đúng.

Playground chỉ gửi khi bấm Send, từ browser tới HTTPS endpoint đã chọn, không gắn OAuth/cookie FlareArc, không theo redirect tự động. Có Cancel, timeout 30 giây, request/response preview tối đa 256 KiB và snippets cURL/JS/Python/Rust. CORS/Access/network có thể ngăn browser đọc response; dùng snippet hoặc mở endpoint theo quyền thực tế, không có proxy vượt CORS. Response được render như text/JSON, không chạy HTML/JS trả về.

## Logs và analytics

Tail chỉ mở khi bấm Start, được relay qua backend có session/account/Origin validation; browser không nhận capability URL. Stop, account switch, logout, expiry hoặc disconnect sẽ kết thúc stream và best-effort cleanup tail do phiên tạo.

UI giữ tối đa 500 events/2 MiB, có drop notice, search/filter và pause scroll. Redaction là best-effort; tránh log secret từ Worker. Không có event không chứng minh Worker healthy. Studio không lưu lịch sử log tại local database và không tự bật dịch vụ Observability có phí.

Analytics dùng dữ liệu GraphQL theo account/script/time range, có sampling/lag/retention và cache ngắn. CPU P50/P99 được hiển thị theo group, không cộng percentile. Không lấy sample logs làm quota còn lại của account.

## Limitations

| Trường hợp | Hành vi hiện tại |
| --- | --- |
| Git-managed, active split/khác latest, source/provenance chưa xác minh | Direct edit bị chặn hoặc source read-only; review Deploy/Dashboard |
| Assets, Durable Objects/Workflow/migration state, cấu hình lạ, custom limits hoặc placement không round-trip được | Giữ tài nguyên, không strip config để upload |
| Tạo Worker arbitrary/private mới | Bị chặn vì immediate upload và tắt endpoint là hai mutation riêng; tạo private trong Dashboard rồi mở lại tại Studio |
| Scheduled template nguyên bản | Có thể tạo không public fetch; endpoint/previews được cấu hình và kiểm tra sau upload |
| DNS/domain/route conflict hoặc certificate chưa xác minh | Review Dashboard/provisioning; không gọi HTTPS ready chỉ vì đã gắn domain |
| Thiếu scope, product setup hoặc plan | Hiện lỗi/capability thật, grant/reconnect hoặc Dashboard fallback |
| Tail host/protocol ngoài contract relay hỗ trợ | Chuyển Dashboard Real-time logs; không thử URL tùy ý |
| Provider thay đổi giữa các request | Lock/digest giảm overwrite, không bảo đảm transaction với Dashboard/Git bên ngoài |

## Cấu hình operator

Dùng OAuth scopes đã đăng ký cho scripts/content/settings/version/deployment/subdomain và tài nguyên được chọn. Tail, analytics, domain/zone và Mail có quyền riêng theo tính năng. Studio không cần token-admin chỉ để upload JavaScript. `CF_OAUTH_WORKERS_SCOPES` là subset base/optional dành cho Grant permissions; xem [setup guide](README.vi.md#2-scopes).

Build assets qua `npm run build:assets` để tạo Studio/Monaco/worker JS/CSS cùng origin. Node chỉ dùng lúc build. Build/version/CI dùng hướng dẫn chung ở [BUILD.md](BUILD.md); không có pipeline hay version riêng cho Studio.

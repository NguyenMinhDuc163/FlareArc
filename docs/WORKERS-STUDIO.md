# Workers Studio — bàn giao triển khai

Workers Studio được gắn vào `/workers`, dùng chung account selector, OAuth/session RAM, Origin/CSRF guard, Cloudflare client và danh sách Worker với Deploy. Rollback của Deploy dùng chung orchestration/lock với Studio; xóa Worker dùng adapter Deploy hiện có. Không thêm database, service hay Node runtime.

Code mới: `src/server/workers.rs`, `src/pages/workers.rs`, `js/workers-{studio,editor,templates}.js`, hydration bridge `public/js/workers-loader.js`, `style/workers.css`, `scripts/build-workers.mjs`. Vault chứa journal ID/thao tác và cache metrics ngắn theo session/account; logout xóa chúng. Draft/source/secret input chỉ ở memory của tab, không localStorage. Đổi account hoặc rời module hủy request, đóng tail, dispose editor/models/workers.

## Nghiệp vụ

- Danh sách/search/filter theo nguồn và deployment đã xác minh; trạng thái chưa đọc được ghi Unknown, không suy diễn từ thời điểm sửa. Không tải source hoặc mở tail hàng loạt. URL/trạng thái ở overview chỉ lấy từ detail đã đọc, tránh N+1 trên mọi Worker.
- Tạo Worker từ 13 lựa chọn gồm Blank/Hello, REST, D1 CRUD, R2, KV, webhook HMAC, shortener, cron, health, email, gateway và authenticated API. Các mẫu dữ liệu riêng hoặc mutation fail closed bằng secret. D1 schema mẫu chỉ khởi tạo khi người dùng xác nhận, qua SQL service hiện có.
- Monaco ESM tự host, lazy-load; file tree, nhiều module, thêm/đổi/xóa file, JS syntax diagnostics, search/format, undo/redo bằng phím, fullscreen, editor/playground split và responsive layout. Source tải từ Cloudflare được ghi là deployed modules/bundle, không gọi là Git source gốc.
- Import JS/MJS, folder, ZIP với parser TOML/JSONC; path, symlink, file count, byte/ratio guards. Reject npm/remote/nonliteral imports và cấu hình chưa biểu diễn được, không chạy source/build hook. Guard import phía server mang tính bảo thủ; source hợp lệ có import-like text trong comment/string có thể cần artifact đã bundle hoặc Git Deploy.
- Save version chỉ POST versions; Deploy draft upload trước rồi promote ID thật. Strict binding inheritance chỉ khi active 100% trùng latest và snapshot chưa đổi. Version đã save nhưng promote lỗi được giữ lại; retry promote trong Deployments, không upload lại. Rollback và split tối đa hai version, tổng 100%.
- Resource picker D1/KV/R2/Service/Mail đọc account thật; tạo D1/KV/R2 chỉ sau xác nhận chi phí. Binding changes theo tên, revalidate ownership, giữ binding khác bằng strict inherit. Secret riêng write-only, kiểm tra trùng tên, cảnh báo mutation có hiệu lực production, clear field sau thao tác.
- workers.dev onboarding không đổi subdomain có sẵn; production và previews là hai tùy chọn độc lập. Cron update đọc lại/merge theo expression, digest chống overwrite lịch bên ngoài. Custom Domains/Routes kiểm tra account/zone, DNS và conflict, không thay DNS/Tunnel/Pages hiện hữu. Access dùng module Applications hiện có, không tự tạo bypass policy.
- Playground browser fetch theo user action, HTTPS endpoint do provider xác nhận, credentials omit, redirect error, origin/path guard, cancel/30s, request/response preview 256 KiB; CORS/Access/network error thật. Không server proxy. Copy cURL/JS/Python/Rust có placeholder cho credential đã nhận diện.
- Tail relay dùng `trace-v1` theo implementation Wrangler chính thức, không đưa capability URL/OAuth token xuống browser. Một stream/session, tối đa 64/process; message/frame bound; logout/expiry/disconnect cleanup tail ID do session tạo; buffer UI 500 events/2 MiB, search/outcome/pause/copy và thông báo drop. Không lưu log xuống disk. Redaction là best-effort.
- GraphQL `workersInvocationsAdaptive` lọc account/script/time, cache RAM 30s; hiển thị request/error và CPU P50/P99 theo từng group, không cộng percentile. Metrics/no data/permission/partial GraphQL errors tách biệt. Không đo quota cá nhân từ logs hay sample metrics.

## Dependencies và build configuration

Npm khóa `monaco-editor 0.55.1`, `acorn 8.15.0`, `json5 2.2.3`. Cargo bổ sung dependency SSR-only `multer`, `regex`, `toml`, `json5`, `tokio-tungstenite` với TLS roots. Cargo.lock và package-lock đã cập nhật; không nâng cấp hàng loạt dependency hiện có.

`build:assets` gọi thêm `build:workers`; script bundle Studio/Monaco/JS/JSON workers vào `/js`, CSS/icon font cùng origin. Docker và cả hai workflow hiện có đều dùng `build:assets`, nên không cần pipeline mới. CSP giữ script/worker cùng origin; `connect-src https:` cho Playground direct fetch tới hostname account, không thêm unsafe-eval. Server vẫn không có Node runtime.

Dependency setup đã dùng npm `--ignore-scripts`; Cargo chỉ cập nhật lockfile, không chạy compiler. Các asset bundle mới **chưa được tạo** trong phiên coding; build pipeline của chủ dự án sẽ tạo chúng.

## OAuth và giới hạn cần đối chiếu với account thật

Đối chiếu `GET /oauth/scopes`, registration của OAuth client và quyền account/user. Ví dụ chính thức hiện có `workers-platform.read`/`workers-platform.write`; **không coi API Token permission label là OAuth scope ID**. Studio có action Inspect OAuth permissions, hiển thị registry, configured/requestable scopes và grant đã biết. Link grant dùng flow OAuth sẵn có `access=workers`, chỉ thêm subset `CF_OAUTH_WORKERS_SCOPES` đã được operator đăng ký trong base/optional scopes; không tự xin toàn bộ optional scopes cấp phát token. Để rỗng nếu quyền Workers đã nằm trong base scopes. Không nhận API key.

Quyền cần theo tính năng: Workers scripts/content/settings/version/deployment read/write; tail; account subdomain; Analytics read; D1/KV/R2 read và create/write khi sử dụng; Mail destinations/sending read; zone/DNS/routes/domain khi cấu hình hostname. Access vẫn theo quyền riêng của module Access. Không cần Analytics/zone để upload Worker đơn giản. Không xin token-admin để upload code. Operator phải thêm các scope ID thực sự hỗ trợ vào OAuth client/config; session cũ cần reconnect.

Giới hạn hiện được chặn rõ trong sản phẩm:

- Git-managed, legacy source thiếu entrypoint/provenance, active split hoặc active khác latest: direct source mutation bị chặn. Management source không có bằng chứng được ghi Unknown; nguồn của lần upload không chứng minh không có Git trigger.
- Assets, Durable Objects/Workflow/migration state, cấu hình lạ, custom limits hoặc placement không thể round-trip bằng stable version metadata: read-only; mở Deploy/Dashboard, không strip cấu hình.
- Stable immediate script creation và tắt endpoint là các mutation riêng. Không cam kết private atomic: Studio chặn tạo Worker arbitrary/private mới; có thể tạo private trong Dashboard rồi mở tại Studio. Mẫu Scheduled nguyên bản không có fetch handler vẫn tạo được, rồi xác minh endpoint/previews tắt. Các mẫu HTTP công khai yêu cầu review exposure; mẫu nhạy cảm có auth/secret ngay trong upload đầu.
- Tail host chỉ cho `wss://tail.developers.workers.dev` và protocol đã đối chiếu. Provider trả host/contract khác sẽ báo unsupported và hướng Dashboard, không thử URL tùy ý. Không triển khai lịch sử Observability query khi chưa xác minh account feature/plan; không tự bật tính năng tính phí.
- Domain có DNS/route hiện hữu được chuyển Dashboard để review thay vì overwrite. Route cần origin record proxied có sẵn. Certificate/provisioning chưa có bằng chứng không được gọi HTTPS ready.
- Import chỉ map field được hỗ trợ; routes/assets/build scripts và nested field khác bị reject kèm lý do. ZIP/folder runtime sạch; `.env`, `.dev.vars`, `.git`, node_modules và symlink bị từ chối; chỉ README và `.dev.vars.example` được bỏ qua có thông báo.
- Lock/digest không ngăn được race với Dashboard/Git trên hệ thống bên ngoài. Mutation timeout cần đọc lại Cloudflare hoặc dùng Recover recent operations; không blind retry. Journal chỉ giữ ID/phase trong RAM tối đa 30 phút, restart/relogin có thể mất.
- Bundle provider quota, entitlement, sender domain/recipient và OAuth thực tế vẫn do Cloudflare xác nhận. Giá trị limit reference không phải quota còn lại của account.

Không tìm thấy `AGENTS.md` áp dụng hoặc `SPEC.md` trong checkout/ancestor đã kiểm tra. Đã dùng SPEC-WORKERS, các SPEC module liên quan, source/README hiện tại và Taste Skill local `.agents/skills/design-taste-frontend/SKILL.md`; Section 0 ghi đè yêu cầu build/browser của tài liệu cũ và skill.

## Kiểm tra và checklist dành cho chủ dự án

Không viết unit test mới. Không chạy build, cargo check/clippy/test, frontend/WASM/Docker build, dev server, browser/UI/screenshot/E2E hoặc CI/CD. Không login hoặc gọi account production, không tạo/xóa/deploy tài nguyên thật, không commit/push. Đã chạy `cargo fmt --all` một lượt, sau đó `rustfmt` riêng các file có chỉnh sửa cần thiết; `node --check` trên 5 file JS/MJS; Acorn parse cú pháp 13 template (không thực thi template); kiểm tra manifest/lockfile, SSR-only dependency gates và đường dẫn Monaco bằng đọc/parse file; `git diff --check`. Chưa có bằng chứng compile/CI pass.

Chủ dự án thực hiện:

- [ ] Build asset + SSR/hydrate bằng quy trình hiện có; kiểm tra CSP/MIME, Monaco/JS/JSON workers và Docker runtime.
- [ ] Account 0 zones, thiếu quyền, đổi account/logout khi draft/request/tail đang mở; không lẫn dữ liệu.
- [ ] Hello World/subdomain/endpoint, từng protected template, D1 schema consent, picker/create và secret write-only.
- [ ] Multi-file/import ZIP/config/path/binary/export; source gốc khác deployed bundle; giữ binding/secret/date/flags/cron khi edit.
- [ ] Save inactive, deploy, rollback/split, stale base, upload success/promote failure, mutation timeout/recovery.
- [ ] workers.dev/previews, domain/route conflicts và certificate pending; cron UTC không mất lịch khác.
- [ ] Playground Send/Cancel/CORS/redirect/size limits/snippets; tail thật/expiry/stop/logout/drop/redaction; GraphQL no-data/permission/sampling.
- [ ] Delete confirmation/dependencies, không force/cascade D1/KV/R2; dark/light, keyboard và responsive UI.

Nguồn contract: [Upload](https://developers.cloudflare.com/api/resources/workers/subresources/scripts/methods/update/), [Version strict inherit](https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/versions/methods/create/), [SDK version metadata](https://github.com/cloudflare/cloudflare-typescript/blob/main/src/resources/workers/scripts/versions.ts), [Wrangler download](https://github.com/cloudflare/workers-sdk/blob/main/packages/wrangler/src/cfetch/internal.ts), [Wrangler tail](https://github.com/cloudflare/workers-sdk/blob/main/packages/wrangler/src/tail/createTail.ts), [Analytics](https://developers.cloudflare.com/analytics/graphql-api/tutorials/querying-workers-metrics/), [OAuth](https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/), [Monaco ESM 0.55.1](https://github.com/microsoft/monaco-editor/blob/v0.55.1/docs/integrate-esm.md).

## Xác minh build sau merge — 05/12/2026

Theo yêu cầu mới của chủ dự án, đã chạy `npm ci --no-audit --no-fund`, `npm run build:assets` và `cargo leptos build --release`. Lượt đầu phát hiện 11 lỗi biên dịch ở bản dịch D1/Mail, toast borrowing/lifetime, Signal của Remote Access và import trait Workers. Đã sửa và build lại SSR/hydrate release thành công (exit 0).

Đã kiểm tra binary ELF, WASM, `target/release/hash.txt` và các asset Studio/Monaco trong `target/site` theo đầu vào đóng gói CD hiện có. Còn compiler warnings không chặn build; cargo-leptos cũng báo không phân tích được tag Binaryen mới nhất `134.a`, nhưng bước wasm-bindgen vẫn hoàn tất. Không chạy unit test/UI/E2E, không khởi động server, không gọi Cloudflare production hoặc kích hoạt CD trong lượt này.

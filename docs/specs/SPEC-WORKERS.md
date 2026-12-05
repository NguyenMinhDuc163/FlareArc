# FlareArc Workers Studio — SPEC-WORKERS.md

Đặc tả triển khai dành cho coding agent | Cloudflare Workers / Serverless | 05/12/2026

## 0. CHỈ THỊ BẮT BUỘC — IMPLEMENTATION FIRST, OWNER BUILDS & TESTS

Đọc toàn bộ file này, `SPEC.md`, `SPEC-DEPLOY.md`, các SPEC liên quan, `AGENTS.md` nếu có và codebase thực tế. Đây là nhiệm vụ triển khai code đầy đủ, không phải nhiệm vụ viết kế hoạch hoặc tạo mockup. **Quy trình tại mục 0 ghi đè các chỉ thị build/test trong những SPEC cũ đối với nhiệm vụ Workers Studio.** Không thay đổi nghiệp vụ hay quy tắc bảo mật khác của dự án.

- Đọc source, Cargo.toml/Cargo.lock, JS asset pipeline, Dockerfile, auth, Cloudflare client, router, UI components và module Deploy hiện có. Đọc Taste Skill local. Xác minh API contract và chữ ký thư viện cần dùng từ tài liệu chính thức. Chuẩn bị dependency cần thiết một lượt trước khi triển khai, không upgrade hàng loạt hoặc thêm framework không cần thiết.
- **Logic nghiệp vụ trước:** triển khai liên tục từ đầu đến cuối, đúng nghiệp vụ, đúng cú pháp, type, ownership/lifetime, SSR/hydration, feature flags và API contract. Không overthinking, overengineering, chia phase xin duyệt, nghiên cứu kéo dài, lặp lại plan hay dừng ở UI skeleton. Tự xử lý quyết định nhỏ theo convention hiện có. Không phá chức năng đang chạy.
- **Unit test tùy chọn:** chỉ viết test nhỏ cho logic quan trọng (ví dụ binding merge, validation, trạng thái partial failure) nếu hữu ích. Không bắt buộc viết test, không tạo test framework/fixtures/coverage mới, không xóa hoặc vô hiệu hóa test có sẵn. Không chạy test giữa chừng. Nếu có test, chỉ được chạy một lượt ở cuối khi thực sự không phát sinh compile/build; với Rust `cargo test` cần biên dịch thì để chủ dự án chạy. Quy tắc không build luôn ưu tiên cao hơn việc chạy test cuối.
- **TUYỆT ĐỐI KHÔNG BUILD ứng dụng:** không `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `cargo leptos build`, `cargo leptos watch`, npm/pnpm build, WASM build, asset bundle build, Docker build, khởi động dev server, CI/CD hoặc công cụ tương đương phát sinh compile/build. Không chạy build script gián tiếp. Được đọc lockfile, tải/cập nhật dependency cần thiết và chỉnh script/config build cho chủ dự án sử dụng; không chạy scripts tự động build trong khi setup. Không bật watcher biên dịch. Có thể dùng chẩn đoán tĩnh đã có nếu không kích hoạt compile.
- **Không UI/browser/screenshot/integration/E2E testing**, không đăng nhập tài khoản thật, tạo/xóa Worker, gọi endpoint production hay chạy test deploy để xác minh. Chủ dự án tự build, test và E2E. Bỏ qua các bước kiểm thử trực quan của Taste Skill nếu có, nhưng áp dụng đầy đủ phần thiết kế và implementation. Chỉ thị này dành cho quá trình coding agent, không loại bỏ HTTP Playground hoặc chức năng deploy mà sản phẩm cung cấp cho người dùng.
- Sau khi hoàn thành code, rà soát một lượt các imports, module declarations, types, dependencies, lockfile, serialization, SSR/client feature gates, assets path, CI conventions và lỗi cú pháp. Chạy formatter không biên dịch (ví dụ `cargo fmt --all`) một lượt nếu phù hợp; chỉ chạy lại formatter đối với phần sửa cần thiết. Không tuyên bố compile/CI pass nếu chưa build. Không hứa code chắc chắn không có lỗi compile khi không được chạy compiler.
- Không tự commit/push, bật CI, public deploy hoặc thay đổi hạ tầng thật. Không hardcode credential, không mock/fake success. Nếu API/OAuth không hỗ trợ một thao tác, thực hiện các phần còn lại, hiển thị trạng thái thật và fallback chính thức, báo blocker cụ thể. Không dùng private Dashboard API, token operator hay auth bypass.
- Bàn giao ngắn gọn bằng tiếng Việt: nghiệp vụ đã triển khai, file/dependency/config mới, OAuth scopes cần cấp, giới hạn chưa giải quyết, checklist E2E để chủ dự án thực hiện. Nêu rõ format/validation nào thực sự đã chạy, unit test nào được viết (nếu có), **chưa build/chưa chạy test biên dịch/chưa E2E**. Không tự thực hiện các bước này để đánh dấu checklist.

## 1. Product vision & phạm vi

Workers Studio là môi trường tạo, sửa, cấu hình và triển khai serverless trực tiếp trên FlareArc. Sidebar hiển thị `Workers`, tên màn hình `Workers Studio`, tagline `Write. Connect. Deploy.`. Người dùng tập trung vào nghiệp vụ API, webhook, cron hoặc function; FlareArc xử lý hạ tầng qua Cloudflare API. Trải nghiệm lấy cảm hứng từ Supabase Edge Functions, Vercel và editor Cloudflare, không sao chép UI của họ.

**Luồng mặc định:** đăng nhập Cloudflare → Workers → Create Worker → chọn template/nhập tên → Deploy → nhận endpoint HTTPS. Người đã cấp quyền, có account subdomain và chọn template đơn giản không cần CLI, không cần cài Node/Wrangler, không cần tự lấy Account ID hay API Key, không cần domain riêng. Nếu cần tài nguyên/secret/consent thật, chỉ yêu cầu đúng thông tin đó; không tạo nhiều màn hình bắt người dùng điền lại dữ liệu đã có.

Phạm vi: quản lý Worker hiện có; quick create/template library; JavaScript module editor; import source module tương thích hoặc artifact đã bundle; smart configuration; direct deploy/version upload; automatic bindings; env vars/secrets; workers.dev onboarding; domain/route; cron; versions/deployments, rollback/traffic splitting; HTTP Playground; code snippets và project export; logs/analytics/limits; security và permission recovery. GitHub import/build thuộc module Deploy, dùng lại luồng đó. Tất cả phần khả thi trong tài liệu là phạm vi triển khai, không tự chia MVP/phase rồi bỏ phần nâng cao.

Không xây runtime serverless riêng, compiler/build runner đa ngôn ngữ, npm registry, IDE desktop đầy đủ, marketplace, Git host, hệ thống billing hay database của FlareArc. Không thực thi code người dùng trên Axum server, không chạy npm install hoặc shell command từ source upload. Không tự migrate Pages Functions, Workers for Platforms, Durable Objects, Containers hoặc dự án Git sang mô hình direct-edit. Các tài nguyên phức tạp vẫn được hiển thị theo khả năng API, chỉ cho chỉnh sửa các thao tác bảo toàn được cấu hình.

### 1.1. Quan hệ với FlareArc Deploy

Deploy = import repo/website, Cloudflare native builds và CI/CD, static assets. Workers Studio = direct code, templates, serverless config. Một Worker Cloudflare chỉ là một resource, không tạo bản sao khi mở ở hai module. Dùng chung client, models, permission mapping, source/versions/deployments, bindings, domains, logs và error handling hiện có; không tạo hai backend CRUD khác nhau. Nếu repo đang được Cloudflare Builds quản lý, ghi rõ `Git-managed`, link về Deploy/repository; cấu hình repo có thể ghi đè chỉnh sửa trực tiếp. Không tự ngắt Git, disable trigger hoặc thay đổi source of truth. Nếu không xác định được nguồn quản lý thì ghi Unknown, không suy diễn là direct-managed. Cho phép quản lý read-only và thao tác an toàn; chặn sửa code nếu không thể đảm bảo giữ nguyên các thành phần. Không bắt buộc module R2/D1/KV/Mail đã hoàn thành mới mở Studio: dùng client chung hoặc resource picker tối thiểu qua API chính thức, link tới module nếu có; không triển khai lại toàn bộ module khác.

## 2. Kiến trúc và dependency

Giữ Rust + Leptos SSR/hydrate WASM, Axum/Tokio, Tailwind, Lucide, reqwest/Serde, Cloudflare OAuth server-side. Một app, một container, một cổng HTTP, không DB/Redis/worker service riêng. Cloudflare là nguồn dữ liệu thật về Worker, version, deployment, bindings, secrets, triggers, metrics. Session, cache ngắn hạn, pending operations và tail buffer nằm trong RAM, gắn đúng session/account/worker. Restart có thể mất draft RAM và tiến trình điều phối; trạng thái deployment phải đọc lại từ Cloudflare.

Browser: editor, import/export, draft state, resource selection, request playground, render logs. Backend: auth/permission, validation, Cloudflare calls, multipart upload, version/deploy orchestration, safe stream relay, quota/error mapping. Cloudflare chạy code người dùng. Git build do Cloudflare đảm nhiệm theo SPEC-DEPLOY. Không cần Node server trong production; JS bundler ở build-time hiện hữu có thể đóng gói Monaco và interop. Không mang compiler Node hay npm runtime vào server chỉ để deploy Worker đơn giản.

Tích hợp `monaco-editor` qua JS interop/wasm-bindgen theo asset pipeline hiện tại, lazy-load khi mở Editor. Tự host JS, CSS, language worker assets đúng base path, MIME, CSP; không phụ thuộc CDN. Dùng reqwest multipart/stream và thư viện multipart parser nếu cần, ZIP parser có giới hạn, WS client theo stack hiện hữu nếu cần tail. Chọn phiên bản tương thích lockfile; chỉ bổ sung dependency thực sự dùng. Không chuyển app thành React, không dựng service frontend riêng. Đọc hướng dẫn Monaco ESM/worker của phiên bản cài trước khi tích hợp; teardown listeners, model, worker khi unmount. Không chạy build để kiểm tra trong nhiệm vụ agent.

## 3. Account onboarding, OAuth, permission & trạng thái

Workers là account-level: **0 zones vẫn sử dụng được.** Tận dụng selected account sau login, auto chọn khi chỉ có một account và cho phép đổi account. Không block dashboard vì domain rỗng. Danh sách tài nguyên rỗng, thiếu quyền, chưa setup, billing required và API lỗi phải là các trạng thái riêng. Không dùng Zone ID thay Account ID. Chỉ yêu cầu zone khi cấu hình route/custom domain/Access tương ứng.

Cloudflare OAuth là cơ chế xác thực duy nhất, access/refresh token chỉ ở server RAM. Kiểm tra scope đã cấp, scope mà OAuth client được phép request và quyền thực tế của user/account. Nguồn chính thức `GET /client/v4/oauth/scopes` và API permissions. Tài liệu OAuth hiện có ví dụ `workers-platform.read`/`workers-platform.write`; đối chiếu registry, endpoint và cấu hình client thật, không đồng nhất tên API Token permission như `Workers Scripts Write` với OAuth scope. Scope có không đảm bảo user có quyền với từng Worker. Tối thiểu quyền đọc/ghi Workers, quyền đọc tài nguyên D1/R2/KV/Mail khi cần, Analytics đọc, quyền zone/routes chỉ khi gắn domain; Access quyền riêng nếu dùng tính năng đó. Không xin quyền quản trị token chỉ để upload Worker.

Preflight read-only: kiểm tra account, list Worker, status account subdomain, resource picker cần thiết. Không tạo thử/xóa thử để chứng minh quyền. Phân biệt read-only, write unverified, missing permission và ready theo dữ liệu có thật. Khi 401 dùng cơ chế refresh chung tối đa theo policy hiện có; khi 403 không kết luận resource không tồn tại; đề xuất grant permission/reconnect chính thức. Nếu cần operator bổ sung optional scope vào OAuth app, ghi rõ trong handoff, không bắt user lấy Global API Key hoặc dùng credential chung. Fallback mở Cloudflare Dashboard đúng account/worker và hướng dẫn bước còn thiếu; không ghi success cho thao tác chỉ được mở ở ngoài.

Mọi endpoint Studio kiểm tra server-side session, account thuộc user và target Worker thuộc account đang thao tác; kiểm tra lại trước mutation. Không tin ID từ browser. Cache/pending/tail key gồm principal/session + account + worker. Khi account switch/logout, hủy request/stream thuộc account cũ, clear sensitive UI state; response về muộn không ghi vào workspace mới. Không dùng token account A cho B.

## 4. UX/UI — ưu tiên sản phẩm cao nhất

Đọc và áp dụng Taste Skill đã cài (tìm `SKILL.md` local, kể cả thư mục ẩn). Không tự cài lại hoặc thay skill. Nếu không có, ghi rõ. Tuân thủ art direction hiện có của FlareArc; không làm generic admin UI. Tối ưu typography, spacing, hierarchy, màu trạng thái, dark/light theme, animation/micro-interaction, responsive, keyboard, accessibility và hiệu năng. Có thể dùng animation, shader, 3D, JS interop theo Taste Skill khi phù hợp; không tự đặt giới hạn thiết kế, nhưng code editor và nghiệp vụ phải ổn định, đọc rõ, không làm hiệu ứng cản thao tác. Tôn trọng prefers-reduced-motion. Không UI/browser test theo mục 0.

### 4.1. Navigation và màn hình

- **Workers overview:** tiêu đề rõ, primary action Create Worker, search, filter (Direct/Git/Unknown, active, no deployment), list/table hoặc grid phù hợp thiết kế. Tên, URL thực tế nếu enabled, trạng thái deployment, nguồn, thời điểm cập nhật, metrics có dữ liệu. Empty state hướng người dùng tạo Worker đầu tiên; không lấp bằng tài nguyên demo. Row action open endpoint, copy URL, open detail, delete có xác nhận.
- **Create:** một màn hình gọn, tên đề xuất tự sinh có thể sửa, chọn Blank/Template/Import source/GitHub. Template card có use case, yêu cầu resource, runtime, bảo mật, gói dịch vụ. Hiển thị endpoint dự kiến, không gọi là live. CTA `Deploy` cho template không cần cấu hình thêm; `Configure & deploy` cho template cần resource/secret. Code editor mở khi chọn chỉnh sửa, không bắt mọi người xem code trước khi dùng mẫu đơn giản. Advanced settings đóng mặc định.
- **Configure:** chỉ hiện binding/secret/cron cần thiết; Resource picker theo account, chọn existing hoặc create mới có xác nhận nếu được hỗ trợ. Auto-fill variable name, compatibility date, entrypoint; giải thích `env.DB` ngắn gọn. Show review tổng hợp tài nguyên tạo/sửa, public exposure và chi phí/plan nếu có. Không có form nhập Account ID, Zone ID, database UUID cho luồng mặc định.
- **Worker detail:** header tên, status, source, URL copy/open, Deploy/Save version theo quyền; tabs Overview, Code, Bindings, Variables & Secrets, Deployments, Logs, Triggers & Domains, Settings. HTTP Playground là panel trong Code/Overview, không tạo module độc lập. Tab Analytics có thể đặt trong Overview theo UI hiện hữu. Hiển thị production active version, latest uploaded version và draft chưa lưu riêng biệt.
- **Editor:** file tree thu gọn, tab file, syntax highlighting, autocomplete JavaScript, search, format selection/document khi Monaco hỗ trợ, undo/redo, keyboard shortcuts, fullscreen; desktop split view code + playground/logs có resize, mobile chuyển tab hoặc panel. Không tạo layout ép code vào khung nhỏ. Worker name và target rõ khi deploy. Unsaved indicator và confirm navigation/logout nếu có draft. Không auto deploy khi gõ.
- **Deploy result:** progress step theo phản hồi API thật: Checking → Uploading → Activating → Configuring endpoint/triggers → Done hoặc Needs attention. Không tạo phần trăm/thời gian giả. Hiển thị URL đã xác nhận, version/deployment ID, trạng thái URL, copy cURL, open Playground, link detail. Nếu upload thành công nhưng enable URL lỗi, hiển thị `Deployed — endpoint setup pending` với retry đúng bước, không gọi toàn bộ thất bại hoặc giả success.
- **Logs/metrics/settings:** skeleton đúng kích thước, empty/no traffic/no data khác permission/error, reconnect/refresh rõ; biểu đồ units và time range chính xác; secret value masked/write-only; destructive actions có scope và hậu quả rõ. Không dùng màu làm tín hiệu duy nhất, focus management/keyboard đầy đủ.

### 4.2. UX tối thiểu thao tác

Mục tiêu người dùng đã sẵn quyền và account subdomain: chọn template Hello World, chấp nhận tên gợi ý và bấm Deploy; không cần mở CLI/advanced config. Người dùng mới chỉ phát sinh bước đặt workers.dev subdomain và consent cần thiết. Mẫu D1/R2/KV chỉ hiện picker tương ứng, mẫu bảo vệ API tự đề xuất secret mạnh (hiện một lần khi người dùng yêu cầu, không tự copy). Giữ input khi lỗi; có inline validation, lỗi gắn field, retry có lý do. Copy button phải copy giá trị thật, không copy placeholder nếu credential chưa có. Không bắt người dùng reload page để thấy cập nhật.

## 5. Template Library — source thực, không phụ thuộc npm

Dùng registry đơn giản trong source code: id, title, description, files, entrypoint, required bindings, required secrets, suggested vars, optional cron, initialization requirements, public exposure, runtime limitations, code examples. Template là source thực chạy trong Cloudflare ES module, không phải text giả minh họa; không dùng npm dependency cho mẫu deploy trực tiếp. Không cần tạo engine plugin/DSL. Chỉ đọc/render source dưới dạng text, không chạy eval hoặc dynamic import trong FlareArc. Template không tự gửi email, gọi webhook ngoài, ghi/xóa dữ liệu hoặc schedule ngay khi người dùng chọn.

| Template | Nghiệp vụ và điều kiện bắt buộc |
|---|---|
| Hello World / Blank | `fetch` trả JSON/text, không binding, safe public read-only; Blank có skeleton hợp lệ và có thể chỉnh |
| REST API | Routing theo method/path, `/health`, JSON response, 404/405, không DB bắt buộc; mọi mutation demo yêu cầu auth nếu có |
| D1 CRUD | `DB` binding, schema mẫu tách biệt (tên bảng riêng), prepared statements/bound parameters, validation, pagination/size limit, auth cho dữ liệu riêng và mutation |
| R2 File API | `BUCKET` binding; GET/PUT/DELETE có auth phù hợp, giới hạn size/key, stream body, không public toàn bucket, không overwrite tùy tiện |
| KV Cache API | `CACHE` binding; namespace key validation, TTL hợp lệ, auth cho đọc dữ liệu riêng/ghi/xóa, giải thích eventual consistency |
| Webhook Handler | POST only, HMAC verify raw body, timestamp/replay window theo protocol được mô tả, secret required, giới hạn payload; không tuyên bố chống replay tuyệt đối nếu không có durable state |
| URL Shortener | KV binding, chỉ URL http/https hợp lệ, tạo link cần auth, public GET redirect có chủ đích; không tự dùng server FlareArc fetch URL |
| Scheduled Job | `scheduled` handler, cron expression hợp lệ, mặc định tác vụ vô hại; không mở HTTP route nếu không cần, xác nhận trước khi tạo lịch |
| Health Check | Endpoint JSON read-only về chính Worker, không nhận target URL tùy ý, không tiết lộ env/secrets |
| Email Sender | `EMAIL` binding theo Email Service hiện hành; auth bắt buộc, sender/recipient theo plan/domain đã xác minh, validate input/size, không gửi mail ngay khi deploy |
| API Gateway | Service binding đến Worker cùng account đã chọn, route cố định, allowlist method/header, không open proxy, auth mặc định khi cần |
| Authenticated API | Dùng secret `API_KEY` hoặc cơ chế auth tương thích, reject thiếu/sai key, không log Authorization, không tạo JWT auth framework mới |

Ví dụ base template (source thực, không có dependency):

```js
export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (request.method !== "GET") {
      return Response.json({ error: "Method not allowed" }, {
        status: 405, headers: { Allow: "GET" },
      });
    }
    if (url.pathname !== "/" && url.pathname !== "/health") {
      return Response.json({ error: "Not found" }, { status: 404 });
    }
    return Response.json({ ok: true, service: "worker" });
  },
};
```

Với D1, tạo database chỉ khi user chọn Create new; hiển thị SQL schema trước khi init, dùng `CREATE TABLE IF NOT EXISTS` cho bảng riêng, không xóa/alter bảng hiện có hoặc auto chạy SQL do source người dùng cung cấp. Init lỗi phải chặn deploy mẫu phụ thuộc schema hoặc cho phép hoàn tất sau với trạng thái rõ, không báo ready. Nếu tài nguyên đã tạo nhưng deploy lỗi, giữ nguyên resource để retry; không tự xóa. Với template cần auth, secret phải được cấu hình trước khi mở public route; source fail closed nếu env thiếu. Không đưa secret vào file code/export. Ví dụ CORS chỉ bật cho origin xác định hoặc public read-only không credentials; không mặc định mở wildcard cho API nhạy cảm.

## 6. Code Editor, import và export

### 6.1. Editor và draft

Hỗ trợ JavaScript ES module `.js`/`.mjs`, nhiều module local relative imports; text/JSON/WASM module theo loại upload chính thức nếu user cung cấp artifact tương thích. Monaco language services chỉ là trợ giúp; không cam kết full typechecking hay bundle npm. Có thể hiển thị TypeScript source dưới dạng read-only/edit draft, nhưng không deploy raw TS nếu endpoint/runtime không hỗ trợ. Không tuyên bố format là compile. Có dirty flag, validation diagnostics, entrypoint selector, file add/rename/delete, duplicate path check; cảnh báo rename làm hỏng import nếu không refactor được. Không chạy code, auto-fetch imports hay package install từ editor.

Khi mở Worker hiện có, lấy script content theo API (có thể là multipart hoặc bundle). Hiển thị tên file, source nếu API cung cấp và dạng dữ liệu có thể chỉnh. Nếu chỉ trả bundle minified thì ghi `Deployed bundle` và không giả là source gốc; không khôi phục giả TS/React repo. Xác định version/content gốc, entrypoint, settings, assets, secret names, bindings, source management. Nếu không thể round-trip an toàn thì read-only/export, hướng người dùng Git Deploy. Với service-worker syntax cũ, không tự convert sang ES module hoặc overwrite; hỗ trợ đọc và hướng chuyển đổi rõ.

Draft mặc định in-memory trong tab, không lưu source/secrets trên server disk hay DB. User chủ động export để giữ bản nháp; cảnh báo rời tab/restart/login hết hạn có thể mất draft. Không lưu token, secret hoặc source nhạy cảm trong localStorage; nếu reuse draft persistence của app phải bảo đảm đúng user/account, user opt-in và tuyệt đối không chứa credentials; không cần thêm persistence cho nhiệm vụ này.

### 6.2. Import source / artifact

Chấp nhận file JS/MJS, chọn nhiều file/thư mục, ZIP chứa module đã sẵn sàng runtime, và compiled Worker artifact có entry JS + WASM/auxiliary modules cần thiết. Không chấp nhận một file `.wasm` bất kỳ rồi tuyên bố chạy được. Relative imports phải nằm trong bundle; bare package imports chỉ cho phép runtime built-ins theo tài liệu/compat flags hoặc artifact đã bundle. Import `wrangler.toml`/`wrangler.json`/`wrangler.jsonc` bằng parser thích hợp, chỉ map field hỗ trợ (name, main, compatibility_date/flags, vars, bindings, triggers, routes, assets metadata nếu đã hỗ trợ). Không thực thi config code, build.command, package scripts, symlink hay shell; không đọc `.env`, `.dev.vars`, `.git`, `node_modules` tự động. Hiển thị field không hỗ trợ và chặn nếu thiếu thành phần bắt buộc; không silently discard.

Validate path normalized relative POSIX, không absolute/drive/`..`/NUL/symlink, duplicate hoặc collision sau normalization, file count, individual size, tổng compressed/uncompressed bytes và compression ratio. Đặt giới hạn app hợp lý, configurable, không vượt request/plan Cloudflare; ví dụ ZIP 16 MiB compressed, 32 MiB expanded, 256 files là guardrail nội bộ khởi điểm, có thông báo rõ. Giới hạn plan compressed script bundle theo tài liệu hiện hành, không nhầm tổng ZIP size với Cloudflare quota. Parse trong memory có bound; không extract vào thư mục tùy ý. Không upload trực tiếp source chưa bundle chứa framework/npm imports; chuyển Git Deploy hoặc yêu cầu artifact đã build. Không cần transpiler/bundler mới cho Studio.

### 6.3. Export

Export ZIP hoặc tải từng file source/module hiện có và `wrangler.jsonc` hoặc TOML tương thích, mapping bindings/triggers/settings có thể biểu diễn, README ngắn (deploy bằng Wrangler là lựa chọn bên ngoài FlareArc). Export chỉ chứa code/config người dùng được quyền đọc, resource ID trong account, secret names + `.dev.vars.example` với placeholder; không export secret values, OAuth token, tail URL, credentials hoặc `.env` thực. Nếu source là compiled bundle hoặc config không tái tạo đầy đủ, ghi rõ giới hạn; không gọi export là original project. Không thay đổi state Cloudflare khi export.

## 7. Smart configuration, bindings, variables & secrets

### 7.1. Default configuration

Tên Worker normalize theo quy tắc Cloudflare hiện hành, không tự overwrite tên tồn tại; khi name conflict đề xuất tên mới hoặc mở Worker hiện hữu bằng hành động riêng. Server kiểm tra uniqueness ngay trước upload, mutation serialize theo session/account/name và kiểm tra lại nếu có race; không hứa atomic create-if-absent nếu API không cung cấp. Entrypoint mặc định `index.js`. Compatibility date mặc định là ngày UTC hợp lệ không trong tương lai, hiển thị và cho chỉnh ở Advanced; Worker cũ giữ nguyên date/flags, không tự nâng khi sửa code. `nodejs_compat` chỉ bật khi user/source thực sự cần, giải thích không đảm bảo mọi Node API chạy được. Giữ limits/observability/placement/assets hiện hữu nếu API hỗ trợ. Không tự bật tính năng tính phí.

### 7.2. Automatic bindings

Picker đọc tài nguyên thật theo account, phân trang, search, loading/empty/permission states. Chọn tài nguyên và variable name, gợi ý tên từ template. Validate JavaScript identifier, unique trên tất cả vars/secrets/bindings (không trùng), không auto rename binding trong source hiện hữu. Server revalidate resource ownership/id trước upload; không chấp nhận tài nguyên khác account. Create inline nếu API và quyền hỗ trợ, có tên đề xuất, consent rõ cho tài nguyên mới/cost, hiển thị ID chỉ ở Advanced. Khi create lỗi giữ draft. Xóa binding chỉ detach, không xóa resource. Không yêu cầu API key riêng để Worker truy cập D1/KV/R2 bằng binding.

| Loại | Metadata tham khảo (đối chiếu schema thật) | Ví dụ dùng |
|---|---|---|
| D1 | `type: d1`, `name: DB`, `id: database UUID` | `env.DB.prepare(sql).bind(...).all()` |
| KV | `type: kv_namespace`, `name: CACHE`, `namespace_id` | `env.CACHE.get(key)` |
| R2 | `type: r2_bucket`, `name: BUCKET`, `bucket_name`, jurisdiction nếu cần | `env.BUCKET.get(key)` |
| Service | `type: service`, `name: SERVICE`, `service`, environment theo schema | `env.SERVICE.fetch(request)` |
| Email | `type: send_email` và field theo Email Sending/Routing docs hiện hành | `env.EMAIL.send(...)` theo đúng API của binding |
| Plain variable | `type: plain_text`, `name`, `text` | `env.APP_NAME` |
| Secret | `type: secret_text`, `name`, `text` khi tạo/thay giá trị hoặc inherit khi giữ | `env.API_KEY` |

Email Sending không phải Email Routing forward binding mặc dù có thể cùng tên type; kiểm tra đúng field, API send method, verified recipients, plan, sender domain và trạng thái onboarding theo SPEC-MAIL; không gán schema suy đoán. Nếu chưa setup, link sang Mail; nếu API không hỗ trợ binding cụ thể thì báo blocker, không dựng fake resource. Giữ các binding nâng cao chưa hỗ trợ edit (Durable Objects, Queues, AI, Hyperdrive, assets, v.v.) bằng round-trip/inherit đã xác minh, không strip. Nếu không bảo toàn được, chặn upload và chỉ hướng luồng Git/Dashboard.

### 7.3. Secrets và settings mutation

Secret list chỉ names/type, không reveal giá trị cũ. Add/replace/delete có action riêng, field password, clear sau response, no-store. Tạo secret ngẫu nhiên bằng CSPRNG nếu người dùng chọn Generate; chỉ reveal giá trị vừa tạo một lần trong UI nếu cần copy, không lưu lại, không gửi lên analytics. API credentials của FlareArc không bao giờ được gắn vào Worker. API upload new Worker có thể gồm secret bindings để bảo vệ ngay từ đầu; nếu dùng endpoint secret riêng thì giữ public routes/previews chưa bật cho đến khi xác nhận secret đã có, source vẫn fail closed.

Đọc tài liệu endpoint mutation: một số secrets/settings thay đổi có thể tạo version/deployment ngay lập tức. Hiển thị rõ `Save and deploy` nếu có hiệu lực production, không gọi đó là draft; không tự thay toàn bộ active bindings trong khi sửa một var. Dùng version upload để lưu draft version khi hỗ trợ. Merge theo binding name, explicit add/update/remove; phân biệt omitted/empty/null. Đọc lại settings và active deployment sau mutation. Không read-back secret value để so sánh. Với unknown bindings không thể inherit an toàn, chặn mutation, không xóa rồi recreate.

## 8. Direct deploy & lifecycle — dữ liệu thật, bảo toàn cấu hình

### 8.1. New Worker

1. Validate auth/account, name, source/entrypoint, template requirements, plan, bindings, secret presence, public exposure và user confirmation. Nếu template đã đủ thông tin, button Deploy thực hiện ngay, không wizard dư thừa. Tạo resource/initialize schema chỉ theo lựa chọn user, ghi nhận mỗi kết quả để retry đúng bước.
2. Dùng public API được hỗ trợ trong client hiện có. Đối với Scripts API, `PUT /accounts/{account_id}/workers/scripts/{script_name}` upload multipart và triển khai ngay. `metadata` JSON và từng module part đúng tên, MIME theo docs. Không gửi raw JSON body chứa source nếu endpoint yêu cầu multipart. Nếu codebase dùng Workers API mới, tái sử dụng họ endpoint và identifier nhất quán, xác minh lifecycle trước khi gọi; không trộn Beta/stable tùy tiện.
3. Ví dụ metadata tối thiểu minh họa (date chỉ ví dụ, tính theo mục 7):

```json
{
  "main_module": "index.js",
  "compatibility_date": "2026-12-05",
  "bindings": []
}
```

`index.js` part có type `application/javascript+module`. `metadata` part `application/json`. Aux modules phải có type theo API. Dùng multipart encoder thư viện để tạo boundary, không nối chuỗi thủ công. Source bytes và response có giới hạn. Không log multipart/body chứa secrets. Cloudflare trả validation/runtime upload error thì hiển thị thông báo thật (sanitize), liên kết file/line nếu có, giữ draft để sửa.

4. Verify resource/version/deployment bằng API đọc; sau đó enable workers.dev, domain/cron theo user đã chọn. `workers.dev`/preview default của provider không được giả định; kiểm tra semantics trước khi upload, bảo đảm không vô tình publish mẫu private thiếu auth. Không cần domain cho luồng mặc định. Nếu cron-only không có public fetch, không bật public endpoint vô ích. Không tự deploy HTTP test request.
5. Chỉ gọi `Live` khi deployment active và route tương ứng enabled đã được xác nhận; không hứa request thực tế thành công nếu chưa được user kiểm tra. Hiển thị ID/URL thật, copy/open, hướng dẫn Playground. Nếu deployment có nhưng route/cron lỗi, báo partial success, retry route/cron riêng.

### 8.2. Existing Worker / Save version / Deploy

Lấy active deployment, latest uploaded version và snapshot settings/code base trước edit. Trước save/deploy re-read, phát hiện thay đổi bên ngoài so với base version/settings digest; cảnh báo reload/compare, không silent overwrite. Không tự dùng latest version làm active source nếu traffic đang split hoặc latest chưa deploy. User chọn base version nếu API lấy đúng content được; nếu không lấy đúng, chỉ edit active bundle có provenance rõ hoặc read-only. Không tuyên bố optimistic concurrency tuyệt đối nếu API không có conditional write; local lock không chặn Dashboard/Git bên ngoài.

Ưu tiên `POST .../versions` để upload version chưa active, sau đó `POST .../deployments` để promote theo ý user. `Save version` không được dùng endpoint immediate deployment. `Deploy` mặc định promote 100% sau khi review. Với bindings inherit, xác minh `bindings_inherit=strict` nếu endpoint hỗ trợ và kiểm tra rằng nguồn inherit là version phù hợp: docs hiện nêu latest uploaded version có thể khác active. Không inherit mù khi base không trùng latest; chặn hoặc dùng phương thức API được tài liệu xác nhận giữ đúng nguồn. Với immediate script upload, `keep_bindings` giữ theo **type** của lần upload trước, không phải danh sách tên; `keep_assets` phải dùng đúng semantics. Không suy diễn giữ tất cả nếu thiếu field. Giữ compatibility, assets, migrations, unknown binding, placement, observability và triggers cần thiết; nếu không thể bảo toàn thì chặn action thay vì làm mất secrets hoặc cấu hình.

Không gửi migration Durable Objects, xóa binding/resource hoặc replace route ngoài phạm vi user đã chọn. Secret changes có thể tác động active deployment: xem mục 7. Nếu version upload thành công nhưng promote lỗi, hiển thị saved version ID và retry promote, không upload trùng. Không xóa version khác để dọn lỗi. Đọc lại deployment/status trước retry mutation khi network timeout hoặc response không rõ; không blind retry POST/PUT gây duplicate/deploy không mong muốn. 429 retry read với backoff/Retry-After; mutation chỉ retry khi xác minh an toàn.

### 8.3. Version history, rollback, traffic splitting

List versions/deployments paginated theo API, phân biệt created/active, percentage, timestamp, author/message nếu API cung cấp. Không tự suy diễn version số v1/v2 từ thứ tự. `Rollback` là promote version đủ điều kiện 100% bằng API, không xóa bản mới. Show current/target version, binding/secret changes nếu đọc được, cảnh báo rollback code không khôi phục D1/KV/R2 data, domain, cron hoặc các setting ngoài version; Cloudflare có thể reject khi resource/binding không còn tồn tại. Không force rollback hoặc bypass provider guard mặc định. `Gradual deployment`: tối đa số version được provider hỗ trợ (hiện docs mô tả hai version), % dương, tổng 100, precision theo schema; hiển thị before/after, xác nhận production traffic change. Không tạo fake rollout chart. Không tự điều chỉnh traffic dựa trên metrics. Chỉ hiển thị eligible versions theo provider, hiện giới hạn 100 version gần nhất; lấy lại active state sau deploy/rollback.

### 8.4. Delete & partial failure

Delete Worker cần confirmation tên, hiển thị endpoints/cron/Git association/service bindings đã biết, cảnh báo dependency chưa kiểm tra được. Không force delete mặc định, không cascade xóa DB/KV/R2/mail/domain khác. Không tự delete resource sau failed create. Phân biệt permission, not found thật, conflict, API unavailable. Không gọi success chỉ vì resource biến mất khỏi cache. Partial failure giữ result IDs trong RAM/session, khi reload/relogin đọc cloud state và cho user tiếp tục bước còn thiếu. Không triển khai job queue/database chỉ để retry.

## 9. Endpoint, workers.dev, domains, routes & access

### 9.1. workers.dev không cần domain

Đọc `GET /accounts/{account_id}/workers/subdomain`. Nếu chưa có, đưa ra tên account subdomain gợi ý từ tên account đã normalize; user xác nhận tên công khai một lần, xử lý conflict và availability theo Cloudflare. `PUT` cùng path với payload `subdomain` theo schema. Không đổi subdomain account đã tồn tại vì ảnh hưởng mọi Worker đang dùng nó. Nếu API không cho tạo hoặc user thiếu quyền, hướng dẫn Cloudflare onboarding và nút Refresh. Không yêu cầu thêm domain hay Zone ID.

Bật/tắt endpoint của từng Worker qua `GET/POST .../scripts/{script_name}/subdomain`, body `enabled`, `previews_enabled` theo contract. Không nhầm production workers.dev với version/preview URLs; các tùy chọn public độc lập phải được hiển thị. Mặc định public chỉ cho template read-only hoặc code đã được user xác nhận exposure và bảo vệ cần thiết. Đối với private/cron-only, kiểm tra cả preview URLs; không khẳng định private nếu còn route/preview public. Hiển thị HTTPS URL từ response/API state, không dùng tên dự đoán làm live URL. Không tự gửi request đến endpoint khi vừa deploy.

### 9.2. Custom domain và Worker route

Tận dụng zone picker và Automatic Zone Detection nếu có. Khi user nhập hostname, tìm zone thuộc account phù hợp, kiểm tra active status, DNS/route/custom-domain conflict, permission zone. Phân biệt Custom Domain (Worker là origin) và Route (Worker chạy trên pattern của zone có origin/DNS phù hợp); giải thích bằng ví dụ, mặc định đề xuất Custom Domain cho standalone API. Dùng API account `workers/domains` và zone `workers/routes` đúng nghiệp vụ; không tự tạo CNAME giả cho mọi custom domain. Với Route, kiểm tra DNS proxied và origin requirement theo Cloudflare docs; nếu cần record mới, hiển thị thay đổi và yêu cầu user xác nhận. Không ghi đè DNS, Tunnel hostname, Pages domain hoặc route của Worker khác. Với conflict, hiển thị resource hiện hữu, không tự detach/migrate. Hiển thị certificate/provisioning pending nếu API cung cấp, không gọi HTTPS ready khi chưa có bằng chứng. Xóa domain/route không xóa zone hoặc DNS record không thuộc thao tác. Không dùng custom domain làm prerequisite cho Create Worker.

### 9.3. Access Protection

Worker public không tự kế thừa OAuth của FlareArc. Phân biệt auth control plane (user đăng nhập FlareArc) và auth data plane (client gọi Worker). Template write/data/email/gateway có auth fail closed; user cung cấp hoặc generate secret, sử dụng Authorization Bearer theo template, không expose API key trong URL/query. Không auto inject middleware vào source tùy ý và tuyên bố đã bảo vệ. Hỗ trợ Cloudflare Access nếu target URL loại tương ứng được tài liệu/API hỗ trợ và account đã onboard Zero Trust; dùng module Access hiện có, review application/policy, không tự tạo bypass policy. Nếu API chỉ cho cấu hình qua Dashboard, cung cấp link chính thức và refresh status; không giả trạng thái protected. Bật/tắt public URL không đồng nghĩa xóa toàn bộ đường truy cập; liệt kê domain/routes/previews còn hoạt động nếu đọc được.

## 10. HTTP Playground & Developer Integration

Playground dùng để **người dùng** thử Worker sau khi deploy, không phải agent tự kiểm thử app. Giao diện tương tự HTTP client gọn: method GET/HEAD/POST/PUT/PATCH/DELETE/OPTIONS, endpoint selector lấy từ Worker đã xác nhận, path/query, headers, JSON/text body, Send/Cancel, elapsed time, status, response headers mà browser được phép đọc, formatted JSON/raw text, copy/download có giới hạn. Không tự gửi khi mở page hoặc khi gõ. Hành động có side effect hiển thị method/path rõ, không retry tự động. Secrets người dùng nhập vào header chỉ tồn tại trong state tạm, không lưu request history chứa credential. Không tự gắn Cloudflare OAuth token, cookies của FlareArc hoặc token operator vào request Worker.

**Kiến trúc mặc định: browser fetch trực tiếp**, `credentials: omit`, redirect error (không follow tự động), URL HTTPS thuộc endpoint đã chọn, path tương đối được validate và kiểm tra origin sau parse, không cho đổi origin bằng `//`, scheme, userinfo hoặc URL absolute. Không làm universal proxy qua backend; không cần SSRF surface mới. CORS là giới hạn thật: nếu Worker không cho phép origin FlareArc hoặc preflight/header/method thì hiển thị lỗi CORS/network theo mức xác định được, cung cấp copy cURL hoặc Open endpoint. Không dùng `no-cors` rồi giả status/body. Không sửa CORS của Worker hiện có chỉ để Playground chạy. Template public read-only có thể hỗ trợ CORS theo mục 5; private API cần cấu hình origin/method/header hợp lệ. Với Cloudflare Access, browser direct fetch có thể cần auth flow riêng; không bypass. Không execute Worker response HTML/JS trong origin FlareArc. Render response như text/JSON escaped, không raw HTML, không iframe same-origin, giới hạn response preview (ví dụ 256 KiB), timeout/cancel (ví dụ 30s); binary có summary, download an toàn theo giới hạn, không buffer không giới hạn. Request URL và body được validate/size bound. Không thêm server-side request proxy chỉ để vượt giới hạn CORS.

Developer Integration: copy endpoint và snippets cURL, JS fetch, Python requests, Rust reqwest; dùng URL thật, method/header/body từ form đã validate, shell/string escaping đúng, secret placeholder theo mặc định, user chủ động copy giá trị nếu cần. Không đưa OAuth credential vào snippet. Worker endpoint thuộc Cloudflare của user, không phụ thuộc FlareArc running. Cung cấp short guide `env.*` bindings và auth template. Không tự tạo OpenAPI schema từ code tùy ý; nếu có template schema thật, cung cấp ví dụ phù hợp.

## 11. Triggers & Cron Jobs

Cron UI hỗ trợ preset (mỗi giờ/ngày/tuần), cron expression 5 field theo Cloudflare, timezone UTC rõ ràng, preview lịch chạy tiếp theo chỉ khi parser hỗ trợ đúng semantics. Không giả thiết cron dùng local timezone; có thể hiển thị conversion sang giờ địa phương. Validate cú pháp và giới hạn theo docs/plan, Cloudflare là authority. Hiển thị danh sách thực tế, add/edit/delete, duplicate check. GET/PUT `.../scripts/{script_name}/schedules`; update thường thay toàn bộ danh sách, đọc lại ngay trước write, merge thay đổi theo expression, không xóa schedule khác vô ý. Cảnh báo thay đổi có thể mất thời gian propagate. Không gọi scheduled handler qua endpoint tự tạo; không giả nút Run now nếu API không hỗ trợ. Template cron phải có `scheduled` handler; arbitrary code có thể không detect được, cảnh báo khi chưa xác định. Không tự chạy Cron trên FlareArc server, không lưu local scheduler. Cron tiếp tục chạy khi FlareArc tắt. Hiển thị email/queue trigger hiện hữu nếu API cho đọc, link module tương ứng; không tự thêm Queue consumer hoặc email route mới khi chưa được yêu cầu.

## 12. Live Logs, Analytics, diagnostics & limits

### 12.1. Real-time logs

Dùng Workers Tail API: tạo tail bằng `POST .../scripts/{script_name}/tails`, nhận id, expiry, WebSocket URL; mở kết nối đúng protocol Cloudflare, xóa tail khi kết thúc. Đối chiếu tài liệu và handshake/subprotocol/filters của implementation Wrangler chính thức tại version hiện hành nếu tài liệu API chưa đủ. Không tự suy diễn protocol hoặc yêu cầu user nhập tail URL. Backend dùng URL chỉ từ Cloudflare API response, validate wss + host theo contract chính thức, TLS verification; không nhận upstream URL từ browser, không follow redirect bất kỳ, không tự truyền OAuth token qua WS nếu protocol không yêu cầu. Relay qua authenticated Axum WS/SSE tùy stack hiện hữu; không expose capability URL cho client. Verify Origin/session/target/account khi mở và trong vòng đời stream, hủy khi logout/account switch/session expire. Không mở tail mọi Worker khi vào Overview; chỉ Start tail khi user chọn tab/action. Có stop/reconnect/expiry, giới hạn stream/session và buffer vòng (ví dụ 500 events hoặc 2 MiB), backpressure/drop indicator, bounded frame size, reconnect backoff có giới hạn. Best-effort delete đúng tail id do session tạo; không delete tails người khác. Không ghi raw log xuống disk/DB.

UI hiển thị timestamp, level/outcome, method/path (redact query secrets), status, duration/version nếu event thực có, console messages và exception; search/filter/pause scroll/copy sanitized output, auto-scroll chỉ khi user ở cuối. Redact header Authorization/Cookie, token-like values, known secret fields, query/body nhạy cảm trước khi render/export; không đảm bảo nhận diện mọi secret được user log. Render text escaped, không terminal escape/HTML nguy hiểm. No events ≠ Worker healthy. Nếu endpoint/tail auth/protocol chưa được xác minh, ghi unsupported/blocker, link Dashboard Real-time logs; không gọi polling metrics là live execution logs. Không tự bật Workers Logs/logpush/tail consumer mới hoặc phát sinh chi phí. Historical logs chỉ truy vấn qua official Observability API nếu tính năng đã enabled, scope/plan hỗ trợ; không giả lưu lịch sử local.

### 12.2. Analytics

Dùng GraphQL Analytics API hoặc client hiện có, filter đúng account/scriptName và thời gian, theo schema `workersInvocationsAdaptive`/dataset chính thức hiện hành. Hiển thị requests, errors/outcome, CPU duration/quantile, duration, traffic breakdown theo trường thật có sẵn. Không lấy request count thay CPU, không cộng percentile tùy ý, không gộp account-wide metrics thành per-Worker. Phân biệt data sampling, lag, no traffic, unavailable/permission, plan retention. Chọn 1h/24h/7d theo retention; lazy query tab, cache ngắn theo session/account/worker/time window, refresh thủ công/interval nhẹ khi tab visible, cancel khi đổi account. Không yêu cầu Analytics scope để deploy nếu user không dùng metrics. Không bịa quota usage từ sample logs.

### 12.3. Limits & diagnostics

Hiển thị giới hạn theo nguồn Cloudflare hiện hành và gói thực tế nếu API đọc được: request/day, CPU, memory, bundle size, bindings, cron, version eligibility và tài nguyên phụ thuộc. Docs hiện nêu Free 100k requests/day, CPU HTTP 10ms, memory 128MB/isolate; dùng như reference, không suy diễn là quota cá nhân hoặc hạn mức còn lại. D1/KV/R2/Mail có quota riêng. Không auto upgrade plan hoặc subscribe. Không tính estimate giả nếu thiếu usage/plan. Diagnostics dựa trên auth preflight, resource existence, active deployment, endpoint enabled, configuration và lỗi API thật; không tự chạy HTTP request production. Các tình huống cần hướng dẫn cụ thể: 401/403, missing subdomain, invalid name/entrypoint, unsupported import/module, bundle too large, secret/binding missing, Git-managed conflict, rate limit, missing cron handler, CORS, runtime exception. Phân biệt upload validation error và runtime invocation failure. Giữ Ray ID/request ID nếu provider trả, loại secret khỏi error. Không thêm LLM assistant để giải thích lỗi; map lỗi phổ biến có điều kiện và giữ raw sanitized provider details cho Advanced.

## 13. API contract & backend organization

Dùng route/server function convention hiện tại. Không ép tạo route trùng nếu client/service đã có. Các API nội bộ đề xuất (đặt namespace theo codebase): list/detail workers, source get/import, validate plan, create/deploy, versions list/upload/promote, bindings/settings/secrets, subdomain, domains/routes, schedules, tail start/stop/stream, analytics, export. HTTP mutations chỉ POST/PUT/PATCH/DELETE theo app convention, auth + CSRF + Origin. Public Cloudflare endpoints dưới đây dùng prefix `https://api.cloudflare.com/client/v4`; ký hiệu `S = /accounts/{account_id}/workers/scripts/{script_name}`, `A = /accounts/{account_id}/workers`, `Z = /zones/{zone_id}/workers/routes`. Kiểm tra official docs tại thời điểm code, không dùng path nội bộ đề xuất như thể là API Cloudflare.

| Nghiệp vụ | Cloudflare API (Scripts API family) |
|---|---|
| List Workers | `GET A/scripts` |
| Download source | `GET S` hoặc `GET S/content/v2` theo response/content contract |
| Create/immediate upload, delete | `PUT S` (multipart), `DELETE S` |
| Worker-level settings | `GET/PATCH S/script-settings` |
| Script/version settings | `GET/PATCH S/settings` theo official Script And Version Settings contract; xác minh effect deployment |
| Versions | `GET/POST S/versions`, `GET S/versions/{version_id}` |
| Deployments | `GET/POST S/deployments`, `GET S/deployments/{deployment_id}` |
| Secrets | `GET/PUT S/secrets`, `DELETE S/secrets/{secret_name}`, bulk endpoint nếu cần và xác minh |
| Account workers.dev | `GET/PUT A/subdomain` |
| Worker workers.dev | `GET/POST S/subdomain` |
| Cron | `GET/PUT S/schedules` |
| Tail | `POST S/tails`, `DELETE S/tails/{id}` |
| Custom Domains | `GET/PUT A/domains`, `DELETE A/domains/{domain_id}` |
| Routes | `GET/POST Z`, `PUT/DELETE Z/{route_id}` |
| Analytics | `POST /graphql` (query theo account/script và schema) |
| Resource picker | D1 `/accounts/{account_id}/d1/database`, KV `/accounts/{account_id}/storage/kv/namespaces`, R2 `/accounts/{account_id}/r2/buckets`, Mail API theo SPEC-MAIL |

Ví dụ promote version đã upload (không phải version number tự tạo):

```json
{
  "strategy": "percentage",
  "versions": [{"version_id": "<verified-version-uuid>", "percentage": 100}]
}
```

API response envelope `success`, `result`, `errors`, `messages`, pagination/`result_info` nếu endpoint có; một số content endpoints trả bytes/multipart, không parse JSON blanket. Phân biệt HTTP status với envelope success và GraphQL `errors`; handle partial data. Encode path segments chính xác, validate identifier; không concat user URL vào API base. Reuse token refresh, typed errors, reqwest client/pool, request ID, timeout, bounded response size. GET có thể retry hạn chế khi transient/429; mutation không blind retry. Không tự dùng private API hoặc Beta endpoint khi stable family đủ, nhưng không cố ép stable nếu codebase đã dùng public API mới phù hợp.

Model đề xuất (adapt tên theo source hiện có): `WorkerSummary` (account, script identity, source kind, status, timestamps, endpoint summaries); `WorkerDetail` (settings, current deployment, versions, bindings/secret names, domains, schedules, capability flags); `ModuleFile` (path, content type, text/binary bounded bytes); `WorkerDraft` (target, base_version, entrypoint, files, compat, binding changes, pending secret input tách khỏi serializable draft); `DeployPlan` (validation, required resources, exposure, mutations, warnings, estimated effects nếu biết); `DeployResult` (step statuses, resource/version/deployment IDs, endpoint state, warnings, next action); `BindingSpec` typed enum + unknown preservation; `DeploymentSummary`/`VersionSummary`; `TailEvent`/`MetricsSnapshot` nullable fields; `CapabilityState` (available, empty, setup_required, permission_required, billing_required, upgrade_required, unsupported, unknown, unavailable). Secret-bearing structs không derive Debug/log raw; server-only auth/token/tail URL không serialize vào WASM. Không hardcode API IDs. Không thêm DB schema cho các model này.

## 14. Security, reliability, performance & CI compatibility

- Tôn trọng auth/session/CSRF/CSP/Cache-Control trong SPEC.md. Authenticated SSR/JSON/export/logs dùng `private, no-store`; không shared cache. Editor assets tĩnh được cache versioned, CSP chỉ allow phần Monaco workers/WASM cần thiết theo docs, không tắt CSP toàn bộ hoặc bật unsafe-eval tùy tiện. Không render source/log/response dạng raw HTML.
- Source code người dùng có thể chứa secret hoặc code độc hại: xử lý như dữ liệu; không evaluate, run subprocess, npm install, build hook, dynamic import, load remote module URL, clone arbitrary URL trên server. ZIP giới hạn, không extract symlink/path traversal, no unbounded buffers. Không cung cấp general-purpose proxy. Không tự fetch arbitrary endpoint trong server hoặc chuyển tiếp auth header. Worker runtime là Cloudflare, không phải sandbox tự tạo của FlareArc.
- All mutating operations có auth/account/resource validation và user action rõ ràng; protect public routes/secret/template auth trước exposure. Không tự thay đổi Cloudflare resources trong agent coding session. Không vượt plan/permission; unknown API capability hiển thị thật. Không dùng API token shared. Không lưu secret values, OAuth credentials, raw tail capability trong disk/localStorage/analytics/log.
- Bounded uploads, parallelism, sessions/tails, timeouts, cancellation, retry policies; tránh N+1 list calls. Lazy-load editor/analytics, tránh poll mọi resource; cancel stale requests. Không đưa source/large files vào global reactive state SSR payload; truyền theo API phù hợp. Lỗi một tab không block toàn app. Không add telemetry third-party hoặc network calls không phục vụ nghiệp vụ.
- Code phải phù hợp Rust SSR/hydration feature flags; server-only reqwest/multipart/ws/ZIP nếu thực sự server-side, browser-only JS APIs behind hydrate guard. Không serialize non-Send server structs qua client boundary. Kiểm tra asset manifest/path, JS worker entry paths, static copy rules, Docker build context, MIME, CSP, lockfiles và CI scripts bằng đọc source. Thêm env vars chỉ khi thật cần, document `.env.example`, không yêu cầu user nhập API key. Không sửa CI để bỏ build/test hiện hữu; không thực thi CI trong nhiệm vụ. Không thêm install script tự build lúc agent chuẩn bị dependencies.
- Không tự làm feature giả bằng mock, không suppress errors, không `unwrap` dữ liệu người dùng/API, không để `todo!()`/panic/placeholder action ở flow production. Nếu blocker ngoài tầm API thì explicit disabled state + lý do + recovery/link; ghi bàn giao, không coi đó là chức năng triển khai thành công.

## 15. Điều kiện nghiệm thu nghiệp vụ — chủ dự án thực hiện, không phải lệnh test agent

Checklist dưới đây mô tả hành vi cần đạt. Agent dùng để rà soát code bằng đọc source ở cuối, không chạy build, UI, browser, test suite, deploy thử hoặc E2E. Chủ dự án sẽ xác nhận bằng account thật.

- [ ] Account mới có 0 zones mở được Workers Studio; list empty hợp lệ, account switch không lẫn dữ liệu; thiếu OAuth quyền hiển thị hướng dẫn thay vì lỗi toàn app.
- [ ] Tạo Worker Hello World với tên gợi ý, không cài Wrangler/Node phía user, không API key thủ công, tạo account subdomain một lần khi cần, Cloudflare xác nhận active và endpoint enabled; copy URL gọi được trong E2E của chủ dự án.
- [ ] Tạo REST API bằng editor, chỉnh code nhiều file module, import ZIP hợp lệ, reject ZIP/path/import không tương thích, export đúng files/config không chứa secrets; không fake original source từ bundle.
- [ ] Template D1/R2/KV/Mail/service picker dùng resource thật; chỉ tạo mới khi user chọn; binding env đúng ID/account; secret write-only; CRUD/email/file templates không public quyền ghi hoặc dữ liệu riêng khi chưa auth.
- [ ] Chỉnh existing Worker không làm mất bindings, secrets, assets, date/flags/cron; unknown/complex/Git-managed bị chặn khi không preserve được. Phát hiện thay đổi bên ngoài, không overwrite tên có sẵn. Git deploy vẫn hoạt động theo SPEC-DEPLOY.
- [ ] Save version khác Deploy; promote 100%, rollback và traffic splitting hiển thị active state thật; version upload thành công nhưng promote lỗi cho retry đúng bước. Rollback không tuyên bố khôi phục DB/data.
- [ ] Bật/tắt workers.dev và preview độc lập; không đổi account subdomain hiện hữu; custom domain/routes kiểm tra conflict/DNS/permissions, không phá Tunnel/Pages; cron lưu đúng UTC và không xóa schedule khác vô ý.
- [ ] HTTP Playground gửi request trực tiếp theo user action, CORS/timeout/error thật, không proxy arbitrary URL hoặc leak token, response hiển thị an toàn; copy cURL/snippet hoạt động với placeholder hợp lệ.
- [ ] Tail stream thật, stop/logout/account switch cleanup; metrics thật, no-data/permission khác nhau, không bịa log; limits đúng plan/nguồn hoặc unknown.
- [ ] Worker delete có confirmation, không cascade tài nguyên D1/KV/R2, không force mặc định; partial failure/restart/timeout có recovery rõ.
- [ ] Taste Skill được áp dụng vào UI hoàn chỉnh: desktop/mobile, dark/light, editor, feedback, loading/empty/error, keyboard/accessibility; không bắt user hiểu config kỹ thuật thông thường.
- [ ] Source/dependencies/imports/types/config/CI conventions đã được rà soát tĩnh; formatter không compile đã chạy nếu phù hợp; ghi rõ chưa build, chưa test cần compile, chưa E2E. Không đánh dấu test pass khi chưa chạy.

## 16. Nguồn chính thức để triển khai

Đã đối chiếu tài liệu công khai ngày 05/12/2026 về upload, OAuth, lifecycle, routing và logs. Agent kiểm tra các field/permissions liên quan trực tiếp với codebase tại lúc triển khai; không cần nghiên cứu lại toàn bộ hệ sinh thái. Tài liệu API là nguồn authority; không giả định quyền OAuth thực tế đã được kiểm thử.

- Workers API: https://developers.cloudflare.com/api/resources/workers/
- Script API: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/
- Script upload: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/methods/update/
- Multipart metadata và bindings: https://developers.cloudflare.com/workers/configuration/multipart-upload-metadata/
- Version upload, strict inherit: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/versions/methods/create/
- Deployments create: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/deployments/methods/create/
- Versions/deployments: https://developers.cloudflare.com/workers/versions-and-deployments/
- Rollbacks: https://developers.cloudflare.com/workers/versions-and-deployments/rollbacks/
- Gradual deployments: https://developers.cloudflare.com/workers/versions-and-deployments/gradual-deployments/
- workers.dev: https://developers.cloudflare.com/workers/configuration/routing/workers-dev/
- Create account subdomain: https://developers.cloudflare.com/api/resources/workers/subresources/subdomains/methods/update/
- Worker subdomain update: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/subdomain/methods/create/
- Routes/domains API: https://developers.cloudflare.com/api/resources/workers/subresources/domains/
- Secrets: https://developers.cloudflare.com/workers/configuration/secrets/
- Cron API: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/schedules/
- Tail API: https://developers.cloudflare.com/api/resources/workers/subresources/scripts/subresources/tail/
- Real-time logs: https://developers.cloudflare.com/workers/observability/logs/real-time-logs/
- Workers Logs: https://developers.cloudflare.com/workers/observability/logs/workers-logs/
- GraphQL metrics: https://developers.cloudflare.com/analytics/graphql-api/tutorials/querying-workers-metrics/
- Workers permissions: https://developers.cloudflare.com/workers/authorization/workers/
- OAuth client scopes: https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/
- Limits: https://developers.cloudflare.com/workers/platform/limits/
- Git builds config: https://developers.cloudflare.com/workers/ci-cd/builds/configuration/
- Static assets direct uploads (chỉ reuse khi cần bảo toàn hoặc handoff Deploy): https://developers.cloudflare.com/workers/static-assets/direct-upload/
- Email bindings: https://developers.cloudflare.com/email-service/configuration/send-bindings/
- Email Service: https://developers.cloudflare.com/email-service/
- Monaco Editor: https://microsoft.github.io/monaco-editor/ (đối chiếu package/version đã cài và asset pipeline hiện có)
- Taste Skill local là nguồn thiết kế chính; dự án upstream: https://github.com/Leonxlnx/taste-skill

## 17. Prompt giao việc ngắn (session mới)

> Đọc toàn bộ `SPEC-WORKERS.md` và triển khai đầy đủ Workers Studio trên codebase FlareArc hiện tại. Đọc SPEC cũ, AGENTS.md, source code và Taste Skill local; ưu tiên Section 0 của spec này nếu quy trình cũ xung đột. Reuse module Deploy, OAuth, UI và Cloudflare clients; không tạo backend trùng. Logic đúng nghiệp vụ trước, code liên tục, không overthinking/overengineering, không dừng xin duyệt quyết định nhỏ. Đảm bảo cú pháp, types, dependencies, API contract, SSR/WASM và convention CI. Unit test chỉ viết nếu thật sự cần, không chạy giữa chừng; chỉ được chạy cuối nếu không compile/build, Rust cargo test để tôi chạy. TUYỆT ĐỐI KHÔNG BUILD (kể cả cargo check/clippy/test, cargo leptos build, frontend/WASM/Docker build hoặc CI), không chạy UI/browser/screenshot/integration/E2E, không deploy tài nguyên thật để thử. Tôi sẽ trực tiếp build và test E2E. Rà soát source và format không compile một lượt ở cuối. UI/UX là điểm ăn tiền: áp dụng đầy đủ Taste Skill, ưu tiên typography, interaction, animation, responsive, hiệu năng và số thao tác tối thiểu. Không fake API/success, không làm mất secrets/bindings Worker cũ. Bàn giao code, config/scopes và blocker thật; không tuyên bố build/test pass. Bắt đầu triển khai trực tiếp, không trình bày lại kế hoạch dài dòng.

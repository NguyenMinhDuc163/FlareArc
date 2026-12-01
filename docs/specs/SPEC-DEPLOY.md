# FlareArc Deploy — SPEC-DEPLOY.md

Đặc tả triển khai cho coding agent | Cloudflare Pages + Workers | 01/12/2026

## 0. CHỈ THỊ BẮT BUỘC CHO AGENT — ƯU TIÊN CAO NHẤT

Đọc toàn bộ tài liệu này, đọc SPEC.md, SPEC-EXTENSIONS.md và codebase hiện tại. Triển khai trực tiếp module Deploy trên FlareArc; không viết lại app, không dừng ở mockup, không biến nhiệm vụ thành nghiên cứu hoặc roadmap. Tài liệu này bổ sung nghiệp vụ Deploy và **ghi đè quy trình kiểm thử trong các SPEC cũ đối với nhiệm vụ này**.

- **KHÔNG viết unit test. KHÔNG chạy unit test.** Không tạo test fixtures, mock server, test harness, coverage, integration test hoặc framework test mới. Không chạy `cargo test`, `npm test` hay lệnh tương đương. Không xóa, sửa hoặc vô hiệu hóa test có sẵn chỉ để né lỗi.
- **KHÔNG kiểm thử UI, browser, screenshot, visual regression, Playwright, Cypress, E2E hoặc đăng nhập/tạo tài nguyên thật để thử nghiệm.** Chủ dự án tự kiểm thử UI và E2E. Nếu Taste Skill yêu cầu các bước kiểm tra này, bỏ qua bước kiểm tra, nhưng áp dụng đầy đủ hướng dẫn thiết kế và triển khai của skill.
- Tập trung vào code đúng nghiệp vụ, đúng cú pháp, đúng type, đúng API contract, bảo mật và convention của repository. Đọc code/API cần thiết một lượt, chọn giải pháp đơn giản, chuẩn bị dependencies cần thiết trước khi code; không overthinking, không overengineering, không chia thành nhiều phase rồi dừng xin xác nhận.
- Code liên tục từ đầu đến cuối; không chạy formatter/linter/build/check sau từng file, từng màn hình hoặc từng chức năng. Không chạy lại các lệnh giống nhau khi không có lý do. Không tạo tài liệu kế hoạch dài hoặc nhiều bản đặc tả khác.
- Sau khi code xong, thực hiện **một lượt format và build production** theo scripts/toolchain hiện tại: ví dụ `cargo fmt --all`, asset build nếu thực sự được yêu cầu, `cargo leptos build --release`. Chỉ thêm lint nếu repository bắt buộc và không bị trùng lặp vô ích. Build production đã kiểm tra compile, không cần chạy thêm `cargo check` chỉ để lặp lại. Nếu build có lỗi, sửa lỗi và chạy lại đúng bước bị ảnh hưởng; không chạy toàn bộ chuỗi nhiều lần. Không bỏ qua lỗi compile hoặc che lỗi bằng cách tắt feature.
- Tôn trọng code đang có và thay đổi của người dùng; không tự commit/push/deploy public hoặc sửa hạ tầng thật. Không tự mở rộng sang tính năng ngoài SPEC này. Nếu API/auth không hỗ trợ, hoàn thiện phần có thể triển khai, làm fallback trung thực theo tài liệu và ghi rõ blocker; tuyệt đối không fake success.
- Bàn giao ngắn bằng tiếng Việt: nghiệp vụ hoàn thành, cấu hình cần thiết, lệnh chạy, kết quả format/build thực tế và các giới hạn API còn lại. Ghi rõ **không viết/chạy test; UI/E2E do chủ dự án thực hiện**. Không tuyên bố production-ready hay E2E passed khi chưa được kiểm chứng.

## 1. Product vision & phạm vi

FlareArc Deploy là một module quản lý và triển khai website/app trên tài khoản Cloudflare của chính người dùng. Trải nghiệm lấy cảm hứng từ Vercel: Connect GitHub → Import repository → auto-detect framework/config → Deploy. Người dùng đã cấp quyền và có repository tương thích nên chỉ cần chọn repo, xem cấu hình đề xuất và bấm Deploy. Cloudflare thực hiện build, CI/CD, hosting và HTTPS; FlareArc là control plane, không phải hosting/build provider.

Phạm vi triển khai: danh sách và quản lý Pages + Workers, GitHub import, tự nhận diện framework, tạo project, native auto-deploy, lịch sử build/deployment, logs, preview, redeploy, rollback, domain, environment variables/secrets, bindings, deploy hooks, direct upload static assets, thông tin giới hạn sử dụng. Mọi chức năng có API được hỗ trợ phải dùng dữ liệu thật. API chưa hỗ trợ phải có trạng thái giới hạn và link/hướng dẫn chính thức phù hợp, không coi fallback là chức năng tự động hoàn thành.

GitHub là Git provider ưu tiên; GitLab đã có trên Cloudflare có thể hiển thị và quản lý tài nguyên hiện hữu theo khả năng API, nhưng không cần tự xây thêm luồng GitLab OAuth/import trong nhiệm vụ này. Không migrate Pages hiện hữu sang Workers tự động. Không làm Git hosting, build runner, AI assistant, marketplace, team billing hoặc tự triển khai container tùy ý.

### 1.1. Chọn nền tảng thông minh

Cloudflare khuyến nghị Workers Static Assets cho dự án mới (tài liệu Workers Best Practices tại ngày viết); Pages vẫn là mục tiêu hỗ trợ thực sự của module.

| Dự án | Đề xuất |
|---|---|
| Pages/Workers hiện hữu | Giữ nguyên loại và cấu hình |
| HTML/CSS/JS, SPA, static site mới | Workers Static Assets; cho chọn Pages nếu phù hợp |
| Next.js static export | Static hosting khi đã cấu hình export; không mặc định mọi Next.js là static |
| Next.js SSR, Nuxt SSR, SvelteKit, Astro SSR | Workers khi adapter/runtime và build contract tương thích |
| Hono hoặc Worker có wrangler config | Workers |
| Django/Spring Boot/ứng dụng cần Docker hoặc server process dài hạn | Không hỗ trợ deploy trực tiếp theo luồng này; giải thích ngắn |

UI hiển thị đề xuất và lý do, cho phép đổi nền tảng tương thích. Không gọi Workers là Pages, không mô tả SSR chưa tương thích là deployable. Không tự sửa repository để ép tương thích.

## 2. Kiến trúc và giới hạn

Giữ Rust + Leptos SSR/WASM + Axum + Tokio + reqwest/Serde + Tailwind CSS + Lucide, build và Docker hiện tại; dùng Taste Skill local. Tái sử dụng session RAM, Cloudflare OAuth client, account selector, API error handling, layout/navigation, permission preflight và zone detection nếu đã có. Không phụ thuộc bắt buộc vào Drive hoặc module mở rộng chưa triển khai.

- Browser gọi API/server functions của FlareArc; backend kiểm tra session/account rồi gọi GitHub/Cloudflare. Cloudflare native Git integration xử lý push, PR và build. Không clone hoặc chạy repo trên server FlareArc; không chạy shell command do người dùng nhập. Build/deploy commands chỉ truyền tới Cloudflare qua contract chính thức sau khi người dùng xác nhận.
- Cloudflare là nguồn sự thật của project, bindings, build token registration, build history, deploy hook và production traffic. GitHub là nguồn sự thật của repo/branch/config. Không thêm database/Redis/queue, không lưu source code hoặc credential dài hạn tại FlareArc. Cache metadata ngắn trong RAM, ràng buộc user/account/repo; hết session thì bỏ. Preferences không nhạy cảm có thể dùng browser storage.
- Một container và port như hiện tại. Không cần Node.js server, worker companion hoặc GitHub Actions riêng. Không yêu cầu FlareArc online để native auto-deploy tiếp tục.
- Tổ chức code theo convention hiện có, chỉ thêm adapter/service/component cần thiết: Cloudflare Pages, Workers scripts/versions/deployments, Workers Builds, GitHub repository reader, framework detector, deploy UI. Không tạo abstraction phức tạp để giả vờ hai nền tảng có cùng contract.

## 3. OAuth, GitHub và quyền tối thiểu

Cloudflare OAuth vẫn là đăng nhập duy nhất vào FlareArc. GitHub là kết nối bổ sung, không tạo hệ thống user/login mới. Hai quyền GitHub khác nhau: Cloudflare Workers & Pages GitHub App để Cloudflare build từ repo; FlareArc GitHub integration để liệt kê repo và đọc cấu hình phục vụ detection. Quyền cấp cho một app không chuyển sang app kia.

### 3.1. Cloudflare

Dùng OAuth grant hiện có, bổ sung scope đúng theo registry/tài liệu hiện hành và client registration nếu cần: Pages Read/Write, Workers Scripts Read/Write, Workers Builds Configuration/CI Read/Write, domain/zone/DNS và resource bindings khi thực sự dùng. Tên permission API không đương nhiên là OAuth scope string. Không hardcode scope suy đoán. Kiểm tra account membership và khả năng API bằng read-only request, không mutation probe. Thiếu quyền thì hiển thị Reconnect / Grant access và giữ form không nhạy cảm khi có thể. Không yêu cầu Global API Key hoặc nhập API key thủ công.

Workers Builds API yêu cầu ngữ cảnh đại diện Cloudflare user; tài liệu chính thức minh họa user-owned API token và từ chối account-owned API token cho các request quản trị Builds. Không giả định access token OAuth của FlareArc chắc chắn được endpoint chấp nhận. Thử triển khai bằng OAuth đúng scope đã được hỗ trợ; nếu endpoint từ chối, hiển thị rõ hạn chế và dẫn tới Cloudflare Dashboard thiết lập Builds, sau đó cho refresh/import trạng thái. Không dùng account token làm fallback quản trị Builds hoặc token của operator cho user khác. Không đưa token OAuth ngắn hạn làm build token.

### 3.2. GitHub integration cho FlareArc

Ưu tiên GitHub App với quyền đọc Metadata/Contents, chọn repository cụ thể, hỗ trợ org approval; operator cấu hình app ID/client ID/client secret/private key cần thiết tùy flow chính thức. Nếu codebase đã có tích hợp GitHub phù hợp thì tái sử dụng. Chỉ lấy danh sách installation/repository/branch mà người dùng được phép truy cập; backend mint/refresh installation token theo contract, hạn chế repo được chọn, không cho user tùy ý dùng installation ID. Dùng GitHub API pagination, default branch, file/tree metadata theo commit/ref cụ thể. Không cần quyền ghi repo, webhook, actions hoặc admin mặc định. Không dùng installation token để xác thực danh tính FlareArc. Không đọc private repo từ URL nếu thiếu grant.

Khi operator chưa cấu hình GitHub App: public repo có thể nhập URL GitHub chính thức để lấy metadata trong giới hạn API; private import phải hiển thị setup required hoặc mở Cloudflare Git connect chính thức. Không giả lập danh sách repo. Với self-host, README ghi rõ các ENV và cách đăng ký một lần, không bắt mọi end-user đăng ký GitHub App. OAuth callback state, PKCE khi flow hỗ trợ, exact redirect URI, session binding, CSRF, TTL, one-time state, return URL allowlist. Không ghi credential vào URL/log/browser storage. Disconnect chỉ xóa liên kết/session FlareArc, không tự revoke Cloudflare GitHub App đang phục vụ app khác.

### 3.3. Native Cloudflare Git connection và build tokens

Trước deploy kiểm tra repo đã được Cloudflare GitHub App cấp quyền chưa, trong giới hạn API cho phép. Nếu chưa hoặc không xác định được, hướng dẫn cấp quyền lần đầu qua Cloudflare/GitHub chính thức và có nút Recheck. Không tự động thao tác Dashboard bằng scraping/private endpoint. Người dùng vẫn phải đồng ý GitHub permission/org approval.

Pages tạo project với source config native; Workers Builds kết nối bằng `script_tag`, Git provider account ID, repo ID, branch và build token UUID. Build token là credential CI tồn tại trên Cloudflare độc lập session. Ưu tiên chọn token đã có và phù hợp, hiển thị tên/scope nếu được phép. Nếu cần tạo mới, chỉ thực hiện khi user đồng ý, có OAuth scope cấp phát và API xác nhận hỗ trợ; tạo credential quyền tối thiểu đúng account, đăng ký vào Builds bằng contract hiện hành. Endpoint `POST /builds/tokens` nhận cả token ID và secret, không phải API tự phát sinh toàn bộ credential. Không dùng chung token cho nhiều tenant. Secret chỉ tồn tại tạm trong RAM, gửi server-to-server và giải phóng sau khi đăng ký; Cloudflare quản lý credential CI bền vững. Khi không thể tự cấp, mở đúng phần Builds/API token trên Dashboard cho Cloudflare xử lý, rồi cho reload. Không mở form nhập key thủ công như luồng mặc định. Không xóa token đang được project khác sử dụng; chỉ đề nghị cleanup token mới do thao tác hiện tại tạo khi có đủ bằng chứng không được dùng, hoặc cho user quản lý trên Dashboard.

## 4. UI/UX — điểm ăn tiền, bắt buộc Taste Skill

Đọc và áp dụng Taste Skill bản local đã cài (upstream https://github.com/Leonxlnx/taste-skill). Giữ design system của FlareArc, chuyển đúng sang Leptos/Tailwind/JS interop thay vì ép React. Tôn trọng art direction, typography, spacing, màu sắc, hierarchy, motion, shader/3D nếu phù hợp; không tự cắt bỏ khả năng của skill. Hiệu ứng phải có mục đích, không làm chậm thao tác chính, hỗ trợ reduced motion. Không tự chạy browser/visual verification dù skill có hướng dẫn; người dùng kiểm tra thực tế.

### 4.1. Information architecture

Sidebar thêm Deploy (rocket icon), route theo cấu trúc app hiện có, không trùng với Quick Deploy của Tunnel. Quick Deploy hiện tại giữ nguyên nghiệp vụ network. Module có Projects, project detail và import/deploy flow. Project detail có Overview, Deployments, Settings; trong Settings có Git & Build, Environment, Domains, Bindings, Hooks và Danger Zone. Có filter All/Pages/Workers, search, sort, refresh và account selector hiện tại. Dữ liệu lấy thật từ Cloudflare, không làm demo card lẫn vào production.

### 4.2. Trải nghiệm từng màn hình

- **Projects:** top bar gọn, CTA New project nổi bật, danh sách responsive, trạng thái live/last build, production URL, repo, framework nếu biết, branch, lần deploy gần nhất; loại Pages/Workers dưới dạng thông tin phụ. Empty state có Import Git Repository hoặc Upload static files; không có số giả. Nếu chỉ một provider thiếu quyền, hiển thị provider còn lại và lỗi riêng.
- **Import:** danh sách repo searchable, avatar/owner, public/private, branch, pagination, organization filter; không yêu cầu copy ID. Có Connect GitHub hoặc Reconnect khi thiếu grant. Chọn repo đưa đến màn cấu hình đơn giản; có preview framework detected và lý do. Cho back mà không mất lựa chọn trong phiên.
- **Configure:** project name, platform đề xuất, production branch, build command, root directory, output directory (Pages/static) hoặc deploy command/config (Workers). Advanced Settings gập mặc định; env names gợi ý, preview và auto-deploy settings. Field tự điền nhưng chỉnh được; inline validation; preflight không mutation. CTA Deploy duy nhất, bên cạnh giải thích sẽ tạo tài nguyên/website public và có thể phát sinh phí theo plan. Khi build cần thêm adapter hoặc config, hiển thị chính xác bước còn thiếu trước khi deploy.
- **Deployment:** status rõ ràng, production/preview badge, commit SHA, branch, duration có dữ liệu, URL thật, bước build thật, log viewer monospace, tìm kiếm/copy/redact, auto-scroll có toggle, giữ vị trí khi đọc log cũ, nút cancel/retry tùy trạng thái. Không bịa percentage hoặc giai đoạn không có từ provider. Thành công: Visit site, Copy URL, Add domain. Lỗi: thông báo dễ hiểu, lỗi gốc đã redaction, action tiếp theo. Không hiển thị Ready trước khi provider xác nhận deploy.
- **Settings:** forms gọn, save khi dirty, validation và feedback rõ ràng; destructive action có confirm, secrets write-only. Action không hỗ trợ bị disable hoặc thay bằng link có giải thích. Domain DNS conflict phải nêu cụ thể thay vì generic error.

Responsive desktop/mobile, keyboard navigation, focus management, semantic label, contrast, accessible status không chỉ dựa màu. Skeleton chỉ khi đang load, empty/forbidden/error/partial/stale states riêng. Loading cho từng action; không freeze toàn trang; giữ dữ liệu cũ khi refresh và gắn stale nếu cần. Motion nhẹ, feedback rõ, không dashboard nhiều gradient/card vô nghĩa. Không dùng toast làm nơi duy nhất hiển thị lỗi quan trọng. Không tự chèn iframe trang deploy không tin cậy vào origin dashboard; mở external tab `noopener noreferrer`.

## 5. Framework Detection Engine (deterministic, không AI)

Backend đọc metadata và một tập file giới hạn: package.json, lockfiles, wrangler.toml/json/jsonc, vite/astro/next/nuxt/svelte config, angular.json, workspace manifests, Hugo config, .env.example (chỉ tên biến), file HTML và entrypoint cần thiết. Không tải toàn bộ repo, không evaluate JavaScript/config script, không chạy build, không lấy `.env` thật hoặc đọc secret. Giới hạn size, số file, số root candidate, thời gian request và concurrency. Cache theo repo ID + commit SHA + root trong session. Repository nội dung không tin cậy; render escaped text.

Ưu tiên cấu hình khai báo rõ ràng > scripts thực tế > preset framework. Khi mơ hồ cho user chọn root/preset; không đoán certainty giả. Hỗ trợ packageManager field, lockfile, engines Node, .nvmrc, default branch và monorepo workspace root. Không ép package manager nếu nhiều lockfile. Root/output chỉ đường dẫn tương đối trong repo, không traversal/absolute. Branch được xác nhận tồn tại theo quyền. Không tự cài adapter hoặc tạo commit.

| Framework/preset | Cấu hình gợi ý (chỉ khi repo phù hợp) |
|---|---|
| React/Vue/Svelte/Vite | script build thực tế, thường dist |
| Astro static | build script, thường dist |
| Next.js static | next build hoặc script tương ứng, out khi output: export |
| Nuxt static | generate script, .output/public |
| Angular | đọc outputPath; xử lý browser subdir khi cấu hình yêu cầu |
| VitePress | docs build script, output từ docs root/config |
| Hugo | hugo, public hoặc config thực tế |
| HTML/CSS/JS | không build, root/output chứa website |
| SSR/Worker | adapter/entrypoint/config Workers, command theo framework guide |

Workers có wrangler config: tên Worker phải khớp `name`, đọc assets.directory/main/compatibility settings; ưu tiên chính xác cấu hình repo. Với static repo chưa có wrangler config, chỉ dùng native automatic configuration nếu API/CLI được Cloudflare tài liệu hóa cho flow đang dùng; hoặc dùng deploy command được Cloudflare hỗ trợ cho static assets với tên/path được validate. Nếu không thể deploy đúng, hướng dẫn config snippet để user tự thêm hoặc chuyển Pages cho static tương thích. Không giả định Dashboard auto-configuration luôn có trong REST API. Hiển thị detection evidence và warnings. Không tự sửa compatibility date/flags hoặc secrets ở repo.

## 6. Project lifecycle & Smart Deploy

### 6.1. Quản lý existing projects

List/read Pages projects và Workers scripts trong account đang chọn; pagination thực sự, chỉ hiện tài nguyên được quyền. Mở project hiện hữu không tạo lại, không yêu cầu GitHub grant chỉ để quản trị tài nguyên Cloudflare đã có. Phân biệt Git-connected, Direct Upload, unconnected, legacy config và unknown. Đối với Workers không có Git build, vẫn hiển thị deployment/runtime metadata và action hợp lệ. Không tự chuyển đổi project type.

### 6.2. Tạo Pages Git project

Preflight tên, branch, root/output/build settings, repo authorization, env scope. Tạo bằng API Pages project với production_branch, source.type github và config theo schema hiện hành; bật auto-deploy/preview theo lựa chọn. Sau create fetch lại project/source và deployments; nếu provider chưa tạo initial deployment, chỉ trigger theo endpoint documented và sau khi kiểm tra chưa có build tương ứng, tránh double deploy. Hiển thị setup pending nếu chưa kết nối Git. Direct Upload Pages không có Git auto-build; không hứa chuyển mode in-place nếu provider không cho phép.

### 6.3. Tạo Workers Git project

Dùng Cloudflare API tạo Worker/initial resource theo contract được tài liệu hóa, lấy script tag thật. Không tạo public placeholder tự động: nếu cần bootstrap Worker, hiển thị rõ và giữ không public khi API cho phép. Nếu không có cách tạo resource an toàn qua API đang dùng, dẫn user tạo Worker bằng flow chính thức rồi import/connect. Tạo native Builds config với repo IDs, production settings, build/deploy commands, build_token_uuid và previews settings. Kiểm tra source kết nối và trạng thái từ API. Initial build: dùng native API/Deploy Hook theo contract, tránh trùng build đã chạy. Không coi upload Worker/version là build thành công.

### 6.4. Trạng thái và partial failure

UI tiến trình: validating → creating resource → connecting Git → configuring builds → waiting for build → deployment status. Bước phụ thuộc provider có thể skipped/not required. Mỗi bước thực hiện xong phải lưu ID trả về trong phiên, cho resume/reconcile dựa tài nguyên thật. Khi network timeout sau mutation, read lại theo ID/name trước khi retry. Không tự xóa project có sẵn, DNS, token hay deployment đã tạo thành công. Nếu user hủy, chỉ hủy request hoặc build khi API hỗ trợ, không âm thầm xóa tài nguyên. Action retry chỉ chạy bước thiếu, không tạo resource trùng. Không cần transaction engine hoặc persistent job queue.

## 7. Auto Deploy, history, logs, preview, rollback

- Native Git auto deploy: production branch và preview branches theo cấu hình Cloudflare; hỗ trợ enable/disable và watch path khi API có. Thay đổi phải xác nhận từ provider. FlareArc không nhận GitHub webhook để tự build, không cron polling nền chỉ để CI chạy.
- Hiển thị lịch sử Pages deployments và Workers Builds riêng với Workers versions/deployments; normalize cho UI nhưng giữ provider IDs, raw status, timestamps, outcome, commit và URLs. Workers build thành công không đồng nghĩa version đang live: đọc active deployment và traffic percentages, map version ID sang build khi có. Không suy luận từ timestamp. Unknown/retention hết hạn hiển thị rõ.
- Poll status/logs có giới hạn khi màn hình đang mở: nhanh khi build active, chậm khi idle, backoff 429/Retry-After, dừng khi terminal, logout, đổi account/project hoặc tab ẩn. Có refresh thủ công. Append log theo offset/cursor nếu API hỗ trợ, nếu full snapshot thì dedupe theo contract; giới hạn RAM/render. Không cần WebSocket nếu polling đủ tốt. Redact token/secret biết được, sanitize ANSI/HTML/control chars, không lưu log bền vững.
- Cancel chỉ khi API hỗ trợ và trạng thái cho phép. Retry/redeploy phân biệt rebuild latest branch với retry commit cụ thể; nếu provider không đảm bảo cùng commit phải ghi rõ. Workers production build có thể dùng native Deploy Hook; không tạo hook trùng mỗi lần, URL hook là secret, chỉ gửi POST từ server khi user xác nhận. Không tự trigger build sau mỗi save trừ khi provider tự làm và UI đã báo.
- Preview URL thực tế từ provider, không quảng cáo preview private nếu chưa có Access/protection. Production và preview env secrets/bindings tách biệt, cảnh báo preview có thể chạy code chưa được review; không tự copy production secrets vào preview. Legacy Workers branch builds không được hiển thị như modern Worker Previews nếu chưa migrate.
- Pages rollback chỉ tới deployment đủ điều kiện theo API. Workers rollback dùng version/deployment API thực sự, đọc live traffic và xác nhận đích/percentage (100% cho rollback đơn giản sau confirm, không tự thay đổi gradual rollout). Không xóa build history. Cảnh báo rollback không phục hồi dữ liệu D1/R2/KV, external side effects hoặc tất cả settings/secrets. Fetch lại active state sau mutation.
- Build Error Assistant dùng rules nhỏ cho lỗi phổ biến: thiếu output directory, script không tồn tại, lockfile mismatch, Node version, Git permission, Worker name mismatch, adapter/runtime incompatibility, missing env, quota. Hiển thị excerpt đã redaction và gợi ý cụ thể; không cần AI/LLM, không tự chạy lệnh sửa repo.

## 8. Domains, HTTPS và DNS

List/add/remove custom domain theo API riêng Pages và Workers. Validate hostname, zone detection longest suffix nếu có, account ownership và DNS conflict. Dùng zone/DNS feature hiện có; không ghi đè record không thuộc thao tác nếu chưa có xác nhận riêng. Ưu tiên provider domain binding API tự xử lý DNS/cert khi được hỗ trợ, không tạo duplicate CNAME. Pages domain phải được đăng ký với project trước khi hướng DNS tới Pages; external DNS hiển thị record chính xác provider yêu cầu và hướng dẫn thủ công. Workers custom domains khác routes và workers.dev; không tự bật/ghi đè route khác. Hiển thị pending verification/DNS/certificate/active/error thật; không báo HTTPS ready chỉ vì DNS tồn tại. Không xóa zone/record unrelated khi detach. Không chỉnh domain bảo vệ chính FlareArc.

## 9. Variables, secrets, bindings và deploy hooks

- Pages production/preview config: build/runtime variables theo API và hành vi provider; không hứa mọi variable là runtime secret. Workers phân biệt Build variables (Builds API) và runtime vars/secrets (Workers APIs hoặc Wrangler source of truth), preview config riêng. Cảnh báo cấu hình dashboard có thể bị Wrangler redeploy ghi đè; không ghi file repo tự động. Secrets write-only: create/replace/delete, không reveal giá trị provider không trả; mask placeholders, không gửi secret cũ lên API như giá trị mới. Form clear sau save/logout.
- Bindings D1, R2, KV: chọn resource đã có trong account, binding name validate và không trùng, phân biệt production/preview và resource ID đúng schema. Không yêu cầu user nhập ID nếu có list API. Chỉ mutate config bằng contract giữ nguyên bindings khác; nếu API yêu cầu upload version đầy đủ và không thể chỉnh an toàn, hướng dẫn wrangler config snippet và Dashboard chính thức. Không tạo/xóa database/bucket/namespace ngầm; không truy cập nội dung. Không bắt buộc các module D1/R2/KV của FlareArc phải tồn tại.
- Deploy hooks: list/create/revoke theo API hỗ trợ, chọn branch. URL có quyền trigger nên xử lý như secret, copy chủ động, no-store, không log hoặc SSR embed. Không dùng hook làm auth quản lý resource. Có code snippet cURL/CI dùng placeholder, không đưa secret thật vào tài liệu/log. Nếu Pages/Workers hook CRUD không được OAuth cho phép, cung cấp đường dẫn setup phù hợp thay vì gọi endpoint nội bộ.

## 10. Direct Upload — website đã build

Cung cấp lựa chọn Upload static files trong New project và deployment với project tương thích. Kéo thả folder hoặc ZIP chứa artifact đã build (không build source). Preview file list, tổng size/count, entrypoint/cấu hình hosting, progress bytes thực nếu có, cancel và retry. Không tự execute bất kỳ file nào. Giới hạn theo provider hiện hành, plan và giới hạn HTTP proxy của FlareArc. Validate normalized relative paths, reject traversal, absolute path, symlink, archive bombs/oversized entries, duplicate normalized paths, file count; giới hạn RAM/temporary disk và cleanup luôn kể cả lỗi/hủy. Không giải nén ZIP không giới hạn. Không lưu file lâu dài.

Workers Static Assets: dùng assets-upload-session manifest hash theo thuật toán/tài liệu Cloudflare hiện hành, upload nhóm asset thiếu bằng JWT ngắn hạn và multipart contract chính thức, nhận completion credential rồi tạo/upload Worker version/assets metadata và deploy theo API. Không đưa OAuth token ra browser; nếu direct browser upload không được CORS/contract hỗ trợ, dùng backend streaming có giới hạn. Pages Direct Upload: dùng manifest/assets flow và deployment multipart được tài liệu hóa; không giả định `POST deployments` nhận ZIP raw. Đối chiếu API chính thức/Wrangler implementation nếu protocol chưa rõ; không cài Node runtime/CLI server riêng chỉ để thực hiện upload. Nếu không thể thực hiện qua contract ổn định, dùng flow Workers static được hỗ trợ hoặc hướng dẫn Wrangler/Cloudflare Direct Upload cho Pages; không hiển thị upload thành công giả. Không overwrite Git-connected project hoặc deploy production ngoài lựa chọn user. Không hỗ trợ upload tùy ý Worker code thực thi trong FlareArc. Static output public là hành động có chủ ý; cảnh báo trước khi publish.

## 11. Usage, limits, hiệu năng

Hiển thị plan/usage/build quota nếu Cloudflare cung cấp quyền/API và số liệu thực. Không tạo counter tự ước lượng thành quota thật; nếu chưa có API ghi Unavailable và link tài liệu giới hạn chính thức. Không mặc định Pages/Workers có cùng quota/pricing, không hardcode giá như cam kết. Không tự upgrade/bật dịch vụ tính phí. Dùng pagination, bounded concurrency, request cancellation, shared connection pool không shared credential, TTL cache theo session/account, invalidate sau mutation. Giảm request trùng; list project có thể lazy-load chi tiết để tránh N+1. Không polling mọi project toàn thời gian.

## 12. API contracts và backend models

Base Cloudflare: `https://api.cloudflare.com/client/v4`. Đối chiếu schema hiện hành trước khi implement, không tự invent API path/fields. Các nhóm API chính:

| Nghiệp vụ | Contract tham chiếu |
|---|---|
| Pages projects | `/accounts/{account_id}/pages/projects` và `/{project_name}` |
| Pages deployments | project path + `/deployments`, detail, retry/rollback theo method documented |
| Pages logs | deployment path + `/history/logs` |
| Pages domains | project path + `/domains` |
| Workers scripts | `/accounts/{account_id}/workers/scripts` và `/{script_name}` |
| Workers versions/deployments | script path + `/versions` và `/deployments` |
| Workers Builds config | `/accounts/{account_id}/builds/workers` (POST), `/{worker_tag}` (GET/PATCH) |
| Workers Builds history | `/accounts/{account_id}/builds/workers/{worker_tag}/builds` |
| Worker Previews | Builds worker path + `/previews`, preview ID và builds theo API |
| Workers build detail/logs/cancel | `/accounts/{account_id}/builds/builds/{build_uuid}`, `/logs`, `/cancel` (PUT) |
| Workers build tokens | `/accounts/{account_id}/builds/tokens` |
| Workers direct upload | script path + `/assets-upload-session`, upload asset endpoint chính thức |
| GitHub | `https://api.github.com` installation/repo/branches/contents endpoints chính thức |

Dùng typed DTO vừa đủ, serde cho optional/unknown fields/status, xử lý cả HTTP code và envelope `success/errors/result/result_info`. Không deserialize strict đến mức breaking khi provider thêm field. Distinguish authentication, forbidden, repo not connected, resource not found, conflict, rate limited, invalid config, quota, provider error, timeout, partial success. Không đưa raw upstream secret vào lỗi.

Models logic (tên điều chỉnh theo codebase): ProjectRef(account_id, platform, provider_name, worker_tag optional), GitRepoRef(provider, installation/repo identity, owner, name, default_branch), DetectionResult(preset, evidence, root, build/deploy/output, compatibility, warnings), ProjectConfig, BuildRef, DeploymentRef, LiveVersion, DomainStatus, CapabilityState. Không cần tạo bảng DB. UI DTO chỉ chứa dữ liệu được phép render; secret input tách khỏi response DTO. Route/API local dùng convention hiện tại, mọi handler phải verify session + account/resource relationship và CSRF/Origin cho mutations. Không cần tạo API public cho FlareArc CI; dùng Cloudflare Deploy Hooks/API chính thức. Không tin account/zone/worker tag/installation ID do browser gửi nếu chưa đối chiếu ownership.

## 13. Security & reliability

Giữ tất cả yêu cầu security của SPEC gốc: OAuth state/PKCE, HttpOnly Secure SameSite cookie, session isolation, no-store dữ liệu private, no shared credential, HTTPS, CSRF/Origin, timeout, bounded retry, redaction. GitHub App private key/client secret là cấu hình operator, server-side ENV/secret mount; không commit, không nhúng trong WASM/SSR. User GitHub/OAuth/build secret không lưu persistent tại FlareArc. Không log query chứa hook secret, authorization header, GitHub config response có secret, environment inputs. Chỉ mở external URL từ provider đã xác minh scheme/domain; không fetch URL tùy ý, không SSRF qua repo/import/domain probe. Không render raw HTML từ repo/log. Không execute code repo trên host. Verify resource ownership trước mọi action, cả logs/preview/rollback/cancel. Recheck account khi đổi tab, hủy request cũ, không hiển thị dữ liệu từ session/account khác.

Destructive actions cần xác nhận tên tài nguyên và hậu quả, không bulk delete ngầm. Delete project không delete repo, DNS zone, external storage, token dùng chung. Khi user logout/restart, cloud resources và native auto deploy vẫn tồn tại; session phải đăng nhập lại như SPEC gốc. Không cấp rộng quyền chỉ để làm UX nhanh. Không giả lập API response production.

## 14. Điều kiện bàn giao — KHÔNG PHẢI yêu cầu chạy test

Danh sách dưới đây là tiêu chí nghiệp vụ để agent đối chiếu khi đọc code và để chủ dự án tự kiểm tra E2E sau bàn giao, **không phải danh sách test agent phải viết hoặc thực thi**:

- Deploy xuất hiện trong sidebar, tách Quick Deploy; UI hoàn chỉnh, responsive, dùng Taste Skill, không mock production.
- Đọc existing Pages/Workers, search/filter, detail; account switch không lẫn dữ liệu.
- Kết nối GitHub public/private đúng grant; missing org approval/Cloudflare Git connection hiển thị action rõ ràng; repo detection không chạy source.
- Import → config → deploy đúng provider; không tạo trùng resource/build; lỗi partial có cách tiếp tục.
- Pages và Workers native Git integration, trạng thái/logs/preview/production URL thật; auto deploy không phụ thuộc FlareArc online.
- Rollback/redeploy/cancel theo capability; live traffic không nhầm với latest build; secret và binding đúng scope.
- Domain/HTTPS/pending/error đúng dữ liệu, không overwrite DNS; upload có progress/limits/cleanup; unsupported feature ghi rõ.
- Không API key thủ công mặc định, không lưu credential user bền vững, không tự kích hoạt billing, không tạo database/service mới.
- Code format và production compile/build thành công hoặc báo đúng blocker. README bổ sung setup GitHub App/OAuth, quyền Cloudflare, giới hạn native connection, cách dùng module và lệnh chạy; không lộ secret.

**Agent không viết hay chạy unit/integration/UI/E2E test, không chạy browser/screenshot.** Chủ dự án là người duy nhất thực hiện E2E thực tế theo yêu cầu nhiệm vụ này. Chỉ format/build cuối như mục 0; báo kết quả thật.

## 15. Nguồn chính thức cần đối chiếu

Các API/auth có thể thay đổi; dùng tài liệu chính thức và code hiện tại, không suy đoán. Tham chiếu tại ngày 01/12/2026:

- Workers best practices (khuyến nghị Static Assets): https://developers.cloudflare.com/workers/best-practices/
- Pages Git integration: https://developers.cloudflare.com/pages/configuration/git-integration/
- Pages GitHub App: https://developers.cloudflare.com/pages/configuration/git-integration/github-integration/
- Pages API: https://developers.cloudflare.com/api/resources/pages/
- Pages Direct Upload: https://developers.cloudflare.com/pages/get-started/direct-upload/
- Pages rollbacks: https://developers.cloudflare.com/pages/configuration/rollbacks/
- Pages limits: https://developers.cloudflare.com/pages/platform/limits/
- Workers Builds API guide (30/11/2026): https://developers.cloudflare.com/workers/ci-cd/builds/api-reference/
- Workers Builds endpoint reference: https://developers.cloudflare.com/api/resources/workers_builds/
- Workers build token create: https://developers.cloudflare.com/api/resources/workers_builds/subresources/tokens/methods/create/
- Workers Builds config: https://developers.cloudflare.com/workers/ci-cd/builds/configuration/
- Workers API: https://developers.cloudflare.com/api/resources/workers/
- Workers Static Assets: https://developers.cloudflare.com/workers/static-assets/
- Workers direct upload: https://developers.cloudflare.com/workers/static-assets/direct-upload/
- Workers framework guides: https://developers.cloudflare.com/workers/framework-guides/
- Cloudflare OAuth: https://developers.cloudflare.com/fundamentals/oauth/
- GitHub Apps authentication: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app
- GitHub REST API: https://docs.github.com/en/rest
- Taste Skill: https://github.com/Leonxlnx/taste-skill (đọc bản local trước khi thiết kế).

## 16. Lệnh giao việc ngắn cho coding agent

Đọc SPEC-DEPLOY.md và triển khai toàn bộ module FlareArc Deploy trên codebase hiện tại. Giữ kiến trúc, dùng Cloudflare Pages + Workers native và GitHub, ưu tiên UX như Vercel, áp dụng đầy đủ Taste Skill. Đọc SPEC cũ để hiểu hệ thống nhưng quy trình mục 0 của SPEC-DEPLOY.md có ưu tiên cao hơn: KHÔNG viết unit test, KHÔNG chạy test, KHÔNG UI/browser/E2E test. Chủ dự án tự E2E. Code liên tục, đúng nghiệp vụ/API/cú pháp, không overthinking, không overengineering. Chỉ format và production build một lượt cuối; nếu lỗi sửa và chạy lại đúng bước lỗi. Bàn giao tính năng, cấu hình, kết quả build và blocker thực tế, không giả lập success. Không tự sửa repo GitHub của người dùng hoặc deploy tài nguyên thật để test.

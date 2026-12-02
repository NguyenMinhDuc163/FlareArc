# FlareArc Mail — SPEC-MAIL.md

Đặc tả triển khai cho coding agent | Cloudflare Email Routing + Email Sending | 01/12/2026

## 0. CHỈ THỊ BẮT BUỘC CHO AGENT — ƯU TIÊN CAO NHẤT

Đọc toàn bộ tài liệu này, `SPEC.md`, `SPEC-EXTENSIONS.md`, `SPEC-DEPLOY.md` (nếu có), AGENTS.md và codebase thực tế. Đây là nhiệm vụ **triển khai source hoàn chỉnh**, không phải lập kế hoạch, nghiên cứu kéo dài hoặc dựng mockup. Quy trình dưới đây ghi đè yêu cầu kiểm thử của các SPEC cũ trong phạm vi Mail.

- **KHÔNG viết unit test. KHÔNG chạy unit test, integration test hoặc bất kỳ test suite nào.** Không tạo fixtures, mock servers, test harness, coverage hoặc dependency test mới. Không xóa hay vô hiệu hóa test hiện hữu để né lỗi.
- **KHÔNG chạy UI test, browser test, screenshot, visual regression, Playwright, Cypress hay E2E.** Chủ dự án tự kiểm thử UI/E2E. Nếu Taste Skill yêu cầu kiểm tra UI, bỏ qua bước kiểm tra nhưng áp dụng đầy đủ phần thiết kế và triển khai. Không gửi mail, tạo token, sửa DNS hoặc tài nguyên thật để thử nghiệm trong quá trình coding.
- Đọc source và hợp đồng API cần thiết một lượt; chuẩn bị toolchain/dependencies còn thiếu trước khi code; giữ lockfile, convention và code đang hoạt động. Không thay đổi framework, không nâng dependency hàng loạt. Không overthinking, không overengineering, không tạo abstraction vô ích. Tự quyết định chi tiết nhỏ theo spec; không chia phase rồi dừng xin duyệt.
- Code liên tục đúng nghiệp vụ, cú pháp, types, API contract và bảo mật. Không chạy formatter/linter/check/build sau mỗi file hay mỗi màn hình. Dùng thông tin từ editor/source nếu cần.
- Sau khi hoàn thành toàn bộ code, chỉ chạy **một lượt format và production build** theo toolchain hiện hữu (ví dụ `cargo fmt --all`, asset build nếu cần, `cargo leptos build --release`). Chỉ chạy lint nếu repository bắt buộc, không thêm `cargo check` trùng lặp với build. Nếu lỗi compile, sửa và chạy lại đúng bước cần thiết. Không bàn giao lỗi compile đã biết hoặc tắt feature để che lỗi.
- Không tự commit/push/deploy public; không thay đổi hạ tầng thật của chủ dự án. Khi Cloudflare không cung cấp API hoặc OAuth không được hỗ trợ, triển khai phần khả thi, hiển thị blocker và đường dẫn chính thức để hoàn tất; không bịa endpoint, không dùng private Dashboard API, không giả lập thành công.
- Bàn giao ngắn bằng tiếng Việt: nghiệp vụ đã làm, file/cấu hình cần bổ sung, cách chạy, kết quả format/build thật, API/auth còn hạn chế. Ghi rõ không viết/chạy test; UI/E2E do chủ dự án thực hiện. Build thành công không đồng nghĩa nghiệp vụ đã được kiểm thử.

## 1. Product vision và phạm vi

FlareArc Mail là module quản lý dịch vụ email trên tài khoản Cloudflare của chính người dùng, với trải nghiệm đơn giản như Resend nhưng bao gồm cả nhận/chuyển tiếp email. Sidebar hiển thị `Mail`. Hai dịch vụ độc lập, có thể sử dụng đồng thời trên cùng domain nếu DNS tương thích:

- **Receive / Email Routing:** nhận thư gửi đến địa chỉ tên miền riêng rồi forward đến Gmail/Outlook/hộp thư hiện hữu, drop hoặc chuyển cho Email Worker đã có. Không phải mailbox.
- **Send / Email Sending (Beta):** gửi email giao dịch (OTP, hóa đơn, thông báo) qua Cloudflare REST API, SMTP và Workers binding. Không phải dịch vụ marketing hàng loạt. Không yêu cầu kích hoạt Routing để onboard Sending.

Người dùng đã đăng nhập chỉ cần chọn domain, chọn mục tiêu, nhập địa chỉ và xác nhận. Account ID, Zone ID, API permission IDs, MX/SPF/DKIM/DMARC, endpoint SMTP được lấy/tính tự động. Chỉ yêu cầu tương tác khi có consent thật, xác minh đích, xung đột DNS, nâng cấp gói hoặc API không hỗ trợ. Không tự bật cả hai dịch vụ khi người dùng chỉ chọn một.

Phạm vi bắt buộc: account/zone discovery, onboarding hai chiều, DNS preflight và health, domain manager, aliases/rules, destination verification, catch-all, worker routing hiện hữu, composer và gửi thử do người dùng chủ động, SMTP/API credentials, code snippets, activity/analytics, suppressions, usage/limits, diagnostics. Quản lý event subscriptions tới Queue hiện hữu theo API công khai nếu quyền cho phép; hướng dẫn chính thức nếu không. Hỗ trợ subdomain theo khả năng API, không tự bật wildcard. Mọi chức năng đọc/ghi tài nguyên hiện hữu, không chỉ tài nguyên do FlareArc tạo.

Không xây Webmail, Inbox/Sent/Drafts/Trash lưu thư, IMAP/POP3 server, SMTP relay, Postfix/Dovecot, campaign/bulk sender, contact marketing, tự động gửi định kỳ, AI assistant, hệ thống lưu file đính kèm, R2/D1 lưu nội dung email hoặc Worker/Queue bắt buộc mới. Không tự deploy Worker để thực hiện fan-out hay nhận thư. FlareArc không đứng trên đường truyền email; Cloudflare xử lý routing/delivery khi FlareArc offline. Module không tuyên bố cung cấp địa chỉ có mailbox thực tế hoặc cho phép đăng nhập Gmail bằng alias.

## 2. Kiến trúc và tech stack

Giữ Rust + Leptos SSR/WASM + Axum/Tokio + Tailwind + Lucide + reqwest/Serde, một Cargo package, một HTTP port, một container. Tái sử dụng auth/session, account switcher, Cloudflare client, DNS manager, error envelope, form components, toast/dialog, route conventions, i18n nếu có. Không thêm database, Redis, microservices, background job service hoặc mail server. Không thêm SDK lớn nếu reqwest hiện hữu đủ. Thư viện bổ sung nhỏ cho parse email, IDNA, base64 hoặc sanitize HTML chỉ khi cần; ưu tiên dependency đang dùng.

Browser → FlareArc SSR/API (OAuth session cookie) → Cloudflare REST/GraphQL. External application → Cloudflare REST/SMTPS/Workers binding trực tiếp, không dùng API trung gian của FlareArc. Browser không cầm OAuth token hay secret nội bộ. Cloudflare là nguồn dữ liệu chính, không lưu local bản sao rules, domains, destinations, suppression, credential hay activity. Dữ liệu UI/cache ngắn hạn trong RAM theo session/account/zone; invalidate sau mutation. Khi restart/logout, chỉ mất phiên và trạng thái tạm; tài nguyên đã tạo trên Cloudflare vẫn còn. Không bổ sung persistent volume chỉ để lưu mail.

Tách logic theo convention hiện hữu: Cloudflare email client; domain/onboarding & DNS preflight; routing; sending; credential integration; observability/suppressions; UI. Không bắt buộc tạo nhiều module nhỏ nếu codebase đang dùng cấu trúc đơn giản. Shared models tối thiểu cho SSR/WASM; HTTP clients, secrets và permission policy server-only feature.

## 3. OAuth, account isolation và quyền API

### 3.1. Quyền và capability discovery

Cloudflare OAuth hiện tại là cơ chế đăng nhập duy nhất; không thêm auth mode, không yêu cầu Global API Key hoặc token thủ công làm đăng nhập. Đối chiếu OAuth scope registry (`GET /oauth/scopes` theo tài liệu Cloudflare), permission group và endpoint hiện hành. Không tự suy ra scope từ tên UI. Cập nhật cấu hình scope/README/.env.example theo cơ chế project đang có; nếu operator phải cập nhật OAuth client trên Cloudflare thì ghi rõ chính xác quyền cần thiết, redirect URI không đổi trừ khi bắt buộc. Không yêu cầu quyền admin toàn account chỉ để gửi mail.

Nhóm capability cần ánh xạ: account/zone read; DNS read/edit (khi cần); Email Routing settings/rules/addresses read/edit theo resource scope; Email Sending read/edit; Analytics Read; account API token creation/list/revoke nếu người dùng chủ động tạo credential; Workers read để chọn Worker hiện hữu; Queues/event subscription read/edit chỉ khi dùng tích hợp sự kiện. Tên permission cụ thể lấy theo tài liệu từng endpoint, không coi chúng là OAuth scope literal. Quyền tạo token là nhạy cảm: chỉ yêu cầu cho luồng cần thiết nếu OAuth client/consent hỗ trợ; nếu không hỗ trợ incremental consent thì yêu cầu reconnect với cấu hình đã đăng ký và giải thích rõ. Không xin quyền không liên quan.

Mỗi capability có `available`, `read_only`, `missing_permission`, `unknown`, `not_entitled`, `unsupported`. Probe read-only bằng endpoint có thật và phân biệt 401/403/404/429, không dùng mutation/send thử để đo quyền. Read success không chứng minh write success; khi chưa biết ghi `unknown` và xử lý từ mutation do người dùng yêu cầu. 401 xử lý refresh theo cơ chế hiện tại; 403 không mặc định do plan. OAuth access token không mặc nhiên được mọi endpoint chấp nhận, đặc biệt Send API có lỗi `bad_token_type` (10103). Đối chiếu tài liệu và xử lý lỗi chính xác, không thử token bừa bãi.

### 3.2. Tạo credential khi cần

Cloudflare công bố ngày 01/10/2026 hỗ trợ account API token provisioning qua OAuth scope `account_api_tokens:create` cho OAuth client phù hợp. Đây là hướng ưu tiên nhưng không phải đảm bảo client FlareArc được hỗ trợ. Quyền token con phải nằm trong quyền role + OAuth đã cấp. Dùng permission groups thật của account và API account-owned token, giới hạn account và chỉ `Email Sending: Edit` (cùng ràng buộc cần thiết có căn cứ); không gộp DNS, Routing, Tunnel, Workers, token creation vào credential gửi mail. Không dùng token của operator cho người dùng khác.

Composer ưu tiên OAuth trực tiếp nếu endpoint hỗ trợ; nếu endpoint yêu cầu API token, có thể cấp token nội bộ hạn ngắn với sự đồng ý rõ ràng (một lần trong phiên), chỉ lưu RAM server theo session/account và expiry. Chỉ triển khai khi API xác nhận có thể tạo token với expiry/permission phù hợp. Reuse trong phiên, giới hạn số lần cấp, best-effort revoke khi logout nếu quyền cho phép, expiry là hàng rào khi restart hoặc revoke thất bại. Nếu không bảo đảm expiry, không tự tạo token nội bộ lâu dài. Không tái sử dụng secret tích hợp bên ngoài làm credential nội bộ. Không lưu refresh token hay API secret trên disk/localStorage/cookie.

Khi thiếu quyền: ưu tiên nút `Grant permissions`/reconnect; nếu API token creation không khả dụng, cho mở trang chính thức tạo token theo hướng dẫn, copy cấu hình placeholder dùng cho app ngoài; không yêu cầu paste token vào FlareArc. Nếu composer không thể gửi do token type và không cấp được token nội bộ, hiển thị hạn chế và hướng dẫn gửi trực tiếp bằng SMTP/API từ ứng dụng khác. Quản lý Routing và các chức năng độc lập vẫn hoạt động. Không coi fallback là luồng tự động đã hoàn tất.

### 3.3. Tenant isolation

Mọi route và server function phải xác thực session, account membership/authorization, zone thuộc account, resource ID thuộc scope đã chọn. Không tin `account_id`, `zone_id`, domain, token ID, worker name hay Queue ID từ browser. Xác nhận qua API/trusted session data và revalidate khi mutation. Cache theo session + account + zone + query; hủy request cũ khi đổi account; chống response account A hiện trên B. CSRF protection cho mutation, cookie HttpOnly/Secure/SameSite theo project, same-origin checks, không wildcard CORS. Không gửi secret hoặc recipient/body vào URL/log. Không dùng user-provided URL làm Cloudflare base URL.

## 4. UI/UX — YÊU CẦU TRỌNG TÂM

Tìm và đọc Taste Skill (`SKILL.md`) đã cài trong môi trường/repo, áp dụng đầy đủ art direction và kỹ thuật triển khai. Không cài lại skill nếu đã có. Dùng Leptos signals, SSR/WASM, CSS/Tailwind, JS interop nếu cần; không đổi sang React. Không giới hạn shader/3D/animation nếu skill thấy phù hợp, nhưng chúng phải hỗ trợ trải nghiệm, không cản trở thao tác email. Không chạy UI test/screenshot theo Section 0. Chất lượng UI là điểm khác biệt của sản phẩm, không phải phần phụ sau backend.

### 4.1. Information architecture

Một sidebar `Mail` và các tab contextual, không tạo hàng chục mục sidebar. Đề xuất `Overview`, `Routing`, `Sending`, `Activity`, `Integrations`, `Settings` (domain/DNS/suppressions có thể ở tab phù hợp). Dùng account selector chung, domain selector có search, badge trạng thái đơn giản, breadcrumb và deep links nếu repo hỗ trợ. Mặc định mở overview, giữ domain đã chọn trong session/URL nếu an toàn; không auto-select account khác. Có action rõ `Create address`, `Set up sending`, `Send email`, `Connect app` theo context. Không biến giao diện thành bản sao dashboard Cloudflare hoặc Gmail.

- Overview: card Receive và Send riêng; health domain, số alias/destination, cảnh báo cần xử lý, hoạt động gần đây, quota thực tế nếu có. Chỉ hiển thị số đã tải được, `—`/unavailable nếu thiếu dữ liệu, không dùng dữ liệu mẫu production.
- Routing: danh sách alias → destination/Worker; trạng thái Active/Disabled/Pending verification/Needs attention, search, filter, row action, catch-all rõ tác động; destination manager dùng chung cấp account. Hiển thị địa chỉ nguồn/đích có thể copy nhanh.
- Sending: domains onboarded, trạng thái DNS, Free/Paid/unknown, composer, quick-start SMTP/API, suppression access. Không hiển thị sender alias đã được tạo nếu chỉ là địa chỉ được phép gửi theo domain.
- Activity: tab incoming/outgoing, range selector, filters, table đọc dễ, detail drawer có timeline dữ liệu thật; không gọi Inbox. Không dùng mã màu là dấu hiệu duy nhất.
- Integrations: SMTP, REST API, Workers, event subscriptions; preset cho n8n/WordPress/Authentik/Vaultwarden/Grafana/Nextcloud (chỉ cấu hình đã xác minh), Node/Python/Rust/PHP/cURL/.env; copy theo field/copy all; hướng dẫn secret setup và TLS.
- Settings: domain health, DNS diff, plus-addressing, preview opt-in nếu được hỗ trợ, suppressions, plan/limits; advanced settings collapsed mặc định.

### 4.2. Hai luồng tối giản

Receive: `Create address` → chọn domain hoặc dùng domain hiện tại → local part + chọn destination đã verified → `Create`. Nếu domain chưa onboard: cùng form thêm DNS summary và một lần xác nhận `Activate & create`; nếu destination mới: gửi verification do Cloudflare thực hiện, giữ form tạm, màn hình chờ với hướng dẫn `Check your inbox`, nút `I've verified` và refresh nhẹ. Chỉ tạo/enable forwarding khi đích đã verified và DNS phù hợp; không bắt user nhập lại form khi refresh. Nếu mất session, hướng dẫn resume bằng dữ liệu Cloudflare, không hứa khôi phục draft chưa lưu. Existing ready domain + verified destination phải tạo rule ngay trong một form, không wizard nhiều màn hình.

Send: `Set up sending` → chọn domain/subdomain → preflight → `Activate` → trạng thái DNS xác minh → `Connect app` hoặc `Send email`. Nếu đã ready, bỏ onboarding. Free hiển thị rõ chỉ gửi tới verified destinations; `Add recipient` mở destination verification chung. Không yêu cầu người dùng biết thuật ngữ DKIM trước khi gửi. Lựa chọn nâng cấp chỉ mở trang chính thức sau khi người dùng quyết định, không tự mua.

### 4.3. Interaction & quality

Typography, spacing, hierarchy, visual identity hiện tại; responsive desktop/mobile, không horizontal overflow page, table thu gọn thành row/card khi phù hợp, keyboard navigation, focus trap trong dialog, focus return, accessible labels, reduced motion, contrast. Skeleton giữ layout, empty state có CTA đúng điều kiện, inline validation, error cụ thể cạnh field, toast không che lỗi cần xử lý. Progressive disclosure cho DNS/IDs/permission. Loading theo action, disable double submit, không block toàn app. Debounce tìm kiếm, pagination, cancel poll khi route/tab/session đổi, không tự refresh form người dùng đang sửa. Tất cả nút production phải có hành vi thật hoặc disabled với lý do. Không fake progress, không fake logs. DNS pending có thể dài; chỉ hiển thị trạng thái thật, last checked, refresh, không countdown giả.

## 5. Domain discovery, smart setup và DNS protection

Lấy zones của account đã chọn (phân trang), trạng thái Cloudflare DNS, quyền, tên zone chuẩn hóa lowercase/IDNA. Tận dụng longest-label-suffix Zone Detection hiện hữu để gắn domain/subdomain vào đúng zone; kiểm tra trên server. Không chấp nhận URL/path/wildcard/hostname ngoài account; wildcard sending chỉ khi được hỗ trợ rõ, ngoài phạm vi mặc định. Phân biệt apex của zone với subdomain và child zone được delegate. Không khẳng định subdomain đã onboard chỉ vì apex enabled. Kiểm tra tồn tại resource trước khi tạo; phát hiện tài nguyên đã tạo bên Dashboard.

Read-only preflight trước mọi onboarding/DNS mutation: zone/account hợp lệ, DNS authoritative/active theo dữ liệu có được, permission, service capability, hiện trạng routing/sending, MX tại đúng owner name, SPF/DKIM/DMARC và record xung đột, giới hạn nếu biết. Lấy required records qua API chính thức, không hardcode MX server, SPF include, DKIM selector/key, bounce name hoặc TTL theo suy đoán. Khi API không trả required records trước create, hiển thị loại thay đổi dự kiến và chỉ gọi onboarding sau consent; đọc lại records sau create. Không dùng DNS public lookup thay cho API quản trị; có thể đối chiếu resolver chuẩn để xác nhận propagation, chỉ query tên miền hợp lệ, không gửi token cho DNS resolver, không probe SMTP host tùy ý.

### 5.1. Routing DNS

Routing nhận mail thay đổi MX tại domain nhận thư. Native onboarding là `POST /zones/{zone_id}/email/routing/dns` (thêm và lock records); đọc `GET .../email/routing/dns` và `GET .../email/routing`. Dùng API native, không tự dựng chuỗi CRUD nếu có endpoint chính thức. `POST .../enable` cũ đã deprecated; không dùng làm mặc định. Kiểm tra contract subdomain tại phiên bản hiện hành; nếu API có documented selector dùng đúng, nếu không, dùng hướng dẫn dashboard cho subdomain, không gọi route apex để giả lập onboard subdomain.

Nếu có MX ngoài Cloudflare (ví dụ Workspace, M365, Zoho), blocker `Existing mail provider`, hiển thị record và giải thích mail có thể bị gián đoạn; **không tự động xóa/replace/unlock MX hoặc bỏ qua lỗi 2008**. Đề xuất subdomain riêng nếu phù hợp hoặc hướng dẫn migration có kế hoạch do user thực hiện. Không tự thêm MX Cloudflare cạnh MX của provider khác. Không xây tính năng migrate destructive trong nhiệm vụ này. Sending vẫn có thể tiếp tục độc lập nếu DNS sending không xung đột.

### 5.2. Sending DNS

Sending domain là resource theo exact sender domain, tách apex/subdomain. Native API `.../email/sending/subdomains` có create/list/get/update/delete; lấy required DNS bằng `.../{subdomain_id}/dns`. Đối chiếu cách onboard apex thực tế; không giả định create subdomain hỗ trợ apex chỉ vì tên endpoint. Nếu API không thể onboard apex, dùng Dashboard handoff và refresh. API native/Cloudflare onboarding xử lý DNS bounce, SPF, DKIM và DMARC theo contract; không tự sửa root MX cho Sending. Không xem việc gửi được từ subdomain là tự động cho phép gửi từ apex hay sibling.

Không overwrite record DKIM/DMARC/SPF hiện hữu, không tạo hai SPF records tại cùng owner, không hạ `p=reject/quarantine` của DMARC hiện tại; không tự merge SPF hoặc xóa record khác provider. So sánh theo type/name/value/priority với canonical TXT, record IDs và DNS ownership; phân biệt expected vs actual vs public resolved. Nếu cần tự tạo record do API chỉ trả required values, chỉ thêm record đã xác nhận không xung đột, sau consent, dùng DNS manager hiện có, re-read trước khi write và verify sau. Không tạo lại record native đã tạo/lock. Không tự chỉnh DMARC policy hoặc MTA-STS. Mọi sửa chữa DNS có review diff nếu có thay đổi thực tế; không yêu cầu user copy record khi có thể tự làm an toàn.

### 5.3. Trạng thái và recovery

Tách status `routing` và `sending`: not_configured, pending_verification, dns_pending, ready, disabled, conflict, permission_required, restricted, unknown/error (mapping từ API có thật, không phải field upstream). Ready chỉ khi trạng thái API và điều kiện DNS được kiểm tra đủ; nếu API không có readiness rõ, hiển thị configured/verification unknown thay vì ready tuyệt đối. Domain health cho từng record: pass, missing, mismatch, conflict, pending, unknown, not_applicable. Không đánh đồng enabled = delivered, SPF/DKIM configured = từng email pass, DMARC absent = mọi gửi bị lỗi.

Onboarding là chuỗi bước có thể partial success; trả kết quả từng bước, resource đã tạo và next action. Nếu timeout/mutation ambiguity, đọc lại trạng thái trước retry; tránh duplicate rule/token/domain. Không rollback mù xóa records đang dùng; không tự sửa DNS ngoài scope. Retry chỉ bước còn thiếu; cho phép resume qua dữ liệu Cloudflare sau restart. Poll có backoff, dừng khi terminal, mất session hoặc unmount; manual refresh luôn có. Deactivate routing/sending phải xác nhận ảnh hưởng, dùng endpoint documented đúng resource và đọc lại; không xóa toàn zone hay DNS không liên quan. Không tự tắt service khi logout.

## 6. Email Routing — aliases, destinations và catch-all

### 6.1. Destination manager

Destination là địa chỉ email nhận thư có sẵn, dùng chung ở account level, không phải một mailbox mới. List toàn bộ theo pagination, hiển thị `verified` timestamp nếu có, null/missing là chưa xác minh hoặc unknown theo contract. Reuse địa chỉ đã có khi trùng; không gửi verification lại vô cớ. `POST /accounts/{account_id}/email/routing/addresses` với schema chính thức để tạo đích mới; Cloudflare gửi email xác minh. Không tự xác nhận ownership, không đọc verification link/token, không yêu cầu user nhập mã bí mật. Poll GET/list với interval vừa phải, nút refresh; không tạo rule forward enabled tới destination chưa verified. Resend chỉ khi API công khai xác nhận hỗ trợ; không delete/recreate để lách rate limit. Nếu không có endpoint resend, hướng dẫn Dashboard. Rate-limit action resend/create theo session và account, chỉ do user chủ động.

Đổi/xóa destination: đọc danh sách rule theo account (tất cả zone, pagination) và catch-all liên quan, hiển thị nơi đang sử dụng nếu xác định được. Nếu không có quyền đọc đầy đủ thì thông báo không kiểm tra được tác động; không tuyên bố unused. Không tự cascade xóa rule hoặc thay destination khác; cho sửa rule trước, xác nhận riêng việc xóa. Destination còn dùng để gửi free, nên cảnh báo mất khả năng gửi tới địa chỉ đó nếu xóa. Không tự xóa địa chỉ đã verified chỉ vì xóa alias cuối cùng.

### 6.2. Routing rules CRUD

List account/zone rules, map `id` (ưu tiên) và `tag` legacy nếu contract cho phép, `enabled`, `name`, `priority`, `matchers`, `actions`, `source` và zone. UI thông thường là một alias đầy đủ → một destination verified, Worker đã tồn tại hoặc Drop. Local part nhập riêng, domain selector sinh địa chỉ hoàn chỉnh. Validate cú pháp email, độ dài theo contract; không tự lowercase local part khi không có căn cứ, không tạo alias chứa CR/LF, không coi plus-addressing là địa chỉ khác nếu service đang honor subaddress. Check duplicate/conflict cùng exact recipient trong zone, bao gồm disabled và wrangler-managed rules. Không tạo duplicate khi rule đã tồn tại, mở edit hoặc show conflict.

Mapping tham khảo từ API chính thức: `matchers: [{type:"literal",field:"to",value:"contact@example.com"}]`, `actions: [{type:"forward",value:["owner@example.net"]}]`, `enabled:true`. Thêm `name`, priority nếu contract cần. Mỗi pattern chỉ một action/destination; không dùng nhiều destination trong array để fan-out. Worker action chọn Worker thuộc account và có khả năng xử lý email theo dữ liệu Cloudflare; không cho nhập arbitrary URL. Nếu không xác định được handler, show cảnh báo và chỉ cho chọn Worker mà user xác nhận theo capability thực tế. Drop là hành vi chủ ý, có giải thích rằng thư sẽ không được chuyển tiếp. Không mặc định drop khi chưa chọn action.

Edit/toggle bằng PUT đúng resource và preserve các trường cần thiết; lấy lại current resource trước update để tránh ghi đè trường ngoài form. Không âm thầm đổi priority, source hoặc matchers ngoài phạm vi. Rule `source=wrangler` hiển thị Managed by Wrangler, chỉ đọc/hướng dẫn sửa source config, không chiếm quyền quản lý. Rule lạ không parse được phải giữ nguyên, hiển thị advanced read-only thay vì normalize làm mất dữ liệu. Delete rule có confirm alias/action, không tự xóa destination, đọc lại sau mutation. Bulk enable/disable/delete chỉ nếu có use case và có confirm, concurrency thấp, kết quả theo từng item; không cần bulk UI phức tạp.

### 6.3. Catch-all và plus-addressing

Catch-all apex độc lập với named rules, GET/PUT `/zones/{zone_id}/email/routing/rules/catch_all`. Hiển thị current enabled/action; mặc định không tự bật; chỉ áp dụng khi thư không match enabled named rule. Match `type:all` và action forward/worker/drop theo schema. Cảnh báo lượng thư/spam tăng khi forward tất cả. Không tạo catch-all như normal alias, không hứa catch-all cho routing subdomain vì tài liệu hiện chỉ hỗ trợ apex. Quản lý plus-addressing bằng settings API nếu quyền cho phép, default giữ nguyên hiện trạng. Không đổi cả settings object để bật một flag; dùng PATCH hoặc preserve theo contract.

## 7. Email Sending — domain, composer, trạng thái giao thư

### 7.1. Sending domain management

List sending domains theo zone, hiển thị exact sender domain, enabled, DKIM selector, return-path, DNS readiness và suppression behavior nếu API trả. Tạo/onboard apex hoặc subdomain theo Section 5; chọn `notifications@...` không đồng nghĩa tạo mailbox/alias. Một sending domain có thể gửi từ các local part hợp lệ theo provider; không dựng bảng Sender Identity giả như tài nguyên độc lập nếu Cloudflare không có API. Không auto enable wildcard, preview lưu nội dung thư, drop suppressed recipients hoặc paid subscription. Các setting này cần thao tác rõ và quyền phù hợp. Khi xóa/disable sending domain cảnh báo ứng dụng đang dùng domain sẽ không gửi được, không revoke toàn account tokens tự động.

### 7.2. Composer và Send test email

Giao diện soạn thư đơn giản, polished: From (local part + onboarded exact domain), To nhiều recipient dưới dạng chips, CC/BCC optional, Reply-To nếu API hỗ trợ, Subject, plain text và HTML editor/preview, attachments (upload/remove, filename và size), send CTA. `Send test email` dùng nội dung đơn giản editable và chọn verified destination mặc định nếu có. Không tự gửi khi onboarding, không gửi test để kiểm tra permission. Chỉ gửi do người dùng bấm và xác nhận nội dung/người nhận. Đây là transactional/manual sending, không xây bulk campaign, scheduler, recipient scraping hoặc tự gửi lại tự động.

Backend xác thực tất cả field, sender thuộc account/onboarded domain, recipient syntactic validation, số người nhận To+CC+BCC tối đa 50, subject <=998 chars theo tài liệu và reject header injection/control chars ở header fields; custom headers chỉ allowlist documented, không cho ghi đè authentication/transport headers. Free: nếu plan xác nhận chỉ cho verified destinations, kiểm tra mọi To/CC/BCC theo danh sách account; nếu plan unknown không suy đoán paid/free, hiển thị giới hạn chung và xử lý server response. Không dùng legacy routing-only send path làm UX chính. Không tạo/verify recipient tự động khi gửi. Suppression preflight nếu có thể đọc; nếu chưa biết vẫn dựa authoritative send response. Không bypass suppression hoặc tách mail để né giới hạn.

Email tổng kích thước tối đa 25 MiB kể cả MIME encoding/attachments; custom headers <=16 KB theo provider. Tính bound base64 (~4/3 + MIME overhead), giới hạn app request trước khi đọc toàn bộ payload, validate actual size phía server, không coi 25 MiB raw attachments là hợp lệ. Dùng multipart browser→Axum nếu phù hợp convention; transform thành JSON base64 theo schema Cloudflare; giới hạn memory và concurrent attachments theo session, không ghi disk/R2, không fetch file từ URL, reject filename/path/control chars nguy hiểm, không extract archives. Chấp nhận types theo provider, không tự chạy attachments. Nếu Cloudflare Tunnel/app body limit thấp hơn, báo rõ mức nhỏ hơn, không cố lách. Preview HTML bằng sanitizer/iframe sandbox không scripts, forms, network, remote images hoặc inline event handlers; không dùng raw HTML unsafe trong DOM. Không lưu bản nháp/nội dung mail trên server hoặc browser persistent storage mặc định; form state trong RAM.

Gửi qua `POST /accounts/{account_id}/email/sending/send` (structured JSON), dùng `send_raw` chỉ nếu cần nghiệp vụ MIME thực tế và xác nhận contract, không cần tự xây MIME engine cho composer. Dùng chính xác object/string schema `from`, `to`, `cc`, `bcc`, `reply_to`, `subject`, `html`, `text`, `attachments`, `headers` theo API phiên bản hiện hành, omit optional absent. `POST` là non-idempotent: disable double submit, có request guard RAM ngắn hạn; không auto retry khi timeout/5xx/connection reset nếu không chắc chưa gửi, hiển thị `Outcome unknown — check Activity before resending`. Chỉ retry theo user action hoặc documented 409 no-send sau khi setup ready, không tự retry mọi lỗi. Không lưu nội dung trong request guard.

### 7.3. Kết quả gửi và lỗi

Parse Cloudflare envelope và send result thật (`message_id`, `delivered`, `queued`, `permanent_bounces`, `suppressed_recipients` nếu có). Hiển thị chi tiết từng recipient, partial success không bị ghi đè thành all sent; queued không phải delivered, delivered là nhận bởi mail server chứ không chứng minh vào Inbox/được đọc. Copy message ID, link sang Activity filter nếu API hỗ trợ. Không gửi lại toàn bộ recipients chỉ vì một địa chỉ bounce. Không bịa progress, latency hay delivery metrics.

Map lỗi theo HTTP + numeric code Cloudflare: 10101 unauthorized, 10103 bad token type, 10102 forbidden, 10105 not entitled, 10203 sending disabled, 10204 sender not configured, 10205 suppressed, 10206 setup not ready (409, chưa gửi), 10207 suspended, 10208 recipient plan restricted, 429 throttled/daily limit. Đọc schema hiện hành, không coi danh sách này đầy đủ. Unknown error hiển thị message safe + request ID, không dump request/credentials. 429 respect Retry-After nếu có, không tự bypass, phân biệt rate limit API và daily quota nếu upstream xác nhận. Không kết luận email đã thất bại khi request outcome unknown.

## 8. SMTP / REST API / Workers Integration

### 8.1. Luồng Create credentials

Integrations → chọn sending domain (gợi ý sẵn From) → nhập tên credential có ý nghĩa, chọn expiry (ưu tiên preset ngắn hợp lý, user có thể chọn dài/không hết hạn nếu API hỗ trợ và hiểu rủi ro) → review quyền/account → Create. Dùng account-owned API token nếu có quyền; resolve permission group `Email Sending: Edit` từ API, policy resource đúng account, expiry/conditions theo documented schema. Không mặc định permission group ID cứng hoặc cố cấp quyền cao hơn OAuth. Token có thể gửi từ mọi onboarded sending domain trong account: domain selector chỉ để sinh config, **không phải ranh giới quyền per-address/per-domain** nếu provider không hỗ trợ. Hiển thị cảnh báo này trước Create. Không tạo credential trước consent, không tự tạo mỗi lần mở tab hoặc copy config.

Sau khi tạo, show secret đúng một lần trong secure dialog (masked mặc định, reveal/copy do user action), name, account, permission, expiry, token ID nếu cần quản trị, SMTP config/API endpoint. Secret không đưa vào SSR serialized state, URL, logs, analytics, localStorage, clipboard tự động, service worker cache, persistent config. Response chứa secret `Cache-Control: no-store`, chỉ trả đúng session, không refetch theo GET; clear secret UI khi close/unmount/logout/account switch. Người dùng copy vào secret manager/backend env của họ. Nếu đóng dialog, không hứa xem lại secret; create replacement theo consent, revoke old khi đã đổi cấu hình. Token dành cho app ngoài tồn tại độc lập với session FlareArc, không tự revoke lúc logout; token nội bộ Section 3 khác hẳn. Không lưu token value để khôi phục sau restart.

List credentials metadata bằng API account tokens nếu được cấp quyền; chỉ gắn nhãn Email credential khi policies thực sự xác nhận; không giả định mọi token là FlareArc-owned. Hiển thị name/status/expiry/permissions thật, không đọc lại secret. Revoke riêng token selected với confirmation rằng các app có thể ngừng gửi. Rotate bằng create mới → user cập nhật app → explicit revoke cũ; không tự revoke trước khi app ngoài được đổi cấu hình. Không fake rotation atomic. Nếu API chỉ cho create hoặc không list/revoke, hiển thị khả năng thiếu và mở Dashboard. Không dùng broad token management để thu hồi token ngoài phạm vi Mail.

### 8.2. Cấu hình SMTP thật

- Host: `smtp.mx.cloudflare.net`; port `465`; implicit TLS/SMTPS; username literal `api_token`; password = Cloudflare API token có `Email Sending: Edit`; From = địa chỉ thuộc sending domain onboarded của account token.
- AUTH PLAIN/LOGIN trong TLS theo docs; không đề xuất port 587/STARTTLS hoặc 25 outbound, không tắt TLS certificate verification. Không hỗ trợ tự cấu hình incoming IMAP/POP3 vì Cloudflare không cung cấp mailbox.
- Cho copy từng field, copy `.env`, snippet theo ứng dụng và giải thích From display name/Reply-To. Không cố tự đăng nhập WordPress/n8n/server để cấu hình. Dùng placeholder khi credential chưa có hoặc secret dialog đã đóng. Integration guide không đưa token vào frontend JS hoặc Git.

Ví dụ output `.env` (field names là convention gợi ý, không phải mọi app hiểu giống nhau):

```dotenv
SMTP_HOST=smtp.mx.cloudflare.net
SMTP_PORT=465
SMTP_SECURE=true
SMTP_USER=api_token
SMTP_PASSWORD=<YOUR_EMAIL_SENDING_TOKEN>
SMTP_FROM=notifications@example.com
CLOUDFLARE_ACCOUNT_ID=<SELECTED_ACCOUNT_ID>
CLOUDFLARE_EMAIL_API_TOKEN=<YOUR_EMAIL_SENDING_TOKEN>
```

### 8.3. REST API và Worker binding

Cung cấp endpoint Cloudflare chính thức `https://api.cloudflare.com/client/v4/accounts/{account_id}/email/sending/send`, bearer token, JSON payload và mẫu cURL, Node/TypeScript, Python, Rust, PHP. Code mẫu ngắn đúng syntax/API, dùng env variables, không hardcode secrets. Gợi ý SMTP libs phổ biến nếu dùng app legacy. Không phát hành API token FlareArc riêng hoặc proxy send public. Không tự gửi request khi copy code. Test button chỉ gọi flow Send test email nếu auth hỗ trợ; không yêu cầu người dùng paste secret tích hợp trở lại FlareArc.

Workers: hiển thị binding/email API theo hướng dẫn hiện hành, chọn Worker có sẵn và chỉ thêm binding khi API công khai hỗ trợ, có quyền Workers edit cần thiết và người dùng xác nhận diff; preserve tất cả bindings/settings hiện có, không overwrite script hoặc deploy lại source không chủ ý. Nếu không đủ contract, cung cấp snippet wrangler config + official guide và liên kết Deploy module. Không bắt buộc tạo Worker, Queue, D1, R2 để gửi email REST/SMTP.

## 9. Activity, analytics, suppression và sự kiện

### 9.1. Activity và analytics

Dùng Cloudflare GraphQL Analytics API `/client/v4/graphql` với quyền Analytics Read đã xác nhận; datasets `emailSendingAdaptive`, `emailRoutingAdaptive` cho per-event và aggregate dataset theo schema thực tế (`emailSendingAdaptiveGroups`, `emailRoutingAdaptiveGroups` nếu được introspection/documentation xác nhận). Query server-side theo account/zone scope hỗ trợ, domain/time filter và fields được schema cho phép; không forward raw GraphQL tùy ý từ browser. Nếu chỉ query zone-level thì aggregate qua zones được phép với concurrency thấp hoặc hiển thị per-zone; không truy vấn account khác. Chỉ load phần màn hình đang mở, bounded range/limit, pagination/order theo contract, không bịa cursor/total. Dữ liệu sampling/retention/lag ghi rõ; không hứa realtime hoặc lưu vĩnh viễn. Time UTC trên API, hiển thị timezone user, range 24h mặc định, 7d/30d nếu plan/dataset hỗ trợ, không query unbounded.

Sending status: Sent/Queued, Delivered, Delivery failed, Rejected, Failed; Routing: Forwarded, Handled, Dropped, Rejected, Delivery failed, Error. Map raw enum từ schema, unknown giữ raw label safe. Show time, sender/recipient, subject nếu được phép, status, messageId/sessionId, auth results SPF/DKIM/DMARC/ARC, error detail/rule matched nếu schema có. Không giả định một event = một message hoặc một message = một recipient. Dùng `isLastEvent`/message-recipient semantics theo docs khi tính delivery rate, ghi rõ mẫu số và range; không sum cả queued và final events thành số sent. Verified recipient filter (`isVerifiedRecipient`) nếu có. Không coi activity là billing source of truth. Error/permission/unsupported khác empty. Ẩn giá trị nhạy cảm khi logs ứng dụng; UI người dùng có quyền có thể xem dữ liệu Cloudflare của họ.

UI timeline chỉ ghép events với correlation ID thật; không tự sinh trạng thái intermediate. Nội dung email preview không đồng nghĩa mailbox; Cloudflare có tùy chọn preview gửi đi, giữ off mặc định/không thay đổi thiết lập hiện có; chỉ quản lý flag khi API hỗ trợ và người dùng hiểu Cloudflare lưu nội dung. Chỉ hiển thị nội dung nếu public API tài liệu hóa, authorization rõ và sanitizer an toàn; nếu không, mở Dashboard activity, không scrape private endpoint. Không lưu lại body, tracking pixel hoặc auto-load remote images.

### 9.2. Suppressions

Account-level list/get/create/update/delete/bulk import qua API `/accounts/{account_id}/email/sending/suppressions`. Filter email/reason/scope, pagination theo contract (không total count), show expiry và `read_only` flag authoritative. Scope `account` hoặc `sending_domain` exact envelope sender domain; validate domain, không coi apex bao gồm subdomain. Create manual suppression để không gửi tới recipient; default explicit scope account hoặc selected domain có giải thích. Update fields được phép, không đổi scope qua PATCH. Không chỉnh/xóa khi `read_only=true` (không suy từ reason). Xóa suppression cần confirm; với complaint/hard bounce cảnh báo chỉ bỏ chặn khi recipient hợp lệ và đồng ý nhận lại; không auto unsuppress khi send fail. Bulk import nếu làm, giới hạn 1.000 items/request và rate limit theo docs, validate file nhỏ, preview scope và counts, không retry cả batch khi kết quả chưa rõ; xử lý duplicate/partial. Không xây marketing list.

Drop suppressed recipients là sending domain setting, off mặc định cho domain mới theo provider, không tự bật để tránh reject; cho đổi nếu API hỗ trợ và consent rõ. Hiển thị partial delivery / rejected recipients thực tế.

### 9.3. Event subscriptions và Email Workers

Nếu account có Queue, cho list/select Queue thuộc account, list subscriptions, tạo/xóa subscription theo public Queues Event Subscriptions API và quyền phù hợp. Chỉ scope exact onboarded sending domain, chọn event documented: delivered/deferred/bounced/failed/rejected/complained. Không tự tạo Queue hoặc consumer, không hứa webhook trực tiếp, không nhận routing events từ sending source. Nêu at-least-once delivery, consumer cần dedupe, chi phí Queues riêng; không chạy consumer trong FlareArc. Nếu API/permission không cho quản trị, cung cấp link official guide và schema snippet, đánh dấu limited. Routing tới Worker đã có theo Section 6; không tự triển khai Worker code để forward nhiều nơi hoặc lưu thư.

## 10. Usage, limits và pricing

Snapshot theo docs ngày 01/12/2026, hiển thị dưới dạng published limits có link tài liệu, không hardcode thành account quota nếu upstream trả khác. Free/Paid đều nhận/forward không giới hạn theo pricing; Worker processing có Workers limits/pricing riêng. Email Sending trên Free chỉ đến verified destinations. Paid cho gửi đến arbitrary recipients theo policy; 3.000 outbound emails/account/billing month được bao gồm rồi $0.35/1.000, chưa bao gồm Workers Paid base subscription/thuế. Gửi tới verified destinations miễn phí trên cả hai gói và không tính quota bao gồm; accepted/hard bounce có thể tính, API rejection không tính theo docs. Không suy diễn hóa đơn từ analytics hoặc giả định số events = billable emails. Nếu plan/quota/billing API thiếu thì show unknown + link, không default Paid/Free, không tự đăng ký nâng cấp.

Giới hạn tham khảo: 200 rules/domain, 200 destinations/account, 30 domains/zone tổng cả hai dịch vụ, 50 recipients/message To+CC+BCC, 25 MiB total message inbound/outbound, subject 998 chars, custom headers 16 KB. Daily sending quota động theo reputation/account, không gán cố định; 429/SMTP 451 là throttling theo ngữ cảnh. Không dùng nhiều account/domain/token để né quota. Không claim deliverability 100%. Transactional email phải tôn trọng anti-spam, opt-out, suppression và Cloudflare terms. Hiển thị count/quota nếu dữ liệu có thật, không tạo usage gauge ảo.

## 11. Diagnostics & lỗi có thể khắc phục

`Diagnose` read-only trong domain/detail: quyền OAuth; active Cloudflare DNS; routing status/required MX/SPF và destination verified; rule enabled/action; sending enabled/exact domain; expected bounce MX/SPF/DKIM/DMARC; public DNS propagation nếu kiểm tra được; plan restrictions; suppression và activity failure code nếu được phép. Kết quả có check/pass/warning/error/unknown/not applicable và CTA đúng phần cần xử lý. Không test bằng gửi email tự động, không probe SMTP relay tùy ý, không tự resolve nội mạng. Xác thực domain không chứng minh từng thư được giao; hiển thị lời giải thích spam/bounce/queued và hướng dẫn dựa trên code thật.

Các trường hợp UX bắt buộc: OAuth expired → reconnect giữ context khi có thể; missing scope → grant/reconnect; destination pending → refresh verification; MX conflict → show conflict + alternative subdomain; DNS pending → wait/recheck; Free recipient restricted → verify recipient hoặc xem plan; suppressed → xem suppression (không auto delete); daily limit → chờ/reset theo docs; sender not configured → onboard exact domain; token bad type → Section 3; partial onboarding → resume; timeout send unknown → check Activity; analytics unavailable → cấu hình vẫn dùng được. Lỗi upstream hiển thị code/request ID đã sanitize; không dump raw body, tokens hay recipient lists vào logs.

## 12. Cloudflare API contract map

Base URL cố định `https://api.cloudflare.com/client/v4`. Các path dưới đây là API upstream, không phải route mới bắt buộc của FlareArc. Kiểm tra method/schema/required permissions từ nguồn chính thức ngay khi setup; không tự phát minh endpoint. Dùng shared Cloudflare envelope/pagination và xử lý unknown field. Account/zone identity derive từ session và validate, encode path segments. Các API mới/beta có thể không khả dụng theo account, fallback minh bạch.

| Nghiệp vụ | Method + path |
|---|---|
| Routing settings | GET, PATCH, PUT `/zones/{z}/email/routing` (PATCH/PUT tùy contract) |
| Routing DNS | GET, POST, PATCH, DELETE `/zones/{z}/email/routing/dns` (PATCH unlock, DELETE disable: không gọi vô cớ) |
| List rules | GET `/zones/{z}/email/routing/rules` hoặc `/accounts/{a}/email/routing/rules` |
| Rule create | POST `/zones/{z}/email/routing/rules` |
| Rule detail/update/delete | GET, PUT, DELETE `/zones/{z}/email/routing/rules/{r}` |
| Catch-all | GET, PUT `/zones/{z}/email/routing/rules/catch_all` |
| Destinations | GET, POST `/accounts/{a}/email/routing/addresses` |
| Destination detail/edit/delete | GET, PATCH, DELETE `/accounts/{a}/email/routing/addresses/{d}`; resend chỉ theo contract |
| Sending domains | GET, POST `/zones/{z}/email/sending/subdomains` |
| Sending domain | GET, PATCH, DELETE `/zones/{z}/email/sending/subdomains/{s}` |
| Sending required DNS | GET `/zones/{z}/email/sending/subdomains/{s}/dns` |
| Send | POST `/accounts/{a}/email/sending/send` |
| Raw MIME (không bắt buộc) | POST `/accounts/{a}/email/sending/send_raw` |
| Suppressions | GET, POST `/accounts/{a}/email/sending/suppressions` |
| Suppression detail | GET, PATCH, DELETE `/accounts/{a}/email/sending/suppressions/{id}` |
| Bulk suppressions | POST `/accounts/{a}/email/sending/suppressions/bulk` |
| Account permission groups/tokens | GET `/accounts/{a}/tokens/permission_groups`; GET/POST `/accounts/{a}/tokens`, detail/revoke theo documented contract |
| Analytics | POST `/graphql` với dataset/schema hợp lệ |
| Zone/DNS/Worker/Queue | Reuse client hiện hữu và API official phù hợp, không suy diễn capability |

Không nhầm Routing settings API `POST .../enable` deprecated với DNS onboarding mới. Sending API trả domain resource có `tag` hiện hành; route parameter dùng đúng identifier theo docs. Destination `verified` là timestamp, không boolean giả. Không assume endpoint quản lý token nhận OAuth chỉ vì API token được chấp nhận. Không dùng `X-Auth-Key`/`X-Auth-Email` để lách quyền.

## 13. Internal API / models và performance

Theo pattern hiện có (Leptos server functions hoặc Axum REST). Không cần dựng cả hai cho cùng nghiệp vụ. Gợi ý logical operations: `mail_overview`, `list_mail_domains`, `mail_preflight`, `activate_routing`, `activate_sending`, `list_destinations`, `create_destination`, `refresh_destination`, `delete_destination`, `list_rules`, `create/update/delete_rule`, `get/update_catch_all`, `send_email`, `create/list/revoke_email_credentials`, `list_activity`, `get_metrics`, `list/create/update/delete_suppression`, `diagnose_domain`, `list/create/delete_event_subscription`. Đặt path theo conventions, không tạo generic arbitrary proxy endpoint. Mutations POST/PATCH/PUT/DELETE, không GET có side effect. Tách DTO server-only và public UI view; secrets chỉ đi qua dedicated create response.

Model logical (tên theo codebase): `MailScope { account_id, zone_id?, domain? }`, `MailCapabilities`, `DomainSummary { routing, sending, health }`, `Destination { id, email, verified_at? }`, `RoutingRule { id, source, enabled, matchers, actions, priority? }`, `DnsCheck { record_type, owner, expected?, actual?, status, reason }`, `SetupResult { steps, resource_ids, next_action }`, `SendRequest`, `SendOutcome { message_id?, recipients, outcome }`, `CredentialMetadata`, `CredentialCreateResult` (one-time secret), `ActivityPage`, `Suppression`, `UsageSnapshot { plan?, limits?, observed_at, source }`, `MailError { kind, safe_message, upstream_code?, request_id?, retryable }`. Đây là view/domain model gợi ý, không phải schema upstream. Dùng typed enum + unknown fallback, Option cho fields optional, no fake defaults. API responses phân biệt empty, forbidden, unsupported, stale, partial.

List requests bounded concurrency, cache ngắn per session/account, pagination đầy đủ khi check duplicates/dependencies; load tab on demand, tránh fan-out tất cả zones trên mỗi render. Cancel/backoff polling, HTTP timeout, capped response size. Retry GET transient/rate limit theo shared client; mutation no blind retry. Use per-session/account action guard cho create/send/token/resend, bounded memory attachment body, reject quá lớn trước allocation. Không tạo mail background scheduler. Không ghi nội dung thư/token vào tracing, error telemetry hay panic debug; redact header authorization, response secret và PII. Không cung cấp open relay endpoint; auth + CSRF + per-account/session rate limit trên send và credential/verification mutations. Cloudflare vẫn là quota authority; giới hạn local không thay upstream. Không thay đổi module khác chỉ để thêm Mail; nếu thêm cross-link từ DNS/Deploy, reuse route và không tự tạo tài nguyên khi user click mở trang.

## 14. Acceptance criteria — dành cho chủ dự án E2E, agent KHÔNG chạy

Đây là tiêu chí nghiệm thu nghiệp vụ để agent code đúng, không phải yêu cầu viết/chạy tests. Chủ dự án tự kiểm thử trên account thật.

| Tình huống | Kết quả mong muốn |
|---|---|
| Vào Mail với OAuth hiện tại | Hiển thị domain và capability thật; thiếu scope có CTA, không yêu cầu Global Key |
| Đổi account/zone | Dữ liệu cũ không xuất hiện ở account mới; mutation bị chặn nếu resource không thuộc scope |
| Domain chưa routing, MX sạch | Review và activate native DNS, đọc lại trạng thái; không tạo mail server |
| Domain có Google Workspace/M365 MX | Block destructive onboarding; records cũ không bị sửa; Sending độc lập vẫn xem xét được |
| Tạo alias với verified destination | Một form, rule thật được tạo, refresh vẫn thấy |
| Destination mới | Cloudflare gửi verification, pending đúng, sau user xác minh thì resume rule; không bypass |
| Alias duplicate/managed by Wrangler | Show conflict/read-only; không duplicate/overwrite |
| Catch-all, plus-addressing | Đổi đúng setting được xác nhận, không enable ngầm; subdomain không giả catch-all |
| Onboard sending domain | Native setup và DNS status thật; không thay inbound root MX hoặc downgrade DMARC |
| Free send tới verified/unverified | Verified được phép theo upstream; unverified có hướng dẫn, không bypass |
| Composer send | Sender hợp lệ, attachments/recipients bounded, explicit action; result per recipient, queued khác delivered |
| Timeout send | Unknown outcome, không tự resend; user xem Activity |
| Create SMTP/API credential | Token least privilege account scope nếu quyền hỗ trợ; reveal once; không lưu secret; config 465 implicit TLS |
| OAuth không hỗ trợ send/token creation | Missing capability và fallback chính thức, không fake success; routing vẫn hoạt động |
| Revoke/rotate credential | Explicit user consent, không revoke nhầm token unrelated; token outside app có lifecycle độc lập |
| Analytics/activity | Dữ liệu Cloudflare thật, filter/range đúng, không nhầm queued với delivered, unavailable khác 0 |
| Suppression read-only | Không sửa/xóa; mutable scope/expiry đúng; không bypass suppression |
| Event subscription/Worker routing | Chọn existing resource đúng account, không auto deploy/create infra; unsupported hiển thị rõ |
| Reload/logout/restart | Resource Cloudflare còn nguyên, không lưu secret lâu dài; không tắt routing/sending |
| UI mobile/desktop | Taste Skill được áp dụng, trạng thái rõ, thao tác ít, no dead buttons, no fake data |
| Final build | Một lượt format và production build; lỗi sửa đúng bước, không viết/chạy tests |

## 15. Tài liệu chính thức và các blocker cần xác minh

Nguồn đối chiếu ngày 01/12/2026. Agent dùng các trang này làm hợp đồng chính thức, không copy cấu hình từ bài blog cũ. Chỉ tra phần cần để triển khai, không kéo dài nghiên cứu khi đã rõ.

- Email Service overview: https://developers.cloudflare.com/email-service/
- Route emails: https://developers.cloudflare.com/email-service/get-started/route-emails/
- Send emails: https://developers.cloudflare.com/email-service/get-started/send-emails/
- Routing API: https://developers.cloudflare.com/api/resources/email_routing/
- Native routing DNS: https://developers.cloudflare.com/api/resources/email_routing/subresources/dns/
- Destination addresses: https://developers.cloudflare.com/email-service/configuration/destination-addresses/
- Rules: https://developers.cloudflare.com/email-service/configuration/email-routing-addresses/
- Domain/subdomains: https://developers.cloudflare.com/email-service/configuration/domains/ và https://developers.cloudflare.com/email-service/configuration/subdomains/
- Sending API: https://developers.cloudflare.com/api/resources/email_sending/
- Sending domains API: https://developers.cloudflare.com/api/resources/email_sending/subresources/subdomains/
- REST API: https://developers.cloudflare.com/email-service/api/send-emails/rest-api/
- SMTP: https://developers.cloudflare.com/email-service/api/send-emails/smtp/
- Workers binding API: https://developers.cloudflare.com/email-service/api/send-emails/workers-api/
- Metrics: https://developers.cloudflare.com/email-service/observability/metrics-analytics/
- Activity: https://developers.cloudflare.com/email-service/observability/logs/
- Suppressions: https://developers.cloudflare.com/email-service/configuration/suppressions/
- Events: https://developers.cloudflare.com/email-service/reference/event-subscriptions/ và https://developers.cloudflare.com/queues/event-subscriptions/manage-event-subscriptions/
- Pricing/limits: https://developers.cloudflare.com/email-service/platform/pricing/ và https://developers.cloudflare.com/email-service/platform/limits/
- Troubleshooting: https://developers.cloudflare.com/email-service/reference/troubleshooting/
- OAuth: https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/
- Token creation announcement: https://developers.cloudflare.com/changelog/post/2026-10-01-account-api-token-provisioning/
- Account API tokens: https://developers.cloudflare.com/fundamentals/api/get-started/account-owned-tokens/
- Token creation API: https://developers.cloudflare.com/fundamentals/api/how-to/create-via-api/
- Taste Skill (dùng bản local đã cài): https://github.com/Leonxlnx/taste-skill

Chưa có kiểm chứng với OAuth client/account thật của FlareArc: scope Email Sending/Routing/Analytics cụ thể, token provisioning eligibility, OAuth token type cho send, apex/subdomain onboarding contract, resend verification public API, per-message preview content API, plan/daily quota API, event subscription permissions. Agent xác minh bằng documentation/schema khi setup; không gọi mutation thật để probe. Nếu API không hỗ trợ phần nào, giữ UI/flow có ích, ghi rõ blocker, không đánh dấu feature tự động hoàn tất. Zero-config là mục tiêu UX, không phải cam kết bỏ qua xác minh email, consent, giới hạn plan hoặc DNS conflict.

## 16. Prompt giao việc cho coding agent

Hãy đọc toàn bộ `SPEC-MAIL.md`, các SPEC cũ và codebase hiện tại, rồi triển khai đầy đủ module FlareArc Mail. Ưu tiên Section 0 của SPEC này trong phạm vi Mail. Giữ Rust/Leptos/Axum/Tailwind, Cloudflare OAuth, một container, không database/Redis/mail server. Triển khai Email Routing, Email Sending, auto DNS setup, SMTP/API credentials, activity/analytics, diagnostics, suppressions và integrations theo khả năng API thực tế. Không bịa endpoint, không mock success, không làm Webmail. Bắt buộc áp dụng đầy đủ Taste Skill đã cài, UX/UI là ưu tiên lớn: ít thao tác, đẹp, responsive, trạng thái thật, xử lý lỗi rõ ràng. Chuẩn bị dependencies một lượt, code liên tục đúng nghiệp vụ/cú pháp/convention, không overthinking/overengineering, không chia phase xin xác nhận. KHÔNG viết/chạy Unit Test, Integration Test, UI/Browser/Screenshot/E2E hoặc test suite. Tôi tự test E2E. Chỉ format và production build sau khi hoàn thành tất cả code, nếu lỗi chỉ sửa và chạy lại bước bị ảnh hưởng. Không tự commit/push/deploy hoặc gửi mail/sửa DNS thật để thử. Bàn giao code, kết quả build thật, config cần thiết và blockers ngắn gọn bằng tiếng Việt. Bắt đầu triển khai trực tiếp.

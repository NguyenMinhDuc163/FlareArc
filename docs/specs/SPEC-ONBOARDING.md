# SPEC-ONBOARDING — FlareArc Guided Experience

> **UX update:** [SPEC-INTERACTIVE-ONBOARDING.md](SPEC-INTERACTIVE-ONBOARDING.md) takes precedence for interactive presentation, direct task launch and action-driven progression. Security, consent, real evidence and capability requirements below remain in force.

**Status:** Implementation specification · **Baseline:** `main` at `820b3329717d62853d16cbb953f9eb6be163e28b` (2026-12-05) · **Product principle:** Guide when needed. Stay out of the way otherwise.

> Phạm vi: bổ sung onboarding và contextual help lên ứng dụng FlareArc hiện hữu, không xây dựng lại các dịch vụ Cloudflare. Tài liệu này là yêu cầu giao cho coding agent; các tên component, event và anchor mới bên dưới là contract đề xuất, không phải code đã tồn tại.

## 0. Chỉ thị thực thi bắt buộc — ưu tiên hơn quy trình build/test trong SPEC cũ

- Đọc SPEC này, source mới nhất, `docs/FEATURES.md`, các SPEC liên quan trong `docs/specs/`, chỉ thị repository nếu có và `.agents/skills/design-taste-frontend/SKILL.md`. Đối chiếu branch đang làm với baseline, dùng tên route/component thực tế. Đọc đủ để hiểu nghiệp vụ, không audit lại toàn bộ Cloudflare API khi không thay đổi nghiệp vụ.
- Chuẩn bị dependency/lockfile cần thiết một lượt trước khi viết code. Triển khai liên tục: logic onboarding, tích hợp vào từng service thực tế, hoàn thiện UI/UX, rà soát tĩnh và format cuối. Không chia phase rồi dừng xin xác nhận, không overthinking, không overengineering, không tạo framework generic quá mức.
- Ưu tiên đúng nghiệp vụ, đúng cú pháp, types, closure ownership/lifetime, module declarations, imports, feature flags SSR/hydrate, JS bridge, asset packaging, i18n keys và CI contract. Tái sử dụng code hiện có; không refactor diện rộng hoặc đổi hành vi service đang hoạt động chỉ để thuận tiện làm tour.
- Unit test **tùy chọn**, chỉ viết cho logic thuần có giá trị (state transition, scoped preference, capability mapping). Không chạy test giữa chừng. Không viết bộ test/UI fixture lớn. Không chạy unit/integration test nếu yêu cầu build; chủ dự án sẽ chạy. Không chạy browser, screenshot, E2E, dev server, test harness hoặc scripts kiểm tra của Taste Skill có khởi động browser.
- **Tuyệt đối không build**: không `cargo check`, `cargo build`, `cargo test`, `cargo clippy`, `cargo leptos build/watch`, `npm run build:*`, `npx esbuild` để validate, Docker build, không kích hoạt CI/CD hay tự push/merge. Cài dependency/cập nhật lockfile được phép nhưng tránh lifecycle scripts thực hiện build dự án. Không thay đổi CI flags để né lỗi.
- Sau khi hoàn thành, chạy format một lượt nếu không phát sinh build (ví dụ `cargo fmt --all`), rà soát diff, module registration, JS syntax bằng kiểm tra nhẹ không build nếu cần. Không lặp lại các vòng kiểm tra không cần thiết. Không tuyên bố đã compile/test nếu chưa chạy. Chủ dự án chịu trách nhiệm build, test và E2E; liệt kê rõ các lệnh chưa chạy và phần cần xác minh.
- Áp dụng Taste Skill thật sự, ưu tiên UI/UX là điểm khác biệt sản phẩm. Không giới hạn kỹ thuật thiết kế một cách máy móc; tuy nhiên onboarding phải nhẹ, không cưỡng ép, không làm xáo trộn giao diện làm việc. Không đưa animation trang marketing vào form nghiệp vụ nếu không có ích.
- Không mock production state, không fake success, không tạo tài nguyên Cloudflare thật để tự thử nghiệm. Không tự thay đổi quyền OAuth, đăng ký dịch vụ tính phí, chạy migration, gửi email, approve MCP plan hoặc thực hiện mutation vì mục đích hướng dẫn.
- Bàn giao source hoàn chỉnh, danh sách màn hình/tour tích hợp, thay đổi dependency và cấu hình, giới hạn thực tế, checklist E2E dành cho chủ dự án. Không đánh dấu hoàn thành phần chỉ có placeholder.

## 1. Căn cứ source thực tế và giới hạn phạm vi

Repository: <https://github.com/NguyenMinhDuc163/FlareArc/tree/820b3329717d62853d16cbb953f9eb6be163e28b>.

Đã rà soát tree, router, navigation, docs tính năng, component dùng chung, session/context, error types, i18n, cấu hình auth và pipeline assets; đã xem các phần liên quan của page và JS Workers. Đây là review source tĩnh, không phải kiểm thử runtime hay audit toàn bộ từng dòng. Agent đối chiếu lại những hàm cụ thể trước khi gắn anchor/event.

| Source thực tế | Vai trò / hướng tích hợp |
|---|---|
| `src/app.rs` | `Shell` tải `get_session`; `Dashboard` tạo `AppCtx`, account selector `#acct-select`, rail/nav, mobile topbar, `Outlet`. Đặt onboarding context ở authenticated Dashboard; không đưa vào login/public shell. |
| `src/util.rs`, `src/model.rs` | `AppCtx`, `Ctx`, `SessionInfo`, `use_ap`, `run`, `local_get/local_set`, `AppError`; context account, scopes, CSRF; không có user subject ổn định trong SessionInfo hiện tại. |
| `src/components/mod.rs` | `PageHead`, `EmptyState`, `ErrorState`, `Field`, `Drawer`, `Confirm`, `ZonePicker`, `default_zone`, `ZoneHint`, `PreflightView`, `DiagnosePanel`, `CopyBox`, `Toasts`. Tái sử dụng; không tạo bộ UI kit thứ hai. |
| `src/pages/overview.rs`, `src/pages/settings.rs` | Getting Started, Help launcher, preference/replay. Overview hiện có resource tunnels/apps/zones/policies và shortcuts; không tải tất cả service ngay khi login. |
| `src/pages/*.rs` | Các page Leptos nghiệp vụ, dùng resource/action/signal hiện có làm nguồn sự kiện hoàn thành. |
| `src/pages/workers.rs`, `public/js/workers-loader.js`, `js/workers-studio.js` | Workers Studio mount/unmount qua WASM bridge, lazy import JS, Monaco và dirty-draft/account/logout guards; phải tích hợp cả JS workspace, không chỉ gắn anchor ở vỏ Leptos. |
| `src/i18n/mod.rs`, `src/i18n/locales/{en,vi}/` | `t`, `ts`, `tf`, `tn`, catalog song ngữ, thay đổi ngôn ngữ reactive; onboarding phải dùng cùng cơ chế. |
| `src/server/auth.rs`, `src/server/guard.rs`, `src/server/config.rs` | OAuth scope, xác thực account/zone, optional scopes, Workers scopes, MCP/SSH operator settings. Không tạo bypass. |
| `package.json`, `package-lock.json`, `scripts/build-workers.mjs`, `scripts/copy-assets.mjs`, `style/main.css`, `style/workers.css`, Dockerfile/CI | Build-time npm/esbuild/Tailwind, static assets self-host; không có Node server production. |
| `.agents/skills/design-taste-frontend/SKILL.md` | Taste Skill đã có; có assets checklist, spotlight, motion để tham khảo, nhưng không dùng demo UI làm logic tour runtime. |
| `docs/FEATURES.md`, `docs/WORKERS-STUDIO.md`, `docs/RUNBOOK.md`, `docs/README.vi.md` | Nguồn nội dung hướng dẫn đã có, cập nhật nếu onboarding thay đổi cách người dùng tìm tính năng. |

Main có 16 route màn hình chuẩn: `/`, `/tunnels`, `/pages`, `/workers`, `/publish`, `/ssh`, `/remote-access`, `/mcp-server`, `/drive`, `/databases`, `/applications`, `/policies`, `/dns`, `/mail`, `/rules`, `/settings`. `/deploy` là alias của `/pages`, `/quick-deploy` là alias của `/publish`; không tạo tour hoặc preference riêng cho alias. `/login` không có tour authenticated.

Điều chỉnh so với các ý tưởng cũ: chưa có route KV Manager độc lập; KV có trong Workers binding. Pages hiện import URL GitHub public và quản lý Pages/Workers đã có; private discovery và tạo mới Workers Builds không hoàn toàn tự động. MCP grant được cấp qua luồng kết nối/auth của client, không giả định có nút Create Grant độc lập trên page. Workers JS có nhiều nhãn English hardcoded; toàn bộ **nội dung onboarding mới** phải song ngữ và các anchor/label hướng dẫn phải phù hợp màn hình thật. Không biến nhiệm vụ này thành dịch toàn bộ Studio ngoài phạm vi.

## 2. Product goals và non-goals

Mục tiêu: người mới có thể xác định đúng service theo công việc, hiểu trường cần nhập, hoàn thành tác vụ đầu tiên với ít thao tác; người đã biết dùng không phải đi qua màn hình chào mừng, tour, checklist hoặc popup. Hướng dẫn là lớp trợ giúp trên luồng thật, không phải wizard thứ hai.

- Discovery theo mục tiêu, không theo thuật ngữ Cloudflare: deploy website, tạo API, đưa server nội bộ ra Internet, lưu file, tạo SQL database, nhận/gửi mail, bảo vệ ứng dụng, remote access, kết nối coding agent.
- Giảm thao tác: prefill/detection từ nghiệp vụ hiện có, giải thích giá trị mặc định, hỗ trợ điều kiện tài khoản, hướng dẫn recovery đúng ngữ cảnh.
- First successful outcome: đo bằng trạng thái provider/response hợp lệ, không đo bằng số lần click Next.
- Không làm onboarding tự động bắt buộc, không survey, không thu thập analytics bên thứ ba, không AI/LLM, không database, không storage service mới, không feature flag SaaS. Không thêm KV page, email inbox, build server, token/permission provisioning mới hoặc service activation chưa có API hợp lệ chỉ vì onboarding.

## 3. UX contract — không gây khó chịu

### 3.1 Default experience

1. Sau login, mở Dashboard hoặc deep link hợp lệ như trước. Không redirect sang `/onboarding`, không modal, không spotlight, không chặn navigation. Chờ khôi phục account selector và hydrate rồi mới hiển thị preference-dependent UI để tránh nháy.
2. Overview có một `Getting Started` panel gọn, không chiếm hero hoặc thay thế số liệu. Lời mời: “Bạn muốn làm gì với Cloudflare?”; CTA “Bắt đầu” và “Để sau”/đóng. Nếu chưa biết trạng thái tài nguyên, không gọi người dùng là tài khoản trống. Với account có tài nguyên, giảm ưu tiên panel hoặc chỉ để link Help. Không hiện lại sau dismiss cho scope tương ứng, kể cả reload và cập nhật bản nhỏ. Không đếm dismiss là completion.
3. Chỉ khi người dùng bấm Bắt đầu mới mở goal picker dạng drawer/panel nhỏ. Cho phép chọn một hoặc nhiều mục tiêu, hoặc bỏ qua; không hỏi thông tin đã biết, không hỏi trình độ nếu không cần. Hiển thị checklist nhỏ theo mục tiêu, tối đa 3 việc gợi ý cùng lúc, mỗi việc có CTA chính xác. Không bắt hoàn thành các mục tiêu không chọn; chọn lại bất kỳ lúc nào qua Help.
4. Trên mỗi service, thêm `Guide`/`Hướng dẫn` action ổn định ở page header hoặc trong Help menu, và link “Hướng dẫn tạo …” trong EmptyState thật. Primary action Create/Connect không đổi hành vi. Người dùng chủ động chọn guide mới bật overlay. Không bật tour ngay sau create/update success. Không hiển thị balloon quảng cáo hoặc pulse vô hạn.
5. Form nghiệp vụ: dùng helper text một dòng cho trường phổ biến, `aria-describedby` và nút help có thể click/focus cho chi tiết. Giải thích “nhập gì / lấy ở đâu / ví dụ / khi nào giữ mặc định”. Nếu có lỗi validation, thông báo lỗi ưu tiên hơn tip. Không để helper text làm nhảy layout liên tục.
6. Help menu luôn truy cập được, desktop/mobile. Có `Guide for this page`, `Getting Started`, `Search help`, `Guidance preferences`, `Replay`. Search local catalog theo EN/VI, đồng nghĩa nhu cầu, không tìm kiếm dữ liệu người dùng. Link docs chính thức cho advanced troubleshooting. Không mở Help drawer nếu đang trong confirm dialog; giữ trạng thái form khi đóng.
7. What's New chỉ ở Help hoặc thông báo nhẹ do user mở; không tự reset tour đã dismiss khi version bump. Không cần onboarding badge toàn bộ sidebar.

### 3.2 Guided mode

- Mỗi guide ưu tiên 3–6 bước, một mục tiêu rõ ràng, không kéo dài để cover mọi tab. Guide dài tách thành mục tiêu độc lập do user chọn. Một overlay/popover tại một thời điểm; stage padding ~6–10px, overlay nhẹ (tham khảo 0.45–0.60), không che input, lỗi hay primary action. Popover tối đa khoảng 320–360px desktop; mobile adaptive bottom/inline panel không che keyboard. Không hardcode kích thước làm tràn màn hình.
- Bước giải thích có Back/Next; bước thao tác có chỉ dẫn cụ thể và tiến khi thao tác hợp lệ được xác nhận. Không buộc click Next sau save thành công; không tự nhấn nút Save/Deploy/Confirm. Nút `Bỏ qua bước` hoặc `Kết thúc hướng dẫn` luôn có, kể cả pending/error. Người dùng có thể thao tác ngoài tour; nếu library overlay chặn ngoài vùng highlight, click ngoài đóng/pause tour, không nuốt thao tác mãi. Bước nhập phức tạp, Monaco, picker, modal, external consent dùng inline guidance thay vì overlay chặn.
- ESC, close, click outside (khi phù hợp) đều thoát/pause dễ dàng, không thêm dialog hỏi “có chắc muốn rời tour?”. Không đóng form nghiệp vụ, không xóa draft, không thay đổi selection. Khi user tự điều hướng khác mục tiêu, pause/destroy. Nếu dirty draft guard từ Workers chặn navigation, không bypass bằng `location.href`, synthetic click hoặc force mount.
- Bước thực hiện mutation không thể được đánh dấu done bằng Next, keyboard shortcut hoặc click overlay. Có thể đọc qua phần giải thích nhưng milestone vẫn chưa đạt. Tiến trình guide và task achievement là hai khái niệm độc lập.
- Khi đang có dialog confirm, nhập credential, terminal, file picker, native OAuth hoặc hệ điều hành instruction, suspend overlay; inline help tiếp tục khả dụng. Sau xác nhận thật và resource refresh, nếu còn trong guide tự nguyện thì tiếp tục bước phù hợp. Khi thoát app qua external link, không auto-open overlay khi quay lại; hiện Resume.
- Mọi lỗi onboarding phải fail-open: lỗi import JS/CSS, thiếu target, route không sẵn sàng, storage bị chặn -> inline help/Help catalog vẫn hoạt động, không chặn nghiệp vụ.

## 4. Account-level discovery, zero-domain và capability states

Tài khoản có 0 zone là hợp lệ. Không yêu cầu Zone ID ngay sau login; không dùng empty string như Zone ID khi gọi mutation. Account selector vẫn hoạt động. Account-level: Workers, Pages, D1, R2, tunnel/connector/private routes, MCP theo cấu hình. Zone-dependent: DNS, Single Redirects, mail domain, published hostname, custom domain, nhiều Access/Remote flows. Từng capability có điều kiện riêng; không khóa cả module nếu chỉ thiếu custom domain. SSH cần đường mạng và operator allowlist, không được coi OAuth là SSH auth.

Dùng các Resource/DTO/error hiện tại và `list_zones` theo account; discovery read-only, lazy theo mục tiêu hoặc page đang mở. Reuse resource của Overview/page, không fetch toàn bộ account services song song khi login; không thêm request thăm dò write permission. Nếu cần context cache nhỏ: per account + generation, invalidate khi đổi account/reconnect/mutation/explicit refresh; TTL ngắn, không persist provider response; không tự poll nền liên tục. Dữ liệu chưa tải, bị lọc hoặc không đủ quyền không phải 0.

| Trạng thái đề xuất | Ý nghĩa và UX |
|---|---|
| `unknown/loading` | Chưa có dữ liệu tin cậy; không show Ready hoặc đếm 0; skeleton nhẹ hoặc không hiện task status. |
| `available_empty` | List đầy đủ thành công nhưng không có resource; CTA tạo lần đầu. |
| `available_existing` | Có resource tương ứng; offer quản lý/chọn hiện hữu, không tạo trùng. |
| `setup_required` | Có capability/provider evidence chưa activation/subdomain/team; giải thích bước cần làm và dùng CTA hiện có. |
| `domain_required` | List zone thành công nhưng không có zone hợp lệ cho feature, hoặc zone chưa active; mở hướng dẫn Add domain/Dashboard đã xác minh, đề xuất tác vụ no-domain. |
| `permission_required` | Forbidden/scopes có căn cứ; phân biệt quyền user/account role với scope của OAuth app; chỉ offer reconnect/scope flow có thật. |
| `billing_required/upgrade_required` | Chỉ khi provider xác nhận, mô tả chi phí/điều kiện, link chính thức. Không tự subscribe. |
| `operator_required` | MCP disabled, SSH target chưa được operator cấp; giải thích ai cần chỉnh config. Không tiết lộ allowlist không được phép. |
| `unsupported` | Feature/provider/UI không hỗ trợ thực tế, nêu lý do và đường thay thế. |
| `error/offline/rate_limited` | Dùng ErrorState, retry chủ động/backoff theo contract hiện có. Không biến lỗi thành empty hoặc success. |

`AppError::Unauthenticated` -> existing login flow, suspend tour; `Forbidden` -> permission; `RateLimited` -> thời gian retry; `Conflict` -> refresh/compare; `Invalid` -> validation tại field; `Upstream/Internal/NotFound` -> phân loại theo ngữ cảnh, không mặc định setup required. Scope không được provider trả xác nhận không phải permission chắc chắn. Tận dụng OAuth optional/Workers scope flow trong `src/server/auth.rs` và config; không request thêm scope chỉ để hiển thị onboarding. Nếu user không có account được grant, auth flow hiện tại chịu trách nhiệm; không tạo account giả.

## 5. Architecture và dependency

**Driver.js là dependency runtime browser mới duy nhất dự kiến** (MIT, JS thuần); Leptos chịu trách nhiệm state, i18n, rule/capability, event, UI inline. Driver.js chỉ là renderer của spotlight, không phải nguồn nghiệp vụ. Không React, không server mới, không database/Redis, không CDN, không analytics external. Không dùng library onboarding panel có storage/telemetry mặc định thay thế state project.

Cấu trúc đề xuất (điều chỉnh theo convention hiện hữu):

```text
src/onboarding/mod.rs          # context, types, registry, entry points
src/onboarding/registry.rs     # guide IDs, steps, goals, help references
src/onboarding/state.rs        # pure progress/preference/capability transitions
src/onboarding/views.rs        # GettingStarted, GuideButton, HelpPanel, inline guide
src/onboarding/bridge.rs       # hydrate-gated JS integration
src/i18n/locales/en/onboarding.rs
src/i18n/locales/vi/onboarding.rs
js/onboarding.js              # esbuild entry, Driver.js renderer
public/js/onboarding-loader.js # stable lightweight wasm-bindgen import (source)
style/onboarding.css          # tokens/driver overrides, imported by existing pipeline
```

Không bắt buộc tách file nếu module nhỏ. Đăng ký module trong `src/lib.rs` và catalogs theo cấu trúc repo. `Dashboard` cung cấp `OnboardingCtx` sau `AppCtx`, không nhân đôi session. `use_onboarding()`/optional accessor chỉ có trong shell; khi component chạy ngoài shell/fixture không có context thì guide button/helper degrade, không panic.

### 5.1 Asset integration

- Chọn phiên bản stable Driver.js hiện hành đã xác nhận license và API bằng official docs/types; pin exact version và update `package-lock.json`. Không giả định option của docs mới có ở version cũ. `npm ci` pipeline phải khớp lockfile; cài package/lockfile không được build dự án trong session agent.
- Thêm build script vào `package.json`/`build:assets` bằng esbuild hiện có; import `driver.js` và CSS, xác định output JS/CSS đúng đường `public/js` hoặc style pipeline. CSS nếu esbuild tách riêng phải có cơ chế load stylesheet same-origin (lazy khi mở guide), hoặc tích hợp vào CSS build hiện hữu. Giữ quy ước generated vs tracked assets và `.gitignore`. Không commit output build giả, không chỉnh CI để né build. Owner chạy pipeline thật.
- Dùng loader tương tự `public/js/workers-loader.js`: dynamic import cùng origin, version query theo `meta[name=asset-ver]` hoặc mechanism thực tế, single-flight import, handle rejection, guard stale mount; CSS cũng version/cache phù hợp. Không import bundle lớn ở login, không kéo Monaco chỉ để chạy onboarding. Không thêm external host hoặc nới CSP. Kiểm tra tĩnh đường asset trong Dockerfile, Dockerfile.ci, static route/cache, packaging; đảm bảo `/public/js/...` wasm-bindgen source import tồn tại lúc compile.
- Dùng `#[cfg(feature="hydrate")]` cho DOM/wasm-bindgen/web-sys/JS bridge; SSR stub không truy cập window/document/storage, output SSR/hydration đồng nhất. Không tự sinh randomized markup ID khác giữa SSR/client. Thêm web-sys feature chỉ khi cần thực sự và rà soát type.

### 5.2 Driver bridge contract

Logical interface: `startHighlight(stepPresentation, runId)`, `updateHighlight(...)`, `stopHighlight(runId, reason)`, `refreshHighlight(runId)`; callback từ JS báo `next/back/close/target_missing` cho Leptos. Agent chọn wasm-bindgen callback hoặc scoped CustomEvent, không làm cả hai nếu không cần. Rust owns active guide; JS renderer chỉ có một instance, cleanup khi route/component/account/session đổi; không lưu business context/CSRF/token trong bridge payload.

- Dùng anchors `[data-tour="workers.create"]` hoặc NodeRef stable; selector phải do registry code kiểm soát, không lấy từ query/string user. Anchor đặt trên wrapper có kích thước hữu hình và semantic role, duy nhất trong active page/drawer, không gắn lên mọi row trong list. Nếu list, anchor toolbar hoặc item đang được chọn, không lấy row đầu tiên làm resource của người dùng.
- Driver API từ docs: `driver()`, `highlight`/`drive`, `destroy`, `refresh`, hooks `onNextClick/onPrevClick/onDestroyed`, config `allowClose`, `disableActiveInteraction`, `popoverClass`. Dùng tùy version đã pin. Với action steps, intercept next callback, không auto-advance dựa click; chỉ advance sau event hợp lệ. Nếu version hỗ trợ nonblocking page interaction/hints, tận dụng có kiểm soát; nếu không, dùng inline cho bước cần toàn form. Không chặn Escape, không dùng `allowClose:false`.
- Sau user chọn Guide, điều hướng bằng router hiện có hoặc mở view tương ứng qua callback có thật; không synthetic-click business button. Chờ DOM mount, async resource và dialog transition bằng observer/bounded retry ~3s (tối đa 5s), xác nhận visible, owner/run token trước highlight. Khi target không có vì state/capability, giải thích và render inline fallback hoặc skip bước optional; không treo spinner, không highlight body ngẫu nhiên. Không chờ vô hạn bằng global MutationObserver.
- Cleanup observer, listeners, timers, JS callbacks, CSS class, focus, overlay khi stop/replaced/unmount. Bỏ qua callback cũ theo run/generation. `refresh` sau resize/scroll hoặc target relayout, throttle nếu cần. Không tự cuộn khi user đang nhập, không phá focus/scroll của drawer. Nếu target bị replace, pause hoặc re-resolve cùng stable anchor; không reset form.
- Popover content chỉ từ catalog tin cậy, escape hoặc textContent; không inject HTML từ provider, account name, hostname, error, worker source hoặc user input. Dùng translation text làm label, không lưu selector theo label dịch. `onDestroyed` phân biệt close với finish (nếu version thiếu reason, dùng state flag explicit). Destroy do route change không được mark done.

### 5.3 Workers Studio bridge đặc biệt

`WorkersPage` hiện mount JS host với `mountStudio`/`unmountStudio`, `js/workers-studio.js` sở hữu list/create/workspace, editor, dialogs và guard unsaved changes. Gắn anchor trực tiếp trong helper DOM `el`/render, ví dụ `workers.create`, `workers.name`, `workers.template`, `workers.bindings`, `workers.deploy`, `workers.endpoint`, `workers.versions`. Không dùng tọa độ Monaco hoặc nội dung source làm selector. Khi JS render lại, bridge biết mount/replace; fallback guide ở shell/page wrapper vẫn khả dụng nếu bundle chưa tải.

Thêm event nghiệp vụ hẹp từ JS tới context Rust, chỉ enum event, run/account correlation đã đăng ký khi mount (không phát `Ctx`, secret, source, header, URL ký số). Có thể dùng callback bridge hoặc CustomEvent scoped trên host; Rust bỏ qua event từ host/account cũ. Events ở create/deploy/save/promote và detail refresh thành công, không bắt click hay thông báo text. Không phá `beforeunload`, `navigation`, `accountGuard`, `logoutGuard`, `dispose()` hoặc Monaco lifecycle. Bước nhập code chỉ dùng inline; không overlay trên editor, secrets, native dialog. Hướng dẫn JS render theo active language snapshot/translation map, update khi đổi EN/VI không remount hoặc mất draft. Chỉ cần localize string onboarding mới và label guide liên quan, không refactor toàn Studio.

## 6. State, persistence và event contract

Registry compile-time tĩnh, dễ thêm guide; không remote JSON DSL, không plugin engine, không tự sinh flow từ DOM. Đề xuất model logic (không bắt buộc tên Rust chính xác):

```text
GoalId: DeployWebsite | BuildApi | PublishService | StoreFiles | SqlDatabase |
        ReceiveMail | SendMail | SecureApp | ManageDns | RedirectUrl |
        RemoteDevice | Terminal | ConnectAgent
GuideId: stable slug, e.g. workers.first-api, mail.first-route
StepDef: id, canonical_route, optional view intent, anchor, title_key, body_key,
         kind (explain/action/observe/external), optional, completion predicate,
         capability requirements, fallback help key
GuideRun: run_id, guide_id, step_id, account_generation, state, initiated_by_user
RunState: idle | resolving | showing | waiting_action | waiting_external |
          paused | finished | cancelled
TaskState: unknown | pending | satisfied | blocked | failed
Preference: schema_version, dismissed_invite, selected_goal_ids,
            seen_guide_ids, completed_guide_ids, resume_step_ids, guidance_enabled
```

- `seen_guide`, `completed_guide` = trải nghiệm hướng dẫn; `satisfied task` = bằng chứng nghiệp vụ. Tour kết thúc bằng Done/Close không làm tài nguyên xuất hiện. Resource xóa sau này có thể làm checklist trở lại pending nhưng không tự bật tour. Không lưu toàn bộ provider payload vào preference.
- Transition: user Start/Replay -> resolve capability+step -> show; Explain Next -> step kế; Action -> đợi success event/valid resource -> advance; mutation failure -> ở nguyên/pause + recovery; user Skip step -> chỉ skip guide; user Close -> pause/dismiss; resume chỉ user chủ động; finish -> record tour viewed/finished, task status tính độc lập. Back không rollback mutation; nếu action đã thành công, show explain/read-only hoặc skip, không tạo trùng.
- Success event phát sau `run(... on_ok)` hoặc API result/callback đã xác nhận đúng outcome, không ở đầu click hay lúc request pending. Không patch `run()` để mọi toast success tự trigger tour. Phát event tại nghiệp vụ có liên quan, phân biệt create accepted với endpoint ready, report partial. Mỗi event có type hữu hạn, account/zone scope đã kiểm tra, generation/run correlation hoặc check current context; không mang secret, email, SQL, hostname, file name, command hay response body vào persisted state. Dedupe repeated event, ignore stale async after account switch/logout; event không phải authorization hay proof cho backend mutation.
- Dùng resource existence cho các milestone có thể xác minh khi user đã có tài nguyên. Ví dụ list Worker có deployment active -> không yêu cầu tạo thêm, nhưng không suy ra API đã đáp ứng HTTP. D1 có database không chứng minh đã có table. Email rule tồn tại không chứng minh thư giao thành công. Nếu không có historical evidence upload/HTTP send, dùng “đã có file/đã có endpoint” thay cho “bạn đã upload/gửi”, hoặc để unknown.

### 6.1 Lưu trữ an toàn và account isolation

`localStorage` chỉ cho preference phi nhạy cảm, key versioned như `flarearc.onboarding.v1:<opaque-user-scope>:<account-scope>` nếu có identity ổn định đã xác thực. Không dùng CSRF/session token, OAuth token, cookie, email, account name, source code, host, secret hoặc resource payload làm key/value. `SessionInfo` tại baseline **không có user ID**; không bịa user subject hoặc gọi API scope mới để lấy identity. Mặc định trong baseline: preference theo account/browser (opaque account identifier nếu phù hợp convention), không chứa dữ liệu nghiệp vụ; nếu cùng account có nhiều user thì preference dùng chung trên browser. Để tránh gán progress cho user khác, task state chỉ tính từ provider hiện tại, resume run không restore tự động, xóa volatile state khi logout/account switch. Nếu đã có identity server-verified trong branch triển khai, scope theo user + account; nếu bắt buộc privacy per-user nhưng chưa có stable identity, fallback session-memory cho preference cá nhân thay vì claim isolation sai. Nêu rõ giới hạn trong bàn giao.

Preference corrupt/disabled/quota/storage unavailable -> defaults memory-only, fail-open. Parse với version, validate ID whitelist, bỏ key cũ không hợp lệ; không lưu step pointer stale nếu guide thay đổi, reset riêng guide đó; không reset tất cả vì app version. Không persist user input hoặc draft. `Reset guidance` chỉ xóa onboarding prefs của scope hiện tại, không xóa theme, language, Drive favorites, session. `Disable guided tips` tắt lời mời/hotspot nhưng Help/manual guide vẫn dùng được; bật lại không auto-open. Cross-browser sync không thuộc phạm vi, không thêm DB. Account change: destroy tour, clear ephemeral task/cache, load scoped preference, respect existing draft guard. SSR không quyết định dựa trên localStorage.

## 7. Goal catalog và Getting Started checklist

Goal picker dùng ngôn ngữ người dùng, giữ tên service trong subtitle. Chỉ render goal có route/feature thực tế; capability chưa rõ -> hướng dẫn có điều kiện, không gắn Ready. CTA dùng route chuẩn, mở form qua existing query param hoặc explicit local intent có thật; không bịa `?new=1` cho page không hỗ trợ.

| Goal / Guide | CTA | Checklist dựa trên dữ liệu thật |
|---|---|---|
| Deploy website / `pages.first-site` | `/pages` | Repo hợp lệ + preflight -> project đã tạo -> deployment production ready. GitHub consent chỉ khi cần. |
| Build API / `workers.first-api` | `/workers` | Chọn template/code -> cấu hình endpoint/binding cần thiết -> deployment active + URL nếu bật public. |
| Publish local service / `publish.first-service` | `/publish` | Tunnel/connector -> hostname/zone -> preflight -> report + diagnostics (partial khác ready). |
| Connect server / `tunnels.first-connector` | `/tunnels` | Tunnel tồn tại -> install command được cung cấp -> connector observed. |
| Store files / `drive.first-file` | `/drive` | R2 usable -> bucket chọn/tạo -> list có object hoặc upload success. |
| SQL database / `d1.first-query` | `/databases` | DB -> table (nếu cần) -> query success hoặc result. |
| Receive mail / `mail.first-route` | `/mail` | Zone/routing -> destination verified -> rule enabled. |
| Send mail / `mail.first-send` | `/mail` | Sending domain verified -> capability credential -> user send accepted; delivery tách riêng. |
| Secure app / `access.first-app` | `/applications` | Prerequisite -> app -> policy attached theo provider. |
| Manage DNS / `dns.first-record` | `/dns` | Zone -> record saved, propagation chưa được suy ra. |
| Redirect URL / `rules.first-redirect` | `/rules` | Zone -> redirect enabled, no fake HTTP check. |
| Remote device / `remote.first-device` | `/remote-access` | Target plan -> review -> report -> external/client connection nếu evidence có. |
| Terminal / `ssh.first-session` | `/ssh` | Allowed target -> host key verify + credentials -> terminal connected. |
| Connect agent / `mcp.first-client` | `/mcp-server` | Operator enabled -> client auth/grant observed -> read-only call nếu activity có evidence. |

Show only relevant selected tasks. Checklist compact: progress `n/m` chỉ tính mục tiêu có predicate xác định, unknown hiển thị “chưa kiểm tra” thay vì false; nếu không xác định mẫu số, dùng mô tả trạng thái. Có “Hide checklist”, “Change goals”, “Resume guide”. Không countdown, không celebratory confetti toàn màn hình, không marketing copy. Milestone đã đạt chỉ thông báo inline nhẹ nếu đang guide; không toast thêm trùng toast nghiệp vụ.

## 8. Tour catalog — mandatory coverage theo source main

Mỗi row dưới là một guide độc lập hoặc biến thể, 3–6 bước tương tác/giải thích. Các anchor/events là đề xuất stable IDs cần agent thêm vào component thật. Không copy cứng số step nếu optional/capability thay đổi. Khi cần form mới, sử dụng action hiện tại; tour không tự gọi mutation. Các completion event bên dưới phải dựa trên success/re-read tương ứng, không tự dispatch để đạt checklist.

### 8.1 Overview, account và Settings

- `overview.find-service`: `overview.getting-started` -> `overview.goals` -> `overview.tasks` -> Help launcher. Chỉ show khi user mở, không chạy ngay login. Nội dung hướng theo công việc, không dẫn tour qua tất cả sidebar.
- `account.switch`: `#acct-select`/`shell.account` -> giải thích account-level vs zone-level -> account change do user -> page reload resources; respect dirty-draft guard. Không tự đổi account. Nếu chỉ một account, skip selector step.
- `settings.guidance`: `settings.guidance` -> enable/disable invites -> replay/reset preference. Nêu rõ lưu tại browser và không xóa resource. Nếu account scope thiếu user identity, giải thích preferences dùng theo account/browser. Help luôn còn.
- Contextual Help: OAuth session, granted scopes, logout, theme, language. Không đưa CSRF/token vào guide. Khi reconnect, không tự mở lại tour.

### 8.2 Tunnels — `src/pages/tunnels.rs`

`TunnelsPage`, `NewTunnel`, `TunnelDetail`, `ConnectorsPanel`, `RoutesPanel`, `PrivateRoutes`.

| Guide | Steps / anchor IDs | Completion và guard |
|---|---|---|
| `tunnels.first-connector` | `tunnels.create` → `tunnels.name` → `tunnels.install` (OS, command) → `tunnels.connectors` → status | Tunnel create success; install command copy chỉ viewed; connector active/readback mới connected. Local-managed tunnel không sửa ingress. |
| `tunnels.published-hostname` | `tunnels.routes` → `tunnels.hostname` → `tunnels.origin` → zone/preflight → save/report | Zone thuộc account, hostname hợp lệ, origin theo protocol. Route/DNS verified; không đồng nhất tunnel healthy với origin healthy. No-zone -> private route hoặc Add domain help. |
| `tunnels.private-route` | `tunnels.private` → CIDR → tunnel/VNET picker → review/save | CIDR hợp lệ, provider result; cần client/network authorization, không yêu cầu domain. |

Help: tunnel vs connector, remote/local management, connector token bí mật, OS/container install command (chỉ hiển thị/copy tại UI hiện hữu), ingress, origin `http://localhost:3000` là từ máy cloudflared, protocol, CIDR, VNET, diagnostics. Không tự chạy lệnh máy user hoặc lưu/copy token qua tour. Không hướng dẫn Quick Tunnel nếu không có luồng thật.

### 8.3 Pages — `src/pages/cloud_deploy.rs`

`DeployPage`, `ImportProject`, `ProjectWorkspace`, `BuildView`, `DeploymentsView`, `SettingsView`.

- `pages.first-site`: `pages.new-project` → `pages.repo-url` (URL GitHub public, official app permission) → `pages.detected-config` (framework, branch, root, build/output; advanced tùy chỉnh) → `pages.preflight` → `pages.deploy-status` (status/logs/URL). Reuse wizard sẵn có, không tạo wizard chồng. `on_created` chỉ mark project created; deployment ready cần re-read. Nếu Cloudflare GitHub App thiếu repo access, link setup hiện có, pause, user quay lại Retry. Không hướng dẫn chọn private repo qua picker nếu chưa có, không hứa ZIP source tự build.
- `pages.existing-project`: `pages.project-list` → select project → `pages.deployments`/`pages.build-logs` → settings capability. Giải thích Pages vs Workers; Git-based updates source-of-truth; retry/cancel/rollback cần user action; không chạy rollback trong guide mặc định.
- `pages.custom-domain` (optional): domain picker/verified external domain theo capability → DNS review → provider status. No-zone vẫn dùng pages.dev; không tự add domain. `pages.settings` contextual help: variables vs secrets, preview vs production, hook URL là bí mật, bindings capability. Workers Builds chưa có đủ token/tag/repo connection -> Dashboard fallback, không tạo token scope tự động để tour xanh.

### 8.4 Workers Studio — `src/pages/workers.rs`, `js/workers-studio.js`

- `workers.first-api`: `workers.create` → `workers.name`/`workers.template` (Hello World/REST) → `workers.endpoint` proposed vs active và setup `workers.dev` khi cần → `workers.deploy` → `workers.live-url`/Playground. No domain required. User chọn public/private rõ ràng; không bật public tự động, không tạo subdomain/worker trước consent. Chỉ mark deployed khi API/readback xác nhận active traffic; nếu chỉ save version thành công, hiển thị Saved not deployed. URL public chỉ khi thực sự bật và provider xác nhận; protected API vẫn có thể deploy không public.
- `workers.bind-resource`: `workers.bindings` → kind D1/KV/R2/Service/Mail → resource picker → binding name/sample `env.DB` → review/save/deploy. Tái sử dụng resource picker; KV binding không phải KV Manager. Không tự tạo resource, không tự query/write D1. Nếu list empty, CTA tạo resource có thật hoặc open provider Dashboard; với Mail cần capability domain/plan theo module.
- `workers.edit-version`: `workers.code` → save inactive version → `workers.versions` → promote/review. Git-managed, unsupported metadata or stale base -> read/export/Dashboard; preserve secrets and config. No automatic rollback/traffic split; explain risk in Contextual Help.
- `workers.inspect`: `workers.playground` → user sends request (ưu tiên GET safe; explicit action mọi method) → response or CORS explanation → `workers.logs`/analytics. No backend arbitrary proxy, no fake `200`, no capture body/secret in progress. Tail connection ready khác có log và khác healthy. HTTP Playground action optional, không ép user gửi request để kết thúc guide.
- Contextual: JS modules vs TS/npm bundling, import artifact, compatibility date/flags, entrypoint, variables vs secrets, cron UTC, versions/production traffic, routes vs custom domains, preview exposure, source Git-managed, sample schema/auth. Templates có data writes/email cần secrets, guard, user chọn resource, không publish unsafe mặc định. Monaco editing giữ draft khi pause/dismiss.

### 8.5 Publish (Quick Deploy) — `src/pages/deploy.rs`

`QuickDeployPage`, `ReportView`. `publish.first-service`: `publish.tunnel` → `publish.hostname`/ZoneHint → `publish.origin` → `publish.access` (protection option) → `publish.preflight` → `publish.report`. Không tự chọn public bypass, không bỏ qua review. Preflight đọc-only; explain blocking vs warning, show actual detected zone và conflicts. DeployReport từng step, partial success giữ IDs, user retry đúng bước; không tự rollback/xóa. Nếu tunnel mới chưa có connector, hướng tới install flow. Completion publish config thành công khác endpoint reachable; chỉ diagnostics có evidence mới reachable. `/quick-deploy` alias chung guide.

### 8.6 R2 Cloud / Drive — `src/pages/drive.rs`, `src/server/drive.rs`

- `drive.first-file`: `drive.bucket-picker`/`drive.create` → chọn bucket thường vs managed Drive → `drive.permission` nếu cần cấp transfer credential/CORS → `drive.upload` → `drive.transfers`. Activation/billing/permission fallback theo provider. Completion upload confirmed (multipart complete + refresh nếu có), không tính file selected, 100% progress trước confirm, copy link hoặc failed transfer là success. Không tự bật public bucket. No-domain vẫn dùng private R2/signed links.
- `drive.share-file`: select object → `drive.share` → expiry → signed link created. Giải thích bearer URL chia sẻ, có thời hạn, không phải public toàn bucket. Không lưu URL trong onboarding storage; không copy thay user.
- `drive.connect-app`: `drive.api-access` → bucket + permission + expiry → explicit create credential → `drive.integration` copy config. Credentials show-once, không highlight secret value/reveal field; chỉ label/hướng dẫn. Token lifecycle độc lập app. Không ép tạo token nếu chỉ quản lý file.
- Contextual: ordinary bucket xóa có thể vĩnh viễn; managed `.flarearc/` và Trash semantics; object key/prefix không filesystem thật, move/copy cost; transfer CORS retry/permission. Không tạo metadata ở bucket thường để onboarding. Không tự xóa, publicize, upload file mẫu hoặc thay đổi CORS khi user chỉ xem hướng dẫn.

### 8.7 Databases / D1 — `src/pages/databases.rs`

`DatabasesPage`, `DatabaseWorkspace`, `Structure`, `SqlWorkspace`, `Connect`, `Backups`.

- `d1.first-query`: `d1.create`/picker → `d1.structure` (table schema optional) → `d1.sql` (gợi ý read-only `SELECT 1;`, user chủ động run) → `d1.results`. Existing database skip create, existing schema không buộc tạo table. SQL result success mới complete query; không auto-run DDL/DML/import, không query dữ liệu ngoài scope. `SELECT 1` không chứng minh table tồn tại.
- `d1.connect-app`: `d1.connect` → chọn Native Worker binding hoặc Backend API Gateway hoặc REST theo nhu cầu → preview config/policy → copy/export/credential action. D1 không có TCP `DATABASE_URL` MySQL/Postgres; Gateway là Worker chạy trong account, hạn chế table/column/query; key chỉ backend tin cậy. Không tự tạo gateway/rotate secret. Chỉ mark gateway active sau provider readback, không lộ key trong guide.
- Contextual: data vs structure vs SQL, params, row read/write, import CSV mapping, SQL job/polling, Time Travel timestamp/bookmark, R2 backup cùng account/jurisdiction; restore/schema delete luôn confirm, không bước bắt buộc. CodeMirror không overlay khi nhập SQL.

### 8.8 Mail — `src/pages/mail.rs`

`MailPage` tab overview/routing/sending/activity/integrations/settings; `MailComposer`, `MailCredentials`, `MailSendingDns`, `MailDiagnostics`.

- `mail.first-route`: `mail.zone` → `mail.destination` → `mail.verify-destination` (external email) → `mail.routing-dns` review → `mail.rule` → rule status. Không có mailbox inbox; phải đọc thư tại đích. Không bypass verification; provider observed verified. Không tự thay MX đang hoạt động, cảnh báo conflict và review. Route enabled không chứng minh mail delivery.
- `mail.first-send`: `mail.sending-domain` → `mail.sending-dns`/verification → `mail.integrations` capability/credential → `mail.composer` optional user send → `mail.activity`. Free/Paid hiển thị theo provider/feature data và docs hiện có; không hardcode account eligible, không tự upgrade. Accepted send khác delivered; show evidence từ Activity nếu có. Không tự gửi test mail hay tạo API token; nếu thiếu scope use existing reconnect/Dashboard fallback.
- `mail.connect-app`: SMTP/REST integration selection → review token permission/expiry → create chủ động → copy config. Không lưu recipient, subject, body, attachment, password, API token vào guide. Help: MX/SPF/DKIM/DMARC, forwarding alias vs sender, catch-all, plus addressing, verified recipient, suppressions, bounce. Các template text phải đúng source/capability, không hứa inbound Inbox.

### 8.9 Access Applications và Policies

- `access.first-app` (`src/pages/applications.rs`): `access.create` → application type/hostname hoặc target supported → `access.policy` → review/save → application/policy status. Giải thích Zero Trust setup/team name nếu thiếu, zone chỉ cho loại cần domain. Existing app select thay vì tạo trùng. Unsupported type -> official Dashboard. Không auto-create Allow Everyone/Bypass, không nới scope policy.
- `access.first-policy` (`src/pages/policies.rs`, `PolicyEditor`, `SelectorList`): `policies.create` → action (Allow/Block/Bypass/Service Auth) → Include/Require/Exclude → review → policy result/attach context. Create policy không chứng minh đã attach. Warn broad access; không chọn bypass mặc định, không sửa policy dùng chung bằng tour. Nội dung giải thích identity selector và blast radius.

### 8.10 DNS và Redirect Rules

- `dns.first-record` (`src/pages/dns.rs`): `dns.zone` → `dns.create`/record type → `dns.name` & value → `dns.proxy-ttl` → `dns.save`/result. `A` IPv4, `AAAA` IPv6, `CNAME` alias, MX/TXT theo mục đích; `@` apex nếu UI hỗ trợ, preview full hostname. Proxy chỉ record type hỗ trợ và chỉ traffic phù hợp, không khẳng định ẩn origin hoàn toàn. TTL Auto nếu applicable; DNS mutation success khác propagation. Import/export JSON flow có preview/partial result, không auto-import. No-zone -> Add domain help, không gọi invalid zone.
- `rules.first-redirect` (`src/pages/rules.rs`): `rules.zone` → `rules.create` → `rules.source` → `rules.destination`/status/path/query → preview/review → provider saved/enabled. 301 permanent, 302 temporary, 307/308 preserve method; warn loops, matching expression, order, proxy prerequisite. Không tự gửi request verify hoặc enable rule khi chỉ xem guide.

### 8.11 Remote Access và SSH

- `remote.first-device` (`src/pages/remote_access.rs`, `AddDevice`, `PlanView`, `ReportView`): `remote.add` → OS/origin/device name/method → prerequisites (zone/tunnel/VNET/IPv4 as needed) → `remote.preview` plan/affected resources → explicit review/deploy → `remote.instructions`/diagnostics. Browser/native RDP/SSH/VNC khác nhau. Không tự thay Gateway account-wide rule hoặc xóa tài nguyên dùng chung. User xác nhận thay đổi chung. Report partial khác reachable; external setup không giả lập. Nếu no domain/private route compatible thì offer phương án hiện có, không bịa browser remote available.
- `ssh.first-session` (`src/pages/ssh.rs`, `Terminal`, `NoTargets`): `ssh.target` → allowed target/host info → credentials/host key (inline help, không spotlight sensitive input) → user Connect → connection state. Operator `SSH_ALLOWED_TARGETS` + mạng đến đích là điều kiện; không cho target tùy ý, không bypass host key, OAuth không phải SSH key. Không tự nhập lệnh, copy secret, kết nối hoặc chạy command để hoàn thành. Khi terminal active, không overlay keyboard/focus; help side panel hoặc nút guide ngoài terminal. Nếu NoTargets, offer existing Remote Access/native path hoặc operator instructions.

### 8.12 MCP Server — `src/pages/mcp.rs`

`McpPage`, dashboard enabled, Integrations, Agents, Approvals, Tools, Activity. `mcp.first-client`: `mcp.integrations` → `mcp.client-picker` → `mcp.config`/copy → user connects/auth via client → `mcp.agents` read-only grant seen. Nếu `MCP_ENABLED=false` hoặc operator chưa bật, chỉ giải thích setup; không auto-enable config/restart, không claim connected khi copy command. Existing client auth flow chọn scope/grant; không giả định nút Create Grant trong page. `mcp.approval-guide` explain plan → inspect summary/account/zone/risk → user approve/deny → actual plan state; không tự approve/apply. Guide completion không cần mutation. Tool coverage theo `mcp_dashboard` actual list; không hứa D1/R2/Mail/Workers MCP tools nếu chưa có. Không lưu grant ID/token, plan details, endpoint secret hay client command vào preferences.

## 9. Help content & bilingual UX

Tất cả nội dung mới có key EN/VI, dùng existing translation helpers và catalog registration, không thêm i18n dependency. Key ổn định `onboarding.goal.*`, `onboarding.guide.<id>.<step>.title/body`, `onboarding.help.<field>.*`, `onboarding.action.*`, `onboarding.state.*`. User đổi ngôn ngữ khi guide đang active: cập nhật label/popover hoặc pause sang inline cùng bước; không mất draft, không mark seen lại. Hướng dẫn dùng tên tab thực tế (ví dụ R2 Cloud, Pages, Publish, Databases); với Studio còn English UI, ghi nhãn tương ứng trong nội dung VI. Ví dụ placeholder rõ ràng, không prefill domain cá nhân của owner. Viết ngắn 1–2 câu/step, dùng động từ, không dọa người dùng, không kể lịch sử Cloudflare. Nội dung technical advanced mở bằng disclosure/link docs, không kéo dài popover.

Mẫu microcopy cần triển khai (agent mở rộng theo catalog trên):

| Context | VI | EN |
|---|---|---|
| Invite | “Mới dùng FlareArc? Chọn việc bạn muốn làm, chúng tôi sẽ hướng dẫn từng bước.” | “New to FlareArc? Choose a task and follow a short guide.” |
| Dismiss | “Để sau” | “Maybe later” |
| Guide | “Hướng dẫn” | “Guide” |
| Resume | “Tiếp tục hướng dẫn” | “Resume guide” |
| No zone | “Bạn chưa có tên miền phù hợp. Bạn vẫn có thể tạo Worker, deploy website hoặc dùng D1.” | “No eligible domain yet. You can still create a Worker, deploy a website or use D1.” |
| Pending action | “Lưu thành công để chuyển sang bước tiếp theo, hoặc kết thúc hướng dẫn bất cứ lúc nào.” | “Save to continue, or exit the guide at any time.” |
| Target missing | “Không thể làm nổi bật bước này. Bạn vẫn có thể làm theo hướng dẫn bên dưới.” | “This step can't be highlighted. You can still follow the instructions below.” |
| DNS name | “Nhập phần tên miền phụ, ví dụ api. Dùng @ cho tên miền gốc khi phù hợp.” | “Enter the subdomain, e.g. api. Use @ for the root domain when applicable.” |
| Tunnel origin | “Địa chỉ mà cloudflared truy cập được, ví dụ http://localhost:3000 trên cùng máy.” | “An address reachable from cloudflared, e.g. http://localhost:3000 on the same host.” |
| Worker saved | “Đã lưu phiên bản. Traffic production chưa thay đổi.” | “Version saved. Production traffic is unchanged.” |
| D1 connection | “D1 dùng binding hoặc API, không có TCP host/port như PostgreSQL.” | “D1 uses bindings or an API, not a PostgreSQL-style TCP host/port.” |
| Mail verified | “Xác minh địa chỉ qua email trước khi bật chuyển tiếp.” | “Verify the destination by email before enabling forwarding.” |
| No extra permissions | “Bạn có thể tiếp tục sử dụng các chức năng đã được cấp quyền.” | “You can continue using features you already have access to.” |

Search Help: catalog title, goal aliases, keywords EN/VI (e.g. “đưa web lên mạng”, “serverless”, “SMTP”, “DNS”, “database”, “ssh”), filter client-side, group theo service, kết quả gồm 1 câu và CTA Open/Start Guide; không mở guide ngay khi click search result nếu action chỉ Open page. Không thêm search server hoặc AI. Docs link chỉ allowlisted static HTTPS của Cloudflare/project; external links có `noopener noreferrer` nếu mở tab mới, không include account ID/credential trong query ngoại trừ link hiện hữu đã verified và đúng account.

## 10. Visual design, motion, accessibility và performance

- Áp dụng Taste Skill từ `.agents/skills/design-taste-frontend/SKILL.md`, đọc references motion/copy/system liên quan và checklist fragment làm cảm hứng nếu hợp lý. Dùng typography, spacing tokens, panel/button/icon system, existing dark/light `data-theme`, `style/main.css`; không copy demo theme hay thêm palette riêng. Onboarding là layer nhất quán, không redesign toàn dashboard.
- Getting Started panel có hierarchy rõ: một headline ngắn, một dòng mô tả, primary + dismiss. Checklist gọn, trạng thái bằng icon/text, không chỉ màu. Help drawer searchable, keyboard navigable, section rõ, tối giản. EmptyState có CTA chính Create và guide secondary text link. Form helper dùng tone muted nhưng đủ contrast, validation ưu tiên.
- Spotlight có chuyển động mềm, focus rõ, popover border/shadow phù hợp, animation khoảng 150–250ms tham khảo. `prefers-reduced-motion` tắt animate/smooth scroll/pulse; không infinite animation. Không dùng effects nặng, canvas/shader hoặc ambient animation chỉ vì Taste Skill có asset. Mobile rail mở theo user intent; nếu rail đóng, guide inline thay vì cưỡng ép mở menu; popover không cắt viewport/scroll, safe-area, 320px screen và zoom 200%.
- Bàn phím: guide launcher có label, focus visible; close/ESC luôn hiệu lực; previous/next accessible; không hijack arrows trong input/Monaco/terminal; focus return tới launcher/target còn tồn tại hoặc heading khi stop. Inline helper có `aria-describedby`, status announcement nhẹ `aria-live=polite` không lặp; không tạo hai modal focus traps. Nếu Driver overlay không đáp ứng accessibility trong modal/editor, dùng inline mode. Không set aria-hidden lên active form/target sai.
- Lazy import JS/CSS khi user start, không network/CDN mới, không overhead polling mặc định. Registry static local, bounded state, no unbounded observers/timeouts. Không load tất cả docs/assets của Taste Skill vào production. Guide lỗi không ảnh hưởng form, routing, auth, CSS global z-index hoặc interaction. CSS class scoped `.fa-onboarding-*`, tránh override `.modal`, `.drawer`, `.btn` toàn app.

## 11. Security, reliability, non-interference

Onboarding không có quyền mới. Mọi mutation đi qua existing guarded server function hoặc REST route, vẫn CSRF, account/zone ownership, confirmation, preflight, provider capability, validation. Không expose token, tunnel connector token, signed URL, SSH credential, D1 gateway key, MCP grant, mail recipient/body, Worker source, SQL query hoặc user resource data trong tour HTML, storage, logs, analytics. Inline help mô tả credential, không reveal/copy tự động. Driver.js callback/CustomEvent không cấp quyền server. Không request OAuth scopes rộng hơn chỉ để kiểm tra tiến trình; dùng scopes/capabilities thực tế và existing guard. Không thêm third-party telemetry/remote personalization.

Luồng failure: if target missing -> inline; if dependency import rejected -> disable spotlight cho session, retry manual, không block Help; if action failed -> error/recovery, giữ user input; if partial success -> show actual completed pieces, refresh before retry; if external consent -> resume button after return; if rate limit -> wait theo AppError; if expired -> existing auth redirect, clear run; if account changed during async -> discard event/result cũ; if locale/theme changed -> refresh presentation without replay. Không swallow lỗi nghiệp vụ hoặc replace message provider bằng “onboarding failed”.

## 12. Integration checklist cho agent (không chạy kiểm thử)

1. Đối chiếu routes, component, catalog registration, current auth/capability, asset script/lockfile, docs trong branch; không build.
2. Thêm Driver.js pinned + lockfile, JS bridge/loader + CSS và script cho owner build; kiểm tra packaging tĩnh. Dùng existing npm pipeline.
3. Thêm OnboardingCtx, pure registry/state, storage guard, UI Guide/Help/Getting Started, bilingual keys. Reuse components; add settings preferences.
4. Tích hợp 16 màn hình và các guide/field help ở Section 8, anchor stable trong cả Rust và JS Workers. Bind action completion ở đúng response handler, not DOM click. Reuse read resources/capabilities. Không implement service mới.
5. Hoàn thiện empty/error/pending/fallback, account switch, mobile/keyboard/reduced motion, theme/locale. Không thay đổi old create buttons hoặc default flows.
6. Cập nhật `docs/FEATURES.md` hoặc hướng dẫn tương ứng ngắn gọn; thêm skill dự án như Section 13. Format/rà soát tĩnh một lượt, bàn giao không build/test.

## 13. Durable agent skill — deliverable trong repo

Để service bổ sung sau này không thiếu onboarding, agent tạo `.agents/skills/flarearc-onboarding/SKILL.md` (hoặc canonical skill directory thực tế trong repo; không duplicate nếu symlink). Không cài thêm skill bên ngoài. Skill ngắn, dùng YAML frontmatter `name: flarearc-onboarding` và description kích hoạt khi tạo/sửa service page, form, flow, permission/setup UX, guide. Nội dung tối thiểu:

```markdown
---
name: flarearc-onboarding
description: Add or update non-intrusive guided UX for FlareArc service pages, setup flows and configuration forms.
---
Read docs/specs/SPEC-ONBOARDING.md and the installed design-taste-frontend skill.
Keep normal workflows unchanged. Never auto-start a tour or require a walkthrough.
Use the existing OnboardingCtx, Guide Registry, Help UI, i18n (EN/VI) and Driver.js bridge.
For each new service: add a goal if useful, a short opt-in first-success guide, stable data-tour anchors, contextual field help and empty/setup/permission/error states.
Reuse real API capabilities and existing action success callbacks. Separate guide completion from business outcome. Never auto-mutate, generate credentials, approve plans, publish or bill.
Support zero-zone accounts, account/session isolation, skip/replay/pause, draft preservation, keyboard/mobile/reduced motion and fail-open behavior.
Do not create a second tour engine, new onboarding database, telemetry or React dependency.
Follow the task owner's current validation restrictions; no build/test unless explicitly requested. Report unverified runtime behavior honestly.
```

Add a short reference in the project's agent instruction file if one exists and convention permits (do not override unrelated rules). If no instruction file exists, reference skill from onboarding docs; no need create AGENTS.md solely for skill discovery unless owner/tool convention requires. Skill is persistent instructions, Driver.js is runtime library; not a replacement for Taste Skill.

## 14. Acceptance criteria — owner E2E, agent không chạy

| Scenario | Expected result |
|---|---|
| Login new account, 0 zones | Dashboard opens normally, no modal/overlay; can open Workers/Pages/D1/R2 setup; zone-dependent task shows prerequisite, no invalid zone mutation. |
| Login account with existing resources | No forced wizard; existing resource tasks reflect confirmed data, no duplicates, no assumption from filters/403. |
| Dismiss invite, reload, revisit | No reappearance for scope; manual Help/Replay works. Reset guidance affects only onboarding prefs. |
| Guide from empty state/header/Help | Same canonical guide, 3–6 steps where possible, user can close/pause, primary create still works normally. Alias pages same preference. |
| Close mid-form/Monaco | Draft, selected account, inputs, file/editor state preserved; no confirm solely for leaving guide. |
| Invalid input/failed create | Step not marked done; actual error shown; normal form corrections possible. |
| Successful create/deploy | Guide advances only on correct success/readback, no duplicate mutation; project created vs deployed, Worker saved vs promoted, mail accepted vs delivered separate. |
| Missing anchor/lazy import error | Fallback inline help; normal navigation/forms work, no overlay stuck or uncaught panic. |
| External GitHub/email/OAuth setup | User controls authorization; pause/resume voluntary, evidence refreshed, no auto-success. |
| Account switch during async | Old guide destroyed, cache/run isolation, stale callbacks ignored, Worker dirty guard respected. Logout clears volatile state. |
| Storage blocked/corrupted | No crash; memory defaults; no sensitive data written. Shared-account preference limitation documented if no stable subject. |
| No permission/billing/operator | Accurate state and existing setup route/link; no forced reauth/subscription, no broad scopes. |
| EN/VI switch, light/dark | All new copy translated, text fits, guide same step, no draft loss; no untranslated i18n keys. |
| Mobile/keyboard/reduced motion | No clipped popover or keyboard trap; ESC/close works; inline guide where spotlight unsafe; normal form/terminal focus unaffected. |
| MCP/SSH/Secrets | Guide never captures token/credentials, approves mutation, sends terminal commands or bypasses host key/allowlist. |
| All 16 pages | Help route/context correct; guide for first meaningful task; relevant field help; no phantom KV page/private discovery/full Workers Builds claims. |
| Production asset build (owner) | Existing `npm ci`/`build:assets` and Docker/cargo-leptos pipeline include new assets; self-hosted CSS/JS served; no CDN/CSP changes, no missing module. |

Manual E2E order recommended for owner: login (new/existing/multi-account) → dismiss/replay/language → Workers simple no-domain deploy → Pages public repo with setup fallback → D1/R2 → DNS/Publish/Tunnel/Access with domain → Mail/Remote/SSH/MCP conditional flows → missing asset/storage/mobile. Use dedicated test resources, no destructive operation on production; check actual provider state. Owner may run unit tests/build/CI per existing docs; agent only supplies checklist, does not execute. Do not claim acceptance criteria passed without real execution.

## 15. References

- Baseline router: <https://github.com/NguyenMinhDuc163/FlareArc/blob/820b3329717d62853d16cbb953f9eb6be163e28b/src/app.rs>
- Feature docs: <https://github.com/NguyenMinhDuc163/FlareArc/blob/820b3329717d62853d16cbb953f9eb6be163e28b/docs/FEATURES.md>
- Workers Studio docs: <https://github.com/NguyenMinhDuc163/FlareArc/blob/820b3329717d62853d16cbb953f9eb6be163e28b/docs/WORKERS-STUDIO.md>
- Driver.js official installation/config/API: <https://driverjs.com/docs/installation>, <https://driverjs.com/docs/configuration>, <https://driverjs.com/docs/api>
- Driver.js action/async/help patterns: <https://driverjs.com/docs/wait-for-a-save>, <https://driverjs.com/docs/start-from-a-help-menu>, <https://driverjs.com/docs/ending-a-tour>
- Package/license: <https://www.npmjs.com/package/driver.js>
- Use Cloudflare official docs linked from service modules/specs for any newly surfaced prerequisite; do not expand feature scope based on documentation alone.

## 16. Copyable implementation prompt

> Đọc toàn bộ `docs/specs/SPEC-ONBOARDING.md`, codebase hiện tại, docs/FEATURES.md và Taste Skill. Triển khai FlareArc Guided Experience đầy đủ trên 16 màn hình thực tế theo SPEC. Ưu tiên non-intrusive UX: không auto-open tour, không blocking welcome, skip/dismiss/replay, contextual help, smart empty states, account-level vs zone-level, EN/VI, Driver.js self-hosted lazy bridge cho cả Leptos và Workers Studio. Tái sử dụng các nghiệp vụ/API/capability hiện tại, không tạo resource giả hay tự mutation. Thêm project skill theo Section 13. Không overthinking/overengineering; chuẩn bị dependency/lockfile một lượt, code đúng nghiệp vụ và cú pháp, rà soát tĩnh và format cuối. Unit test tùy chọn nhưng không chạy test giữa chừng, không chạy lệnh cần compile. TUYỆT ĐỐI KHÔNG BUILD, cargo check/clippy/test, npm asset build, Docker build, browser/UI/screenshot/E2E hay CI/CD. Tôi sẽ build và test E2E. Không tự push/merge. Bàn giao source, các guide tích hợp, dependency/config, blocker và checklist E2E; không tuyên bố build/test thành công. Bắt đầu triển khai trực tiếp, không trình bày kế hoạch dài dòng.

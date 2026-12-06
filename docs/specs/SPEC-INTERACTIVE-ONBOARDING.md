# SPEC-INTERACTIVE-ONBOARDING — FlareArc · Show, don't tell

**Status:** Implementation specification / UX corrective update  
**Baseline reviewed:** `main` at [`e456698ceca06f3fa50ffec10c003ee92c866030`](https://github.com/NguyenMinhDuc163/FlareArc/commit/e456698ceca06f3fa50ffec10c003ee92c866030), merged PR #20 `feat/guided-onboarding`, 2026-12-05 UTC.  
**Product goal:** Người chưa từng dùng Cloudflare có thể chọn một công việc, được chỉ trực tiếp vào UI thật và hoàn thành công việc mà không phải đọc tài liệu trước. Người đã có kinh nghiệm không bị làm phiền.  
**Scope:** Refine existing Guided Experience, Contextual Help and Service Setup; no new product, no duplicate onboarding engine, no new documentation portal.

## 0. Execution contract và thứ tự ưu tiên

Đọc SPEC này trước, sau đó đọc source hiện tại, `docs/specs/SPEC-ONBOARDING.md`, `SPEC-CONTEXTUAL-HELP.md`, `SPEC-SERVICE-SETUP.md`, `docs/ONBOARDING.md`, `docs/CONTEXTUAL-HELP.md`, `docs/SERVICE-SETUP.md`, các SPEC nghiệp vụ liên quan, repository instructions và hai skill `.agents/skills/design-taste-frontend/SKILL.md`, `.agents/skills/flarearc-onboarding/SKILL.md`. Source hiện tại là nguồn sự thật về implementation; SPEC này là yêu cầu sản phẩm mới nhất về UX. Không checkout, merge/rebase, push hoặc ghi đè thay đổi của owner. Nếu tên component/route đã thay đổi, adapt vào implementation thực tế.

**SPEC này thay thế các quy định UX cũ có xung đột**, cụ thể: mặc định biến action/evidence/input/dialog/mobile thành inline text; dùng Help Center làm điểm bắt đầu tour; coi danh sách tài liệu là trải nghiệm chính; yêu cầu chọn mục rồi mở trang rồi quay lại Help để Start. Những yêu cầu về bảo mật, phân quyền, dữ liệu thật, không tự mutation, account isolation, consent, accessibility, i18n và các luồng nghiệp vụ vẫn giữ nguyên. Cập nhật skill onboarding và tài liệu implementation liên quan để agent tương lai không áp dụng lại quy tắc cũ. Không cần viết lại toàn bộ ba SPEC cũ; thêm chỉ dẫn superseded rõ ràng ở đầu tài liệu nếu phù hợp.

Triển khai liên tục, chuẩn bị dependency cần thiết một lần trước khi sửa code, ưu tiên nghiệp vụ và hoàn thiện UX. Không overthinking, không overengineering, không chia phase rồi dừng xin xác nhận. Default không thêm dependency; reuse Driver.js, Leptos, Rust, JS bridge, component, CSS/design tokens, i18n, asset pipeline. Không tạo DB/Redis/microservice, framework tour thứ hai, LLM runtime, analytics hoặc OAuth scope mới. Chỉ thay đổi business flow khi cần tích hợp hook/UI an toàn; không viết lại API đang hoạt động.

**Owner validation restriction:** Agent tuyệt đối không build/compile: không `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `cargo leptos build/watch`, npm asset build/bundle, Docker build, CI trigger hay lệnh tương đương. Không dev server, browser/UI/screenshot/integration/E2E, không chạy script của Taste Skill nếu khởi động browser. Unit test tùy chọn, chỉ viết cho pure logic đáng giá, không chạy trong quá trình triển khai; nếu cần compile thì owner chạy. Một lượt rà soát tĩnh và format cuối cùng được phép. Kiểm tra syntax, imports, ownership/lifetime, signal tracking, SSR/hydrate feature gates, bridge, catalog, lockfile và packaging bằng source. Không claim build/test/visual verification đã pass. Không mock data, placeholder logic, fake success.


> **Implementation update** (work/onboarding-fixes): Navigation engine updated. Unified footer layout: Skip (ghost, `margin-right:auto`) + Next (primary, always present). Next disabled state driven by step mode: `open` mode disables until target visible/triggered; `commit` mode disables until form valid; `select` mode disables until selection made; `outcome` mode always disabled (evidence-driven auto-advance). Guide picker close no longer depends on `event.defaultPrevented`. Done label added for final step. Live `updateNextState()` runs on every `place()` call without coachmark rebuild.

## 1. Findings từ source đã merge — lý do cần corrective update

| Source ở baseline | Finding | Required change |
|---|---|---|
| `src/onboarding/registry.rs` | 30 guides / 111 step definitions; 79 bước có `inline=true` hoặc evidence event; chỉ 32 đủ điều kiện Driver spotlight theo renderer hiện hành. | Phân loại step theo hành động, không theo điều kiện evidence. |
| `src/onboarding/views.rs` | Payload dùng `"inline": s.inline || s.event.is_some()`; `GuideButton` gọi `open_help(false)`; help liệt kê reference topics, manual index, tất cả tour, preferences; Start/Replay disabled nếu khác route. | Tách Start Guided Task khỏi reference; renderer theo interaction mode. |
| `src/onboarding/views.rs` | Active run luôn tạo `fa-onboarding-inline`, kể cả khi Driver highlight; goal row chỉ link mở route. | Một coachmark tại một thời điểm; start trực tiếp từ goal/task. |
| `js/onboarding.js` | `dialogOpen()` hoặc focus input/editor/terminal gọi `missing()`; observer cũng hủy khi dialog mở; tìm anchor giới hạn khoảng 3 giây; không có UI transition contract. | Điều phối qua dialog, tab, state change, anchor replacement, focus; nonmodal anchored rendering cho nhập liệu. |
| `public/js/onboarding-loader.js` | Không render spotlight khi inline, viewport <=768px hoặc dialog busy; lazy-load failure chỉ fallback. | Hỗ trợ touch/mobile bằng coachmark thích ứng; asset failure vẫn có đường làm việc. |
| `src/onboarding/mod.rs` | `record()` đã auto-advance khi event hiện tại đổi sang Satisfied; các bước khác thường chỉ Next; guide route mismatch làm pause. | Bổ sung UI-action transitions, session/step correlation, direct launch và route transition có chủ đích. |
| `src/onboarding/readiness.rs` | `WorkspaceSetup`/`RequirementRow` có Check, Authorize, Open, Dashboard, ManualAction nhưng không start tour setup tương ứng. | Guided Setup từ prerequisite liên quan, giữ readback/permission model. |
| `src/onboarding/help.rs`, `manual.rs`, `public/js/contextual-help.js` | Có contextual help và manual reference riêng, nhưng Help Center gom nhiều nội dung. | Giữ dữ liệu hữu ích, giảm xuất hiện; không render tài liệu như onboarding. |
| `src/pages/workers.rs`, `js/workers-studio.js`, `public/js/workers-loader.js` | JS studio có lifecycle riêng, một số anchors đã có, evidence bridge hữu hạn; setup account subdomain đã có API/action. | Hoàn thiện action anchors và UI events thực tế, giữ draft/dirty guard. |

Số đếm trên là phân tích tĩnh tại commit, không phải kết quả runtime hay chỉ tiêu quota. Không được chỉ đổi tất cả `inline=false`: Driver overlay không luôn phù hợp với form. Bắt buộc review target, timing, dialog/focus và action transition. Mọi bước có UI thật và phù hợp phải có chỉ dẫn trực quan; external/unsafe/unavailable targets được ngoại lệ có lý do.

## 2. Product UX — một công việc, một bước, một hướng dẫn

### 2.1 Mặc định khi không có tour

- Login vào Overview như hiện tại. Không modal chào mừng bắt buộc, không tour auto-start, không checklist setup toàn account bắt buộc, không yêu cầu domain hoặc consent thêm.
- Tối đa một lời mời Getting Started nhỏ gọn khi thích hợp cho account/browser mới; người dùng dismiss được, không tự lặp lại khi F5/relogin/update. Không lấy trạng thái tài nguyên trống làm bằng chứng chắc chắn user mới. Không dùng badge nhấp nháy, icon rải khắp nơi hay banner dài.
- Lời mời ưu tiên việc người dùng muốn làm: deploy website, tạo API, kết nối server, tạo database, lưu file. Chỉ hiện vài lựa chọn hữu ích; mục khác mở theo ý muốn. Không mở mặc định catalogue 30 guide hoặc tất cả prerequisite. Goal picker ngắn gọn, chọn một việc là bắt đầu guide đó.
- Mỗi service giữ nguyên action chính (Create, Deploy, Upload...). Có một action phụ nhỏ `Show me how` / `Chỉ tôi cách làm` khi thích hợp, hoặc một Guide trong header; không lặp cùng action ở nhiều vị trí sát nhau. Empty state có thể dùng action đó, không trở thành tutorial article.
- Người đã có tài nguyên thao tác bình thường. Không block app khi tips tắt, khi guide không có, khi thiếu quyền hoặc khi asset lỗi. Help luôn truy cập được.

### 2.2 Khi người dùng bấm Show me how

Một click bắt đầu guide đúng công việc hiện tại. Nếu nhiều workflow có ý nghĩa, hiển thị menu chọn tác vụ rất ngắn (title + vài từ); chọn xong là start, không đưa vào Help Drawer. Nếu không có guide tương ứng, không quảng cáo một tour giả; cho mở reference theo lựa chọn rõ ràng.

Tour chỉ hiển thị **một chỉ dẫn trực quan** sát target: tiêu đề hành động, một câu hướng dẫn, ví dụ ngắn nếu cần, tiến độ `2/5` nhỏ, nút close. Back/Skip khi có ích; Next chỉ ở bước cần đọc/quan sát hoặc thao tác ngoài hệ thống chưa xác minh. Tại action step, không yêu cầu bấm Next sau khi đã hoàn thành hành động. Không có panel văn bản thứ hai ở góc màn hình khi coachmark/spotlight đang render thành công.

User tự bấm nút thật, nhập liệu vào form thật, chọn template thật và xác nhận thật. Khi UI đổi state hoặc mutation có kết quả đúng, guide chuyển target tiếp theo một cách tự nhiên. Không tạo màn hình wizard giả sao chép nghiệp vụ, không dựng demo trong production. Không tự bấm thay user, không tự submit, upload, chạy SQL, deploy, cấp quyền, tạo token, chọn plan, đăng ký billing hoặc approve MCP.

Ví dụ copy EN/VI (minh họa, viết theo label thực tế):

| Context | VI | EN |
|---|---|---|
| Nút tạo tunnel | **Tạo kết nối đầu tiên** — Bấm Tạo Tunnel để kết nối máy chủ. | **Create your first tunnel** — Select Create tunnel to connect your server. |
| Tên tunnel | **Đặt tên** — Chọn tên dễ nhớ, ví dụ `home-server`. | **Name your tunnel** — Try a name like `home-server`. |
| Origin | **Địa chỉ ứng dụng** — Nhập URL mà máy chạy cloudflared truy cập được. Ví dụ `http://localhost:3000` nếu cùng máy. | **App address** — Enter a URL reachable from cloudflared, e.g. `http://localhost:3000` on the same machine. |
| workers.dev | **Tạo địa chỉ miễn tên miền riêng** — Chọn tên cho account để dùng địa chỉ workers.dev. | **Create your Workers address** — Choose an account subdomain to use workers.dev. |
| Deployment | **Triển khai** — Kiểm tra cấu hình rồi bấm Deploy. | **Deploy** — Review your settings and select Deploy. |

Copy là chỉ dẫn thực hiện, không định nghĩa dài Cloudflare. Nội dung cần thiết về giá, quyền, public exposure, secret, destructive action phải vẫn đầy đủ tại đúng confirmation/risk surface; không cắt cảnh báo quan trọng để đạt word limit.

### 2.3 Bốn tầng — không trộn nội dung

| Tầng | Surface | Nội dung / trigger |
|---|---|---|
| Interactive Onboarding | Spotlight / anchored coachmark | Primary khi user chọn guide; thao tác tiếp theo. |
| Contextual Help | Icon ⓘ ở label/section thực sự khó hiểu | Hover/focus ngắn, click mở popover; ví dụ, lưu ý, link More details nếu cần. |
| Smart Setup | Prerequisite row nhỏ tại action đang cần, Workspace Setup tùy chọn trong Settings | Trạng thái thực tế + một primary CTA sửa điều kiện; Guided Setup thay vì đẩy sang danh sách docs. |
| Documentation | Help Center/reference, manual GitHub độc lập | Chỉ chủ động mở, hoặc fallback có chủ đích khi thao tác không thể thực hiện trong app. |

Help Center vẫn giữ search EN/VI, manual guide và deep links đã có; mặc định search theo intent hoặc current service, không render toàn bộ chủ đề/manual/tour/preferences một lượt. Phân biệt nút `Guide me` với `Help & documentation`. Giữ preferences ở Settings. Manual docs chỉ là reference/fallback, không xóa chúng khỏi GitHub; không trích nguyên văn dài từ Cloudflare vào tooltip/tour. Với setup ngoài app, hiển thị 1 bước cần làm + nút mở Cloudflare + cách quay lại kiểm tra; tài liệu chi tiết là link mở thêm.

## 3. Visual direction và design quality (release requirement)

Áp dụng cả Taste Skill và onboarding skill. Thiết kế như một phần của FlareArc, không giống widget third-party. Reuse typography, surface, accent, spacing, radius, elevation, icons, dark/light tokens và drawer hiện có. Không đổi branding, không hardcode màu của demo. Agent được tự do thiết kế motion, micro-interaction, shape và cách dẫn hướng tốt hơn; các thông số dưới đây là gợi ý, không cap sáng tạo. Ưu tiên trải nghiệm thật hơn hiệu ứng trang trí.

- **Spotlight:** với navigation, toolbar, button, tab không nằm trong modal nhạy cảm, dùng Driver.js để tạo focus rõ ràng. Overlay nhẹ vừa đủ định hướng, không làm app tối quá; target vẫn tương tác được, popover không đè target. Click ngoài không kích hoạt mutation ngoài ý muốn. Không dùng toàn-screen overlay ở mọi bước.
- **Anchored coachmark:** với input, select, dialog, drawer, editor toolbar, terminal instruction, dùng viền/halo nhẹ trên wrapper hoặc control không nhạy cảm và popover gắn cạnh target, không khóa focus. Có thể reuse Driver highlight trong mode tương thích nếu không phá dialog, nếu không dùng renderer nhỏ trong bridge hiện tại. Không cần thêm engine hay thư viện. Không overlay lên editor/secret/terminal content; anchor vùng toolbar/label hoặc container an toàn.
- Coachmark khoảng 260–340px desktop, title dễ đọc, body thường 1–2 câu (định hướng 15–35 từ), một ví dụ nếu hữu ích; progress và close nhỏ nhưng rõ. Không scroll trong coachmark thông thường. Animation opacity/position nhẹ khoảng 150–220ms, smooth handoff giữa targets; không animation liên tục, pulse gây nhiễu, layout shift hoặc rung khi input đổi. Reduced motion dùng instant/ít chuyển động.
- Auto placement flip/shift theo viewport/scroll container, cập nhật khi resize/scroll/dialog chuyển vị trí; không che target, validation message, keyboard focus hoặc CTA. Cuộn nhẹ tới target khi user khởi động/đổi bước nếu target ngoài viewport; không giật scroll khi user đang nhập hoặc đang xem lỗi. Không tự focus input nếu làm hiện bàn phím mobile ngoài ý muốn.
- Mobile: target rõ ràng, coachmark gọn hoặc bottom sheet nhỏ không modal khi thiếu chỗ, có đường chỉ/label liên kết target và không che bàn phím. Không coi viewport nhỏ là lý do toàn bộ tour biến thành tài liệu. Touch targets đủ lớn, close/back/skip truy cập được. Zoom 200%, màn hình 320px, dark/light, EN/VI dài ngắn đều phải usable.
- Accessibility: keyboard navigation, Enter/Space trên controls thật, Escape chỉ đóng lớp hướng dẫn phù hợp với modal hiện tại; không trap focus thứ hai. Restore focus hợp lý nếu target còn tồn tại, không cướp focus từ input; status/step announced lịch sự qua live region không spam. Với hover tooltip, mở khi keyboard focus/touch, không interactive controls trong `role=tooltip`; popover interactive có semantics phù hợp. Giữ aria-describedby/label/validation nguyên vẹn.
- Không dùng tài liệu dài, quotation, markdown wall, checklist dày đặc hoặc progress bar chiếm nhiều chỗ. Các khối manual/cảnh báo kỹ thuật chỉ render khi mở. Một visual cue tại một thời điểm, không chồng Driver + contextual popover + fixed panel + modal help. Nếu contextual help mở theo yêu cầu khi đang tour, pause/hide coachmark phù hợp và khôi phục khi đóng, không mất draft.

## 4. Architecture — extend hiện có, action-driven transitions

Giữ `src/onboarding/{mod,state,registry,views,bridge,readiness,help,manual}.rs` và JS loader/renderer hiện có. Tên dưới đây là contract concept, agent chọn struct/enum/signature phù hợp codebase, không tạo abstraction thừa.

### 4.1 Step definition

Tách **presentation** khỏi **advance condition**. Không dùng `event.is_some()` để chọn inline. Mỗi step có ID ổn định, target anchor(s) tin cậy, title/body translation keys, presentation mode, advance condition, optional prerequisite và expected UI context (route/tab/modal/workspace). Dùng typed definitions/enum phù hợp Rust, allowlist finite events. Registry không chứa dữ liệu provider, user text, selector tự nhập hoặc script tùy ý.

| Step kind | Presentation | Advance condition |
|---|---|---|
| `Explain` | Spotlight hoặc anchored | User Next; không đánh dấu business success. |
| `Open/Select` | Highlight control thật | UI state thực tế đã mở đúng dialog/tab, template/bucket/resource selection. |
| `Input` | Anchored label/field | Validation/commit phù hợp của form (blur/Continue/valid-state + user action), không advance ngay ký tự đầu tiên hoặc trong lúc IME composition; không gửi raw value sang engine. |
| `Submit/Mutation` | Highlight button + sau khi click state pending | Typed operation outcome/readback đúng action/resource/account. Click chỉ chuyển sang waiting, không complete. |
| `Verify` | Highlight kết quả/status thật | Evidence cụ thể; Next ở bước chỉ quan sát, không fake readiness. |
| `ExternalSetup` | Short action card/coachmark cạnh CTA | Người dùng tự mở dashboard/client; resume và explicit refresh/readback; nếu chưa quan sát được, vẫn pending/unknown, có thể skip instruction. |

Ví dụ Create Tunnel nên tách `open form` → `name` → `create` → `install connector` → `verify connector`. Không gộp input tên với event `tunnels.exists` rồi cho biến mất highlight ở form. Mỗi bước chỉ làm một việc, nhưng không bẻ thành hàng chục step vô ích; nhóm nhỏ theo task/subtask và bỏ explanatory steps dư thừa. Trạng thái form hợp lệ chỉ là UI progress, không phải business milestone.

### 4.2 Launch, navigation và target resolution

- Direct entry từ header/empty state/Getting Started/Workspace Setup vào guide ID phù hợp. `GuideButton` không còn mặc định `open_help(false)`. `TaskRow` có start/resume trực tiếp. Global Help là reference. Nếu nhiều task, compact chooser có context; không disable Start chỉ vì khác route nếu user đã chọn mục tiêu.
- Khi explicit start cross-route, sử dụng router navigation hiện có hoặc flow phù hợp. Giữ pending launch trong memory có account generation/guide ID/expected route; đợi route/hydration/target sẵn sàng mới render. Không query payload có secret, không auto-start khi truy cập URL thường. Giữ aliases canonical. Không vượt dirty-navigation guard của Workers hay form bất kỳ. Nếu user cancel navigation, không start nhầm hoặc tiếp tục mutation.
- Trong guide, click thật mở form/tab thì step tiếp theo đợi state/mount. Có thể điều hướng tới tab cần thiết nếu đây là non-mutating view transition nằm trong guide do user vừa chọn và không phá draft/guard; mặc định highlight tab để user bấm khi đó là mục tiêu học. Không tự mở dialog destructive/permission/billing hoặc click button business. Khi user tự rời expected route, pause gọn; không kéo họ trở lại. Resume explicit.
- Anchor gắn vào control/wrapper do app sở hữu (`data-tour`), semantic, ổn định, unique trong active scope; dùng scoped target trong dialog/tab/workspace khi có nhiều instance. Không chọn row đầu tiên tùy tiện, không query provider string hoặc bí mật. Audit toàn bộ anchors thực tế, đặc biệt template/name/deploy/versions/bindings/editor toolbar của Workers; marker gắn vào đúng control, không chỉ wrapper lớn vô nghĩa. Mark actual modal open, tab selection, form validation và success bằng hook ở handler/state thật.
- Resolve target theo lifecycle: route/hydrate ready, DOM mount, visibility/disabled state, UI transition. Chờ bounded (vài giây, điều chỉnh phù hợp) bằng scoped observer/event, cancel khi step/run/account đổi; nếu target rerender, tìm lại anchor và reposition, không tự fallback chỉ vì một mutation observer tick. Nếu target nằm trong modal, xác định modal đó là expected host và gắn coachmark trong layer đúng; nếu modal khác (confirm/error/native picker) xuất hiện, suspend coachmark, không phá dialog, phục hồi sau khi đóng nếu step còn hợp lệ.
- Không cấm mọi `dialog[open]` / `[role=dialog]` / focus input như baseline. Chỉ suspend khi thật sự conflict. Không chạm Monaco model, terminal focus/keys, secret content hoặc native OS/file picker. Với controls nhạy cảm, dùng safe nearby anchor + instruction; không mô phỏng nhập secret hoặc thu raw value.
- Nếu target chưa có vì user cần bấm mở tab/form, dẫn đến control mở đó (fallback anchor thuộc cùng task), không chỉ hiện "target missing". Nếu không thể resolve sau timeout, hiển thị một câu ngắn và Retry / Open relevant view / Read instructions. Không infinite polling, không retry mỗi render, không stale overlay. Thiếu asset vẫn dùng app bình thường và reference trợ giúp theo ý muốn.

### 4.3 State và event correctness

Giữ `OnboardingCtx`, `Tracker`, `Receipt`, evidence thực tế và preferences hiện có. Phân biệt UI progress (`dialog opened`, `template selected`) với domain outcome (`resource created`, `endpoint active`) và guide viewed/finished. Event từ UI chỉ advance active step matching expected event, account generation, run/step epoch và context. Khi mutation cần outcome, capture receipt trước async như hiện tại, correlate resource/action khi có; không dùng evidence của resource khác đã tồn tại để advance task tạo mới. Với guide `use existing`, skip chỉ khi current selected resource đáp ứng; với `create new` không skip vì account có một tài nguyên bất kỳ. Không fabricate current evidence từ localStorage.

Giữ auto-advance `record()` nhưng xử lý evidence đã sẵn có một cách chủ đích khi vào step; không phụ thuộc vào value đổi lần nữa, không chạy qua nhiều step nếu thiếu context. Late/duplicate events không advance nhầm step. Tăng epoch/correlation khi Back/Skip/Pause/Resume/route/target đổi; cleanup renderer, observer/listener/timer khi run/account/logout/hydration dispose. `onDestroyed` do chương trình cleanup không coi là user close. Không capture SQL, source, URL nhạy cảm, credentials, token, provider payload hoặc field contents vào event/log/prefs.

Một guide run, một active coachmark owner. Renderer báo `shown`, `suspended`, `missing`, `closed` với run/step correlation. `GuidanceRoot` chỉ render fallback panel khi renderer không thể trình bày hoặc step external/standalone thật sự cần. Không render `fa-onboarding-inline` đồng thời với spotlight/coachmark. Back/Skip/Close không thay đổi dữ liệu thật, không đảo mutation, không bypass confirmation. Close kết thúc visual immediately, resume affordance nhỏ nếu user muốn; không sticky banner làm vướng. Guide finish và business success tách riêng, nếu user skip mutation không báo `service ready`.

### 4.4 Workers JS integration

Duy trì `src/pages/workers.rs` mount/unmount và `public/js/workers-loader.js` lifecycle; dùng existing generation correlation, finite custom events, locale bridge, dirty-navigation/account/logout protection. Author anchors trực tiếp trong `js/workers-studio.js` cho form name, template option, endpoint mode, setup subdomain CTA, actual deploy/save buttons, deploy status/live URL, bindings tab/create/select, variables/secrets toolbar, code toolbar, versions/promote, HTTP playground và logs controls. Kiểm tra DOM actual render (không chỉ registry strings). UI state events chỉ thông báo selection/open/validated phù hợp, không source hoặc secret. Evidence event vẫn chỉ từ real typed results/readback; save inactive không bằng promote, proposed endpoint không bằng live URL. Không rebuild Monaco model khi đổi step/locale, không mất draft khi setup subdomain/check, không bỏ existing consent. Tận dụng API `account_subdomain` và existing `setupSubdomain()`; không tạo endpoint mới nếu không cần.

## 5. Smart Setup — hướng dẫn tại thời điểm bị thiếu điều kiện

Reuse `src/readiness.rs`, `src/server/readiness.rs`, `src/onboarding/readiness.rs` và existing service observations. Không mở rộng thành all-services audit tự chạy khi login. Account-level, zone-level, OAuth grant, bucket+origin-level, operator-level và resource/action-level khác nhau. Unknown/forbidden/network/rate limit/expired không phải inactive; UI copy nêu đúng blocker, không suy diễn cần billing. Readiness read-only, không phát sinh token/write probes. Chỉ check khi user cần hoặc từ loaded data hiện có. Preserve generation, expiry/retry/stale semantics.

| Requirement | Guided behavior |
|---|---|
| Workers account subdomain | Chỉ khi chọn public workers.dev và confirmed missing: highlight existing Set up workers.dev, name, confirm, readback; quay lại draft/endpoint. Existing address skip, custom domain/private workflow không bị gate. Không rename account address. |
| R2 activation | Khi provider xác nhận R2 inactive, một CTA mở Dashboard, một câu cần Activate R2, billing/usage notice cần thiết. Return → Check again bằng existing readiness. Không đăng ký subscription thay user. |
| R2 token grant | Chỉ khi action cần grant và grant thực sự thiếu: highlight Enable R2/Authorize CTA, chỉ rõ `Account API Tokens Write` trong Sensitive scopes theo OAuth flow thật. Không thu API key; user consent trên Cloudflare. Cancel không loop; reconnect cần re-check. Bucket listing/management không bị khóa nếu hoạt động được. |
| R2 direct transfer | Sau khi chọn bucket đúng, highlight Storage tab và Enable direct transfers, giải thích CORS cho origin hiện tại, explicit consent + existing preserve-CORS mutation + GET readback. Không tự mở rộng wildcard hoặc đánh dấu mọi bucket ready. Actual upload/download là milestone riêng. |
| Zero Trust | Chỉ Access/Remote/browser methods thực sự cần organization: nếu confirmed missing, CTA mở Cloudflare; ngắn gọn hướng dẫn tạo team/plan, review billing/payment theo provider. Không auto-enroll, không hứa luôn free. Return check. Native method và Access-off Publish không bị gate chung. |
| Domain / zone | Khi action thực sự cần active zone (DNS, redirect, public hostname, mail...) và không có visible/active zone: highlight zone picker / Add domain link, nêu thêm domain + đổi nameserver/xác minh nếu áp dụng. Pending khác missing, forbidden khác no zones. Pages/D1/R2/Workers workers.dev/private Tunnel không cần custom domain theo capability thật. Không bắt mua domain hoặc tạo zone tự động. |
| Pages Git connection | Khi preflight xác nhận thiếu GitHub authorization/config: chỉ đúng nút authorize/dashboard, quay lại retry; không giả private repo discovery nếu unsupported. Không yêu cầu domain cho pages.dev. |
| Mail destination/sending identity | Hướng dẫn đúng verify destination hoặc sending domain/DNS records tại flow hiện có; không tự ghi đè MX/SPF, không coi accepted là delivered. |
| SSH/MCP operator configuration | Chỉ rõ điều kiện do operator (SSH_ALLOWED_TARGETS, MCP_ENABLED) và docs khi thiếu; không cho user tưởng có thể enable trực tiếp trong Cloudflare. |

Workspace Setup Settings vẫn có thể xem toàn bộ trạng thái theo yêu cầu. Mỗi blocker có **một primary action** (`Set up`, `Authorize`, `Add domain`, `Check again`, hoặc `Guide me`) phù hợp status, link docs secondary. `Guide me` mở guide setup tương ứng, không mở manual mặc định. Tránh lặp check/manual/open/guide cùng độ nổi bật. Overview không render full Workspace Setup table mặc định. Không forced checklist phần trăm trên toàn account vì nhiều sản phẩm không cần sử dụng.

External Cloudflare Dashboard, OAuth consent, external client/OS không nằm dưới DOM FlareArc: không thể spotlight cross-origin, không inject code/extension. Trước khi mở, hướng dẫn đúng thao tác ngắn, official link và yêu cầu quay lại. Dùng verified current Cloudflare menu/action labels cho copy mới; nếu không xác minh được, link đúng official docs thay vì bịa. Giữ detailed `docs/MANUAL-SETUP.md` và `MANUAL-SETUP.vi.md` độc lập khi server down. Với OAuth navigation/reload, nếu hỗ trợ resume qua existing preferences thì chỉ lưu allowlisted guide ID + step hint theo account/browser; sau quay lại offer Resume và recheck, không auto-start, không lưu bí mật, không bypass authorization.

## 6. Mandatory task coverage — audit tất cả 30 guides, làm thật trên UI

Bảng là hành trình người dùng, không phải API/selector mới. Đối chiếu source hiện tại, từng anchor và handler. Giữ 30 guide ID đang lưu trong preferences nếu có thể; gộp các bước thừa, thêm setup subtask/branch khi cần, không cứng quota. Đối với task có nhiều prerequisites, hướng dẫn nhánh liên quan thôi. Không đánh dấu complete chỉ từ việc xem tài liệu.

| Existing guide | Action path và milestone |
|---|---|
| `overview.find-service` | Chọn việc cần làm → highlight service/nav tương ứng → mở service theo intent; không tour quanh mọi menu. |
| `account.switch` | Highlight account selector → chọn account; account switch kết thúc run cũ và clear evidence, không carry tour cross-account. Single account skip. |
| `settings.guidance` | Highlight preferences, dismiss/replay/reset controls; không reset tự động. |
| `tunnels.first-connector` | Create → dialog name → create/confirm → install instruction đúng OS → connector status/Refresh; connected chỉ từ readback. |
| `tunnels.published-hostname` | Chọn tunnel → Routes tab → Add public route → zone/hostname/origin → save → route readback; route saved != reachable origin. |
| `tunnels.private-route` | Private Routes → CIDR/VNET fields → review/confirm → route readback; không yêu cầu domain. |
| `pages.first-site` | New project → repo URL → framework/root/build/output → preflight → create/deploy → status/logs/URL; external Git authorization nếu cần. |
| `pages.existing-project` | Chọn project → deployment/status/logs controls → hành động retry/rollback nếu user chọn, giữ confirmation; không mutate trong tour inspect. |
| `pages.custom-domain` | Chọn project → Domains tab → Add domain → zone/domain → verification status; không bắt custom domain cho pages.dev. |
| `workers.first-api` | Create → template/name/config theo thứ tự UI thật → chọn endpoint mode → workers.dev setup branch nếu cần → Deploy → confirmed active version/endpoint status. |
| `workers.bind-resource` | Chọn Worker → Bindings tab → Add/select resource + binding name/type → review/save/promote theo flow; xác nhận binding/config readback; KV không có manager page riêng. |
| `workers.edit-version` | Code toolbar → edit/import by user → Save version → Versions → optional promote/rollback; không auto edit hay publish, phân biệt inactive/active. |
| `workers.inspect` | Playground controls → user gửi request nếu chọn → logs tab/status; không auto execute, không đoán health từ no logs. |
| `publish.first-service` | Chọn zone/hostname/origin/tunnel → Access option (nếu muốn) → preflight → review/deploy → result per step → connector/diagnosis; partial không full success. |
| `drive.first-file` | Chọn/tạo bucket → activation/grant/CORS branch nếu cần → Upload button → file picker (suspend) → confirmed upload result → transfers. |
| `drive.share-file` | Chọn object thật → Share → expiry → user create link → result; signed link sensitive, không capture. |
| `drive.connect-app` | Chọn bucket → API Access → scope/read-write choice → user create credential/confirmation → show once; guide không copy/reveal secret. |
| `d1.first-query` | Create/select DB → name/create → Structure/SQL tab → user nhập/chọn query → Run → real result; query success != schema created. |
| `d1.connect-app` | Connect tab → choose Workers binding/API gateway/REST/ORM path hiện có → relevant config/credentials → verify available endpoint; không TCP host/port giả. |
| `mail.first-route` | Chọn zone → routing setup/DNS review → verify destination → create forwarding rule → readback; verification external pending khi chưa có evidence. |
| `mail.first-send` | Chọn domain/sending identity → verify DNS → composer fields → user send/confirm → acceptance/activity; accepted != delivered. |
| `mail.connect-app` | Integrations → supported API/SMTP method → scoped credentials action nếu capability cho phép → external config; không ghi log credential. |
| `access.first-app` | Create app → supported type/hostname → session/policy → review/save → actual app readback; app exists != protected traffic. |
| `access.first-policy` | Policy editor → decision → include/exclude/require → review/save → policy readback; no broad Bypass default. |
| `dns.first-record` | Zone selector → Add record → Type/Name/Content → Proxy/TTL → Save → record readback; propagation separate. |
| `rules.first-redirect` | Zone → Add redirect → match/target/query/status → preview/review → Save → readback; không tự publish hoặc tạo loop. |
| `remote.first-device` | Add device → OS/method/host/email fields → plan/permissions → explicit review (Gateway consent nếu cần) → deploy → connector/client instruction; native/browser prerequisites khác nhau. |
| `ssh.first-session` | Chọn allowed target → username/auth fields an toàn → host key verify → Connect → terminal ready; không send command/secret tự động. |
| `mcp.first-client` | Chọn supported client/config → external OAuth grant → chọn account/zone/read scopes ở flow thật → refresh active grants; copy config != connected. |
| `mcp.approval-guide` | Approvals tab → select actual plan → inspect actions/effect → user approve/reject/confirm → status; approval != client apply, không auto approve/apply. |

Các flow đầu tiên và guided setup (Workers, R2, Zero Trust, Domains, Tunnels, Pages, D1, DNS) đặc biệt quan trọng với fresh account; không chỉ sửa một demo Worker rồi bỏ các guide còn lại dạng text. Với mỗi guide, report anchors/UI hooks đã kiểm tra, những ngoại lệ external/secret/editor/OS/capability cần short instruction và lý do. Không ép highlight vô nghĩa nếu workflow không có control tương ứng. Unknown capability được hiển thị trung thực.

## 7. Copywriting, reference cleanup và localization

- Rà soát mọi title/body hiện có trong `src/i18n/locales/{en,vi}/onboarding.rs` và catalog liên quan. Rewrite bằng ngôn ngữ sản phẩm, động từ cụ thể, label thật, ví dụ thực tế (example.com, RFC documentation IPs, tên minh họa). Không chỉ đổi layout còn nguyên paragraph dài. EN/VI tự nhiên, không dịch word-for-word, không nhồi jargon. Giải thích thuật ngữ ở icon ⓘ chứ không cần lecture ở mỗi step.
- Tooltip chỉ trả lời "đây là gì / điền gì"; popover có example/caution nếu cần. Không lặp tooltip dưới mọi field, không đặt icon bên cạnh Name/Description đơn giản trừ khi có constraint quan trọng. Click mở interactive content; hover không auto mở manual. Links, copy code, official docs và multi-step manual ở popover mở thêm/reference, không hover.
- Nếu người dùng cần troubleshooting hoặc FlareArc lỗi, reference/manual vẫn đầy đủ và searchable, link GitHub/public docs trong README giữ nguyên. Không kéo cả tài liệu vào coachmark, không mặc định render excerpt/link list của Cloudflare trong active tour. Chỉ thêm official link đúng nơi cần xác minh/external step, không giả menu.
- Giữ i18n key compatibility và namespace; add new keys đầy đủ EN/VI, update Workers JS locale bridge đúng cơ chế hiện tại. Không tạo parallel hardcoded English strings cho flow mới. Đổi locale không reset progress/draft; reposition coachmark khi text đổi. Theme không reload app.

## 8. Security, reliability và performance invariants

Không thay đổi session/auth/CORS policy ngoài những luồng business hiện hữu được user xác nhận. Không expose secrets, OAuth tokens, CSRF, SQL, editor content, terminal buffer, provider payload qua guide events hoặc persistence; không query user/resource string làm CSS selector; no HTML injection từ provider. Escape/localize trusted content. SSR path không gọi DOM/JS, lazy-load renderer qua existing asset-version/cache/CSP/same-origin, không CDN. Không import/bundle thêm lib nếu native primitives và Driver đủ. Tất cả user actions vẫn qua validation, guards, confirmations và existing server handlers. No extra bulk network on login, no background polling for readiness, bounded observers/listeners scoped active guide, stop all when closed. Không làm chậm normal render hoặc block pointer/keyboard của người dùng không chạy tour. Account/browser preferences chỉ UI metadata, actual evidence memory-scoped như hiện tại; no stable user subject => không claim per-user sync. Reset chỉ namespace guide, không xóa account/theme/session/draft.

## 9. Owner acceptance checklist — UX là release gate, không chỉ số lượng guide

Owner sẽ trực tiếp build và E2E. Agent chỉ dùng checklist để triển khai và rà soát source, không chạy. **Một tooltip xuất hiện, một file docs tồn tại, hoặc 30 guide definitions không được xem là hoàn thành nếu user vẫn phải tự đi tìm nút.**

| Acceptance case | Pass condition |
|---|---|
| Fresh account, no domains | Login thẳng Overview; invitation nhỏ, dismiss; không mandatory setup; Pages/D1 entry dùng được nếu capability phù hợp. |
| Experienced user / tips off | Không auto tour/overlay/manual wall; normal actions unchanged; Guide/Help vẫn mở được khi chủ động yêu cầu. |
| One-click guide | Từ service `Show me how` → đúng target ngay khi sẵn sàng; không phải mở Help, tìm bài, mở page rồi quay lại Start. |
| Cross-route goal | Chọn task tại Overview → đúng service + first step; nếu dirty guard cancel, không cưỡng ép nav/start. |
| Tunnel create dialog | Highlight Create → click mở dialog → coachmark name → user điền hợp lệ → highlight Create → server outcome mới advance; không mất focus/text hoặc rơi về bài văn. |
| Workers first API | Template/name/endpoint/deploy được chỉ đúng vị trí UI thật, setup subdomain conditional, draft intact; active endpoint chỉ theo readback. |
| R2 guided setup | External activation → refresh; grant consent/cancel → đúng trạng thái; bucket-specific CORS → verified → upload control; không khóa bucket ops khác. |
| D1 first query | Create/select DB, Structure/SQL/Run/result đều có visual guidance phù hợp; không auto-run, không fake result. |
| Zero Trust/domain missing | Chỉ hiện blocker khi action liên quan; external handoff ngắn, manual optional, refresh xác thực; unrelated services không bị chặn. |
| UI vs business evidence | Mở modal/select template advance UI step; click Save/Deploy/Upload không complete trước typed result; failure/partial remain correct; existing resource khác không satisfy create-new. |
| Visual quality | Từng bước có một visual cue; không cùng lúc fixed panel + Driver; popover không che input, validation hoặc CTA; không layout jump, scroll jerk, stale overlay; copy ngắn, EN/VI đẹp. |
| Input/modal/terminal | Keyboard và focus bình thường; correct layering; secret/Monaco/terminal safe anchors; confirmation/native picker suspend/recover; dialog close/back re-resolve. |
| Mobile/zoom/theme | 320px, touch, keyboard open, 200% zoom, dark/light, reduced motion; có cue trực quan, không chỉ text wall, không che thao tác. |
| Back/Skip/Close/Resume | Không mutation, không mất input; close dọn overlay; resume vào đúng context; skip không fabricate milestones. |
| Target missing/assets fail | Bounded wait, retry hoặc next relevant control, short fallback; app vẫn dùng được; không loop/ghost panel. |
| Account switch/logout/async race | Cleanup đúng; no stale events advance; account evidence isolated; expired session không false setup-required. |
| Help vs manual | Icon ⓘ giải thích ngắn; manual là opt-in, GitHub reference vẫn đọc được khi app down; Help Center không phải gateway bắt buộc vào tour. |
| All guide catalogue | Rà soát toàn bộ 30 guide hiện có; từng action anchor/transition thật hoặc ngoại lệ có lý do. Không chỉ một service được đẹp. |

**Definition of done:** Người mới thực hiện được một task mà không cần đọc trước documentation; direct guide launch, visual action-driven steps, appropriate prerequisite handoff, verified outcomes; user có thể bỏ qua và dùng app bình thường. Không đặt tỷ lệ spotlight cứng; đánh giá từng target actionable và từng ngoại lệ. Thiết kế hoàn chỉnh, consistency, no clutter, no forced flow là yêu cầu bắt buộc. Không thêm tính năng chỉ để tăng số lượng.

## 10. Deliverables và handoff

- Code tích hợp trực tiếp vào branch hiện tại: updated registry/state/view/bridge/renderer, existing service entry points/anchors/outcome hooks, Smart Setup links và contextual Help surfaces. Không tạo module duplicate nếu có thể extend existing.
- EN/VI copy rewrite; CSS/animation/positioning theo Taste Skill, existing asset pipeline và pinned Driver.js; dependency changes mặc định none.
- Cập nhật `docs/ONBOARDING.md`, `docs/CONTEXTUAL-HELP.md`, `docs/SERVICE-SETUP.md` phần implementation/UX contract và owner checklist, update `.agents/skills/flarearc-onboarding/SKILL.md` để ưu tiên interactive action guidance. Giữ manual docs hiện có; chỉ sửa phần sai/cần thiết, không tạo thêm doc wall.
- Handoff ngắn gọn: files/modules changed, direct entry flows, 30-guide coverage/exception table, known limitations (external Cloudflare/OS, permissions, missing provider evidence), dependency changes, static review/format actually done, owner E2E checklist. Báo blocker trung thực. Không claim build/UX validated nếu chưa chạy. Không tự commit/push/merge/CI nếu owner không yêu cầu.

## 11. Copyable agent task

Read `docs/specs/SPEC-INTERACTIVE-ONBOARDING.md`, existing implementation and the two skills; implement this corrective update directly. Follow Show, don't tell: direct one-click task guides, highlight real controls, preserve input/dialog interaction, action-driven progression, verified mutation outcomes, one visual coachmark, compact copy. Integrate Smart Setup into actual dependent tasks, keep Contextual Help short and Manual Setup opt-in. Audit all existing guides and Workers Studio, reuse the current engine/Driver.js/asset pipeline; no second help system. Prioritize premium UX, no clutter, no forced onboarding, no documentation walls. Respect all security/capability constraints and the owner validation contract in Section 0: no build, compilation, tests during work, browser/E2E or push/merge/CI. Implement continuously and report actual changes and limitations. Owner will build and test.

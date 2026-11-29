# CF Manager — Đặc tả triển khai dành cho coding agent (SPEC.md)

> Tài liệu triển khai dành cho coding agent. Đây là công cụ quản trị Cloudflare cá nhân, có thể self-host hoặc host cho cộng đồng với cùng một cơ chế OAuth, ưu tiên thao tác nhanh, UI có chất lượng thiết kế cao và hiệu năng tốt. Triển khai trực tiếp một ứng dụng hoàn chỉnh; không chia phase, không biến thành nền tảng enterprise.

## 0. Chỉ thị thực thi — đọc trước khi bắt đầu

Bạn là coding agent trực tiếp triển khai ứng dụng trong repository hiện tại. Đây là yêu cầu **thực hiện code hoàn chỉnh**, không phải yêu cầu tư vấn, lập kế hoạch, tạo bản mẫu hay đưa ra một lộ trình phát triển. Chủ dự án muốn một công cụ cá nhân đơn giản, đẹp và dùng được; không cần một hệ thống enterprise.

### 0.1. Cách làm việc bắt buộc

1. Đọc toàn bộ SPEC.md, các quy ước repository (AGENTS.md nếu có) và Taste Skill đã cài. Kiểm tra source code, hệ điều hành, công cụ và dependency hiện có trước khi sửa file. Giữ nguyên những phần đang hoạt động và thay đổi của người dùng.
2. Setup môi trường, khởi tạo project nếu chưa có, cài đủ thư viện và khóa phiên bản theo mục 2.1. Làm rõ hợp đồng API và chữ ký hàm của các thư viện đã chọn từ tài liệu chính thức ngay trong quá trình setup; không viết theo trí nhớ khi chưa chắc cú pháp. Hoàn thành setup trước khi bắt đầu viết chức năng.
3. Sau khi setup, **code liền mạch toàn bộ chức năng** trong một lần thực hiện nhiệm vụ. Tự quyết định chi tiết kỹ thuật nhỏ dựa trên spec, không xin duyệt giữa chừng, không chia phase/sprint/milestone, không dừng ở skeleton, không báo hoàn thành chỉ vì đã dựng UI. Có thể tự sắp thứ tự sửa file theo phụ thuộc kỹ thuật, nhưng không biến thứ tự đó thành các đợt bàn giao.
4. Viết unit test ngay cùng hàm nghiệp vụ tương ứng. Trong lúc code, dùng việc đọc source, rust-analyzer (nếu có), kiểm tra kiểu dữ liệu và rà soát logic để tránh lỗi từ đầu; **không liên tục chạy cargo check, cargo test, cargo build, Docker build, test browser hoặc benchmark sau từng file/tính năng**. Không làm vòng lặp test–sửa–test mang tính thói quen. Các lệnh setup như kiểm tra phiên bản, tải dependency và tạo lockfile không được tính là lượt test ứng dụng.
5. Sau khi code xong tất cả chức năng, chạy **một lượt kiểm tra tổng hợp duy nhất** theo mục 8. Không tự chạy E2E trên tài khoản Cloudflare thật, không tạo/xóa tài nguyên thật để thử. Chủ dự án sẽ tự thực hiện E2E và nghiệm thu nghiệp vụ cuối cùng.
6. Nếu lượt kiểm tra cuối phát hiện lỗi, sửa tập trung tất cả lỗi liên quan rồi chỉ chạy lại lệnh bị lỗi hoặc kiểm tra tối thiểu cần thiết để xác nhận bản sửa. Không chạy lại toàn bộ suite vô lý, không bỏ qua lỗi compile, không sửa test để che lỗi, không tuyên bố PASS nếu chưa có kết quả. Mục tiêu là một lượt nếu code đúng; ngoại lệ chỉ để không bàn giao code đã biết là lỗi.
7. Bàn giao source hoàn chỉnh, hướng dẫn chạy, kết quả kiểm tra thật và các điều kiện môi trường mà chủ dự án cần cung cấp. Không tự triển khai lên Internet, không commit/push nếu không được yêu cầu. Nếu thiếu token/SSH host/browser hoặc môi trường hạn chế, tiếp tục hoàn thiện phần code không phụ thuộc chúng; chỉ hỏi khi thực sự không thể tiến hành an toàn. Không yêu cầu người dùng gửi secret qua chat.

### 0.2. Các quyết định không được tự thay đổi

- Rust + Leptos + Axum, SSR và hydration bằng WebAssembly; một Cargo package, một ứng dụng, một container production, một cổng HTTP của app.
- Không database, không Redis, không Cargo Workspace, không tách service FE/BE, không tự thêm hệ thống tài khoản riêng. Chỉ dùng Cloudflare OAuth 2.0 server-side; token/session trong RAM. Không AUTH_MODE, không tùy chọn API Token thủ công, không Remember me, không lưu refresh token trong cookie hay ổ đĩa.
- Taste Skill là nguồn định hướng thiết kế chính; UI đẹp là yêu cầu bắt buộc, không phải tính năng phụ. Không cắt bỏ khả năng thiết kế của skill chỉ vì đây là dự án cá nhân.
- Toàn bộ CRUD dùng Cloudflare API thật; dữ liệu minh họa chỉ dùng trong unit test hoặc chế độ xem UI dành cho development được phân biệt rõ ràng.
- Không thêm tính năng ngoài phạm vi. Không cần coverage 100%, benchmark lặp lại, bộ E2E tự động hay hạ tầng CI/CD riêng.

## 1. Mục tiêu và phạm vi

Tôi thường xuyên sử dụng Cloudflare Tunnel, Zero Trust Access, DNS và Redirect Rules. Dashboard chính thức mất nhiều thao tác để cấu hình các tài nguyên có liên quan. Tôi muốn một web app riêng để đọc, tạo, chỉnh sửa và quản lý chúng từ cùng một giao diện, đồng thời có terminal SSH tích hợp.

Ứng dụng phải quản lý được tài nguyên đã tồn tại trên Cloudflare, không chỉ những tài nguyên do app tạo. Cloudflare là nguồn dữ liệu chính; mọi thay đổi thành công phải được lưu thật qua API và phản ánh lại trên giao diện. Không yêu cầu database, tài khoản nội bộ hay hệ thống phân quyền doanh nghiệp. Mỗi người kết nối bằng OAuth Cloudflare, chọn account/zone đã được chính họ cấp quyền; tất cả phiên và dữ liệu phải tách biệt. Cùng một source, một cơ chế xác thực cho cá nhân và cộng đồng.

Các chức năng bắt buộc: Tunnel và connector, lệnh cài đặt cloudflared theo OS, published hostname và private routes, Access Applications và Policies, DNS, Single Redirect Rules, Quick Deploy và Web SSH. Browser RDP là tùy chọn: ưu tiên dùng tính năng có sẵn của Cloudflare nếu thuận tiện. Không mở rộng sang monitoring, Docker Manager, SFTP hoặc hệ thống khác khi chưa được yêu cầu.

## 2. Tech stack đã chốt

| Thành phần | Công nghệ |
|---|---|
| Ngôn ngữ | Rust stable |
| Full-stack UI | Leptos + leptos_router + leptos_axum |
| HTTP server và async | Axum + Tokio |
| Rendering | SSR + WebAssembly hydration |
| Styling | Tailwind CSS + CSS tùy chỉnh + Lucide SVG |
| HTTP client | reqwest (tái sử dụng client, TLS phù hợp, ưu tiên rustls nếu tương thích) |
| Models | serde / serde_json |
| Terminal | xterm.js + russh + Axum WebSocket |
| JavaScript interop | wasm-bindgen, web-sys, JS modules khi cần |
| Xác thực | Cloudflare OAuth 2.0 Authorization Code phía server + `oauth2` + `tower-sessions` (MemoryStore) |
| Secret | `secrecy`, `zeroize` cho dữ liệu nhạy cảm do app quản lý; cookie session ID opaque |
| Cấu hình | ENV / `.env` khi development; Docker secrets nếu cần |
| Build | cargo-leptos, wasm-opt nếu có lợi; công cụ build CSS/JS nếu cần |
| Triển khai | Docker Compose, một application container, một port |
| Database | Không sử dụng |

Chọn các phiên bản stable tương thích với nhau từ tài liệu chính thức tại thời điểm triển khai, khóa dependency bằng Cargo.lock. Không buộc dùng phiên bản cũ chỉ vì một UI library. Có thể dùng thư viện nhỏ hỗ trợ design hoặc animation khi cần, nhưng không đổi framework chính. Node.js được phép dùng ở môi trường development/build/test để chạy Taste Skill, Tailwind, bundler và xterm.js; không cần Node.js server ở production.

### 2.1. Setup môi trường và dependency trước khi code

Agent phải thực hiện setup thực tế trong môi trường được cấp quyền, không chỉ đưa ra danh sách lệnh cho người dùng tự chạy. Ưu tiên tận dụng công cụ đã cài; không nâng cấp toàn hệ thống, không xóa thư mục hiện có hoặc thay đổi global config nếu không cần. Nếu dùng Windows, chọn native toolchain phù hợp hoặc WSL đã có; không giả định mọi máy chạy Ubuntu.

**Kiểm tra công cụ** (chạy các lệnh tương ứng với môi trường):

```bash
rustup --version
rustc --version
cargo --version
cargo leptos --version
node --version
npm --version
git --version
docker --version
docker compose version
```

Cài Rust stable qua rustup chính thức nếu chưa có. Trên Linux, đảm bảo có compiler/linker C (ví dụ build-essential), pkg-config, CA certificates, git, curl; chỉ cài thư viện hệ thống bổ sung mà dependency yêu cầu. Trên Windows, đảm bảo MSVC Build Tools hoặc môi trường WSL tương ứng. Node.js LTS/npm chỉ cần cho build assets và công cụ Taste Skill; không đưa Node runtime vào image chạy app. Docker + Compose cần cho lựa chọn triển khai Docker; nếu môi trường agent không có daemon/quyền Docker, vẫn tạo đầy đủ file và build native để kiểm tra, ghi rõ Docker chưa xác minh.

```bash
# Chỉ thực hiện những mục còn thiếu; dùng toolchain được chọn cho project
rustup toolchain install stable
rustup component add rustfmt clippy --toolchain stable
rustup target add wasm32-unknown-unknown --toolchain stable
cargo install cargo-leptos --locked
# Chỉ nếu cần tạo project từ template
cargo install cargo-generate --locked
```

- Kiểm tra `rust-toolchain.toml`, Cargo.toml, Cargo.lock và lockfile JS sẵn có. Nếu repository đã khởi tạo Leptos, sử dụng project hiện tại. Nếu chưa có source, dùng template chính thức `https://github.com/leptos-rs/start-axum` (lệnh `cargo leptos new --git https://github.com/leptos-rs/start-axum`). Nếu template tạo thư mục con, tạo ở vị trí tạm rồi đưa các file cần thiết vào root hiện có; không ghi đè SPEC.md, skill, .git hoặc mã của người dùng, không để nested repository. Template chỉ là cơ sở, bỏ demo không sử dụng.
- Chọn một bộ phiên bản stable tương thích theo Cargo metadata, template và tài liệu hiện hành. Ưu tiên Leptos 0.8 hoặc dòng stable tương thích tại thời điểm thực hiện; các crate Leptos phải cùng dòng phiên bản. Axum/Tokio phải khớp `leptos_axum`, không thêm hai phiên bản Axum khác major nếu tránh được. Ghi phiên bản thực tế vào Cargo.toml/Cargo.lock và tài liệu nếu cần. Dùng toolchain đã chọn cho cả native và WASM; không dùng nightly nếu không có lý do cụ thể.

**Danh sách dependency Rust cần thiết** (chọn feature đúng theo phiên bản đã khóa; không sao chép một Cargo.toml phỏng đoán):

| Phạm vi | Crate và yêu cầu |
|---|---|
| Dùng chung UI/DTO | `leptos`, `leptos_router`, `leptos_meta`, `serde` (derive), `serde_json` |
| Server native (`ssr`) | `leptos_axum`, `axum` (ws), `tokio` (runtime, macros, net, sync, time; process khi cần), `tower-http` (static assets, trace và compression nếu dùng) |
| Cloudflare API (`ssr`) | `reqwest` (JSON, TLS; ưu tiên rustls nếu tương thích), `url` nếu cần chuẩn hóa URL |
| SSH (`ssr`) | `russh` (client, key parsing theo phiên bản), `futures-util` để xử lý stream WebSocket nếu cần |
| Auth/config (`ssr`) | `oauth2` (HTTP adapter tương thích reqwest), `tower-sessions` với MemoryStore, `secrecy`, `zeroize`, `dotenvy` (development), `tracing`, `tracing-subscriber`, `thiserror` nếu cần. Dùng RNG bảo mật từ crate phù hợp nếu cần sinh state/session/CSRF. `jsonwebtoken` chỉ khi sử dụng OIDC ID token cần xác minh. |
| Browser (`hydrate`, WASM) | `wasm-bindgen`, `web-sys` (chỉ Web API thực sự sử dụng), `js-sys` và `wasm-bindgen-futures` nếu cần |
| Unit test | Rust test harness có sẵn, `#[test]` / `#[tokio::test]`; fixture JSON nhỏ; chỉ thêm dev-dependency khi thực sự cần |

Khai báo `ssr` và `hydrate` riêng theo starter chính thức. Crate native như russh, reqwest native, dotenvy và xác thực phải là dependency tùy chọn bật qua `ssr`, hoặc target/feature-gated đúng cách; không kéo chúng vào WASM. Mã browser interop được giới hạn vào target WASM/feature hydrate. Không sử dụng `--all-features` cho app Leptos SSR/hydrate nếu các feature loại trừ nhau. Giữ metadata của cargo-leptos và đường dẫn site root nhất quán trong Cargo.toml, Dockerfile và lệnh chạy.

**Dependency CSS/JS và Taste Skill:**

- Đọc bản Taste Skill local ngay lúc setup; cài các dependency/script cần thiết theo đúng phiên bản đã có. Nếu skill yêu cầu browser tooling, chuẩn bị browser hoặc binary cần thiết từ đầu nếu được phép; không chạy bộ browser check ứng dụng trong lúc code. Không cài lại skill, không sửa file hướng dẫn skill để tránh yêu cầu thiết kế.
- Dùng Tailwind CSS với một quy trình build duy nhất. Có thể dùng tích hợp Tailwind của cargo-leptos nếu phù hợp phiên bản, hoặc Tailwind CLI qua npm (Tailwind v4 dùng `tailwindcss` và `@tailwindcss/cli`). Với CLI tự quản lý, thiết lập CSS input/output, scan `src/**/*.rs` và assets theo cú pháp của phiên bản Tailwind; đảm bảo CSS được đưa vào site assets. Không ghép cấu hình Tailwind v3 với v4. Không xây class động mà scanner không nhận diện được.
- Dùng `@xterm/xterm`, `@xterm/addon-fit`; import stylesheet của xterm.js, bundle ES module cho terminal bằng bundler nhẹ như esbuild nếu cần. Cài thêm thư viện đồ họa/animation đúng theo art direction của Taste Skill, không hạn chế trước danh sách hiệu ứng. Asset production phải được build/copy vào đúng site root, không dựa vào CDN không ổn định.

Ví dụ khi project chưa có package.json và chọn cách build CSS qua npm (điều chỉnh nếu đã có package manager khác):

```bash
npm init -y
npm install @xterm/xterm @xterm/addon-fit
npm install -D tailwindcss @tailwindcss/cli esbuild
```

Không chạy `npm init` nếu package.json đã có. Dùng lockfile của package manager hiện có; khi dùng npm, commit package-lock.json và dùng `npm ci` cho build tái lập. Tạo scripts trong package.json cho CSS/JS thật sự cần thiết, ví dụ `build:assets` nếu chọn quy trình tự quản lý; tích hợp vào Dockerfile/README. Không thêm React/Vite frontend chỉ để bundle vài JS modules.

**Hoàn thành setup:** sau khi đã khai báo dependency theo hợp đồng API và art direction, chạy `cargo fetch` (hoặc `cargo fetch --locked` khi đã có lockfile tương thích) để tải dependency; tạo/cập nhật lockfile hợp lệ. Chuẩn bị `.env.example`, `.gitignore`, biến cấu hình bắt buộc và các thư mục assets. Không tạo secret giả để chạy production. Nếu cargo-leptos tự quản lý wasm-bindgen-cli/wasm-opt, không cài bản CLI không tương thích; nếu cài thủ công, đối chiếu phiên bản crate và tool. Không chạy build/test ứng dụng ở bước setup. Sau khi môi trường sẵn sàng, tiếp tục code toàn bộ ứng dụng mà không chờ duyệt.

## 3. UI/UX — bắt buộc dùng Taste Skill

Taste Skill đã được cài trong dự án: https://github.com/Leonxlnx/taste-skill. Agent phải chủ động tìm và đọc `SKILL.md` của skill đã cài (`design-taste-frontend` hoặc tên tương ứng với bản local), cùng các tài liệu, script và asset liên quan mà skill yêu cầu. Tìm ở thư mục skills của project/agent, kể cả thư mục ẩn. Không tự cài lại, cập nhật hay thay thế skill của người dùng. Nếu không tìm thấy, báo đúng tình trạng, không giả vờ đã sử dụng.

**UI đẹp là yêu cầu sản phẩm, không phải phần phụ.** Dùng skill thực sự để art-direct toàn bộ trải nghiệm: lựa chọn palette, font, spacing, bố cục, hierarchy, visual identity, icon, assets, animation, shader, 3D, micro-interaction, chuyển cảnh và các chi tiết khác. Không áp đặt một theme, màu cam Cloudflare, card layout hay template dashboard có sẵn nếu skill đưa ra hướng tốt hơn. Không loại bỏ hiệu ứng chỉ vì đây là app cá nhân, dùng Rust hoặc cần hiệu năng. Agent được quyền sáng tạo và sử dụng đầy đủ các khả năng thiết kế của skill, bao gồm kỹ thuật đồ họa chạy bằng JavaScript/WebGL nếu phù hợp với hướng thiết kế của skill.

### 3.1. Chuyển thiết kế sang Leptos

- HTML/starter/markup của skill → component Leptos `view!`; CSS, design tokens, font, SVG, ảnh và các asset có thể dùng trực tiếp qua static assets. Giữ nguyên chất lượng thị giác khi chuyển đổi.
- React/Vue/Svelte snippets nếu có → chuyển component, state và lifecycle sang Leptos signals, effects, node refs và event handlers. Không dựng thêm một frontend React hoặc Next.js chỉ để dùng skill.
- JS/Web Animations, shader, canvas, WebGL/3D, scroll effects, xterm.js → dùng JS module hoặc thư viện JS thích hợp, gọi qua wasm-bindgen/web-sys hoặc ES module. Khởi tạo sau khi browser mount/hydration, không truy cập window/document trong SSR. Cleanup listener, timer, WebGL context, terminal instance khi component unmount.
- Nếu skill có workflow/script art direction, dùng trong quá trình thiết kế; gom browser checks của bản đã cài vào lượt kiểm tra cuối tại mục 8. Với phiên bản có `start.mjs`, `effects.mjs`, `moments.mjs`, `consistency.mjs`, `perf.mjs`, `shoot.mjs`, `gate.mjs`, dùng các công cụ phù hợp và đúng cú pháp của bản local. Nếu workflow giả định static landing page, chuyển markup sang Leptos và kiểm tra URL app đang chạy qua HTTP. Các quy tắc hình thức dành riêng cho landing page (hero, footer, mỗi section một màn hình) cần diễn giải theo màn hình quản trị, không phải loại bỏ art direction hay hiệu ứng của skill. Không báo PASS giả nếu checker không tương thích; ghi rõ điểm không áp dụng và kiểm tra tương đương trên dashboard.

### 3.2. Yêu cầu trải nghiệm

Giao diện là một sản phẩm phần mềm được thiết kế có chủ đích, không phải tập hợp trang CRUD mặc định. Art direction nhất quán trên tất cả các màn hình, có dark/light mode được chăm chút và responsive desktop/mobile. Sidebar hoặc navigation dễ truy cập, hỗ trợ chọn zone khi cần. Ưu tiên bảng dữ liệu dễ đọc, form tạo/sửa rõ ràng, panel chi tiết nhanh, tìm kiếm, copy một chạm, feedback khi lưu và lỗi dễ hiểu. Cho phép Taste Skill quyết định cách trình bày cụ thể, không cần sao chép Cloudflare Dashboard.

Mọi UI state đều phải đẹp: loading, empty, error, permission denied, pending, offline, success và destructive confirmation. Hỗ trợ bàn phím, focus rõ ràng, contrast, reduced motion và fallback đồ họa theo khả năng của skill; không làm hiệu ứng mất tác dụng một cách mặc định. Tối ưu tài nguyên bằng lazy loading, nén, cache và quản lý lifecycle, không đánh đổi chất lượng thiết kế bằng việc cấm các kỹ thuật hình ảnh.

Chỉ thực hiện lượt kiểm tra hình ảnh trên trình duyệt ở cuối theo mục 8, sử dụng kích thước desktop/mobile và công cụ do Taste Skill yêu cầu. Đây là đánh giá thị giác và hydration bằng dữ liệu minh họa dành riêng cho development, không phải E2E nghiệp vụ. Không viết hay chạy các vòng lặp browser test cho từng trang trong lúc code. Nếu môi trường không có browser, ghi rõ chưa kiểm tra thị giác thực tế; không tuyên bố UI đã được xác minh. Production không được giả lập thành công API. Không đưa secret vào screenshot hoặc browser tooling.

## 4. Các màn hình và chức năng

Mọi màn hình phải có thao tác thật, dữ liệu phân trang, trạng thái đang tải/lỗi/rỗng, kiểm tra đầu vào ở cả client và server, vô hiệu hóa submit trùng trong lúc request đang chạy. Xác nhận khi xóa hoặc thay đổi có ảnh hưởng lớn; thông báo thành công chỉ sau khi Cloudflare xác nhận. Có trang đăng nhập/Connect with Cloudflare, account selector và Logout/Disconnect; xem mục 6.1. Tên menu gợi ý: Overview, Tunnels, Applications, Policies, DNS, Rules, SSH, Settings. RDP chỉ xuất hiện khi hỗ trợ. Nhãn UI tiếng Anh ngắn gọn là mặc định đề xuất, không bắt buộc i18n; có thể thay bằng tiếng Việt nếu người dùng muốn.

### 4.1. Overview

Hiển thị trạng thái kết nối Cloudflare API, account đang dùng, số tunnel và trạng thái, danh sách ứng dụng/domain, shortcut tạo Tunnel, Application, DNS, Redirect và mở SSH. Dùng dữ liệu thật. Nếu API một module lỗi hoặc thiếu quyền, hiển thị lỗi riêng module đó, không biến cả dashboard thành trắng. Có refresh thủ công; không yêu cầu hệ thống realtime analytics.

### 4.2. Tunnel Manager

- Liệt kê và tìm kiếm tunnel hiện có, gồm tên, ID, trạng thái Cloudflare trả về, loại cấu hình remote/local, connector và thời gian kết nối nếu API cung cấp.
- Tạo remotely-managed tunnel, đặt tên, lấy ID và token từ API; đổi tên, xóa sau xác nhận. Xem connector/replica, trạng thái, thông tin client được API hỗ trợ.
- Token & Install: mở panel chọn Debian/Ubuntu, RHEL/Fedora, Windows, macOS, Docker hoặc Docker Compose; chọn kiến trúc CPU khi cần. Sinh lệnh cài cloudflared, đăng ký service hoặc chạy connector và copy từng lệnh/toàn bộ. Cùng một tunnel token dùng cho các OS/replica của tunnel đó. Token lấy theo yêu cầu, ẩn mặc định; hỗ trợ hiện/copy. Rotate token chỉ khi xác nhận và có API chính thức, cảnh báo các connector cần cập nhật token.
- Lệnh cài đặt phải được kiểm tra theo hướng dẫn Cloudflare tương ứng OS/architecture hiện tại; không tạo link package theo suy đoán. Ví dụ lệnh đã cài cloudflared trên Linux: `sudo cloudflared service install <TUNNEL_TOKEN>`; Docker: `docker run --restart unless-stopped cloudflare/cloudflared:latest tunnel --no-autoupdate run --token <TUNNEL_TOKEN>` (thêm `-d`/tên container nếu tạo service chạy nền). Dùng placeholder khi token chưa được reveal.
- Published routes: danh sách hostname, path (optional), protocol, origin host/IP, port, originRequest. Hỗ trợ HTTP, HTTPS, SSH, RDP, TCP, VNC và các kiểu service được API cho phép. Cho phép thêm/sửa/xóa/reorder, xem raw config khi cần; nâng cao gồm No TLS Verify (mặc định tắt), Origin Server Name, HTTP Host Header và timeout nếu được hỗ trợ.
- Tự động tạo CNAME proxied trỏ tới `<tunnel-id>.cfargotunnel.com` trong zone đúng khi người dùng chọn publish; nếu DNS đã tồn tại, nhận diện đúng record và hỏi trước khi thay đổi record xung đột. Không tự xóa DNS không liên quan.
- Config ingress là danh sách có thứ tự; giữ catch-all cuối danh sách và không phá rule hoặc trường chưa được UI hỗ trợ. Khi sửa remote tunnel: GET config mới nhất, merge thay đổi mục tiêu, PUT toàn bộ config, kiểm tra lại. Không ghi đè cấu hình do dashboard thay đổi mà không cảnh báo nếu phát hiện conflict. Với local-managed tunnel, hiển thị thông tin hỗ trợ và giải thích không chỉnh remote ingress trực tiếp được; không tự migrate.
- Private routes: list/add/edit/delete CIDR và virtual network nếu hỗ trợ; không bắt buộc public DNS cho private network. Hiển thị conflict và các dependency liên quan khi xóa tunnel/route.

### 4.3. Access Applications và Policies

- List, search, detail, create, update, delete Access Applications hiện có. Form self-hosted app gồm name, hostname/path hoặc private destination phù hợp, session duration, identity providers, App Launcher visibility và browser rendering theo giao thức được API hỗ trợ. Cho phép gán reusable policy và chỉnh app-specific policy.
- Policies: list/create/edit/delete reusable policies; hỗ trợ Include / Require / Exclude, thứ tự policy, Allow / Block / Bypass / Service Auth khi hợp lệ với loại application. Tối thiểu hỗ trợ email, email domain, group và service token selector nếu API hỗ trợ. Không ép các loại application khác nhau dùng cùng schema; hiển thị giá trị/rule chưa hỗ trợ ở chế độ đọc hoặc advanced JSON và không làm mất chúng khi cập nhật.
- Lấy identity provider, nhóm và policy có sẵn để người dùng chọn, không bắt nhập UUID thủ công nếu lấy được qua API. Khi sửa policy dùng chung, hiển thị ứng dụng chịu ảnh hưởng nếu có thể truy vấn. Không tạo Allow Everyone mặc định hoặc vô tình bypass xác thực.
- Có nút mở Browser SSH/VNC khi ứng dụng được cấu hình cho browser rendering. RDP browser là tùy chọn, ưu tiên Cloudflare Access App Launcher; theo đúng tài liệu cho private routing, target criteria và Gateway policy nếu loại cấu hình yêu cầu. Không giả định RDP giống SSH ingress và không hứa iframe hoạt động nếu chưa kiểm tra.

### 4.4. DNS Manager

Zone selector từ account đang chọn trong phiên OAuth, chỉ lấy account/zone được phép. List/search/filter, add/edit/delete DNS records; hỗ trợ A, AAAA, CNAME, TXT, MX, SRV, CAA và các field phù hợp từng loại. TTL, proxied/DNS only với loại record hỗ trợ, priority MX, nội dung record và comment nếu API hỗ trợ. Hiển thị tunnel liên kết khi nhận diện CNAME. Tôn trọng phân trang. Khi sửa hoặc xóa record, chỉ tác động record đã chọn, không ghi đè record khác. Sau khi lưu, reload đúng danh sách.

### 4.5. Rules — Single Redirects

Chọn zone, list redirect rules hiện có, create/edit/delete, enable/disable và reorder. Form dễ dùng: tên rule, source hostname hoặc URL/path, destination URL, HTTP status 301/302/307/308 (chỉ code hợp lệ theo Cloudflare), preserve path, preserve query string. Có preview ví dụ URL đầu vào và URL kết quả; hỗ trợ expression nâng cao để không mất khả năng sửa rule phức tạp. Phân biệt static target và dynamic expression. Cảnh báo redirect loop rõ ràng, host nguồn DNS chưa proxied, plan/quota/permission thiếu.

Dùng Rulesets API, phase `http_request_dynamic_redirect`. Nếu phase entrypoint chưa tồn tại, tạo zone entrypoint ruleset hợp lệ; nếu có, dùng API thêm/sửa/xóa rule riêng lẻ và giữ thứ tự/rule khác. Không thay toàn bộ ruleset bằng một rule mới. Bulk Redirects, WAF, Cache Rules không bắt buộc trong công cụ này.

### 4.6. Quick Deploy

Một form kết hợp chọn tunnel (sẵn có hoặc mới), tên service, domain/subdomain, origin host/IP, port, giao thức, Access policy, session duration và browser access nếu có. Preview các tài nguyên sẽ tạo/sửa. Đối với service cần bảo vệ, thiết lập Access policy/app hợp lệ trước khi publish DNS; nếu hostname đã tồn tại, kiểm tra tình trạng trước khi thay đổi. Sau đó cập nhật ingress và DNS theo lựa chọn. Các service public chủ động chọn không yêu cầu Access.

Mỗi lần deploy hiển thị kết quả từng thao tác, trạng thái thật, link hostname, lệnh cài connector nếu tunnel mới, và mở SSH nếu phù hợp. Nếu có lỗi giữa chừng, thông báo bước nào thành công, giữ ID tài nguyên liên quan để người dùng sửa/retry. Chỉ hoàn tác các tài nguyên do thao tác vừa tạo hoặc thay đổi khi có thể làm an toàn; không xóa tài nguyên sẵn có để rollback. Không cần workflow engine hay distributed transaction.

### 4.7. Web SSH — terminal thực sự trong app

Mở terminal từ menu SSH hoặc hostname đã cấu hình. Giao diện xterm.js có input hostname/target, port, username, phương thức password hoặc private key (có passphrase nếu hỗ trợ), connect/disconnect, resize PTY, copy/paste, fullscreen và trạng thái phiên. Có thể có nhiều tab nếu đơn giản; không bắt buộc lưu SSH profile. Không ghi mật khẩu/key/session output vào log hoặc localStorage. Dùng WSS trên production.

Luồng: xterm.js trong browser ↔ Axum WebSocket ↔ russh ↔ SSH server. Kiểm tra session OAuth, Origin và quyền truy cập mục tiêu trước khi mở phiên; username/password/key gửi qua phiên TLS đã xác thực, chỉ giữ trong bộ nhớ cần thiết. Giới hạn phiên, buffer, timeout và cleanup khi đóng socket. Xác minh SSH host key bằng known_hosts hoặc fingerprint pin; lần đầu hiển thị fingerprint và xác nhận qua nguồn đáng tin cậy, không dùng accept-all host key.

**OAuth Access Token quản trị Cloudflare không phải SSH credential và không tự cấp đường mạng tới server.** Hỗ trợ SSH trực tiếp đến LAN/VPN/private route nếu backend có kết nối. Với SSH qua public hostname Cloudflare Access, cần transport hợp lệ, chẳng hạn cloudflared access tcp/ssh hoặc kết nối private network đã được cấp phép; tích hợp theo tài liệu, không kết nối TCP thẳng tới hostname Cloudflare như SSH server thông thường. Nếu cần helper cloudflared, có thể đóng gói helper trong container hoặc dùng kết nối đã có; không bắt buộc thêm service riêng. Chỉ dùng Service Auth/service token cho SSH transport nếu app/policy và flow Cloudflare hỗ trợ, không vô hiệu hóa Access để kết nối. Không thực thi chuỗi shell tùy ý do browser gửi; dùng argument array và kiểm soát target. Cho phép mở browser-rendered SSH của Cloudflare trong tab mới khi transport tích hợp không phù hợp, nhưng không coi link ngoài là hoàn thành Web SSH tích hợp. Ghi rõ đường kết nối được hỗ trợ và lý do nếu môi trường thực tế chưa kiểm thử được.

Khi app có người dùng bên ngoài, không cho phép nhập đích bất kỳ để backend kết nối TCP. Web SSH tích hợp chỉ bật với target được operator cấu hình rõ ràng, gắn với account Cloudflare được cấp quyền trong session và kiểm tra server-side; danh sách mặc định rỗng. Không lấy ingress IP/hostname do người dùng tạo làm chứng cứ rằng họ có quyền truy cập mạng của host. Chặn truy cập loopback, link-local, metadata, mạng nội bộ hoặc đích không được phép; ngoại lệ cho target LAN/VPN cá nhân chỉ khi operator chỉ định đích/IP/port và account cụ thể. Kiểm tra địa chỉ đã resolve, kết nối đúng địa chỉ đã kiểm tra để tránh DNS rebinding; không cho user sửa allowlist. Không dùng credential transport chung của operator cho người ngoài. Với tài nguyên không có đường kết nối tin cậy, nút Open Browser SSH/RDP của Cloudflare là hành vi đúng; không nhận mật khẩu/key cho phiên không thể kết nối. Giữ xterm.js + russh cho các target hợp lệ, không tự xây relay đa tenant hoặc thêm service chỉ để SSH công khai. Đây là giới hạn an toàn của SSH gateway, không phải chế độ đăng nhập thứ hai.

### 4.8. Settings

Hiển thị trạng thái kết nối OAuth, account ID/tên account đang dùng, account/zone có thể chọn, quyền được cấp hoặc còn thiếu theo dữ liệu xác thực và phản hồi thực tế; không hiển thị raw OAuth token. Có Refresh, Logout/Disconnect Cloudflare và liên kết quản lý/thu hồi ủy quyền tại Cloudflare. Khi cần thêm quyền, hướng người dùng kết nối lại qua consent chính thức; không có form nhập API key/token. Không tự quét hay thay đổi cấu hình Cloudflare khi app khởi động. Preference giao diện không nhạy cảm có thể lưu trong localStorage; không lưu dữ liệu tài khoản riêng tư ở đó. Hiển thị chính sách minh bạch: token chỉ trong RAM server, không lưu lâu dài; người vận hành server vẫn có khả năng sử dụng token trong phiên, người dùng có thể tự host và thu hồi quyền. Không tuyên bố app không bao giờ nhận token hoặc rằng OAuth là zero-knowledge.

## 5. Cloudflare API và quản lý dữ liệu

Base URL: `https://api.cloudflare.com/client/v4`. Mọi management API call chạy ở server với `Authorization: Bearer <OAuth access token>` lấy từ session hiện tại. Dùng một reqwest client dùng chung cho connection pool, nhưng tuyệt đối không cấu hình default Authorization header hoặc token/account toàn cục. Gắn header riêng cho từng request sau khi xác thực session. Parse Cloudflare envelope (`success`, `result`, `errors`, `messages`, thông tin pagination khi có), xử lý cả HTTP error và `success=false`. Phân trang đủ, timeout, xử lý 429/Retry-After, không retry mù quáng thao tác POST. Không ghi log header Authorization, tunnel token hoặc secret response.

Bảng endpoint định hướng (agent phải đối chiếu API reference hiện hành và schema từng operation, không suy ra field chưa kiểm chứng):

| Tài nguyên | Endpoint tương đối |
|---|---|
| Account/zone | `/accounts`, `/zones?account.id=...` |
| Tunnel | `/accounts/{account}/cfd_tunnel`, `/{tunnel}` dưới collection |
| Config/token/connectors | `/accounts/{account}/cfd_tunnel/{tunnel}/configurations`, `/token`, `/connections` (đối chiếu operation) |
| Private routes | `/accounts/{account}/teamnet/routes` và operation liên quan |
| Access apps | `/accounts/{account}/access/apps` |
| App policies | `/accounts/{account}/access/apps/{app}/policies` |
| Reusable policies | `/accounts/{account}/access/policies` |
| Infrastructure targets | `/accounts/{account}/infrastructure/targets` (nếu RDP cần) |
| DNS | `/zones/{zone}/dns_records` |
| Redirects | `/zones/{zone}/rulesets/phases/http_request_dynamic_redirect/entrypoint`; `/zones/{zone}/rulesets/{ruleset}/rules` và rule ID |

Dùng OAuth scope theo account/zone người dùng đã cấp quyền. Quyền cần đối chiếu: đọc account/zone; Tunnel Read/Write; Access Apps and Policies Read/Write; Zero Trust/private routes/targets; DNS Read/Write; Single Redirect/Dynamic URL Redirects; đọc identity/group khi cần. Tên trên là nhóm chức năng, không phải literal scope string. Trong setup, đối chiếu API reference và danh sách scope chính thức `GET https://api.cloudflare.com/client/v4/oauth/scopes` (endpoint quản trị cần credential phù hợp của người đăng ký client, không yêu cầu end user cung cấp); lập bảng scope ID/tên thật và endpoint cần quyền tương ứng trong README. Không bịa scope, không yêu cầu Global API Key, quyền tạo API token hay Full Account Access. Chỉ yêu cầu quyền thực sự cần; optional scope bị từ chối hoặc API trả 403 thì hiển thị đúng chức năng không được cấp quyền, không fallback sang token operator. Nếu OAuth chưa hỗ trợ operation nào, ghi rõ blocker, không giả lập thành công hoặc âm thầm đổi cơ chế xác thực. Dữ liệu trực tiếp từ API; nếu cache RAM thì key phải gồm session/authorization + account + zone + resource, xóa khi đổi quyền, mutation, logout/expire; không cache dữ liệu riêng tư dùng chung.

### 5.1. Hợp đồng API và nguyên tắc viết code đúng ngay từ đầu

- Trước khi viết từng hàm API, đối chiếu method, URL, permission, path/query params, request body, response envelope và phân trang theo reference chính thức. Dùng chữ ký hàm đúng phiên bản dependency đã khóa, không bịa method hoặc field. Những API beta/plan-dependent cần thông báo nếu không được hỗ trợ; không coi mọi account đều có cùng khả năng.
- Dùng DTO Serde có kiểu rõ ràng, `Option` đúng với field tùy chọn/null, `rename` theo schema. Khi sửa resource chứa field chưa hỗ trợ, giữ nguyên field đó (ví dụ `serde_json::Value` hoặc `flatten` tại ranh giới cần bảo toàn). Không gửi toàn bộ response chứa field read-only thành request nếu API không cho phép. Tách model đọc và payload ghi khi cần.
- Kiểm tra ID/account/zone thuộc phạm vi được cấp quyền của session hiện tại (không chỉ dựa vào ID browser gửi), hostname/domain/path hợp lệ, port 1–65535, IP/CIDR, URL đích redirect là HTTP(S), field bắt buộc và giá trị hợp lệ của enum theo API. Không dùng input browser để quyết định URL API base hoặc header Authorization. Không tự ý sửa hostname khác zone.
- Hàm mutation phải trả kết quả có kiểu hoặc lỗi có ngữ cảnh, không swallow error. Không `unwrap()`/`expect()` trên input, network response, JSON, credential hoặc thao tác I/O do người dùng điều khiển. Chỉ dùng unwrap trong test hoặc invariant thực sự được bảo đảm. Dùng `Result`, `?` và chuyển lỗi thành thông báo an toàn. Không dùng blocking I/O trực tiếp trong async handler.
- Với Leptos, dùng đúng API signal/resource/action và lifetime của phiên bản đã chọn; tránh clone/state dư thừa, dùng key ổn định cho danh sách, không giữ lock qua `.await` nếu không cần. Không render HTML không tin cậy; không gọi DOM trong SSR, không tạo nội dung SSR/client khác nhau gây hydration mismatch. Server Function phải kiểm tra auth phía server, không tin vào UI hoặc dữ liệu do browser gửi.
- Với Quick Deploy, kiểm tra tài nguyên hiện tại và chỉ thực hiện bước khi điều kiện trước đó hợp lệ. Nếu Access không tạo được, không publish service đã đánh dấu protected. Nếu request timeout sau mutation, làm mới trạng thái để xác định kết quả trước khi retry; không tạo trùng tài nguyên. Các request ghi thật và refresh sau mutation là logic sản phẩm, không phải test trong lúc agent code.
- Với Web SSH, thiết kế protocol nhỏ, rõ ràng giữa browser và Axum: thông điệp điều khiển kết nối/xác thực/resize/disconnect/error, binary frame cho dữ liệu terminal nếu phù hợp. Validate kích thước frame, rows/cols, trạng thái phiên; không nhận lệnh shell tùy ý ở lớp gateway ngoài phiên SSH hợp lệ. Khi browser hoặc SSH đóng kết nối thì đóng cả hai đầu, cleanup task/child process. Kiểm soát target được phép bằng cấu hình hoặc danh sách host được chọn có kiểm tra phía server; không biến app thành proxy tùy ý vào mạng nội bộ.

## 6. Cấu trúc app và bảo mật

Giữ một Cargo package đơn giản, tổ chức tương tự sau (điều chỉnh theo starter Leptos):

```text
cf-manager/
  src/
    main.rs             # Axum native server
    lib.rs              # entry hydration + app exports
    app.rs              # Leptos router/layout
    components/
    pages/
    cloudflare/         # reqwest client + domain functions
    ssh/                # WebSocket + SSH session
    auth.rs
  public/               # assets, JS modules, fonts, Taste assets
  style/                # Tailwind + CSS
  Cargo.toml
  Cargo.lock
  .env.example
  .gitignore
  package.json          # nếu cần build JS/CSS
  package-lock.json     # nếu dùng npm
  Dockerfile
  docker-compose.yml
  README.md
```

`cargo-leptos` build native server với feature `ssr` và client WASM với `hydrate`. Dùng server functions cho CRUD, SSR data fetching, Axum routes cho WebSocket và các nhu cầu HTTP đặc biệt. DTO dùng chung được, nhưng Cloudflare client/credentials, russh, OAuth client, session store và ENV secret phải server-only; kiểm tra artifact WASM không chứa secret. Không cần Cargo workspace hoặc hai ứng dụng độc lập.

ENV bắt buộc (placeholder, không commit giá trị thật):

```dotenv
CF_OAUTH_CLIENT_ID=
CF_OAUTH_CLIENT_SECRET=
CF_OAUTH_REDIRECT_URI=https://manager.example.com/auth/callback
APP_ORIGIN=https://manager.example.com
LEPTOS_SITE_ADDR=0.0.0.0:8080
# Danh sách SSH đích tin cậy do operator cấu hình, ràng buộc account + host/IP + port; mặc định rỗng
SSH_ALLOWED_TARGETS=
SSH_KNOWN_HOSTS=
```

Không có `CF_API_TOKEN`, `CF_ACCOUNT_ID` toàn cục, `CF_ACCESS_TEAM_DOMAIN`, `CF_ACCESS_AUD` hoặc `AUTH_MODE`. Client ID/Secret là thông tin của **ứng dụng OAuth** do người triển khai đăng ký, không phải API key của người dùng. Không đưa Client Secret vào WASM, SSR payload, log hoặc build arg. README hướng dẫn ENV/ Docker secrets, callback chính xác, HTTPS và cấu hình local development theo redirect URI thực sự được Cloudflare chấp nhận. Không đoán rằng HTTP localhost luôn được hỗ trợ; không giảm bảo mật production để chạy dev.

### 6.1. OAuth 2.0 — cơ chế đăng nhập duy nhất

Dùng Cloudflare OAuth Applications (quản trị Cloudflare API), **không phải Cloudflare Zero Trust Access Managed OAuth**. Access vẫn là tài nguyên ứng dụng quản lý, không phải điều kiện để end user đăng nhập CF Manager.

**Setup OAuth client (operator thực hiện theo README, agent không tự tạo tài nguyên thật):** vào Dashboard → Manage Account → OAuth clients → Create client. Chọn Authorization Code, client confidential có client secret, token authentication method khớp cấu hình thư viện (ưu tiên `client_secret_basic` nếu đã đăng ký). Cho phép `refresh_token` và scope protocol `offline_access` theo cấu hình/tài liệu Cloudflare hiện hành để nhận refresh token nếu được cấp. Nếu dùng OIDC để hiển thị danh tính, đăng ký response type/scope phù hợp và xác minh ID token/nonce/issuer/audience/expiry; không mặc định Access Token là JWT hoặc dùng claim chưa kiểm chứng làm danh tính. Không cần hệ thống user riêng; session được tạo từ grant hợp lệ và tài nguyên truy vấn bằng grant đó.

Đăng ký redirect URI chính xác, client name, logo, client URL, scopes và privacy policy. Client mới mặc định private; để người ngoài account đăng ký client có thể ủy quyền, xác minh domain bằng DNS TXT rồi chuyển visibility sang Public (Cloudflare ghi rõ thay đổi này không đảo ngược được). Đây chỉ là cấu hình đăng ký cùng một OAuth client, không phải hai chế độ app. Người dùng chọn account được cấp quyền trên consent screen Cloudflare; account admin có thể hạn chế quyền OAuth công khai. Không thu thập password Cloudflare.

**Endpoints chính thức** (đối chiếu discovery và tài liệu khi triển khai):

| Mục đích | URL |
|---|---|
| Authorization | `https://dash.cloudflare.com/oauth2/auth` |
| Token exchange/refresh | `https://dash.cloudflare.com/oauth2/token` |
| Revoke | `https://dash.cloudflare.com/oauth2/revoke` |
| Discovery nếu dùng OIDC | `https://dash.cloudflare.com/.well-known/openid-configuration` |
| JWKS / UserInfo nếu được cấp scope phù hợp | `https://dash.cloudflare.com/.well-known/jwks.json` / `https://dash.cloudflare.com/oauth2/userinfo` |

**Luồng thực thi:**

1. Trang login đẹp theo Taste Skill, nút Connect with Cloudflare. `GET /auth/login` tạo state ngẫu nhiên mật mã, PKCE S256 (dù confidential client không bắt buộc, dùng nếu provider hỗ trợ), lưu pending state/verifier trong RAM gắn phiên browser, TTL ngắn (10 phút), chuyển hướng đến consent URL chính thức. Dùng `oauth2` theo đúng phiên bản và scopes đã đăng ký. Không nhận URL redirect tùy ý.
2. `GET /auth/callback`: xử lý denied/error, kiểm tra state khớp đúng browser và còn hạn; tiêu thụ state một lần, chống callback replay/login CSRF. Dùng code + redirect URI + client credentials + verifier (nếu đã gửi challenge) đổi token bằng HTTPS server-side. Không log query chứa code/state, không redirect tới URL tùy ý. Token endpoint không thành công thì không tạo session authenticated.
3. Sau token exchange, lấy danh sách account/zone thực sự được cấp qua API hoặc cơ chế chính thức. Tạo session ID mới để chống fixation, lưu token bundle chỉ server-side trong RAM. Trả cookie ID opaque, redirect về dashboard đường dẫn sạch. Nếu chưa có account được cấp, hướng dẫn kết nối lại; không tự chọn account operator.
4. Mỗi SSR route, Server Function, API, mutation và WebSocket phải xác thực session tại server; dùng access token đúng session, kiểm tra account/zone hiện chọn thuộc quyền được cấp. Account selector chỉ chọn account được phép; đổi account xóa dữ liệu cũ trên UI và tách cache. Không tin account ID, zone ID, quyền hoặc user identity gửi từ WASM. Nếu có nhiều tab, yêu cầu mutation mang context account/zone rõ ràng và từ chối context không hợp lệ, tránh thao tác nhầm do đổi account.
5. Trước khi gọi API, kiểm tra expiry theo token response. Nếu sắp hết hạn và có refresh token hợp lệ, refresh server-side; serialize refresh theo session để không dùng đồng thời một refresh token đã rotation. Cập nhật atomically token mới, expiry và refresh token mới nếu provider trả về; giữ refresh token cũ chỉ nếu hợp đồng provider cho phép. Không giữ global lock qua network await. `invalid_grant`/token bị thu hồi hoặc không refresh được do hết quyền: hủy phiên và yêu cầu kết nối lại. Lỗi mạng tạm thời không đồng nghĩa grant bị thu hồi; báo lỗi có thể retry, không gửi token hết hạn. Với 401 có thể refresh một lần theo hợp đồng; không tự replay mutation nếu kết quả ghi chưa rõ. 403 thiếu scope hiển thị lỗi quyền, không refresh loop.
6. `POST /auth/logout` (CSRF protected) đóng session và các SSH socket/task liên quan, xóa cookie, xóa token/pending grant/cache. Gọi endpoint revoke chính thức cho refresh/access token theo hợp đồng Cloudflare; nếu revoke thất bại vẫn phải logout local, thông báo không xác nhận được thu hồi phía Cloudflare và cung cấp link Manage OAuth authorizations. Không logout toàn bộ tài khoản Cloudflare của người dùng trên dịch vụ khác. Logout/expiry không được để request refresh đang chạy phục hồi session đã xóa.

### 6.2. Session trong RAM và bảo mật khi host công khai

- Dùng `tower-sessions` MemoryStore, cookie chỉ mang session ID opaque, sinh bởi RNG bảo mật; secret/token bundle lưu server-side, không serialize vào client. Có thể dùng map RAM nhỏ theo session để giữ secret wrappers và lock refresh; phải dọn cùng lifecycle session, không tạo thêm storage service. Không lưu token/session vào DB, file, Redis, localStorage, sessionStorage hoặc cookie mã hóa. Không có nút Remember me hay tùy chọn xác thực khác.
- Cookie production `HttpOnly`, `Secure`, `SameSite=Lax` để hỗ trợ OAuth top-level GET callback, `Path=/`, không đặt Domain (host-only). Dùng persistent session cookie với Max-Age/Expires phù hợp server TTL để đóng rồi mở lại trình duyệt vẫn vào được. Mặc định đề xuất idle TTL 24 giờ và absolute TTL 7 ngày, hoặc ngắn hơn nếu grant hết hiệu lực; giữ một chính sách chung, không cung cấp lựa chọn cho user. Có cleanup định kỳ cho session/pending state/SSH hết hạn, giới hạn session/TTL và rate limit auth/API để tránh chiếm RAM. Nếu app/container restart thì mọi session mất và phải kết nối lại. Không tuyên bố restart tự thu hồi token tại Cloudflare.
- Dùng `secrecy`/`zeroize` cho secret do app kiểm soát, hạn chế clone, Debug/log/serialize và giải phóng dữ liệu khi hết phiên. Không tuyên bố xóa RAM tuyệt đối; tránh core dump/swap chứa secret ở production hoặc cấu hình host phù hợp. Không ghi OAuth code, token, cookie, Client Secret, Tunnel Token, SSH password/key, terminal output trong log/tracing/error/analytics. Redact cả OAuth URL query và response nhạy cảm.
- Auth middleware + server function guard thực sự; bảo vệ mutation bằng CSRF token gắn session và kiểm tra Origin đúng APP_ORIGIN, không dùng GET để ghi dữ liệu, không CORS wildcard credentials. Callback OAuth là ngoại lệ dùng state/PKCE. WebSocket kiểm tra Origin, cookie, target/account và đóng khi session hết hạn/logout; không dùng token trong query string. Static assets công khai được, SSR/JSON chứa dữ liệu người dùng và reveal token dùng Cache-Control: private, no-store; cấu hình Cloudflare proxy không cache dashboard/API. CSP phù hợp art direction/Taste Skill và WASM, không tắt toàn bộ CSP để xử lý lỗi; không render raw HTML không tin cậy.
- Không có client/session/account singleton chứa credential. Dùng một HTTP connection pool nhưng token theo request; mọi danh sách, cache, Quick Deploy, ID tài nguyên, connector, redirect và SSH session phải tách user. Kiểm tra quan hệ account/zone/resource từ API đúng token, không chỉ tin URL/query. Không chuyển tài nguyên hoặc phản hồi từ user A sang B. Không tạo token quyền cao thay user hoặc dùng OAuth client secret làm Bearer token API.
- Tunnel Token là secret khác OAuth Access Token: chỉ trả về đúng session đã có quyền khi user chủ động reveal/copy; không đưa OAuth Access/Refresh Token xuống trình duyệt trong mọi trường hợp. Không cache Tunnel Token hoặc nhúng nó vào SSR HTML; dùng response no-store, clear state khi đóng panel/logout/đổi account.
- App phải chạy sau HTTPS (Cloudflare Tunnel/reverse proxy phù hợp), origin không public trực tiếp. Cloudflare Access có thể bảo vệ hạ tầng riêng của operator nhưng không bắt buộc người dùng public đăng nhập Access trước OAuth. Không auth bypass production. Fixture UI chỉ trong build development/loopback rõ ràng, tuyệt đối không truy cập API thật hoặc dùng chung session với production.
- Minh bạch với người dùng: OAuth không đòi API key thủ công, token chỉ lưu RAM nhưng server vẫn có quyền hành động trong phạm vi grant. Có link source/self-host khi được công bố và cách thu hồi quyền Cloudflare; không hứa open-source nếu repository chưa public.


## 7. Chạy và hiệu năng

Dùng `cargo leptos watch` cho development và `cargo leptos build --release` cho production (chạy script build assets trước nếu cấu hình yêu cầu). Đây là lệnh chạy ứng dụng được ghi trong README, không phải yêu cầu agent khởi động lại sau từng lần sửa code. Docker multi-stage build gồm native binary và site assets (WASM/JS/CSS); runtime image không chứa toolchain Rust, Node.js hoặc secret build-time. Compose chạy một app container, bind port host vào `127.0.0.1:8080` nếu cloudflared chạy ở host; nếu cloudflared ở container khác, dùng Docker network phù hợp. README giải thích đăng ký OAuth client, chọn scopes, domain verification/public visibility khi host cho người ngoài, cấu hình callback/ENV, session TTL, logout/revoke, HTTPS, chạy/build và cách truy cập SSH an toàn. Không yêu cầu người dùng tạo API Token. Không tự thay đổi tunnel/Access đang bảo vệ chính app khi chưa có xác nhận rõ ràng.

Ưu tiên tốc độ thực tế: native async I/O, HTTP connection reuse, SSR và hydration ổn định, không gọi Cloudflare trùng không cần thiết, asset compression, lazy loading terminal và effect/asset phù hợp, release optimize server tốc độ và WASM kích thước (đo trước khi chọn). Không đặt con số benchmark giả hoặc bắt app hy sinh art direction để đạt một giới hạn dung lượng tùy tiện. Không cần kiến trúc phục vụ hàng nghìn concurrent users.

## 8. Unit test, lượt kiểm tra cuối và bàn giao

### 8.1. Viết unit test song song với code — không chạy liên tục

Đặt test gần hàm nghiệp vụ bằng `#[cfg(test)] mod tests`, hoặc tổ chức test nội bộ tương đương. Ưu tiên các hàm thuần, fixture JSON cục bộ và dependency giả đơn giản khi cần kiểm tra lỗi. Unit test không yêu cầu Internet, OAuth client thật, token thật, SSH server, browser hoặc Docker. Không thêm test framework nặng, bộ integration test diện rộng, E2E Playwright/Cypress hoặc coverage target phần trăm. Các test phải kiểm tra kết quả thật, không chỉ kiểm tra rằng hàm chạy mà không panic.

| Logic cần unit test | Trường hợp tối thiểu |
|---|---|
| Cloudflare client | Giải mã envelope thành công, lỗi HTTP/API, `success=false`, result null/field tùy chọn, pagination và lỗi rate-limit được phân loại đúng. Dùng fixture, không gọi API thật. |
| Tunnel ingress | Thêm/sửa/xóa một rule, giữ thứ tự và catch-all cuối, giữ field chưa hỗ trợ, không ghi đè hostname khác, phát hiện conflict. |
| Lệnh cài đặt | Từng OS được hỗ trợ sinh đúng template, token/placeholder, arch hợp lệ, Docker Compose đúng cấu trúc, không trộn lệnh Linux và Windows. Không thực thi các lệnh cài đặt trong test. |
| Access Apps/Policies | Payload đúng loại app, Allow/Block/Bypass/Service Auth theo schema, Include/Require/Exclude, từ chối thiếu trường bắt buộc, không tự tạo Allow Everyone. |
| DNS | Kiểm tra tên/zone, A/AAAA, CNAME, MX/TTL/proxy theo loại, phát hiện xung đột và không nhầm ID record. |
| Redirect | Escape biểu thức, URL đích hợp lệ, status code, preserve path/query, static/dynamic target và cảnh báo loop rõ ràng. |
| Quick Deploy | Thứ tự bảo vệ trước publish, dừng khi bước bảo vệ thất bại, trả partial failure đúng; retry/rollback không xóa tài nguyên có trước. Có thể dùng stub thao tác thuần để kiểm tra logic. |
| OAuth/session | State sai/hết hạn/replay, consent denied, callback lỗi, session fixation, cookie flags/TTL, thiếu session, CSRF/Origin sai, refresh expiry/rotation/concurrency, invalid_grant, logout/revoke lỗi vẫn xóa local, cleanup; nếu dùng OIDC kiểm tra chữ ký/issuer/audience/expiry/nonce. Dùng fixture/stub cục bộ, không gọi OAuth thật. |
| Cách ly người dùng | Hai session A/B dùng đúng Bearer token/account/zone; từ chối ID thuộc account khác, không dùng chung cache, đổi account không ghi nhầm, logout A không ảnh hưởng B, không phục hồi session đã logout do refresh race. |
| Web SSH | Parse thông điệp, validate target/port/resize, phân biệt control và data, xử lý state bất hợp lệ, host-key mismatch bị từ chối, target không trong allowlist hoặc account không khớp, IP metadata/loopback/DNS rebinding bị chặn; không mở SSH session thật trong unit test. |

Nếu có logic shared dùng cả WASM/native, viết test native cho logic thuần; không cần chạy thêm browser unit test chỉ để tăng coverage. Không trì hoãn viết test đến sau khi code toàn bộ; đặt test cùng nơi triển khai logic, nhưng chỉ chạy khi bước cuối bắt đầu.

### 8.2. Một lượt kiểm tra tổng hợp sau khi code xong

Agent phải hoàn tất toàn bộ source, assets, cấu hình, unit test, README và Dockerfile trước khi bắt đầu kiểm tra. Tổ chức lượt cuối với các lệnh sau, theo đúng manifest thực tế; không chạy cả `cargo check` và build chỉ để kiểm tra trùng lặp:

```bash
# 1. Format source một lần
cargo fmt --all

# 2. Chạy toàn bộ unit test native một lần (single package, ssr feature)
cargo test --locked --no-default-features --features ssr

# 3. Build assets nếu chọn script npm riêng (tên script phải tồn tại)
# npm run build:assets

# 4. Build release cả server native và WASM hydration
cargo leptos build --release
```

- Lệnh ở trên là mẫu cho cấu trúc đã chốt; nếu feature/package của template thực tế khác, chỉnh lệnh tương ứng và ghi README. Nếu dùng Docker multi-stage để thực hiện bước 3–4 thì chạy `docker compose build` **thay thế** build release local (Dockerfile phải thực sự build cả native và WASM), không build release hai lần chỉ để có hai kết quả giống nhau. Có thể chạy `docker compose config --quiet` một lần để kiểm tra cú pháp nếu Docker Compose sẵn có, không cần tạo thêm container chỉ để test.
- `cargo test` đã biên dịch native test target; release build kiểm tra native/WASM và assets. Không chạy thêm `cargo check`, Clippy toàn project, test riêng mỗi module hoặc test coverage như một yêu cầu bắt buộc. Nếu môi trường có chẩn đoán IDE sẵn, dùng trong lúc viết code mà không tạo vòng lặp build thủ công.
- Trong **cùng lượt cuối**, nếu có browser và có thể phục vụ bản app/preview cục bộ an toàn, dùng bộ kiểm tra thị giác do Taste Skill bản local yêu cầu (gộp một lượt các màn hình/kích thước cần thiết). Kiểm tra layout, font, responsive, animation, hydration, lỗi console và sự nhất quán; dùng fixture development, không bấm thao tác CRUD thật và không tự thực hiện E2E. Nếu chọn release build mà fixture chỉ có trong debug, dùng preview tách biệt theo khả năng skill; không bật auth bypass trong release để chụp ảnh. Không cần build thêm bản ứng dụng chỉ để lặp lại kiểm tra giao diện nếu môi trường không hỗ trợ, ghi rõ giới hạn. Nếu phát hiện lỗi cụ thể, sửa và chỉ xác nhận lại phần bị ảnh hưởng.
- Kiểm tra secret boundary bằng rà soát source/feature và artifact nếu khả thi; không tìm kiếm/ghi ra token thật trong output. Không chạy test API thật, không tạo tunnel thử, không xoay token, không SSH vào server của người dùng, không gửi request mutation ra Cloudflare để thử.
- Nếu lệnh thất bại, giữ nguyên báo lỗi, sửa đúng nguyên nhân, chạy lại lệnh cần thiết một cách có mục tiêu. Không bỏ test hoặc dùng mock production để ép build/test xanh. Nếu thiếu quyền cài công cụ hoặc dependency không tải được, ghi nguyên nhân và lệnh chưa thực hiện; không báo PASS giả. Đây là giới hạn thực tế của môi trường, không phải lý do để bỏ phần source có thể hoàn thành.

### 8.3. Tiêu chí nghiệm thu của agent (không thay thế E2E của người dùng)

- [ ] Source đầy đủ, không nút giả, không TODO bỏ trống chức năng bắt buộc, không demo thay cho dữ liệu thật. RDP là tùy chọn, không chặn bàn giao.
- [ ] Một project Rust, native SSR và WASM hydrate, assets được build đúng, không Node runtime/database production; Dockerfile + Compose + README chạy được theo cấu hình đã tài liệu hóa.
- [ ] Taste Skill local được áp dụng thật sự; UI hoàn chỉnh desktop/mobile, hiệu ứng được giữ theo art direction; báo riêng nếu chưa có điều kiện kiểm tra thị giác.
- [ ] Tunnel/connector/token/install commands, published/private routes, Applications/Policies, DNS, Redirects và Quick Deploy có triển khai API đúng schema, validation, error handling, bảo toàn cấu hình cũ. Không cần gọi API thật để đánh dấu phần code đã triển khai.
- [ ] OAuth Authorization Code hoạt động về mặt triển khai, session RAM/cookie/refresh/revoke đầy đủ, cách ly user/account, không API key form, không fallback token toàn cục; README có hướng dẫn đăng ký OAuth client, scope và giới hạn quyền.
- [ ] Web SSH terminal tích hợp thực sự, transport phù hợp, xác thực và host-key verification, resize và cleanup; ghi rõ điều kiện kết nối trực tiếp/private network/Cloudflare transport để người dùng tự kiểm thử.
- [ ] Unit test đã viết đầy đủ cho các logic trọng tâm và chạy lượt cuối với kết quả thật. Build đã kiểm tra cả native và WASM. Không đánh đồng build/test pass với E2E pass.
- [ ] `.env.example`, `.gitignore`, README, lockfile, Dockerfile, Compose và script assets (nếu dùng) đầy đủ. Secret không nằm trong source, WASM, SSR payload hay log; không có auth bypass production.

### 8.4. E2E thực tế — chủ dự án tự thực hiện

Agent **không** tự chạy các kịch bản dưới đây. README cần có hướng dẫn ngắn để chủ dự án thực hiện trên account/test hostname/host SSH do mình chọn:

1. Đăng ký OAuth client, điền ENV, mở app và cấp quyền qua Cloudflare. Xác nhận đọc account/zone và tài nguyên đã có; kiểm tra từ chối consent, chọn account, đóng/mở trình duyệt, refresh nếu hết hạn, logout/revoke và restart phải đăng nhập lại. Dùng hai tài khoản/session riêng để kiểm tra không lẫn tài nguyên/token, thử scope thiếu và account không được phép. Chủ dự án tự chạy E2E này, agent không chạy.
2. Tạo một tunnel thử, xem token và copy lệnh đúng hệ điều hành, cài cloudflared trên máy thử; xem trạng thái connector. Thêm/sửa published hostname và private route, đối chiếu dashboard Cloudflare.
3. Tạo Application/Policy, kiểm tra người được phép và người không được phép, xác nhận Quick Deploy không public nhầm service cần bảo vệ.
4. Tạo/sửa/xóa DNS record thử và Redirect Rule, mở URL thực tế để xác nhận status/đường dẫn/query. Dọn chỉ tài nguyên thử do mình tạo.
5. SSH vào host đã cấp phép, kiểm tra terminal, resize, xác thực, disconnect; thử RDP nếu app có tính năng này. Kiểm tra UI trên desktop/mobile và dark/light mode.

### 8.5. Báo cáo bàn giao cuối cùng

Trả lời ngắn gọn bằng tiếng Việt, nêu: tính năng đã hoàn thiện, cách dùng Taste Skill, lệnh setup/chạy Docker hoặc native, biến môi trường cần điền, kết quả unit test/build và kiểm tra thị giác thực tế, vấn đề còn lại nếu có. Ghi rõ E2E OAuth/Cloudflare/SSH/RDP **chưa chạy, dành cho chủ dự án**. Không tuyên bố không còn bug hoặc đã kiểm thử production nếu chưa làm. Không đưa ra roadmap/phases tiếp theo nếu không được hỏi.

## 9. Tài liệu tham khảo chính thức

- Taste Skill: https://github.com/Leonxlnx/taste-skill (bản local là nguồn hướng dẫn thiết kế chính).
- Leptos: https://book.leptos.dev/ ; JS interop: https://book.leptos.dev/web_sys.html
- cargo-leptos: https://github.com/leptos-rs/cargo-leptos
- Cloudflare API: https://developers.cloudflare.com/api/
- OAuth overview: https://developers.cloudflare.com/fundamentals/oauth/
- Đăng ký OAuth client và scope: https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/
- OAuth endpoints: https://developers.cloudflare.com/fundamentals/oauth/integrate-with-cloudflare/
- Consent và thu hồi: https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/
- OAuth client API (refresh_token, offline_access): https://developers.cloudflare.com/api/resources/iam/subresources/oauth_clients/methods/create/
- Rust OAuth/session: https://docs.rs/oauth2/ ; https://docs.rs/tower-sessions/ ; https://docs.rs/secrecy/ ; https://docs.rs/zeroize/
- Tunnel API guide: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/get-started/create-remote-tunnel-api/
- Tunnel token: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/configure-tunnels/remote-tunnel-permissions/
- Browser rendering: https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/
- Browser RDP: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-browser/
- Redirect API: https://developers.cloudflare.com/rules/url-forwarding/single-redirects/create-api/
- Ruleset add rule: https://developers.cloudflare.com/ruleset-engine/rulesets-api/add-rule/
- xterm.js: https://xtermjs.org/ ; russh: https://docs.rs/russh/

- Template Leptos + Axum: https://github.com/leptos-rs/start-axum
- Rust toolchain: https://rustup.rs/ ; https://doc.rust-lang.org/book/
- Leptos setup: https://book.leptos.dev/getting_started/index.html
- Leptos hydration: https://book.leptos.dev/ssr/24_hydration_bugs.html
- xterm.js npm: https://xtermjs.org/docs/guides/download/ ; addon: https://xtermjs.org/docs/guides/using-addons/
- Tailwind CLI: https://tailwindcss.com/docs/installation/tailwind-cli
- Taste Skill upstream: https://github.com/Leonxlnx/taste-skill/blob/main/skills/taste-skill/SKILL.md (đối chiếu; bản local được ưu tiên).

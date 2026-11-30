# FlareArc — Remote Access Specification

**Đặc tả triển khai bổ sung | v1.0 | 29/11/2026**

## 1. Mục tiêu và phạm vi

Xây dựng Remote Access thành module độc lập tại `/remote-access`, có mục riêng trên Sidebar. Đây là một trình cấu hình truy cập máy tính từ xa dành cho cả người chưa từng sử dụng Cloudflare. Người dùng chọn máy Windows, Linux hoặc macOS đã cài dịch vụ remote; FlareArc tự điều phối các tài nguyên Cloudflare cần thiết và cung cấp cách kết nối ngay trong một màn hình.

Không buộc người dùng hiểu Tunnel ID, CIDR, Target, VNET, DNS, Access Application, Access Policy hay Gateway Rule. Không bắt chuyển qua các module khác để hoàn thành thao tác thông thường. Không thay thế hoặc thay đổi hành vi Quick Deploy, Web SSH, Tunnels, DNS, Applications, Policies hay Rules hiện có.

Phạm vi bắt buộc: danh sách thiết bị, thêm thiết bị, lựa chọn nhiều phương thức remote, cấu hình tự động, hướng dẫn cài connector nếu thiếu, kết nối, chẩn đoán, sửa cấu hình, quản lý quyền, tiếp tục triển khai bị lỗi, nhập/nhận diện cấu hình có sẵn và gỡ cấu hình an toàn. Triển khai trong một lượt, không chia phase. Không bổ sung Guacamole, RDP/VNC proxy riêng, agent trên máy đích, WARP enrollment tự động, database, Redis, CLI hay MCP.

## 2. Nền tảng hiện tại và nguyên tắc tích hợp

Đọc [SPEC-EXTENSIONS](SPEC-EXTENSIONS.md), [README](../../README.md), `Cargo.toml`, source code và Taste Skill cài trong repository trước khi sửa. Bản tham chiếu GitHub tại thời điểm viết đặc tả: commit `d1511497890a625d7b4a2d55a93e21fd5364b40b` trên main; đây chỉ là căn cứ phân tích, không phải yêu cầu checkout. Working tree thực tế của người dùng là căn cứ triển khai.

Giữ Rust + Leptos 0.8 + Axum + Tokio, SSR/WASM hydration, Tailwind, OAuth 2.0 và RAM-only sessions. Cloudflare là nguồn dữ liệu bền vững; không lưu token, mật khẩu, private key hoặc trạng thái thiết bị lâu dài trên server. Không thêm cơ chế đăng nhập API token. Không thay đổi CI/CD, Docker, release profile hoặc các chức năng không liên quan.

Tận dụng `src/api.rs`, `src/model.rs`, `src/server/guard.rs`, `src/server/cf/`, `src/server/ops/{tunnels,access,dns,preflight,diagnose}.rs`, `src/logic/{install,ingress,validate,zonematch,deploy}.rs`, hệ thống component và `src/i18n/`. Tái sử dụng client Cloudflare và guard hiện tại, không gọi Cloudflare API trực tiếp từ WASM. Các module mới có thể đặt tại `src/pages/remote_access.rs`, `src/logic/remote_access.rs`, `src/server/ops/remote_access.rs`, `src/server/ops/targets.rs`, `src/server/ops/gateway.rs` và locale en/vi tương ứng; đây là gợi ý, điều chỉnh theo working tree để tránh abstraction dư thừa. Không nhân bản logic cũ. Nếu mở rộng model Access để đọc Browser RDP, giữ nguyên các trường không nhận diện và tuyệt đối không cho màn hình Applications cũ ghi đè nhầm type/payload.

## 3. UX: một form, ít dữ liệu nhất

### 3.1. Danh sách thiết bị

Sidebar: Remote Access / Truy cập từ xa. Màn hình gồm Add device, Import existing, search/filter và device cards/list responsive. Mỗi thiết bị có tên, OS (nếu biết), phương thức kết nối, hostname, trạng thái cấu hình, tunnel, nút Connect, Manage, Diagnose và Remove. Không hiển thị IP hoặc credential ở nơi công khai; toàn bộ màn hình yêu cầu session được cấp account. Hiển thị rõ cấu hình được tạo bởi FlareArc, cấu hình có sẵn được nhận diện và cấu hình không đủ dữ liệu để nhóm. Không dùng trạng thái Tunnel healthy làm bằng chứng máy remote online.

### 3.2. Add device

Form một trang, progressive disclosure, không wizard bắt bấm Next nhiều lần. Các trường bắt buộc trong trường hợp điển hình:

- Tên thiết bị (ví dụ Home PC); sinh slug DNS hợp lệ, hiển thị trước hostname.
- Hệ điều hành: Windows / Linux / macOS; mặc định không đoán hệ điều hành máy đích từ trình duyệt.
- Cách kết nối: ưu tiên browser nếu hỗ trợ; nhiều lựa chọn trong cùng form.
- Địa chỉ máy từ góc nhìn connector: IP LAN hoặc hostname nội bộ; với Browser RDP bắt buộc IP thực hợp lệ, không dùng localhost. Nếu connector chạy cùng máy và chỉ dùng published route, cho chọn Same machine để dùng localhost. Không suy diễn IP từ IP của trình duyệt. Có hướng dẫn lấy IP ngắn gọn theo OS.
- Email được phép truy cập, tối thiểu một email xác định. Có thể điền sẵn email chủ tài khoản nếu API xác thực thực sự trả email người dùng; chỉ là đề xuất có thể sửa, không lấy email người khác hoặc suy đoán từ account name. Người dùng xác nhận danh sách email trước deploy.

Account lấy từ context hiện tại. Domain tự chọn nếu chỉ có một zone active đủ điều kiện; nhiều zone thì chọn một lần hoặc dùng zone đang được chọn rõ ràng. Tunnel: nếu có tuyến chính xác phù hợp đã biết, đề xuất reuse; nếu không có tunnel thì đề xuất tạo mới; nếu có một hoặc nhiều tunnel nhưng chưa biết khả năng tới origin, người dùng xác nhận connector nằm cùng máy hoặc cùng mạng và chọn tunnel. Không tự kết luận connector tới được IP chỉ vì healthy. Tái sử dụng cùng tunnel cho nhiều phương thức. Nếu chưa có connector, tạo tunnel rồi hiển thị lệnh cài; không chặn việc lưu cấu hình vì chưa connected.

Advanced thu gọn: zone, tunnel, origin/port riêng từng giao thức, hostname riêng, VNET, session duration (mặc định 24h), IdP, chính sách clipboard/file RDP, client local port. Port mặc định SSH 22, RDP 3389, VNC 5900. Hiển thị các giá trị tự sinh và cho sửa khi cần. Không yêu cầu nhập ID thô, không hỏi thông tin đã có. Với nhiều phương thức cùng thiết bị, dùng chung danh sách email mặc định nhưng cho phép tùy chỉnh quyền theo từng phương thức nếu cần.

Nút Deploy duy nhất: tự chạy preflight chỉ đọc, hiện tóm tắt tài nguyên mới/reuse và thay đổi có ảnh hưởng, yêu cầu xác nhận khi cần (Gateway cấp account, conflict, delete, quyền rộng hơn). Không bắt người dùng xác nhận từng API call bình thường. Không tạo tài nguyên khi chỉ nhập form hoặc preview. Có nút xem chi tiết kỹ thuật thu gọn.

### 3.3. Preset theo OS

| OS | Đề xuất mặc định | Lựa chọn bổ sung |
|---|---|---|
| Windows | Browser RDP | Native RDP, Browser SSH, Native SSH; VNC nếu đã có server tương thích |
| Linux | Browser SSH | Native SSH, Native RDP (GNOME Remote Login/XRDP), Browser VNC, Native VNC |
| macOS | Browser SSH hoặc Native SSH | Native VNC; Browser VNC nếu đã bật cơ chế xác thực VNC tương thích |

Không mặc định Browser RDP cho Linux/macOS: Cloudflare công bố hỗ trợ Windows RDP có TLS. Linux GNOME RDP dùng native client. SSH trên Windows phải có OpenSSH Server. Windows Home thường không hỗ trợ RDP host tích hợp; hướng dẫn kiểm tra edition và tính năng đã bật. macOS Screen Sharing không mặc nhiên tương thích mọi VNC client; hiển thị yêu cầu cấu hình và trạng thái chưa xác minh. Browser SSH/VNC có giới hạn về username tương ứng email prefix theo tài liệu Cloudflare; giải thích và cho chọn native nếu không phù hợp. Không hứa OS nào cũng hỗ trợ mọi phương thức.

### 3.4. Naming mặc định

Ví dụ tên `Home PC`, zone `example.com`: `rdp-home-pc.example.com` (browser), `rdp-client-home-pc.example.com` (native), `ssh-home-pc.example.com`, `ssh-client-home-pc.example.com`, `vnc-home-pc.example.com`, `vnc-client-home-pc.example.com`. Dùng hostname riêng cho browser/native khi bật đồng thời để tránh xung đột kiểu Access application và routing; không tạo hai application cùng hostname. Có thể tái sử dụng một hostname SSH/VNC cho hai cách nếu docs và cấu hình thật xác nhận tương thích, nhưng mặc định tách rõ. Validate label, IDN, độ dài DNS và zone/account. Tự phát hiện zone bằng module hiện tại. Trùng hostname không ghi đè; đề xuất tên khác hoặc nhập cấu hình đã có. Target hostname phải duy nhất theo thiết bị trong account, không chỉ dựa tên hiển thị; vì criteria có thể match mọi target trùng tên, phải kiểm tra toàn bộ danh sách có quyền đọc. Dùng suffix ngắn ổn định nếu cần và ghi rõ trong preview.

## 4. Ma trận tài nguyên và các luồng triển khai

| Tài nguyên | Browser RDP | Native RDP | Browser SSH/VNC | Native SSH/VNC |
|---|---|---|---|---|
| Remotely managed Tunnel | Có | Có | Có | Có |
| Published ingress | Không cần | Có | Có | Có |
| Private CIDR + VNET | Có | Không cần | Không cần | Không cần |
| Infrastructure Target | Có | Không cần | Không cần | Không cần |
| Access Application + email policy | Có | Có | Có | Có |
| Proxied DNS | RDP proxy placeholder | CNAME tunnel | CNAME tunnel | CNAME tunnel |
| Gateway network policy | Kiểm tra, cấu hình khi cần và có xác nhận | Không mặc định | Không mặc định | Không mặc định |

Không tạo tài nguyên không cần thiết. Không dùng Browser RDP như published RDP route, không tạo Private CIDR cho native chỉ vì giao thức là RDP. Không dùng Single Redirect Rules để thay thế Gateway network policy.

### 4.1. Windows Browser RDP

Tham khảo [CF-RDP-BROWSER], [CF-TARGETS], [CF-APPS], [CF-GATEWAY].

1. Kiểm tra zone active, TLS, Zero Trust team/account, IDP, scope, RDP IP/port, tunnel và VNET. Không cho loopback làm private target. Chỉ sử dụng IP family được toàn bộ chuỗi API và browser RDP hỗ trợ; nếu chưa xác minh IPv6, yêu cầu IPv4, không giả lập.
2. Tạo/reuse remotely managed tunnel. Chọn VNET hiện có phù hợp, hoặc default bằng `is_default_network`; không tự tạo VNET nếu không cần. Kiểm tra route covering IP trong cùng VNET, tunnel tương ứng, longest-prefix routing và xung đột. Reuse route đúng; nếu chưa có thì tạo host route nhỏ nhất `/32` (hoặc `/128` khi thực sự hỗ trợ), không public cả subnet. Không sửa route rộng đã có hay chuyển route sang tunnel khác âm thầm. Kiểm tra các quyền truy cập mạng hiện có trước khi mở private route; nếu không xác định được tác động, yêu cầu xác nhận/khắc phục chứ không coi là đã bảo vệ toàn bộ private network.
3. Tạo/reuse Infrastructure Target qua `/accounts/{account_id}/infrastructure/targets`. Target gắn đúng IP và VNET; cặp IP/VNET không thể dùng lại ở target khác. Nếu target đã có, chỉ reuse khi scope của ứng dụng không mở rộng sang thiết bị khác. Không đổi tên target dùng chung.
4. Tạo policy Allow email rõ ràng và Browser RDP application theo đúng `BrowserRDPApplication` schema (domain, target_criteria, protocol/port/selector, type và các trường liên quan được xác minh). Không truyền `rdp` tùy tiện vào model Access cũ. Xác nhận tiêu chí chỉ match target mong muốn, policy đã gắn đúng application, chỉ Allow/Block, không Bypass/Service Auth. Không tạo app mở rộng sang mọi target. Browser RDP không bật xác thực Cloudflare One Client. App Launcher bật khi phù hợp; không tự mở quyền App Launcher toàn account. Clipboard/file transfer giữ mặc định an toàn, chỉ bật khi user chọn.
5. Tạo DNS proxied chuyên biệt: mặc định A `240.0.0.0` theo tài liệu Browser RDP; đây là placeholder của cơ chế proxy, không phải IP máy đích. Không tạo CNAME tunnel như Quick Deploy. Tái sử dụng record có sẵn chỉ khi xác định đúng mục đích và không xung đột. Ưu tiên tạo Access/policy trước DNS; nếu API thật yêu cầu DNS trước, chỉ cho placeholder an toàn không trỏ origin, rồi xác minh app trước khi báo ready.
6. Kiểm tra Gateway policy và precedence. Cloudflare khuyến nghị Network Allow cho Access Infrastructure Target is Present, có thể ảnh hưởng cả SSH infrastructure; đọc rules và setting enforce client session duration, không tạo trùng. Chỉ tạo rule cần thiết khi user xem phạm vi cấp account và xác nhận rõ. Không thêm Allow IP rộng, không xóa/reorder firewall hiện có âm thầm. Dùng selector/expression và API fields đã kiểm chứng, không đoán. Nếu cần thay đổi precedence, hiển thị vị trí cụ thể, tác động và yêu cầu xác nhận; nếu không đủ quyền, hướng dẫn Dashboard và đánh dấu chưa hoàn tất bước tương ứng. Rule Gateway không thay thế Access policy.
7. Read-back toàn bộ cấu hình và cung cấp URL `https://<app-domain>/rdp/<vnet-id>/<target-ip>/<port>` với encoding hợp lệ và VNET ID thực tế. Có nút Open browser RDP, copy URL và App Launcher nếu lấy được team domain. Không tự tạo iframe hoặc proxy traffic. User xác thực Cloudflare Access rồi dùng Windows credentials trên giao diện Cloudflare. Không nhập Windows password vào FlareArc.

### 4.2. Native RDP — Windows và Linux GNOME/XRDP

1. Chọn/create tunnel và origin nhìn từ connector: `rdp://localhost:3389` nếu cùng máy, hoặc `rdp://192.168.1.100:3389` nếu cùng mạng; port tùy chỉnh.
2. Tạo/reuse self-hosted Access application với hostname riêng và email Allow policy; browser rendering tắt. Xác minh bảo vệ trước khi thêm ingress/DNS. Không reuse policy rộng hơn danh sách được phép nếu người dùng chưa xác nhận.
3. Thêm ingress bằng logic hiện có, bảo toàn catch-all, cấu hình khác, kiểm tra version/concurrency. DNS CNAME proxied `<tunnel-id>.cfargotunnel.com`, giữ TTL phù hợp. Không cần Private CIDR, Target, Gateway rule.
4. Read-back rồi hiển thị hướng dẫn client: cài cloudflared nếu thiếu; chạy `cloudflared access rdp --hostname rdp-client-home-pc.example.com --url rdp://localhost:3390` (hostname thực, local port mặc định 3390 để tránh xung đột 3389; cho đổi port); giữ terminal chạy; mở `mstsc` hoặc RDP client tương thích và nhập `localhost:3390`. Đăng nhập Access và credential máy đích riêng. Không bind 0.0.0.0. Không tự thực thi lệnh trên máy client.

### 4.3. SSH browser/native

Dùng published ingress `ssh://<origin>:<port>`, CNAME tunnel và Access policy trước publication. Browser: dùng type/rendering theo schema hiện hành và docs [CF-SSH-BROWSER], không giả lập terminal; mở `https://<hostname>` do Cloudflare cung cấp. Native: self-hosted app với rendering tắt, cung cấp SSH config `Host <hostname>` và `ProxyCommand cloudflared access ssh --hostname %h` (đường dẫn executable phù hợp OS), sau đó `ssh <username>@<hostname>`. Username chỉ là tham số tùy chọn để sinh hướng dẫn, không lưu credential; nếu chưa có dùng placeholder được chú thích. Giải thích browser username/email prefix. Không nới allowlist hay thay đổi Web SSH gateway sẵn có; OAuth quản trị không cấp quyền đăng nhập OS.

### 4.4. VNC browser/native

Dùng published ingress `vnc://<origin>:<port>` theo [CF-VNC-BROWSER] và [CF-PROTOCOLS]; tạo Access policy/application trước publication, CNAME tunnel. Browser dùng cấu hình rendering VNC đã được xác minh và mở hostname HTTPS. Native dùng self-hosted app không browser rendering; cung cấp `cloudflared access tcp --hostname vnc-client-home-pc.example.com --url localhost:5901` với hostname/port thực, rồi kết nối VNC client tới loopback port theo cú pháp từng client. Kiểm tra service protocol và hỗ trợ client-side cloudflared thực tế; nếu phiên bản yêu cầu ingress `tcp://` cho native VNC, dùng đúng contract, không bịa command. VNC password/credential chỉ nhập ở client hoặc Cloudflare renderer. Giải thích tính tương thích macOS và VNC authentication. Không nhầm VNC với VLC media player.

## 5. Connector và hướng dẫn máy đích

Máy đích đã có RDP/SSH/VNC thì không cài lại, không sửa OS. Nếu chưa có connector, dùng Installation Generator hiện có, chọn OS/CPU của máy chạy connector (có thể khác máy đích), lấy token theo nút Reveal/Copy có guard hiện tại, không đưa token vào SSR, log hoặc cache. Lệnh cài/run service theo OS chính xác, không chạy trên backend. Cho phép copy lệnh và xem connector status/recheck. Không khởi tạo tunnel mới khi tunnel cũ phù hợp đã được chọn.

Hướng dẫn ngắn, chỉ xuất hiện khi cần:
- Windows: Settings > System > Remote Desktop; kiểm tra edition, dịch vụ, TLS cho browser RDP; SSH bật OpenSSH Server nếu cần. Dùng firewall giới hạn phạm vi cần thiết, không mở router port.
- Ubuntu/Linux: GNOME Remote Login hoặc XRDP đã cài; kiểm tra port đang nghe, phân biệt system Remote Login với desktop sharing. GNOME có thể dùng `sudo grdctl --system status`, `sudo ss -lntp | grep ':3389'` nếu port mặc định. Không tự disable/mask XRDP hoặc sửa firewall; chỉ đề xuất khắc phục đúng xung đột và có user thực hiện. SSH/VNC tùy distro/service.
- macOS: System Settings > General > Sharing > Remote Login / Screen Sharing; giới hạn người được phép, lưu ý VNC tương thích và tài khoản. Không tự bật dịch vụ hoặc yêu cầu tắt bảo mật OS.

Nếu connector chưa connected, UI ghi `Configured — waiting for connector`. Khi online vẫn ghi `Tunnel connected — remote service not verified` nếu chưa xác minh thực tế. Người dùng bấm Connect để kiểm tra E2E.

## 6. Backend orchestration và tính nhất quán

### 6.1. Model

Thiết kế model Rust typed cho `RemoteAccessInput`, OS, method, origin, `RemoteAccessPlan`, `PlannedResource`, `RemoteAccessReport`, `RemoteDevice`, `RemoteMethodStatus`. Tên chỉ gợi ý. Plan chứa account/zone/tunnel/VNET ID hợp lệ, cấu hình normalized, các action create/reuse/conflict/skip/manual, rủi ro, fingerprint cấu hình và resource IDs khi đã có. Không chứa token hoặc OS password. Dùng enum machine-readable, dịch UI qua i18n, không dùng text hiển thị để điều khiển logic.

### 6.2. Server functions

Cung cấp API nội bộ theo convention Leptos hiện có: list/discover devices, preview/preflight, deploy/resume, import/inspect, edit, diagnose, remove preview/execute. Mỗi call kiểm tra session, CSRF, Origin, account grant, zone ownership như các module cũ. Server tự dựng lại plan từ input và live API; không tin plan/ID từ client, không chấp nhận endpoint hoặc payload Cloudflare tùy ý. Tạo tài nguyên qua client dùng chung; đầy đủ pagination, timeout, xử lý envelope, 401/403/429 và lỗi Cloudflare. Không dùng mock làm tính năng chính.

### 6.3. Preflight và xử lý xung đột

Kiểm tra account/zone, quyền, Zero Trust/IdP, target, route, VNET, ingress, DNS, Access app/policy, Gateway và giới hạn plan tùy method. Không tạo thử tài nguyên để test quyền. Phân biệt read-only, missing, write-not-verified, conflict, unavailable. Scope không rõ không được coi là có quyền ghi. Nếu không đọc được tài nguyên cần kiểm tra an toàn, chặn thao tác ghi phụ thuộc đó; không bỏ qua vì muốn deploy nhanh. Không dùng wildcard/bypass để né lỗi quyền. Phát hiện exact/wildcard/path Access coverage, route overlap và policy/target selector rộng; nếu không chứng minh được cấu hình bảo vệ đúng, yêu cầu giải quyết conflict thay vì ghi đè. Kiểm tra zone SSL/TLS active khi có thể, không tự đổi setting toàn zone.

### 6.4. Deploy, resume và cleanup

Một thao tác Deploy điều phối tuần tự theo dependency, các lần đọc độc lập có thể chạy song song có giới hạn. Khóa hợp lý theo account + hostname/tunnel khi mutate (RAM), ngăn double click, tránh lost update ingress; đọc lại ngay trước ghi và xác minh sau ghi; không hứa transactional hoặc distributed lock. Gọi API ghi chỉ khi action được user xác nhận. Không retry POST mù khi timeout; truy vấn lại để xác định đã tạo chưa. Phân biệt created, reused, failed, skipped, unknown outcome, needs action. Hiện tiến trình từng bước nếu phù hợp kiến trúc hiện tại; ít nhất trả report từng bước thật, không dùng progress giả.

Nếu lỗi giữa chừng, dừng chuỗi phụ thuộc, giữ Access protection và các resource IDs đã nhận. Cho Retry/Resume bằng việc re-discover tài nguyên và đối chiếu cấu hình thực tế (không dựa vào session cũ); nhận ra app/policy đã tạo để không bị conflict vô lý như một số luồng Quick Deploy. Không tạo lại tunnel/policy/target trùng khi retry. Nếu cần rollback, chỉ xóa resource chứng minh mới tạo trong thao tác và chưa được dùng nơi khác, theo thứ tự an toàn (ngừng published exposure trước khi bỏ Access); hiển thị preview, user xác nhận. Không tự xóa tài nguyên reuse hoặc tài nguyên không rõ ownership; nếu session mất hoặc API trả kết quả không chắc chắn, để nguyên và cung cấp hướng dẫn recover. Không xóa Access trước DNS/ingress nếu có nguy cơ để lộ origin. Không nói rollback thành công nếu chưa read-back. Nếu user logout, ngừng các bước chưa thực hiện, không giữ token để chạy nền.

## 7. Device discovery, import và lưu trạng thái không database

Cloudflare không cung cấp object RemoteDevice của FlareArc. Device là projection từ tài nguyên thực; không giả định Cloudflare có custom metadata cho mọi resource. Khi tạo mới, dùng marker có namespace và group ID ổn định trong trường name/comment/tag **được API hỗ trợ** (ví dụ DNS comment, target tags nếu schema cho phép, application name có format nhất quán). Không thêm trường JSON tùy ý. Không nhét email, credential hay token vào marker. Tên và marker chỉ là gợi ý nhóm, không phải chứng cứ đủ để cấp quyền hoặc xóa. Trước khi chọn convention, xác minh giới hạn field và có thể đọc lại qua API.

Discovery khi reload/relogin/restart: liệt kê account resources (tunnel/ingress, DNS, apps/policies, targets, routes, VNET), join bằng hostname, tunnel ID, IP/VNET, target criteria, port, marker và policy thật. Chỉ nhóm tự động nếu đủ bằng chứng; nếu ambiguous, hiển thị riêng hoặc yêu cầu xác nhận. Không suy ra OS hoặc origin khi API không cho biết. Cache RAM theo session/account chỉ để tối ưu read, có refresh/invalidation; không lưu inventory riêng. Nếu marker bị xóa/đổi ngoài FlareArc, vẫn có thể hiển thị tài nguyên được nhận diện, đánh dấu unmanaged/unknown.

Import existing: scan read-only các cấu hình có sẵn; cho chọn hostname/target/tunnel và xem match. Không tạo lại, không tự sửa policy hoặc mở quyền. Import nghĩa là quản lý qua projection Cloudflare; không hứa lưu grouping tùy ý sau restart nếu không có field metadata thích hợp. Muốn ghi marker lên tài nguyên có sẵn phải có preview + đồng ý và kiểm tra các giới hạn; nếu không thể lưu grouping bền vững an toàn, hiển thị từng phương thức nhận diện độc lập và nói rõ. Không bổ sung database để giải quyết.

Edit: đọc cấu hình thật, hiển thị diff; sửa email/port/origin/hostname theo phương thức tương ứng, không động tài nguyên dùng chung. Khi đổi hostname/origin tạo bảo vệ phù hợp trước exposure, xác minh rồi dọn phần cũ theo confirmation. Nếu app/policy/target dùng chung, ưu tiên tạo bản riêng hoặc hướng dẫn sửa ở module gốc, không thay đổi quyền của thiết bị khác. Remove: hiển thị các resource sẽ xóa/giữ, kiểm tra reverse references và quyền; mặc định chỉ gỡ cấu hình riêng được chứng minh, giữ tunnel/connector, VNET, route subnet, policy và gateway dùng chung. Nếu không chứng minh ownership/references, không tự xóa; điều hướng quản trị thủ công. Không xóa dữ liệu OS.

## 8. OAuth và Cloudflare API contract

Không yêu cầu user nhập API token trong FlareArc. Tận dụng OAuth hiện tại, bổ sung scope theo permission chính thức cho account đang dùng. Các permission dự kiến (đọc/ghi theo endpoint): Cloudflare Tunnel, Cloudflare One Networks (hoặc permission thay thế được docs chấp nhận), Zone Read, DNS, Access Apps and Policies, Access Organizations/Identity Providers/Groups Read, Zero Trust Read/Write cho Infrastructure Targets và Gateway Rules. Kiểm tra permission chính xác từng endpoint và scope ID qua `GET /oauth/scopes`; không tự suy đoán tên dot-delimited. Nếu permission không có trong OAuth scope hoặc OAuth token thật bị từ chối, báo blocker từng method và cho phép các method khác hoạt động. Không fallback token toàn cục hay credential operator. README/.env.example phải ghi quyền mới, cách operator cập nhật OAuth client và người dùng cấp consent lại; không tự sửa OAuth client production hoặc thêm secret vào repo.

Các API family đã biết (prefix `/client/v4`):

| Family | Mục đích |
|---|---|
| `/accounts/{id}/cfd_tunnel` và `/{tunnel_id}/configurations`, `/connections`, `/token` | Tunnel, ingress, connector, install token |
| `/accounts/{id}/teamnet/routes`, `/teamnet/virtual_networks` | Private routing và VNET |
| `/accounts/{id}/infrastructure/targets` | CRUD/list target |
| `/accounts/{id}/access/apps`, `/access/policies`, `/access/apps/{app_id}/policies` | App và policy |
| `/accounts/{id}/access/identity_providers` | IdP đã có |
| `/zones`, `/zones/{zone_id}/dns_records` | Zone và DNS |
| `/accounts/{id}/gateway/rules` | Network rules và precedence |

Đây là bản đồ endpoint, không phải payload copy-paste. Agent phải đối chiếu docs/OpenAPI chính thức, đặc biệt union BrowserRDPApplication, target criteria include/require/exclude, VNET, IdP, Gateway expression/precedence và permission group. Dùng kiểu API, protocol, field enum thật, preserve unknown fields. Không đoán field `browser_rendering`, `type`, `target_id`, settings hoặc payload dựa tên UI. Không báo thành công nếu API chỉ trả HTTP 2xx nhưng envelope failure, hoặc chưa xác nhận policy/link. Nếu account chưa thiết lập Zero Trust/team, OTP hoặc App Launcher: kiểm tra bằng API được cấp quyền; tận dụng IdP hiện có (OTP nếu khả dụng), không tự thay đổi authentication toàn account. Nếu cần onboarding/setting cấp account mà API hoặc quyền không đủ, chỉ rõ bước thủ công tối thiểu và cho resume trong cùng module. Không hứa mọi account đều zero-click onboarding.

## 9. Diagnostics và Connect

Tận dụng module Diagnose nhưng không áp đặt check CNAME-tunnel lên Browser RDP. Diagnostic theo method: OAuth/account, zone/DNS, certificate/HTTPS public endpoint, tunnel/connector, private route+VNET+target hoặc ingress, Access app coverage/policy/IdP, Gateway khi cần, origin reachability nếu có quyền/đường mạng. Phân biệt `Ready to connect`, `Needs setup`, `Partial`, `Conflict`, `Unknown`, `Tunnel disconnected`, `Remote service not verified`. HTTP 401/403/redirect Access không tự coi là lỗi transport hay chứng cứ authorized. Với Browser RDP, xác minh placeholder DNS và route/target thực; không trực tiếp probe placeholder hoặc private IP từ hosted server. Không gửi OAuth token/cookie vào probe public. Giữ SSRF guard, DNS pinning, timeout, no redirect và allowlist hiện có. Không mở rộng khả năng SSH backend, không thêm arbitrary network probe.

Connect hiển thị nút mở URL browser Cloudflare trong tab mới (noopener/noreferrer), hoặc copy lệnh client và địa chỉ local port; hướng dẫn cài client cloudflared khi cần. Không yêu cầu cung cấp username/password cho FlareArc. Không dùng OAuth quản trị như Access session hay credential OS. Trạng thái `Configured` chỉ có nghĩa cấu hình Cloudflare đã read-back đúng, không khẳng định user thực sự remote thành công. Nếu user chưa đăng nhập Access, hướng dẫn xác thực email/IdP và sau đó credential máy đích. Có nút recheck, copy lỗi kỹ thuật đã redacted và link Dashboard đúng resource nếu xác định được.

## 10. UI/UX và i18n

Bắt buộc đọc Taste Skill đã cài (`Leonxlnx/taste-skill`) và dùng cùng hệ thống design hiện tại. Giao diện đẹp, dễ hiểu cho người mới, responsive, dark/light theme theo app, giữ typography, spacing, accessibility, keyboard navigation, loading/error/empty states. Không redesign toàn app hoặc copy UI Cloudflare. Tận dụng component hiện có; có icon OS/protocol phù hợp và badge trạng thái có ý nghĩa; tránh dồn nhiều card, thuật ngữ kỹ thuật và ID vào form mặc định. Preview dễ hiểu: “Máy này sẽ được bảo vệ bằng email X; tạo 1 tunnel, 2 kết nối”, phần chi tiết mở khi cần. Khi thiếu quyền hoặc chưa cài connector, hướng dẫn thao tác cụ thể ngay tại màn hình thay vì báo lỗi chung.

Repo đã có `src/i18n/locales/en/` và `vi/`. Thêm đầy đủ bản dịch cho Remote Access, navigation, validation, toast, accessibility, report, error, diagnostic và connection instructions. Dùng key/param theo cơ chế i18n hiện tại, không hardcode nhãn tiếng Anh rải rác. Không dịch hostname, protocol, API value, command, ID hoặc lỗi gốc Cloudflare. Bảo toàn SSR/hydration, font tiếng Việt, responsive; không tạo hệ thống i18n thứ hai.

## 11. Security invariants

- Mọi request đều tenant-isolated; account/zone/resource xác minh server-side, không tin client ID. Không lưu token ngoài RAM, không log secret, không SSR credential. Không đổi auth/session/CSRF/Origin policy hiện tại.
- Mọi published remote route có Access policy email allow đã được xác nhận trước khi public origin. Không Everyone, Bypass, Service Auth, wildcard cho cấu hình mặc định. Không xóa protection trước exposure. Không tự cấp quyền rộng hơn cho resource dùng chung.
- Không mở port router, không disable firewall, không tạo route cả subnet mặc định, không dùng `noTLSVerify` hay tắt RDP TLS để né lỗi.
- Không chạy shell/command trên server từ input, không truy cập IP tùy ý. Sinh lệnh bằng input validated/escaped; bind client loopback. Không thu thập OS credentials, không proxy RDP/VNC qua FlareArc.
- Gateway/IdP/App Launcher là cấu hình có thể ảnh hưởng toàn account. Chỉ thay đổi có scope phù hợp, preview và confirmation rõ; không tự sửa thiết lập toàn cục nếu không xác minh được contract và tác động.
- Cloudflare API errors, partial state và unknown outcome phải được hiển thị trung thực. Không giả lập hoạt động hay đánh dấu online khi chưa kiểm tra.

## 12. Kiểm thử và tiêu chí hoàn thành

Viết unit tests/fixture tests cùng code, sử dụng framework hiện có, không yêu cầu tài khoản thật để unit test. Bao phủ: OS/method matrix, validation hostname/IP/port/email, naming, longest-prefix/VNET, unique target selector, DNS plan khác biệt Browser RDP/native, Access-before-publication, conflict wildcard/shared resource, policy allow email, gateway confirmation, pagination/403/429, retry sau từng lỗi, unknown POST outcome, idempotent resume, ownership và cleanup, account isolation, localization keys, diagnostics unknown. Dùng fixture chỉ cho test/dev, không để production fallback giả dữ liệu.

Acceptance thực tế do chủ dự án xác minh với Cloudflare thật:
1. Windows Browser RDP: chọn máy, IP, email, deploy; đúng CIDR/VNET/target/app/policy/DNS, mở direct URL, email được phép vào, email không được phép bị chặn; TLS và OS credentials hoạt động.
2. Windows Native RDP: kết nối bằng cloudflared + mstsc, không tạo CIDR/target dư thừa.
3. Ubuntu GNOME Remote Login: native RDP và SSH, không thay đổi XRDP/GNOME đang chạy; sinh đúng lệnh client.
4. macOS: SSH và VNC phù hợp service/authentication đã cài; browser VNC nếu tương thích, native nếu không.
5. Nhiều phương thức cùng thiết bị, dùng chung tunnel, hostname không xung đột, quyền riêng đúng.
6. Nhập cấu hình cũ, reload, logout/login, restart server và nhận diện lại từ Cloudflare; không nhân bản tài nguyên.
7. Thiếu scope, DNS conflict, target overlap, Gateway policy cần xác nhận, lỗi giữa chừng, resume không tạo trùng; không public origin không bảo vệ.
8. Remove một phương thức/thiết bị không ảnh hưởng thiết bị khác hoặc shared resources.
9. UI English/Tiếng Việt, responsive, navigation độc lập, các module cũ vẫn hoạt động. Không thay đổi Web SSH, OAuth hoặc Quick Deploy ngoài phần dùng chung an toàn.

Hoàn thành khi có source code thực tế cho toàn bộ module, API contract chính xác, lỗi được báo thật, UI đầy đủ hai ngôn ngữ, README hướng dẫn OAuth scopes/connector/client/known limitations. Không tính skeleton hoặc TODO chính là hoàn thành. GitHub Actions hiện có tiếp tục là quy trình build/publish; không tạo pipeline build khác hoặc thay đổi workflow ngoài nhiệm vụ. Không tuyên bố compile/test/E2E pass nếu chưa có bằng chứng. Chủ dự án thực hiện E2E thật; không mutate tài khoản/hạ tầng Cloudflare để thử nghiệm thay người dùng.

## 13. Quy định cho coding agent

Đọc và hiểu source trước, kiểm tra tài liệu chính thức cho API mới, triển khai liên tục, không chia phase, không overengineering. Chỉ sửa file cần thiết, giữ nguyên nhánh Git đang đứng, không checkout/chuyển/tạo branch, không commit/push/pull/reset/stash hoặc ghi đè thay đổi người dùng. Không chạy lệnh cài connector hay remote service trên máy của người dùng. Báo cáo ngắn: module/file mới, API/scopes đã xác minh, UI/i18n, những gì reuse, các giới hạn thực tế, kết quả kiểm tra nếu có và E2E checklist. Nếu chưa có quyền/không thể kiểm chứng API thì mô tả blocker rõ, không phát minh implementation. Không tạo thêm cơ chế xác thực hoặc kiến trúc mới để né blocker.

## 14. Tài liệu tham chiếu chính thức

Đã kiểm tra tài liệu công khai tại thời điểm viết; agent kiểm chứng lại schema cụ thể trước triển khai. Tài liệu chứng minh cơ chế/API family, không chứng minh OAuth grant của một account cụ thể có thể gọi tất cả endpoint.

- CF-RDP-BROWSER: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-browser/
- CF-RDP-NATIVE: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-cloudflared-authentication/
- CF-SSH-BROWSER: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-browser-rendering/
- CF-SSH-NATIVE: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/
- CF-VNC-BROWSER: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/vnc-browser-rendering/
- CF-BROWSER-RENDERING: https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/
- CF-PROTOCOLS: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/protocols/
- CF-TARGETS: https://developers.cloudflare.com/api/resources/zero_trust/subresources/access/subresources/infrastructure/subresources/targets/methods/create/
- CF-APPS: https://developers.cloudflare.com/api/resources/zero_trust/subresources/access/subresources/applications/methods/create/
- CF-GATEWAY: https://developers.cloudflare.com/api/resources/zero_trust/subresources/gateway/subresources/rules/methods/create/
- CF-NETWORK-POLICIES: https://developers.cloudflare.com/cloudflare-one/traffic-controls/network-policies/
- CF-OAUTH: https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/
- FlareArc source: https://github.com/NguyenMinhDuc163/FlareArc

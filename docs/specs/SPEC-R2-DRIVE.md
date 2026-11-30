# FlareArc Drive — Đặc tả triển khai (SPEC-R2-DRIVE.md)

> Dành cho coding agent trực tiếp triển khai trong repository FlareArc. Đây là module Cloud Storage dựa trên Cloudflare R2, với trải nghiệm quản lý file gần Google Drive và tích hợp S3 chính thức. Tài liệu bổ sung cho `SPEC.md` và `SPEC-EXTENSIONS.md`, không yêu cầu viết lại ứng dụng hiện có.

## 0. Chỉ thị thực thi — bắt buộc đọc trước

**Nhiệm vụ là sửa code thực tế, hoàn thiện đúng nghiệp vụ, UI/UX xuất sắc, không overthinking.** Không chỉ trả lời bằng plan, demo, pseudocode hoặc skeleton. Chủ dự án sẽ tự chạy E2E, kiểm tra UI thực tế và nghiệm thu trên tài khoản Cloudflare của mình.

1. Đọc spec gốc, spec này, AGENTS.md/quy ước repo, source hiện tại, Cargo.toml/lockfile, auth, Cloudflare client, router, design system, Dockerfile, README và Taste Skill local. Xác định phần đã có để tái sử dụng. Không thực hiện các tính năng tùy chọn khác của SPEC-EXTENSIONS chỉ vì đọc tài liệu đó.
2. Setup một lần trước khi code: kiểm tra toolchain, WASM target, cargo-leptos, CSS/JS build, dependency cần bổ sung và tài liệu chính thức về API/SDK. Chỉ cài phần thiếu, khóa phiên bản phù hợp. Không nâng cấp hàng loạt, không đổi framework. Xác định hợp đồng OAuth, R2, S3, CORS và giới hạn thực tế ngay ở bước này. Không đoán API.
3. Triển khai liền mạch toàn bộ phạm vi tài liệu trong một lượt. Tự quyết định chi tiết nhỏ dựa vào nghiệp vụ và convention hiện tại; không chia phase/sprint, không lập roadmap dài, không xin duyệt từng file, không refactor ngoài phạm vi. Giữ nguyên code đang hoạt động và thay đổi của chủ dự án. Chỉ yêu cầu làm rõ nếu thực sự không thể tiếp tục an toàn.
4. Viết unit test cùng lúc viết logic nghiệp vụ. Rà soát source, type, SDK contract, xử lý lỗi và format code theo convention ngay khi viết. **Không chạy cargo check/test/build, lint, formatter toàn repo hoặc Docker build lặp lại sau mỗi file/module.** Không sử dụng vòng lặp test–sửa–test theo thói quen. Chẩn đoán tĩnh sẵn có trong editor được phép; lệnh setup dependency không tính là test.
5. Chỉ sau khi hoàn tất code, chạy một lượt format, unit test và production build theo mục 13. Nếu lỗi, gom và sửa nguyên nhân rồi chạy lại đúng lệnh bị ảnh hưởng; không chạy lại mọi thứ vô lý, không bỏ qua lỗi compile/test, không sửa test để che lỗi.
6. **Không tự kiểm thử UI/browser, không screenshot review, Playwright/Cypress/Selenium, automated UI test hoặc E2E, kể cả khi Taste Skill hay SPEC-EXTENSIONS gợi ý.** Không tạo, sửa, xóa tài nguyên Cloudflare thật để thử. Không tự login account thật, benchmark live hoặc deploy. Chủ dự án tự nghiệm thu UI và E2E. Vẫn phải hoàn thiện UI cẩn thận thông qua design skill, source review và các trạng thái UX đã nêu.
7. Bàn giao code hoàn chỉnh, cập nhật README/config cần thiết, ghi rõ kết quả các lệnh cuối, giới hạn API/quyền chưa xác minh và checklist E2E ngắn cho chủ dự án. Không tuyên bố chạy được trên Cloudflare thật nếu chưa có bằng chứng. Không commit/push nếu không được yêu cầu. Không yêu cầu secret qua chat.

## 1. Mục tiêu sản phẩm và phạm vi

Tên module: **Drive** (FlareArc Drive). Tagline chung của FlareArc giữ nguyên: Connect. Control. Simplify.

Bốn nguyên tắc: **UX First · OAuth First · Direct Transfer · Minimal Setup**. Người dùng không phải biết S3, bucket ID, CORS, Access Key ID hoặc multipart để upload/download file thông thường. Dữ liệu thuộc tài khoản Cloudflare của người dùng, không nằm trên server FlareArc. Developer dùng được endpoint và credentials R2 chính thức, không phụ thuộc uptime của FlareArc.

Phạm vi bắt buộc triển khai trong một lần (tính năng phụ thuộc capability phải có trạng thái fallback thật, không fake):

- Drive onboarding, account/bucket selector, quản lý bucket hiện hữu và tạo bucket mới, thông tin dung lượng/quyền/public access.
- File manager: folder navigation, grid/list, tìm kiếm tên file, sắp xếp, multi-select, upload file/thư mục, download, preview, tạo thư mục, copy/move/rename, delete, bulk actions, refresh, details.
- Transfer engine: direct PUT/GET, multipart, progress/tốc độ/ETA thật, retry, pause/resume multipart, cancel/abort, phục hồi qua reload theo điều kiện ở mục 6.
- Recent, Favorites, Trash/Restore theo mô hình dữ liệu mục 8; không giả định R2 có các chức năng này native.
- Share link có hạn; quản lý public bucket/custom domain tách riêng, private mặc định.
- API Access: tạo và quản lý S3 credentials chính thức với quyền tối thiểu; temporary credentials nếu provider cho phép; copy endpoint/env và hướng dẫn SDK.
- Analytics: dung lượng, object count, chi phí ước tính, phân biệt Standard/Infrequent Access, không bịa số liệu.

Không bao gồm: Google Docs editor, full-text indexing/OCR, sync desktop, version history, collaborative editing, ACL theo từng người nhận, file deduplication, antivirus service, CDN proxy mới, backup scheduler, billing riêng, marketplace, Workers/D1/KV service bắt buộc. Không tự thêm module khác.

## 2. Kiến trúc và nguyên tắc tích hợp

Giữ Rust + Leptos SSR/WASM + Axum/Tokio + Tailwind/CSS + Lucide + reqwest/Serde; Cloudflare OAuth 2.0 server-side duy nhất; một Cargo package, một app, một container, một port, không database/Redis, không Node production server. Tái sử dụng session/auth, account selector, API wrapper, UI components, error handling, localization và config hiện có.

Bổ sung `aws-sdk-s3` (hoặc SDK Rust S3 hiện có nếu đủ chức năng), `aws-credential-types`/config phù hợp, SHA-256 và thư viện nhỏ cần thiết. S3 SDK và crypto/secret chỉ ở feature server/SSR; không kéo vào WASM bundle. Dùng `web-sys`/JS interop cho File/Blob slicing, XHR upload progress, AbortController, IndexedDB khi cần. Không tự viết SigV4 nếu SDK hỗ trợ. Kiểm tra checksum behavior của SDK với R2, custom headers và endpoint style theo tài liệu/phiên bản thực tế. Không vô hiệu hóa TLS verification.

### 2.1. Control plane và data plane

```text
Browser / Leptos UI
  | authenticated JSON: list, authorize upload, sign parts, complete, abort,
  | metadata operations, share, manage credentials
  v
FlareArc / Axum — OAuth session + Cloudflare REST + S3 SDK signing
  | management requests / object metadata / server-side copy
  v
Cloudflare API / R2

Browser  <====== direct HTTPS GET / PUT / UploadPart ======>  R2 S3 endpoint
External application  <====== official S3 API ======>  R2 S3 endpoint
```

- Cloudflare REST API dùng quản trị bucket, CORS, domain, metrics, token và fallback giới hạn. S3 dùng object operations, list, head, copy, multipart và presigned URLs. Không dùng REST cho bulk transfer thông thường.
- File payload không đi qua server trong đường truyền chuẩn; không ghi file tạm vào disk, không buffer toàn file trong RAM. Copy/move dùng R2 server-side copy khi phù hợp; multipart copy cho file lớn nếu được hỗ trợ.
- Endpoint S3 tạo từ account ID + jurisdiction đã xác minh, region `auto`, dùng domain R2 chính thức. Không hardcode default cho bucket EU/US/FedRAMP; đối chiếu danh sách jurisdiction và endpoint được hỗ trợ, nếu chưa hỗ trợ thì báo rõ. Không nhận arbitrary endpoint/URL từ client.
- Không thêm Worker, reverse proxy hay service ngoài kiến trúc hiện tại. Cloudflare là source of truth; cache ngắn hạn phải có invalidation, không hiển thị thành công trước provider xác nhận.
- Mọi tài nguyên dùng identity `(account_id, jurisdiction, bucket_name, object_key)`; session cache, transfer và metadata không trộn account/user. Sử dụng server-side kiểm tra quyền trước mọi request, kể cả list/preview/presign/resume.

### 2.2. Các ngoại lệ được phép so với spec gốc

Chỉ module Drive được cấp phát API token chính thức phục vụ S3 khi OAuth và role cho phép. Không thêm login bằng API key hay Global API Key, không nhập token thủ công để đăng nhập, không dùng operator key chung, không lưu OAuth/S3 secret dài hạn. Token dành cho ứng dụng tích hợp là tài nguyên Cloudflare do người dùng chủ động tạo, không phải credential đăng nhập FlareArc. Các rule cũ về auth và session tiếp tục áp dụng cho phần còn lại.

## 3. UI/UX — điểm khác biệt chính, không được làm sơ sài

Bắt buộc đọc [Taste Skill](https://github.com/Leonxlnx/taste-skill) đã cài local và áp dụng toàn bộ chỉ dẫn thiết kế phù hợp. Không tự cài lại nếu có. Dùng cùng nhận diện FlareArc, đồng bộ light/dark theme nếu app đã có. Skill được quyền định hướng typography, spacing, layout, motion, shader/3D và các công cụ thiết kế; không áp đặt cấm hiệu ứng vì Rust. Chuyển ý tưởng sang Leptos/CSS/WASM/JS interop; không đổi framework. Chất lượng trải nghiệm là tiêu chí nghiệm thu ngang với nghiệp vụ. Không yêu cầu agent chạy browser để kiểm tra phần này (mục 0).

### 3.1. Information architecture

- Sidebar chính thêm một mục **Drive**, icon storage/folder, active state rõ ràng, không thay đổi các route cũ. Trong Drive có All files, Recent, Starred, Trash, Transfers, API Access và Storage settings; các mục phụ đặt hợp lý theo layout thực tế, không tạo nhiều sidebar dư thừa.
- Header: account selector hiện có, bucket selector, breadcrumb có thể bấm, search rõ ràng, nút Upload nổi bật, New folder dễ tìm. Không bắt chọn bucket lại mỗi lần mở một file. Nhớ lựa chọn gần nhất trên thiết bị, kiểm tra lại quyền khi mở.
- All files: mặc định list hoặc grid phù hợp với design hiện tại; chuyển đổi nhanh, folder trước file khi sort mặc định, thumbnail ảnh chỉ khi visible, icon file theo MIME/extension, tên, kích thước, modified date. Folder không hiển thị size giả; có thể hiển thị `—` nếu chưa tính. Có menu chuột phải/context menu và nút ellipsis cùng hành động, mở file bằng double click hoặc keyboard.
- Details drawer: thông tin object, copy path, download, share, rename, type, storage class, ETag (Advanced). Không mặc định hiển thị S3 jargon.
- Upload: drag/drop toàn vùng file list, highlight drop target, chọn file hoặc thư mục bằng picker, preview danh sách/đích nếu cần; một lần chọn là bắt đầu nếu không có conflict. Transfer panel góc dưới hoặc drawer nhỏ, không chặn điều hướng, có tổng progress và từng file. Không chỉ có spinner.
- API Access: form gọn chọn bucket, tên, read-only/read-write, expiry; phần secret một lần, copy và code sample. Không trộn developer settings vào file browsing.
- Storage: dung lượng thật, free allowance/estimate đúng, status private/public, cấu hình nâng cao có giải thích ngắn. Không biến dashboard thành tập hợp card đồng nhất vô nghĩa.

### 3.2. Hành vi và tiêu chuẩn chất lượng

- Ưu tiên thao tác ít click: mở Drive → kéo thả; share → chọn thời hạn → copy; API Access → chọn bucket/quyền → create → copy config. Không wizard nhiều bước trừ consent thật sự cần thiết.
- Responsive desktop/tablet/mobile; grid/list co giãn, action menu và transfer panel không tràn màn hình. Touch target đủ lớn; chức năng không phụ thuộc hover/drag duy nhất. Keyboard navigation, focus visible, Esc đóng dialog, Enter mở, Delete có confirm phù hợp, multi-select Shift/Ctrl/Cmd; shortcut không kích hoạt khi đang nhập text. Focus trap/restore trong modal; aria labels cho icon-only button.
- Skeleton khớp bố cục, loading cục bộ, empty state có CTA, trạng thái read-only/permission denied/offline/expired session/R2 not enabled/rate limited/partial failure phân biệt rõ. Không hiển thị empty state khi API chưa tải hoặc lỗi. Không báo lỗi chung chung `Something went wrong` nếu biết nguyên nhân; cung cấp retry/action cụ thể.
- Micro-interactions có chủ đích, animation mượt nhưng không làm chậm thao tác hoặc che lỗi; reduced-motion. Lazy load preview, thumbnails và code samples; không fetch toàn bộ file để tạo thumbnail; tránh layout shift. Virtualize/window list khi số lượng lớn; debounce search, bỏ response cũ khi đổi account/folder. Không bắt buộc animation nặng trên mọi màn hình.
- Multi-select hiện số lượng, toolbar theo ngữ cảnh, bulk progress theo file, partial failures có retry riêng. Toast ngắn và đúng kết quả; undo chỉ khi thực sự khôi phục được từ Trash. Không toast success giả, không fake progress/ETA hoặc dữ liệu demo production.
- Dùng text dễ hiểu, đồng nhất ngôn ngữ app. Các hành động xóa vĩnh viễn, overwrite, public exposure và tạo credential dài hạn phải có cảnh báo/confirm phù hợp. Không xác nhận vô ích với thao tác thường ngày.

## 4. Onboarding, quyền và credential lifecycle

### 4.1. Luồng người dùng

1. Login bằng OAuth hiện tại, mở Drive. Dùng account đang chọn, phát hiện quyền/R2 subscription và list bucket theo pagination. Không gọi create token khi chỉ vào dashboard hoặc đổi tab.
2. Nếu có bucket: cho chọn nhanh hoặc tạo bucket mới. Nếu không có: empty state `Create your drive` với tên hợp lệ gợi ý; storage Standard và private mặc định, jurisdiction/placement nâng cao. Không tự chọn bucket public hoặc sửa bucket hiện hữu khi chưa được đồng ý.
3. Khi lần đầu cần direct transfer/S3, giải thích ngắn rằng FlareArc cần quyền truy cập file trên bucket và có thể tạo credential ngắn hạn. Sau consent một lần cho phạm vi phù hợp, tự xử lý provisioning/CORS nếu đủ quyền. Các lượt sau trong cùng session tái sử dụng credential còn hạn, không lặp wizard. Đổi bucket/account yêu cầu kiểm tra lại phạm vi.
4. Nếu thiếu OAuth scope/role, hiển thị đúng phần thiếu, CTA reconnect/authorize hoặc hướng dẫn admin cấp role. Không dùng token admin khác để bypass. Nếu R2 chưa được bật, hướng dẫn mở trang R2 Cloudflare. Chỉ kích hoạt subscription trong app nếu API/OAuth chính thức hỗ trợ và user xác nhận billing rõ ràng; mặc định dùng deep link Dashboard, không tự đăng ký trả phí.
5. Nếu không tạo được S3 credential, REST fallback dùng OAuth hiện tại cho các khả năng được xác minh (list, metadata, small transfer khi có quyền). UI phải ghi rõ chế độ giới hạn, không claim direct/resume; không cản các module FlareArc khác. Nếu không đủ quyền đọc thì báo permission, không giả vờ bucket trống.

### 4.2. OAuth và provisioning contract

- Dùng token OAuth phía server; không lấy access/refresh token từ browser. Cấu hình OAuth client với scope R2 read/write phù hợp và tùy chọn `account_api_tokens:create` nếu được Cloudflare hỗ trợ cho client này. Kiểm tra registry `/oauth/scopes` và config của OAuth client; không đoán scope hoặc tự đổi consent. Reauthorization theo khả năng provider, giữ PKCE/state/session security của app. Nếu provider không hỗ trợ incremental consent, yêu cầu reconnect rõ ràng; không phá login hiện có khi user từ chối quyền tùy chọn.
- Cloudflare công bố hỗ trợ OAuth cấp Account API Token ngày 2026-10-01; role API Token Provisioning hoặc quyền tương ứng và các scope đã grant vẫn là điều kiện. Quyền token tạo ra không vượt quyền user/OAuth. Agent phải xác minh quyền tạo, list, revoke của OAuth client hiện tại từ docs, không giả định quyền create bao hàm list/delete.
- Dùng API Account Owned Tokens `POST /accounts/{account_id}/tokens` với name, policies, expiry theo API thực tế. Permission groups lấy ID từ tài liệu/endpoint chính thức, xác minh group đúng; không đoán UUID. Bucket resource theo mẫu `com.cloudflare.edge.r2.bucket.<ACCOUNT_ID>_<JURISDICTION>_<BUCKET_NAME>` với giá trị `*`. Dùng `Workers R2 Storage Bucket Item Read` hoặc `... Item Write` theo quyền cần, không dùng account-wide admin R2 để ký URL nếu bucket-scoped đủ. Admin/bucket config dùng OAuth REST.
- Theo R2 Authentication docs: Access Key ID là token `id`; Secret Access Key là SHA-256 hex của token `value`. Chỉ derive tại server; không coi OAuth access token là S3 key; không gửi raw API token value cho browser. Đọc kỹ encoding/SDK, không hash lại secret đã derive. Object-only token chỉ dùng S3, không dùng REST.
- Preflight là read-only, kiểm tra granted scopes, role/capability nếu API trả, bucket existence, permissions và CORS. Không tạo object test, không mutate để dò quyền. Phân biệt `unknown`, `read_only`, `ready`, `missing_scope`, `provisioning_denied`, `cors_required`, `subscription_required`. Mutation vẫn xử lý 403 vì preflight không đảm bảo quyền ghi.

### 4.3. Credential nội bộ và an toàn sau restart

- Token nội bộ có expiry ngắn, mặc định 1 giờ (hoặc giá trị nhỏ nhất hợp lý mà provider hỗ trợ, giới hạn cứng theo policy nội bộ); tên phân biệt rõ `flarearc-drive-session-*`, scope bucket, không wildcard. Giữ token ID, derived secret, expiry trong RAM server với key session+user+account+jurisdiction+bucket+permission; không persist vào disk/R2/browser. Dùng single-flight chống tạo token trùng khi nhiều upload đồng thời; giới hạn số token/phiên, renewal trước hết hạn khi có transfer hoạt động.
- Nếu không thể cấp expiry hữu hạn, không tự tạo token nội bộ dài hạn; fallback REST hoặc báo thiếu capability. Khi logout/session expire: stop signing, abort transfer best-effort, revoke đúng token nội bộ đã tạo nếu provider cho phép và không còn operation cần nó. Nếu revoke không có quyền, expiry là safety net; hiển thị rõ không thu hồi tức thì. Không xóa token của developer hoặc token không thuộc app. Token có tên giống không đủ làm bằng chứng ownership.
- Restart server làm mất session và secret RAM, không giả lập persistent login. Token còn tồn tại ở Cloudflare sẽ hết hạn theo expiry. Không tự tạo vô hạn khi create timeout: reconcile qua list/metadata nếu có quyền, nếu không rõ kết quả thì báo unknown và tránh retry mù. Không tự nhận lại secret cũ vì provider không trả lại secret.
- Không log OAuth/S3 token, presigned URL query, Authorization, raw token response. Không serialize secret vào SSR HTML/hydration state, URL, IndexedDB, localStorage, telemetry hay error body. Các response cấp URL/credentials dùng `Cache-Control: no-store`; redact HTTP tracing. Rate limit mint token/sign URLs/operations theo session/account. Không dùng AWS credential chain fallback sang credential máy chủ.

### 4.4. CORS tự động nhưng không phá cấu hình

- Đọc CORS policy hiện tại, kiểm tra origin chuẩn của app từ trusted config (không lấy trực tiếp Host/Origin tùy ý). Nếu rule hiện tại đáp ứng, không ghi lại. Với bucket mới, thiết lập ngay sau consent tạo Drive. Với bucket có sẵn, hiển thị một bước `Enable direct transfers` có giải thích và chỉ bổ sung rule cần thiết khi được đồng ý. Không thay toàn bộ rule của ứng dụng khác.
- Cho phép đúng origin HTTPS của FlareArc (localhost development được cấu hình rõ), methods GET/HEAD/PUT theo nhu cầu; allowed headers là các header thực sự browser gửi, bao gồm content-type, checksum, conditional, metadata, range khi dùng; expose `ETag` và header cần cho preview/download. Không dùng wildcard origin mặc định; CORS không phải cơ chế auth. SDK signing headers phải khớp request thực tế.
- API cập nhật CORS có thể thay policy toàn bộ: read–merge–recheck rồi PUT, bảo toàn rule không thuộc app, không tự sửa/xóa khi phát hiện concurrent change, báo conflict nếu không thể bảo toàn. Không giả vờ atomic nếu API không hỗ trợ CAS. Không tự thay lifecycle/lock/domain policy để phục vụ upload.
- Nếu thiếu quyền cấu hình CORS, hướng dẫn người dùng copy rule hoặc mở đúng bucket settings; nếu phù hợp, dùng bounded REST fallback. Không tắt CORS security hoặc proxy toàn bộ file như giải pháp mặc định.

## 5. File Manager — nghiệp vụ object/folder

### 5.1. Listing, navigation, search

- List bucket qua REST, list object qua S3 `ListObjectsV2` (hoặc REST đã xác minh khi fallback). Dùng prefix + delimiter `/` và continuation token/cursor opaque. Không tải toàn bucket để mở một thư mục, không HEAD tất cả object trong list. Kết hợp common prefixes, objects, folder marker và pagination không trùng hoặc mất item. Breadcrumb/back/forward giữ đúng bucket, prefix và selection hợp lệ; refresh lấy dữ liệu thật. Không coi một trang là toàn bộ bucket.
- R2 object key là chuỗi, không phải đường dẫn filesystem. Giữ chính xác key của object có sẵn (Unicode, khoảng trắng, `%`, `+`, `#`, dấu slash lặp và tên đặc biệt); encode đúng một lần theo API/SDK, không decode/normalize tùy tiện. Với tên mới do app tạo, từ chối empty, slash trong một segment, `.`/`..`, control characters, prefix dành riêng trong managed Drive, key vượt giới hạn UTF-8 bytes của R2; không làm thay đổi tên Unicode âm thầm. Không dùng object key làm đường dẫn local. Object `foo` và prefix `foo/` có thể cùng tồn tại, không gộp thành một item.
- New folder tạo object marker zero-byte có suffix `/` theo chuẩn R2; folder ảo có thể xuất hiện không cần marker. Không xem tất cả file zero-byte là folder. Không overwrite object đã có để tạo folder. Folder tree từ prefix; không thiết kế database directory.
- Search theo tên/key (case-insensitive cho UX, không đổi actual key). Có lựa chọn thư mục hiện tại hoặc toàn bucket; debounce và cancel search cũ. Prefix search dùng provider filter; substring search dùng scan phân trang có giới hạn và nút tiếp tục, không tuyên bố `No results` khi mới scan một phần. Hiển thị phạm vi tìm kiếm và số kết quả đã tải; không xây search cluster/index phức tạp. Sort name/date/size trên tập đã tải, ghi rõ nếu chưa tải toàn bộ; không báo global sort giả. Giữ scroll/selection khi pagination hoặc refresh hợp lý.

### 5.2. File operations và conflict

- Upload, create, copy, move, restore mặc định **không overwrite**. Khi trùng tên, cho chọn Keep both (tên mới hợp lệ và unique), Replace (explicit confirm, snapshot ETag) hoặc Skip. Bulk conflict có `Apply to all` với cùng ngữ cảnh; không tự replace. Dùng `If-None-Match: *` và `If-Match` nơi R2 hỗ trợ (bao gồm multipart completion); HEAD trước thao tác không phải bảo đảm atomic. Nếu SDK thiếu header mở rộng, dùng supported request customization hoặc fallback an toàn, không bịa semantics.
- Rename/move object là CopyObject/UploadPartCopy rồi delete nguồn; copy giữ HTTP metadata, custom metadata và storage class theo chính sách đích đã hiển thị. Khi file vượt single-copy limit, dùng multipart copy nếu R2 hỗ trợ; không tải về FlareArc rồi upload lại. Nếu capability không hỗ trợ hoặc khác jurisdiction, disable có lý do; không chuyển dữ liệu qua jurisdiction khác ngầm. Copy trong bucket là bắt buộc; cross-bucket chỉ thực hiện khi hai bên đều được phép và hợp đồng S3 hỗ trợ, không tự mở rộng credential toàn account.
- Copy dùng điều kiện source ETag và điều kiện destination create-only/replace khi provider hỗ trợ. R2-specific destination conditions hiện có thể ở beta; kiểm tra hợp đồng SDK/API trước khi dùng. Nếu không có cách chống overwrite tại destination, không silently dùng copy không điều kiện cho tên đích có nguy cơ xung đột; cung cấp tên đích unique và báo giới hạn hoặc giữ action ở trạng thái không khả dụng. Kiểm tra copy thành công (bao gồm error trong HTTP 200 nếu SDK xử lý), HEAD đích và metadata/size phù hợp trước khi delete nguồn. Không dùng ETag như hash nội dung chung cho mọi kiểu upload/copy.
- Ngay trước khi delete nguồn, re-read snapshot và so sánh ETag/size/modified hoặc version identifier nếu có. Nếu provider hỗ trợ conditional delete thì dùng; nếu không, phải thông báo race với writer bên ngoài không thể loại bỏ tuyệt đối, mặc định giữ nguồn khi phát hiện conflict hoặc không xác minh được. Không tuyên bố atomic move. Nếu copy thành công nhưng delete lỗi, hiển thị `Copied, original retained`; không rollback bằng cách xóa bản copy an toàn hoặc retry delete mù. Cho user kiểm tra và retry riêng.
- Folder move/copy/delete: xác định chính xác prefix có `/` boundary, không đụng `foo-other/` khi thao tác `foo/`. Liệt kê đủ pagination, giới hạn memory và concurrency, xác nhận số lượng/ảnh hưởng khi cần. Chặn move/copy folder vào chính nó hoặc descendant. Xử lý marker, progress, cancellation và lỗi từng object; không xóa prefix theo wildcard nếu không chứng minh phạm vi. Không hứa transaction cho folder hàng nghìn file. Bulk delete đọc lỗi từng key kể cả khi HTTP success.
- Delete mặc định chuyển Trash chỉ với managed private Drive (mục 8). Với bucket ngoài, chỉ có permanent delete có confirm rõ; không giả vờ restore. Không tự bypass bucket lock/lifecycle, không xóa bucket không rỗng tự động. Xóa bucket chỉ khi user xác nhận chính xác tên và provider xác nhận rỗng; không có nút force delete mặc định.

## 6. Transfer engine — tốc độ, resume và tính đúng đắn

### 6.1. Hợp đồng upload trực tiếp

- Server nhận thông tin tên/key, size, MIME, account/bucket, conflict policy. Xác minh scope, quyền, key, giới hạn file/queue, snapshot, CORS/credential capability. Sinh `transfer_id` và `write_id` ngẫu nhiên, gắn metadata `x-amz-meta-write-id` cho upload mới. Không tin size/content-type/key client khai là dữ liệu đã được xác minh. Trả mode, URL/headers đã sign, expiry, part plan nếu cần; không trả secret.
- Small file: default ngưỡng 64 MiB (cấu hình nội bộ được), single presigned `PUT`, browser gửi File/Blob trực tiếp bằng XHR hoặc API có upload progress thực. Ký Content-Type/conditional headers cần thiết; browser phải dùng đúng header. Không base64 file, không đọc toàn bộ file thành ArrayBuffer. File zero-byte được hỗ trợ. Single PUT không resume từ giữa; retry là upload lại, UX ghi rõ.
- Large file: server `CreateMultipartUpload`, lưu upload ID gắn transfer session; browser lấy presigned `UploadPart` theo batch nhỏ, không sign hàng nghìn URL một lượt. `UploadPart` là PUT tới query có partNumber/uploadId; không nhầm với presigned POST HTML form (R2 không hỗ trợ form POST). Initiate/complete/list/abort do server gọi S3. Dùng part size mặc định 16 MiB, tự tăng để không quá 10.000 parts; tất cả parts trừ cuối cùng có cùng kích thước, ít nhất 5 MiB; không vượt giới hạn upload từng part/total hiện hành. Dùng u64/checked arithmetic phía Rust, tính ceil an toàn; kiểm tra giới hạn chính xác ở docs (R2 có footnote thấp hơn mức danh nghĩa 5 GiB/5 TiB). Không đặt hard limit thấp tùy tiện cho direct mode.
- Concurrency có giới hạn toàn browser, gợi ý tối đa 3 file đang chạy và 4 part mỗi file, tổng 6 request đồng thời; giảm khi 429/network chậm. Không tạo một request/task không giới hạn cho từng object. Dùng `Blob.slice()` mỗi part; giữ memory tỷ lệ với concurrency, không theo size toàn file.
- Thu ETag chính xác từ response từng part qua CORS, lưu partNumber/ETag/size; không tự tạo ETag. Server đối chiếu ListParts (phân trang) khi resume/complete, validate đủ part, kích thước, thứ tự, upload ID, binding account/bucket/key/session. Complete với part list tăng dần và conditional write phù hợp. Điều kiện lúc initiate không thay thế điều kiện lúc complete. 412 conflict có thể abort upload theo provider; UX nêu cần tải lại nếu parts đã bị hủy.
- Sau PUT/complete, server HEAD object kiểm tra write_id, size và kết quả phù hợp; không tin client báo success. Upload timeout có thể đã commit: reconcile theo write_id/HeadObject/ListParts và docs conditional operations. Không tự coi 404 ngay khi request còn in-flight là chắc chắn fail. Trạng thái `Verifying`/`Outcome unknown` khi chưa rõ; retry có idempotency phù hợp, tránh overwrite/mint mới mù. Nếu size khác, cảnh báo và yêu cầu xử lý an toàn, không xóa object của writer khác.

### 6.2. Queue, progress, pause, resume, retry

State machine tối thiểu: `queued → preparing → uploading → verifying → completed`, với `paused`, `retry_wait`, `failed`, `canceling`, `canceled`, `needs_reauth`, `needs_file`, `unknown_outcome`. Transition rõ, bỏ event đến muộn của request đã cancel. UI dùng byte thực tế gửi/đã confirm, aggregate weighted bytes không lấy trung bình phần trăm, không double count retry; speed từ rolling window, ETA chỉ hiện khi đủ dữ liệu. Throttle cập nhật UI, không rerender toàn page mỗi progress event.

- Retry network/429/5xx với exponential backoff + jitter, honor Retry-After, số lần hữu hạn (gợi ý 3). 403/expired signed URL: kiểm tra auth/expiry rồi xin URL mới cho đúng part; CORS/permission lỗi kéo dài phải báo đúng, không retry vô hạn. 409/412/storage lock/quota xử lý theo lỗi cụ thể. Không retry permanent validation errors.
- Pause multipart: ngừng cấp/khởi chạy part mới, cho part đang chạy hoàn thành hoặc abort request theo UX đã chọn; giữ completed parts. Resume đối chiếu ListParts từ R2 rồi chỉ gửi part thiếu. Single PUT nếu pause thì abort và start lại, không gọi là byte-level resume. Cancel multipart: dừng in-flight request, gọi AbortMultipartUpload, xác nhận kết quả hoặc hiển thị `Cleanup pending`; không báo canceled thành công nếu completion thắng race. Cancel single PUT: abort local và reconcile nếu request có thể đã commit; không xóa file tự động.
- Điều hướng trong SPA không hủy queue; account switch giữ scope transfer ban đầu và không ký bằng account mới. Logout chặn signing, dừng queue, cleanup best-effort; cảnh báo transfer đang chạy. Nếu token hết hạn, dừng cấp URL, refresh/re-auth/provision theo session policy và resume khi có quyền. URL đã phát có thể vẫn dùng được đến hết hạn hoặc token revoke; không hứa hủy tức thì.
- IndexedDB chỉ lưu checkpoint không chứa secret/URL (transfer ID, account/bucket identity, object key, upload ID nếu cần, part size, file name/size/lastModified, fingerprint, completed parts, timestamps). Không lưu byte file hoặc File handle mặc định. Namespace theo user/account, TTL dọn dữ liệu, clear theo logout/chọn xóa history; không hiển thị checkpoint của user khác. Khi reload cùng session còn record RAM, user chọn lại file nếu browser không giữ handle; kiểm tra fingerprint theo chunks và size, lastModified không đủ để chứng minh nội dung, không ghép parts nếu không xác minh đúng file. Có thể tính hash part đã hoàn thành và đối chiếu theo checksum có semantics được xác nhận; nếu không đảm bảo, restart upload. Không tin IndexedDB làm auth.
- Server giữ binding transfer trong RAM. Nếu server restart hoặc session cũ mất, không tự adopt/abort upload ID do client cung cấp; thông báo resume không khả dụng, cho restart upload và hướng dẫn kiểm tra incomplete upload trên R2. Đây là giới hạn có chủ đích để giữ no database và không thao tác nhầm multipart của ứng dụng khác. Có thể resume sau re-auth chỉ nếu binding server hợp lệ còn tồn tại và user/account/bucket được kiểm tra lại. Không hứa resume xuyên restart.
- R2 mặc định abort incomplete multipart sau 7 ngày theo docs, nhưng lifecycle có thể khác. Đọc policy nếu có quyền; không sửa rule toàn bucket âm thầm. Cleanup in-memory task cùng app chỉ chạy trên transfer do phiên sở hữu, có TTL/concurrency; không cần background service. Không hứa auto cleanup tức thì khi server offline.

### 6.3. Download

- Presigned GET cho đúng object, TTL ngắn (gợi ý 5–15 phút, không vượt credential expiry). Browser download trực tiếp, dùng response content-disposition nếu R2/SDK hỗ trợ hoặc behavior phù hợp để tên file đúng; không fetch file lớn thành Blob rồi tạo object URL. Nếu provider không hỗ trợ override header cần thiết, hiển thị behavior thực và hướng dẫn save file; không tạo link giả. GET Range/HTTP Range hỗ trợ preview/seek nếu provider cho phép; browser download native không có progress đáng tin trong app, không fake ETA. Hiển thị `Download started` khi chỉ bàn giao cho trình duyệt, không claim đã tải xong.
- Bulk download: cấp URL theo batch có giới hạn, xử lý browser multiple download permission. Không hứa ZIP server-side cho thư mục lớn; không tạo ZIP chứa toàn bộ file trong RAM. Nếu browser hỗ trợ streaming ZIP an toàn có thể dùng thư viện phù hợp, không bắt buộc; fallback danh sách download và hướng dẫn Rclone cho lượng lớn. Giữ UI rõ file nào đã bàn giao/lỗi.
- REST fallback: chỉ khi S3 provisioning/CORS không dùng được và OAuth có quyền, stream request/response qua Axum/reqwest với giới hạn rõ (gợi ý tối đa 16 MiB mỗi file hoặc thấp hơn giới hạn route/Cloudflare thực tế), timeout, backpressure và cancellation; không buffer toàn bộ, không route arbitrary URL, không truyền access token xuống client. Nếu implementation không đáp ứng streaming an toàn thì disable transfer fallback và hướng dẫn reconnect. Hiển thị `Limited mode`, không hỗ trợ multipart/resume ở mode này. Không dùng fallback để lách giới hạn/quyền.

## 7. Preview và Share

### 7.1. Preview

- Drawer/modal/lightbox với navigation file trước/sau, filename, metadata, download/share, loading/error và close keyboard. Image thumbnails lazy, image zoom hợp lý, PDF dùng viewer an toàn hoặc browser native khi phù hợp; video/audio dùng native media + Range; text/JSON/code escape và giới hạn preview bytes (gợi ý 512 KiB text). Unsupported file hiển thị icon + metadata + Download, không báo broken preview.
- Treat mọi object/metadata là untrusted. Không render HTML, SVG hoặc script user upload trong same-origin DOM, không `innerHTML` với nội dung object. SVG/HTML có thể hiển thị text escaped hoặc tải xuống. PDF/media viewer cô lập origin/sandbox phù hợp, không cho uploaded content truy cập app cookie/session. CSP bổ sung đúng origin R2 được phép, không wildcard toàn Internet. Referrer-Policy no-referrer với signed URLs; không đưa signed URL vào analytics, history route hoặc clipboard trừ khi user chọn Share. Revoke object URL khi đóng preview; không ghi file vào disk server.
- Signed URL hết hạn khi seek/reopen: xin lại URL sau authorization, có retry giới hạn; không kéo dài credential tự động ngoài policy. Không request thumbnail cho tất cả hàng; giới hạn số request, có placeholder. Không khẳng định hỗ trợ format mà browser không decode.

### 7.2. Chia sẻ file

- Mỗi file có Share: chọn 15 phút, 1 giờ (mặc định), 24 giờ hoặc thời hạn khả dụng khác, xem thời điểm hết hạn và Copy link. Link là presigned GET cho một object, không phải URL public bucket. Không tự cấp link ghi/xóa, không public bucket để share. Không hỗ trợ share folder hoặc ACL từng người nhận trong phạm vi này.
- Share phải độc lập với việc đóng tab và ưu tiên tồn tại sau logout: nếu OAuth cho phép, mint một token read-only scoped đúng bucket có expiry hữu hạn khớp thời hạn link + buffer nhỏ, chỉ khi user xác nhận Share, tên `flarearc-drive-share-*`; sign GET và bỏ secret sau khi phát link, token ID có thể lưu metadata không secret nếu cần. Không reuse write token nội bộ cho link dài hạn; không tự tạo token share khi preview. Hạn chế số token share, hiển thị rõ đây là capability link, không cho TTL vượt giới hạn presigned R2 (tối đa 7 ngày) hay expiry credential. Không tự revoke share token khi logout. Nếu không cấp được share token riêng nhưng có signer hợp lệ, chỉ cho share ngắn hạn trong TTL còn lại và nói rõ có thể mất hiệu lực khi session/token bị thu hồi; nếu không có signer thì disable share.
- Link có thể được dùng nhiều lần bởi bất kỳ ai có URL trong thời gian hiệu lực; không claim one-time use, password protection, download counter hoặc revoke từng link native. Nếu list/revoke token được API cho phép và ownership xác minh được, cung cấp revoke đúng share token với cảnh báo mọi URL ký bằng token đó bị ảnh hưởng; không hứa thu hồi ngay nếu provider chưa xác nhận. Không lưu lại full share URL để list nếu không cần. Không share `.flarearc/` metadata/trash. Object bị thay thế ở cùng key có thể làm link trỏ nội dung mới; cảnh báo khi chia sẻ file nhạy cảm, không gọi link là immutable snapshot.

## 8. Recent, Favorites, Trash — không database

R2 là object storage; không có Google Drive metadata, recycle bin, ACL theo từng user hoặc rename atomic. Không thiết kế một database giả phức tạp. Quyết định mặc định sau đây giữ nguyên quyền sở hữu bucket hiện có và giảm setup.

### 8.1. Managed private Drive và bucket có sẵn

- Bucket tạo bằng Create Drive là managed private bucket: sau khi tạo thành công, ghi manifest nhỏ có schema version dưới `.flarearc/manifest.json` để nhận diện rõ. Không suy diễn ownership từ tên bucket. Namespace `.flarearc/` được dành riêng, hiển thị giải thích trong Storage settings; không cho thao tác file thông thường vào đó. Nếu manifest không hợp lệ hoặc prefix đã bị ứng dụng khác dùng, không tự ghi đè; coi là ordinary bucket cho đến khi user xử lý. Không tự chuyển bucket hiện hữu thành managed.
- Bucket hiện hữu (kể cả public/CDN) vẫn được quản lý file đầy đủ khi có quyền nhưng không tự tạo hidden metadata/trash hoặc thay đổi public settings. Favorites/Recent dùng local preferences nếu không có managed private Drive. Permanent delete có confirm rõ thay vì giả định có Trash. Hiển thị rõ khả năng từng bucket.
- Chỉ dùng managed metadata/trash khi đã xác minh bucket private (không r2.dev, không custom public domain). Nếu public state không xác minh được thì không ghi metadata nhạy cảm hoặc trash. Managed bucket không được bật public trong FlareArc khi còn metadata/trash; hướng dẫn tạo bucket public riêng. Nếu phát hiện bucket bị bật public từ ngoài, dừng ghi/đọc metadata nhạy cảm, hiển thị cảnh báo khẩn và hướng dẫn user tắt public access; không tuyên bố app bảo vệ được dữ liệu khi cấu hình ngoài thay đổi.
- Reserved prefix không phải access control. Thành viên khác có bucket-wide S3 credentials vẫn có thể đọc/sửa nó. Không lưu secret, token, presigned URL, private per-user info vào metadata. Developer khi cấp bucket-wide key trên managed bucket phải thấy cảnh báo này; ưu tiên dedicated integration bucket cho app khác. Không hứa isolation theo file/prefix đối với long-lived bucket token.

### 8.2. Favorites và Recent

- Star/unstar và recent theo user identity + account + bucket + key, không dùng global list. Đối với managed private Drive, dùng object metadata riêng dưới `.flarearc/preferences/<opaque-user-id>/...`, bounded record count/size, version schema, merge theo từng entry hoặc conditional write (ETag) để tránh lost update. Chỉ lưu reference key/timestamps không secret; scope private ở UI, không hứa bảo mật khỏi thành viên có toàn quyền bucket. Nếu R2 metadata permission thiếu, fallback local preferences và nhãn `On this device`.
- Ordinary bucket: IndexedDB/local preferences theo namespace trên, không chứa nội dung file; ghi rõ chỉ đồng bộ trên thiết bị hiện tại. Không truy cập preferences của user khác, có clear action. Recent gồm file mở/preview/download do app thực hiện, không claim tất cả access từ bên ngoài. Giới hạn ví dụ 100 recent entries mỗi bucket, prune hợp lý. Favorite hoặc recent stale do file đổi/xóa ngoài app được đánh dấu missing hoặc loại bỏ sau xác minh; không tạo lại object. Rename/move do app cập nhật reference sau provider success, failure hiển thị đúng; không mất file vì lỗi preferences.

### 8.3. Trash, restore, permanent delete

- Managed private Drive: trash object dưới `.flarearc/trash/<uuid>/data`, manifest nhỏ chứa original key, timestamps, size, storage class, original snapshot, operation state. Không dùng original key trực tiếp làm namespace trash có nguy cơ collision; UUID server-generated. Giữ metadata gốc cần khôi phục, không ghi secret. Thư mục là batch object trash riêng, có thể partial.
- Trình tự: ghi manifest `pending` (conditional create) → server-side copy sang trash (đích unique, source snapshot) → xác minh copy → recheck nguồn/lock và delete theo quy tắc mục 5 → đánh dấu `trashed`. Nếu lỗi sau bất kỳ bước nào, giữ bản an toàn, manifest thể hiện trạng thái có thể reconcile; UI phân biệt `Original retained`/`Recovery needed`. Không xóa nguồn khi chưa có bản trash đã xác minh. Manifest update lỗi sau delete phải có thể phục hồi từ pending + kiểm tra object, không bỏ qua bản trash orphan.
- Restore: xác minh trash entry/ownership, original key còn hợp lệ và không reserved, áp dụng conflict policy, copy lại và verify, sau đó xóa trash payload/manifest khi phù hợp. Nếu lỗi cleanup, không xóa file restored. Trash list đọc pagination manifest/entry, hiển thị thời điểm xóa, original location, size và trạng thái. Empty trash/permanent delete có confirm và kết quả từng item. Không tự purge sau 30 ngày nếu chưa có policy; mặc định giữ đến khi user xóa. Hiển thị trash vẫn tính phí và bị lifecycle/bucket lock của R2 ảnh hưởng; không hứa recovery nếu file bị xóa trực tiếp bằng API hoặc lifecycle.
- Không dùng object versioning/soft delete giả định có sẵn. Không tự thay lifecycle rules của bucket; không đặt retention giả. Nếu copy/restore không an toàn ở capability hiện tại thì giữ object và báo giới hạn, không downgrade âm thầm thành permanent delete.

## 9. Bucket Manager, public domain và analytics

- List tất cả bucket được cấp quyền theo account/jurisdiction/pagination; hiển thị tên, storage class, location hint/jurisdiction thực, creation date, privacy status và metrics nếu có. Không đoán region từ tên. Create bucket với validation theo Cloudflare hiện hành, Standard mặc định; advanced có location/jurisdiction/class khi API hỗ trợ. Không gọi bucket create lặp khi response mơ hồ, reconcile tên/metadata trước khi retry. Create Drive có manifest riêng theo mục 8.
- Settings cho bucket: CORS status, storage class nếu chỉnh được qua API, lifecycle/lock thông tin đọc nếu có quyền, endpoint copy. Không ép người dùng cấu hình tất cả để upload. Không tự xóa/sửa lifecycle, lock hoặc CORS rules bên ngoài. Bucket name không rename native; không tạo migration bucket tự động.
- Public access/r2.dev/custom domain là hành động nâng cao tách Share. Private mặc định. Cảnh báo public bucket có thể công khai mọi object, không chỉ file đã chọn; không bật với managed bucket chứa metadata/trash. Kiểm tra zone thuộc account, domain hợp lệ, quyền và conflict, dùng R2 custom domain API chính thức, trạng thái pending/active/error thực. Không tạo DNS trùng hoặc route ngoài account, không dùng r2.dev như production CDN. Presigned URLs vẫn dùng S3 endpoint, không đổi host sang custom domain. Disable public không đồng nghĩa đã thu hồi mọi CDN cache; giải thích giới hạn.
- Analytics ưu tiên R2 metrics endpoint (`GET /accounts/{account_id}/r2/metrics`) và GraphQL analytics API nếu cần chi tiết theo bucket, scope/schema xác minh. Hiển thị storage bytes, object count, class, thời điểm dữ liệu, metric scope account/bucket đúng theo response. Nếu chỉ có account aggregate, không chia đều cho bucket; không tải toàn object list định kỳ để tính metric giả. Cache ngắn hạn, refresh khi user yêu cầu.
- Cost estimate: Standard tại thời điểm đặc tả: 10 GB-month free, Class A 1 triệu, Class B 10 triệu mỗi tháng; Standard storage $0.015/GB-month, Class A $4.50/million, Class B $0.36/million, egress R2 không tính phí. Kiểm tra pricing hiện hành trước khi code; free tier account-level và theo loại storage, không áp riêng từng bucket; Infrequent Access có retrieval/minimum storage duration và giá khác, không dùng công thức Standard cho IA. Label `Estimate`, ghi giả định, đơn vị GB decimal vs GiB, dữ liệu usage chưa đủ thì chỉ ước tính storage và không bịa request costs. Không hiển thị 10 GB là quota cứng, không chặn upload sau mức free. Không tự phát sinh subscription/chi phí ngoài hành động đã được user xác nhận.

## 10. API Access — sử dụng Cloudflare R2 trực tiếp từ ứng dụng khác

### 10.1. Luồng tạo credentials

- API Access độc lập với login/session signer. List credentials thuộc account theo khả năng API thật, phân loại `FlareArc integration`, `Share`, `Session`, `Other` nếu metadata xác minh được. Chỉ hiện secret lúc tạo. Không giả định có thể đọc secret cũ hoặc list mọi token với OAuth scope create. Nếu thiếu list permission, hiển thị `Created in this session` và link trang quản lý Cloudflare; không fake danh sách rỗng.
- Form: tên thân thiện, bucket cụ thể (mặc định một bucket), permission `Read only` hoặc `Read & Write`, expiry (7/30/90 ngày, nếu provider hỗ trợ; mặc định 30 ngày; no expiration chỉ nếu user chọn rõ và API cho phép). Giải thích Read & Write bao gồm quyền xóa object, không phải upload-only. Không chọn account-wide Admin R2 hoặc all buckets mặc định. Hiển thị preview quyền, warning về managed prefix nếu có. Token creation phải được user chủ động xác nhận mỗi lần; không tạo developer token để chạy upload thông thường.
- Dùng policy bucket item và derive S3 credentials theo mục 4.2. Tên token có prefix `flarearc-drive-integration-` + tên user đã validate và suffix unique; không chứa secret. Không expose raw API token. Response secret-bearing chỉ trả cho session vừa tạo qua TLS, no-store; frontend memory của dialog, mask mặc định, Reveal/Copy, cảnh báo lưu an toàn, clear khi đóng/navigate/logout. Không đưa vào SSR. Nếu response mất, secret không lấy lại được: reconcile token ID/name khi đủ quyền và hướng dẫn revoke/create mới, không auto-mint liên tục.
- Hiển thị endpoint đúng jurisdiction, bucket, region `auto`, Access Key ID, Secret Access Key, expiry, permissions. Copy từng field, Copy `.env` và snippet config; secret thật chỉ xuất hiện sau create và copy theo thao tác user. Không tự tải file secret, không tự gửi sang app khác. Khuyến cáo giữ secret server-side/env/secret manager; không nhúng trong browser/mobile binary, không commit .env.
- Revoke: hiển thị rõ token ID/name, scope và hậu quả integration có thể ngừng; xác minh ownership/quyền và user confirm, gọi API delete/revoke chính thức. Không revoke token khác chỉ vì tên trùng. Rotate: create token mới → người dùng chuyển app sang key mới → explicit revoke cũ; không tự revoke trước khi user cập nhật. Không lưu secret dài hạn tại FlareArc. Integration tiếp tục hoạt động độc lập khi FlareArc offline/logout nếu token còn hiệu lực.

### 10.2. Temporary credentials

- Nếu API/OAuth hỗ trợ: form chọn bucket, permission, TTL hợp lệ, optional prefix/object; dùng R2 Temporary Credentials API với parent token được phép hoặc cơ chế local signing chính thức nếu SDK hỗ trợ đúng contract. Kiểm tra parent access, TTL, operation scope, prefix semantics và không cấp rộng hơn parent. Parent nội bộ chỉ tồn tại RAM, expiry phải bao phủ TTL cần cấp; nếu không thể thì giảm TTL với consent hoặc disable, không tạo parent vô hạn. Temporary credential gồm Access Key ID, Secret Access Key và Session Token; code mẫu phải có cả 3. Không giả vờ là long-lived key; hiển thị expiry và phụ thuộc parent. Không tự tạo credential khi xem form.
- Nếu endpoint/capability không khả dụng, hiển thị lý do + link tài liệu; không làm UI submit thành công giả. Không tự xây STS/OAuth provider mới, không đưa parent secret vào browser.

### 10.3. Integration Guide

Cung cấp snippet chạy được theo SDK hiện hành: JavaScript/TypeScript AWS SDK v3, Python boto3, Rust aws-sdk-s3, Go AWS SDK v2, PHP AWS SDK, Java AWS SDK v2, AWS CLI, Rclone, Docker env và cURL presigned URL. Tái sử dụng template đơn giản, không tạo code generator framework. Ưu tiên JS/Python/AWS CLI/Rclone ở UI. Snippet lấy secret từ env, đúng endpoint/region và session token nếu có; ví dụ list/upload/download, điều chỉnh theo permission. cURL dùng signed URL hoặc SigV4 chính thức, không gửi Bearer token giả tới S3. Docker không bake secret vào image. Rclone config hướng dẫn interactive hoặc env an toàn. Link docs mỗi SDK; không cần chạy từng snippet trong agent session.

Ví dụ env (placeholder, không phải secret thật):

```dotenv
S3_ENDPOINT=https://ACCOUNT_ID.r2.cloudflarestorage.com
S3_BUCKET=my-drive
S3_REGION=auto
AWS_ACCESS_KEY_ID=YOUR_ACCESS_KEY_ID
AWS_SECRET_ACCESS_KEY=YOUR_SECRET_ACCESS_KEY
# AWS_SESSION_TOKEN=YOUR_SESSION_TOKEN  # only for temporary credentials
```

API Integration ở đây là **Cloudflare R2 S3 API chính thức**, không phải public API mới do FlareArc tự cấp key. Các endpoint nội bộ của Drive phục vụ UI, authenticated bằng session hiện có, không quảng cáo như API developer ổn định.

## 11. Backend contract và bảo mật

### 11.1. Tổ chức code/API

Tuân theo cấu trúc repo thật; không bắt buộc tạo từng file đúng tên dưới đây. Một module `drive` hoặc `r2` với models, Cloudflare REST wrapper, S3/signing, transfer state, metadata/operations và UI routes/components là đủ. Tái sử dụng auth, HTTP client, ApiError, middleware và validation. Không thêm repository pattern, event bus, DI framework hoặc service layer nhiều tầng nếu không cần.

Nhóm operation nội bộ (dùng Axum endpoints/Leptos server functions theo convention hiện có; route dưới đây chỉ là gợi ý, không phải Cloudflare endpoints):

| Nhóm | Hành động |
|---|---|
| `/api/drive/buckets` | list, create, details, delete, capability, CORS, domains, metrics |
| `/api/drive/objects` | list/search cursor, head, folder create, copy/move/rename, bulk action |
| `/api/drive/transfers` | prepare, sign-part batch, status/reconcile, complete, pause/abort |
| `/api/drive/links` | download/preview URL, create share, revoke share nếu hỗ trợ |
| `/api/drive/preferences` | favorite/recent operations |
| `/api/drive/trash` | list, trash, restore, permanent delete |
| `/api/drive/credentials` | capability, list, create, temporary, revoke |

Model đủ dùng: `BucketRef`, `BucketInfo`, `ObjectEntry` (file/folder), `ObjectSnapshot`, `Capabilities`, `TransferState`, `PartPlan`, `SignedRequest`, `ConflictPolicy`, `BulkResult`, `TrashEntry`, `CredentialSummary`, `CredentialCreated` (secret-bearing, không Debug/log). Trả cursor opaque và stable ID; response error gồm code, message dễ hiểu, retryable, provider status/request ID nếu an toàn, item-level errors. Không trả raw provider body chứa secret. Các request mutation dùng POST/PUT/DELETE đúng convention, không GET gây mutation.

### 11.2. Quy tắc bảo mật bắt buộc

- Server-side authorization cho mọi operation; ID do client gửi không phải bằng chứng quyền. Kiểm tra session, current user, account membership và bucket thuộc account/jurisdiction trước khi gọi API; không dùng cache của user/account khác. Transfer IDs opaque, server kiểm tra owner và operation/expiry. Không cho client yêu cầu ký arbitrary method/path/host/query hoặc upload ID không thuộc binding. Không dựa vào UI disabled để bảo mật.
- CSRF protection cho cookie-based mutation/signing, SameSite/Secure/HttpOnly session hiện có, validate origin với config đáng tin, chống session fixation, không mở CORS của app backend cho mọi domain. Rate limit theo user/account và global memory limits; bounded JSON body, part count, pagination, job size, timeouts; direct transfer lớn không nới body limit toàn app.
- Presigned URL là bearer capability: sign đúng operation/object/part, TTL ngắn, headers cần thiết; không cung cấp bucket-level URL; không claim single-use. Không mặc định bảo đảm exact content-length bằng presign nếu SDK/browser/provider không hỗ trợ; kiểm tra trước/HEAD sau, cảnh báo giới hạn; không hứa quota protection tuyệt đối. Quyền cấp cho user được xác thực và scope thấp nhất. Không cấp public write URL vô hạn.
- SSRF: endpoint được derive từ allowlisted Cloudflare hosts/jurisdiction; không follow arbitrary redirects với Authorization; không lấy URL từ user làm remote import. TLS verification, safe URL encoding, escape filenames/content, no inline untrusted HTML, CSP/referrer policy. Không thực thi file, shell hoặc code từ R2.
- Secret management theo mục 4/10: no-store, redact query/headers/errors, no Debug secret, memory only, không gửi secret nội bộ vào browser, không log token IDs cùng secret. Credential dành cho developer chỉ được reveal sau user consent và không lưu lại. Không chia sẻ file/bucket public tự động.
- Không tự thay IAM role, OAuth registration, billing, lifecycle, lock, DNS hoặc public exposure nếu không nằm trong user action. Nếu có config/capability không thể xác minh, fail closed với hướng dẫn cụ thể, không để auth bypass hoặc mock production.

## 12. Unit tests — viết cùng code, chỉ chạy cuối

Không đặt mục tiêu coverage 100%. Viết test tập trung vào nghiệp vụ dễ sai, pure logic hoặc mock HTTP/S3 boundary nhỏ nếu cần; không dùng Cloudflare thật, không tự dựng test framework phức tạp. Test fixture không chứa credential thật. Không viết browser/visual/UI snapshot/E2E tests trong nhiệm vụ này.

Các nhóm bắt buộc có unit test phù hợp:

1. Key/path: UTF-8, spaces/special chars, key length byte, folder marker vs zero-byte file, object và prefix trùng tên, prefix boundary, reserved namespace, descendant move, encoding không double encode.
2. Listing/search: common prefixes + objects, pagination/cursor, không trùng page, partial search, stale response/account scope nếu logic xử lý có thể test bằng state thuần.
3. Permissions/credentials: resource policy đúng bucket/jurisdiction, group mapping read/write, missing scope/role, secret derivation fixture, internal expiry/TTL cap, endpoint builder, no wildcard, session/account isolation, reject mismatched transfer. Không cần test SDK cryptographic implementation thay vendor.
4. CORS: rule đã đủ không update, merge bảo toàn existing rules, origin chính xác, headers/ETag, deny untrusted origin, conflict handling. Không dùng mutation probe.
5. Multipart: 0-byte/small threshold, minimum/last part, equal size, max 10.000 parts, checked arithmetic/limits, part ordering/duplicate/missing, resume missing parts, invalid upload ID, conflict on completion, retry classification, canceled event/late response, progress không double count, ambiguous write reconciliation.
6. Copy/move/trash: không delete nếu copy/verification fail, source changed, destination conflict, partial bulk results, restore conflict, pending manifest reconciliation, public bucket không được dùng metadata/trash. Mock provider khi cần để xác minh call order, không test UI.
7. Share/integration/analytics: TTL cap theo credential, read-only share, temporary session token handling, revoke scope check, cost formula/free-tier scope, unknown metrics không biến thành 0.

Giữ tests deterministic (fixed clock/fixtures khi cần), không phụ thuộc network, không sleep dài. Không chạy từng test khi vừa viết; sửa source/test contract trong quá trình code, chỉ chạy sau khi hoàn tất theo mục 13.

## 13. Kiểm tra cuối và bàn giao

Chỉ bắt đầu phần này khi toàn bộ code đã hoàn thiện. Dùng lệnh đúng với Cargo features/scripts của repo, không chạy cả lệnh ví dụ và lệnh tương đương trùng nhau. Thứ tự đề xuất:

```bash
# 1. Format một lượt theo convention của repository
cargo fmt --all
# 2. Chạy unit tests một lượt với feature server/SSR cần thiết
cargo test --locked --features ssr
# 3. Production build cả SSR và WASM/assets
cargo leptos build --release
```

Nếu repo có canonical test/build script khác, dùng script đó thay thế; bảo đảm tests mới thực sự được compile/run và build kiểm tra cả SSR/WASM. Chỉ chạy lint cuối nếu repo bắt buộc; không thêm cargo check trùng production build. Dockerfile/Compose phải tương thích; chỉ build Docker nếu đây là canonical build hoặc thay đổi Docker cần xác minh và môi trường có quyền, không lặp native + Docker một cách vô ích. Formatter không được làm mất thay đổi người dùng; review diff cuối, không refactor/lint hàng loạt phần không liên quan.

Nếu lệnh fail, sửa gom nguyên nhân và chỉ chạy lại lệnh bị ảnh hưởng (và build/test liên quan khi thay đổi làm kết quả trước không còn đáng tin). Không skip failing tests hoặc báo success giả. Nếu thiếu toolchain/quyền/build resource, ghi rõ lệnh nào chưa chạy và lý do; không coi đó là PASS. **Không browser/UI test, không E2E, không Cloudflare API mutation thật trong bước kiểm tra cuối.**

Bàn giao: source tích hợp vào FlareArc, route/sidebar và UI hoàn chỉnh, config/README cập nhật (OAuth scopes cần thêm, R2 activation, permission/role, direct transfer/CORS, fallback, no-database limitations, secrets, run/build instructions), danh sách file thay đổi, kết quả lệnh thật và blocker cần user xác minh. Không yêu cầu người dùng tự viết phần code còn thiếu vì agent dừng ở plan. Không đưa dependency/version giả hoặc kết quả benchmark chưa chạy.

### 13.1. Checklist E2E dành riêng cho chủ dự án (agent không thực hiện)

- Login bằng OAuth cũ vẫn dùng Tunnel/DNS/Access bình thường; mở Drive với account có R2 và account chưa kích hoạt, thử read-only/missing token provisioning role. Reconnect scope mới nếu cần, kiểm tra không yêu cầu paste key mặc định.
- Tạo managed private Drive, chọn bucket hiện hữu, kiểm tra CORS merge không mất rule cũ, không tự public bucket. Kéo thả file nhỏ, zero-byte, file Unicode, thư mục lồng; upload file lớn multipart, nhiều file đồng thời. Kiểm tra Network panel cho thấy payload đi thẳng R2, không qua FlareArc, progress/ETA thật.
- Pause/resume multipart, tắt/mở mạng, cancel, refresh tab và chọn lại file, thử logout/restart để thấy giới hạn resume đúng; thử conflict Keep both/Replace/Skip, URL hết hạn, token hết hạn, lỗi CORS. Kiểm tra file sau upload bằng ứng dụng R2 chính thức.
- Folder list/pagination/search, grid/list, keyboard/mobile, preview ảnh/PDF/video/text, multi-select, rename/move/copy, Trash/Restore và permanent delete ordinary bucket; lỗi partial không mất bản gốc. Favorite/Recent persistence đúng scope. Kiểm tra file public/managed warnings.
- Share link mở ở browser chưa login, kiểm tra expiry và behavior logout/revoke; API Access tạo read-only/read-write, copy `.env`, dùng AWS CLI/Rclone/SDK từ app ngoài, thử ngoài bucket bị từ chối; revoke/rotate, temporary credentials nếu có. Không thấy secret trong log/SSR/localStorage.
- Kiểm tra dung lượng/metrics/estimate đúng dashboard, UI loading/empty/error, responsive, focus, cảm giác thao tác nhanh. Chủ dự án đánh giá chất lượng UI/UX thực tế; agent không tự tuyên bố đã pass checklist này.

## 14. Tài liệu chính thức cần đối chiếu khi setup

Các nguồn dưới đây đã được tham khảo để viết spec (30/11/2026). Agent đọc phiên bản hiện hành, đặc biệt scope, limits, SDK support và schema có thể thay đổi. Không coi spec là bằng chứng live account hiện tại được cấp quyền.

- [R2 authentication, bucket policy, token → S3 credentials](https://developers.cloudflare.com/r2/api/tokens/)
- [Account API token provisioning via OAuth — 01/10/2026](https://developers.cloudflare.com/changelog/post/2026-10-01-account-api-token-provisioning/)
- [Account-owned tokens](https://developers.cloudflare.com/fundamentals/api/get-started/account-owned-tokens/), [create tokens via API](https://developers.cloudflare.com/fundamentals/api/how-to/create-via-api/), [account token API](https://developers.cloudflare.com/api/resources/accounts/subresources/tokens/)
- [OAuth clients](https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/), [public OAuth client announcement](https://developers.cloudflare.com/changelog/post/2026-06-03-public-oauth-clients/)
- [Cloudflare R2 REST API](https://developers.cloudflare.com/api/resources/r2/), [R2 S3 compatibility](https://developers.cloudflare.com/r2/api/s3/api/), [Rust SDK example](https://developers.cloudflare.com/r2/examples/aws/aws-sdk-rust/)
- [Presigned URLs](https://developers.cloudflare.com/r2/api/s3/presigned-urls/), [CORS](https://developers.cloudflare.com/r2/buckets/cors/), [upload/multipart](https://developers.cloudflare.com/r2/objects/upload-objects/), [limits](https://developers.cloudflare.com/r2/platform/limits/)
- [Conditional operations](https://developers.cloudflare.com/r2/api/s3/conditional-operations/), [R2-specific extensions](https://developers.cloudflare.com/r2/api/s3/extensions/), [consistency](https://developers.cloudflare.com/r2/reference/consistency/)
- [Temporary credentials](https://developers.cloudflare.com/r2/api/s3/temporary-credentials/), [data location](https://developers.cloudflare.com/r2/reference/data-location/), [public buckets](https://developers.cloudflare.com/r2/buckets/public-buckets/)
- [Pricing](https://developers.cloudflare.com/r2/pricing/), [metrics and analytics](https://developers.cloudflare.com/r2/platform/metrics-analytics/), [error codes](https://developers.cloudflare.com/r2/api/error-codes/)

**Tiêu chí hoàn thành:** đúng nghiệp vụ, không mất dữ liệu do thao tác sai, không lộ credential, transfer trực tiếp khi đủ capability, trải nghiệm file manager đẹp và dễ dùng, API integration sử dụng Cloudflare R2 thật, giữ kiến trúc hiện tại, unit tests được viết và chạy cuối, production build thành công hoặc blocker được báo trung thực. Không cần thêm phase, report dài hoặc UI/E2E test của agent. Bắt đầu sửa source trực tiếp sau bước setup.

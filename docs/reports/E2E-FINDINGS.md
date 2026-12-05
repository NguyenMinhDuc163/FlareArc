# Ghi nhận E2E FlareArc

Ngày kiểm tra: 2026-12-05, Asia/Ho_Chi_Minh. Target: https://flarearc.ndtech.io.vn. Nhánh: `test/e2e-user-flows`.

Runtime đọc được `/app/VERSION=1.0.0`, image `nguyenduc1603/flarearc:latest`. Đây là kết quả kiểm tra đọc/giao diện trên bản đang deploy, không phải chứng nhận toàn bộ nghiệp vụ. Không sửa ứng dụng, runtime `.env`, OAuth client, Cloudflare resources hoặc CI/CD. Các ca CRUD đã được viết nhưng không chạy theo phạm vi người dùng chọn.

## Kết quả và ngưỡng chấp nhận

| Lượt | Phạm vi | Kết quả | Cách hiểu |
| --- | --- | --- | --- |
| Khảo sát có phiên hợp lệ | 48 ca UI/form/tab/public | 36 PASS, 5 FAIL, 7 BLOCKED | PASS chỉ là assertions giao diện ban đầu; kiểm tra phản hồi API lúc đổi tab chưa đầy đủ |
| Rà lại kịch bản | Form D1, wizard Remote Access, 13 template Workers, theme | 3 PASS, 1 BLOCKED | Ba form hoạt động sau chỉnh selector/cách chờ; theme chưa kiểm tra lại được vì phiên mất hiệu lực |
| Chạy bộ cuối cùng | 52 ca gồm 4 CRUD bị khóa mặc định | 2 PASS public, 50 BLOCKED | Phiên không còn được server chấp nhận; không suy ra 50 chức năng lỗi |

Ngưỡng cơ bản: HTML/JS/WASM tải được, giao diện đã hydrate trước tương tác, thao tác form/tab có phản hồi, API đọc hoàn tất trong 30 giây và không có lỗi JS chưa xử lý. Khi thêm kiểm tra pending API/HTTP errors vào kịch bản, cần chạy lại nhóm có đăng nhập sau khi xử lý các điều kiện dưới đây. Không đủ điều kiện để kết luận toàn bộ chức năng đã đạt.

Artifact mặc định bị thay thế giữa các lần chạy; trace lượt khảo sát đầu không được giữ như hồ sơ lâu dài. Các request ID và mốc giờ trong ghi nhận dưới đây dùng để đối chiếu log container/provider.

Kết quả chi tiết của lượt cuối được sinh tại [E2E-REPORT.md](E2E-REPORT.md). Bộ test và ma trận những phần chưa được chứng nhận nằm trong [hướng dẫn E2E](../../e2e/README.md).

## Vấn đề cần review

### E2E-01 — Phiên FlareArc mất hiệu lực sau phản hồi 401 từ API KV

Mức ưu tiên đề xuất: **cao** vì chặn các ca tiếp theo; chưa kết luận nguyên nhân gốc là quyền, token bị thu hồi hay vòng đời token.

Bằng chứng:

- Đã lưu cookie FlareArc local và dùng cùng state giữa các ca, không chạy logout/revoke.
- Lúc **18:12:40 (11:12:40 UTC)**, container ghi GET `/accounts/{account}/storage/kv/namespaces` trả **401**, Cloudflare code **10000**, request ID `a6529dfa2c2b9ae8-SIN`.
- Ca theme sau đó bị đưa về Login; kiểm tra lại `/settings` bằng state đã lưu cũng về `/login`.
- Container giữ cấu hình idle 24 giờ, absolute 168 giờ; thời gian khởi động được inspect là 17:48:00 cùng ngày, `RestartCount=0` tại thời điểm kiểm tra. Không có bằng chứng rằng TTL cấu hình đã hết trong vài phút này.
- Trong source hiện tại, [Guard::map](../../src/server/guard.rs#L108) xóa phiên khi nhận `Unauthenticated`; [Cloudflare envelope](../../src/server/cf/envelope.rs#L144) phân loại một số phản hồi 401 theo hướng đó.

Chuỗi sự kiện phù hợp với việc phản hồi 401 làm session bị kết thúc. Source là căn cứ để điều tra, không chứng minh nguyên nhân gốc của token trên provider. Cần kiểm tra grant thực tế và phản hồi KV trước khi quyết định đổi cách xử lý 401; không tăng TTL hoặc bỏ xác thực chỉ để test chạy tiếp.

Giữ browser mở hoặc lưu thêm cookie không khôi phục được entry đã bị backend xóa. Username/password Google cũng không giải quyết được vấn đề này. Auth state vẫn được giữ local, không đưa lên Git.

### E2E-02 — Runtime chưa yêu cầu scope Mail, API Mail trả 403

Phân loại: **cấu hình/quyền runtime chưa sẵn sàng**. Chưa sửa.

Bằng chứng:

- Đọc chọn lọc environment của container `flarearc`: `CF_OAUTH_SCOPES` không có scope chứa `mail`/`email`; không in client secret hoặc token.
- Trong khoảng **18:10:38–18:10:43**, log provider trả **403** cho các endpoint Routing settings, DNS setup, destinations, routing rules, Sending subdomains và suppressions.
- Ví dụ: `/zones/{zone}/email/routing` request ID `a6529aff0d6c9c44-SIN`; `/accounts/{account}/email/routing/addresses` request ID `a6529b112d085f34-SIN`.
- Một số endpoint RPC của FlareArc phản ánh lỗi này bằng HTTP 500. Đây là trạng thái response đã quan sát, không đủ để kết luận tiến trình server crash.
- Sáu tab Mail có thể mở được, nhưng điều đó không chứng minh thao tác Routing/Sending hoạt động. Kết quả PASS giao diện ban đầu không được dùng làm PASS nghiệp vụ Mail.

Cần đối chiếu scope IDs đã đăng ký trên OAuth client với scope runtime, áp dụng cấu hình và cấp lại consent trước khi kiểm tra nghiệp vụ. Cập nhật client ở Dashboard riêng lẻ không làm session đang dùng tự có quyền mới. Không đoán scope ID từ permission label, không đổi `account-api-tokens.write` đang đăng ký sang tên khác khi chưa xác minh registry/client.

### E2E-03 — Remote Access inventory chưa tải xong trong 30 giây

Phân loại: **không đạt ngưỡng thời gian đọc**, cần điều tra độ trễ. Không kết luận toàn bộ RDP/SSH/VNC bị hỏng.

Bằng chứng:

- Mở `/remote-access` qua sidebar: skeleton danh sách vẫn hiện sau 30 giây.
- Trace của lượt đầu: `list_zones` và `list_tunnels` hoàn tất HTTP 200; `remote_devices` còn pending khi ca hết thời gian. Trạng thái trace `-1` là chưa nhận response lúc kết thúc test, không phải HTTP status của server.
- Kết quả tương tự xuất hiện ở hai ca đầu có chờ inventory.
- Khi tách kiểm tra wizard khỏi thời gian tải inventory, **Add device → hiển thị form → chọn phương thức** đạt trong khoảng 2,3 giây.
- Log backend ghi nhiều lượt đọc cấu hình tunnel trong luồng inventory. Source [Remote Access inventory](../../src/server/ops/remote_access.rs#L917) có bước tìm tunnel service theo hostname; đây là hướng cần kiểm tra, chưa chứng minh là nguyên nhân duy nhất.

Cần đo số lượng tài nguyên, thời gian Cloudflare response và số lần đọc cấu hình trùng trước khi sửa. Không tăng timeout toàn suite để che hiện tượng.

### E2E-04 — R2 chưa vào được các tab quản lý file trong phiên thử

Phân loại: **BLOCKED capability/onboarding**, chưa kiểm tra upload/download.

Màn hình R2 Cloud mở được, nhưng navigation bảy tab không xuất hiện trong phiên đã dùng. Các ca tab được đánh BLOCKED, không tính PASS. Chưa xác minh nguyên nhân cuối cùng giữa optional consent, product setup và bucket khả dụng. Cần hoàn tất luồng quyền/capability và chỉ định bucket thử trước khi chạy CRUD; không tự tạo token/bucket hoặc thay CORS trong lượt chỉ đọc này.

## Lỗi kịch bản đã tách khỏi lỗi sản phẩm

| Ghi nhận | Xử lý trong bộ test | Xác minh |
| --- | --- | --- |
| Click ngôn ngữ ngay sau reload, trước hydration | Chờ `html[data-hydrated="1"]` | Login đổi EN/VI, reload và đổi lại đạt |
| Nút mở D1 tên `New database`, khác label dự kiến `Create database` | Chấp nhận đúng label opener của bản đang chạy; nút xác nhận vẫn có scope dialog | Mở/hủy form đạt |
| `.ws-configure h3` khớp cả tiêu đề và resource binding | Scope assertion vào tiêu đề đầu tiên | Chọn 13 template đạt ở lượt rà lại UI; chưa chứng nhận binding/resource API đều thành công |
| Form Remote Access bị phụ thuộc inventory chưa hoàn tất | Ca wizard không chờ danh sách để assert form độc lập; ca inventory vẫn giữ ngưỡng riêng | Wizard đạt; inventory vẫn cần điều tra |
| Theme chưa có `data-theme` nhưng browser ưu tiên light | Đọc fallback bằng `prefers-color-scheme`, không mặc định dark | Chưa chạy lại được sau sửa kịch bản vì session đã bị từ chối |
| Đổi tab có thể assert trước khi API resource hoàn tất | Theo dõi pending API, chờ render/loading và đọc HTTP error | Đã nạp/list bộ test; lượt cuối có auth bị chặn, cần kiểm tra lại khi có phiên hợp lệ |

Không sửa code sản phẩm để làm các ca trên xanh. Không có kết quả unit test, source build hoặc E2E mutation trong báo cáo này.

## Giới hạn và bước tiếp theo

1. Review E2E-01 để có phiên test ổn định; không chia sẻ mật khẩu Google qua chat hay lưu vào repository.
2. Đối chiếu runtime scopes/grant cho Mail; hoàn tất capability R2 rồi chạy lại nhóm đọc với cùng bộ test.
3. Đo và điều tra inventory Remote Access.
4. Chỉ sau đó mới chạy CRUD trên account/zone/bucket thử đã được chỉ định và được cho phép.

Các luồng deployment, gửi/nhận mail thật, kết nối SSH/RDP/VNC, MCP client và các thao tác dữ liệu nâng cao chưa được xác minh. Ma trận E2E ghi rõ từng phần; không gọi việc mở màn hình là kiểm tra trọn module.

## Bản sửa sau kiểm tra

Trạng thái: **đã sửa source và chuẩn bị `.env` local; chưa build/deploy, chưa xác nhận E2E trên bản sửa**. Các kết quả khảo sát ở trên vẫn là kết quả của image cũ.

| Vấn đề | Thay đổi | Giới hạn xác minh |
| --- | --- | --- |
| Resource 401 kết thúc toàn bộ phiên | REST và raw Cloudflare client kiểm tra lại `/accounts?per_page=1` bằng chính token đó. Account còn truy cập được thì trả lỗi quyền tài nguyên; account cũng từ chối xác thực thì vẫn kết thúc phiên. Verification timeout/lỗi trả upstream error, không tự replay mutation. | Chưa biên dịch hoặc chạy trên binary mới; cần kiểm tra cả token thật sự bị thu hồi và thiếu quyền riêng của KV |
| Remote Access đọc ingress lặp theo từng application | Đọc cấu hình mỗi tunnel một lần trong mỗi inventory request, tối đa 6 request đồng thời; tra hostname trong map local, không cache xuyên account/session | Chưa đo lại thời gian trên image mới; không tăng timeout để đổi kết quả cũ |
| Runtime thiếu Mail scopes | Thêm 8 ID Mail/Zone Settings đã đối chiếu gói Wrangler chính thức vào `.env`, giữ mọi scope cũ và optional token scope; có backup local được gitignore | Chưa thay env container hay grant. Cần client đã đăng ký các ID này và cấp consent mới sau khi áp dụng deployment |

Không thêm KV scope vào base grant khi chưa xác minh đăng ký trên client, tránh làm hỏng đăng nhập của các module đang dùng. R2 vẫn dùng optional consent hiện có; không tạo credential hoặc thay CORS trong bản sửa này.

Rà source và rustfmt cho ba file Rust thay đổi đã hoàn tất. `cargo fmt --all -- --check` còn báo format có sẵn ở một số file DNS/D1/Mail không thuộc bản sửa; không sửa lan sang các file đó. Không chạy cargo build/check/clippy/test, frontend/WASM/Docker build hoặc CI/CD.

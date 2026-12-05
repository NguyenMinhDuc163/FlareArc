# Thiết lập thủ công khi không dùng FlareArc

[English](MANUAL-SETUP.md)

Nếu FlareArc không hoạt động, đăng nhập đúng tài khoản Cloudflare và kiểm tra tài nguyên hiện có trước khi thay đổi. Giữ kín credential. Dashboard cũng có thể bị ảnh hưởng bởi sự cố Cloudflare hoặc thiếu quyền.

Tên menu theo tài liệu tiếng Anh đã đối chiếu và có thể khác theo đợt cập nhật. Nếu nút khác, dùng quy trình chính thức được liên kết bên dưới.

Thay mọi ví dụ bằng giá trị thật. Hướng dẫn không tự chạy lệnh hoặc thay đổi tài nguyên.

## Mục lục công việc

- [Chọn tài khoản và công việc](#account)
- [Thêm hoặc sửa bản ghi DNS](#dns-record)
- [Tạo Tunnel và kết nối máy chủ](#tunnel-connector)
- [Kết nối dịch vụ qua hostname](#tunnel-public)
- [Định tuyến mạng IP riêng](#tunnel-private)
- [Triển khai dự án Pages từ Git](#pages-git)
- [Gắn tên miền riêng cho Pages](#pages-domain)
- [Kiểm tra môi trường và cài đặt Pages](#pages-settings)
- [Tạo và xác minh Worker cơ bản](#workers-create)
- [Cấu hình workers.dev và truy cập công khai](#workers-endpoint)
- [Liên kết tài nguyên Cloudflare với Worker](#workers-binding)
- [Đặt biến hoặc giá trị bí mật cho Worker](#workers-secret)
- [Kiểm tra phiên bản và lưu lượng Worker](#workers-release)
- [Gắn tên miền hoặc route Worker](#workers-routing)
- [Cấu hình lịch Worker](#workers-cron)
- [Xem nhật ký và hành vi HTTP Worker](#workers-observe)
- [Tạo bucket R2 riêng tư và tải tệp](#r2-bucket)
- [Cho phép origin trình duyệt cụ thể](#r2-cors)
- [Tạo quyền S3 có giới hạn](#r2-keys)
- [Chia sẻ tạm một đối tượng](#r2-presigned)
- [Tạo D1 và chạy truy vấn an toàn](#d1-query)
- [Kết nối mã ứng dụng với D1](#d1-connect)
- [Kiểm tra khôi phục D1 theo thời điểm](#d1-restore)
- [Chủ động nhập SQL hoặc chuyển CSV](#d1-import)
- [Chuyển tiếp mail tới hộp thư đã xác minh](#mail-routing)
- [Xác minh tên miền gửi và gửi mail](#mail-sending)
- [Kết nối backend qua SMTP hoặc REST](#mail-credentials)
- [Bảo vệ ứng dụng tự lưu trữ](#access-app)
- [Tạo và gắn chính sách Access](#access-policy)
- [Tạo Single Redirect](#redirect)
- [Kết nối RDP trong trình duyệt](#rdp-browser)
- [Mở SSH trong trình duyệt](#ssh-browser)
- [Mở desktop VNC trong trình duyệt](#vnc-browser)
- [Kết nối bằng client SSH, RDP hoặc VNC](#remote-native)
- [Chuẩn bị SSH tích hợp FlareArc](#ssh-operator)
- [Kết nối client MCP với FlareArc](#mcp)
- [Kiểm tra tùy chọn và quyền truy cập](#preferences)
- [Dùng client RDP gốc](#rdp-native)
- [Dùng SSH gốc qua Access](#ssh-native)
- [Dùng VNC viewer gốc qua route riêng](#vnc-native)
- [Tạo namespace KV cho binding](#workers-kv)

- [Chỉ kích hoạt R2 khi cần lưu trữ](#r2-activation)

- [Thiết lập tổ chức Zero Trust](#zero-trust)

- [Thêm hoặc kích hoạt tên miền cho tác vụ cần domain](#domain-readiness)

- [Cấp quyền truyền file cho FlareArc](#r2-transfers)

<a id="account"></a>

## Chọn tài khoản và công việc

**Trước khi bắt đầu:** Đăng nhập bằng tài khoản có quyền cho công việc cần làm.

1. Tại dash.cloudflare.com, chọn tài khoản sở hữu tài nguyên. Zone là một tên miền; Workers, D1 và R2 không bắt buộc có zone.
2. Mở sản phẩm cần dùng. Nếu cần tên miền, chọn Onboard a domain và làm theo hướng dẫn DNS trước khi đổi nameserver.
3. Nếu thiếu quyền, nhờ quản trị viên kiểm tra Members cùng vai trò/phạm vi tài nguyên. Chỉ kết nối lại FlareArc bằng luồng đăng nhập hiện có.

**Xác minh kết quả:** Xác nhận thấy đúng tài khoản và tài nguyên; quay lại FlareArc và chủ động tải lại.

**Giới hạn và xử lý lỗi:** Quyền OAuth không vượt quyền thành viên Cloudflare. Số lượng chưa rõ không có nghĩa tài nguyên bằng không.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-members/manage/), [Cloudflare 2](https://developers.cloudflare.com/fundamentals/manage-domains/add-site/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="dns-record"></a>

## Thêm hoặc sửa bản ghi DNS

**Trước khi bắt đầu:** Cần zone phù hợp, quyền sửa DNS và đích thật do nhà cung cấp dịch vụ cấp.

1. Chọn tài khoản và tên miền, rồi DNS → Records → Add record, hoặc Edit bản ghi trùng đã có.
2. Với A, nhập Name api và IPv4 công khai thật; 203.0.113.10 chỉ để minh họa. AAAA nhận IPv6; CNAME nhận hostname, không nhận URL. MX cần độ ưu tiên mail; TXT cần đúng giá trị nhà cung cấp.
3. Kiểm tra Proxy status và TTL; dùng Auto khi phù hợp. Bấm Save rồi kiểm tra bản ghi, không tạo trùng nếu thao tác hết thời gian chờ.

**Xác minh kết quả:** Xác minh loại/tên/giá trị đã lưu, phân giải DNS sau khi hết cache và dịch vụ thực tế riêng biệt.

**Giới hạn và xử lý lỗi:** Proxy chỉ dành cho lưu lượng phù hợp; xác minh, mail và giao thức không hỗ trợ có thể cần DNS only.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/dns/manage-dns-records/how-to/create-dns-records/), [Cloudflare 2](https://developers.cloudflare.com/dns/manage-dns-records/), [Cloudflare 3](https://developers.cloudflare.com/dns/manage-dns-records/reference/dns-record-types/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="tunnel-connector"></a>

## Tạo Tunnel và kết nối máy chủ

**Trước khi bắt đầu:** Cần máy chủ kết nối ra ngoài và quyền sửa Tunnel; chỉ cần tên miền khi cung cấp hostname công khai.

1. Chọn tài khoản → Networking → Tunnels → Create Tunnel. Đặt tên home-server rồi Create Tunnel; tái sử dụng Tunnel quản lý từ xa nếu phù hợp.
2. Trong Setup Environment chọn đúng OS và kiến trúc. Tự chạy lệnh được tạo ở Install and Run trên máy connector.
3. Chờ connector kết nối rồi chọn Continue. Kiểm tra trạng thái Tunnel và danh sách connector.

**Xác minh kết quả:** Connector đã kết nối/trạng thái Healthy chứng minh kết nối Tunnel, chưa chứng minh dịch vụ gốc hoạt động.

**Giới hạn và xử lý lỗi:** Giữ kín token được tạo. Tunnel quản lý cục bộ dùng cấu hình trên máy connector; không thay bằng luồng ingress từ xa.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/tunnel/get-started/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/get-started/create-remote-tunnel/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="tunnel-public"></a>

## Kết nối dịch vụ qua hostname

**Trước khi bắt đầu:** Cần dịch vụ cloudflared truy cập được, Tunnel đã kết nối và tên miền phù hợp.

1. Với dịch vụ riêng tư, tạo ứng dụng Access giới hạn cho app.example.com trước theo hướng dẫn Access bên dưới.
2. Mở Networking → Tunnels → Tunnel → Routes → Add route → Published application. Nhập Hostname app và chọn example.com.
3. Nhập Service URL mà connector truy cập được, ví dụ http://localhost:3000 chỉ khi cùng network namespace. Nếu UI tách Type và URL, chọn HTTP rồi nhập localhost:3000.
4. Kiểm tra thứ tự route, xung đột và DNS. Tài liệu Tunnel ghi Add route, hướng dẫn Routes ghi Save; dùng nút cuối đang hiển thị, rồi đọc lại route và CNAME trước khi tạo thêm.

**Xác minh kết quả:** Mở hostname bằng danh tính dự kiến. Kiểm tra riêng DNS, Access, connector và origin; tải lại chẩn đoán FlareArc khi quay về.

**Giới hạn và xử lý lỗi:** Kết nối nhanh là luồng phối hợp, không phải wizard Cloudflare. Nếu kết quả từng phần, kiểm tra ID đã có trước; không tạo trùng hoặc bỏ kiểm tra.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/routes/add-routes/), [Cloudflare 2](https://developers.cloudflare.com/tunnel/get-started/), [Cloudflare 3](https://developers.cloudflare.com/tunnel/concepts/routing/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="tunnel-private"></a>

## Định tuyến mạng IP riêng

**Trước khi bắt đầu:** Cần Tunnel cloudflared đã kết nối và quyền truy cập mạng/client.

1. Mở Networking → Routes → Create route → Tunnel CIDR.
2. Chọn connector, nhập IP/CIDR nhỏ nhất cần dùng. Chọn đúng virtual network nếu dải IP trùng nhau, rồi Create route.
3. Cấu hình đăng ký Cloudflare One Client, split tunnel và chính sách mạng theo tài liệu mạng riêng; kiểm tra thay đổi chính sách toàn tài khoản trước.

**Xác minh kết quả:** Kết nối client được phép và kiểm tra dịch vụ đích, không chỉ mục route.

**Giới hạn và xử lý lỗi:** Tạo route không tự đưa lưu lượng client vào Tunnel. Route CIDR khác hostname ứng dụng công khai.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/routes/add-routes/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="pages-git"></a>

## Triển khai dự án Pages từ Git

**Trước khi bắt đầu:** Cần kho mã bạn có thể cấp quyền cùng cấu hình build đúng framework.

1. Mở Workers & Pages → Create application nếu có → Get started hoặc Continue to Pages → Import an existing Git repository.
2. Cấp quyền GitHub/GitLab, chọn kho mã → Begin setup. Nếu thiếu kho mã, kiểm tra quyền Cloudflare GitHub App; nhà cung cấp hỗ trợ kho riêng không có nghĩa FlareArc tự tìm được kho riêng.
3. Nhập tên dự án, Production branch và framework. Dùng đúng Build command, Build output directory, Root directory; Vite thường dùng npm run build và dist, không áp dụng cho mọi dự án.
4. Chọn Save and deploy; xem log build và URL production. Sửa mã quản lý qua Git tại kho mã.

**Xác minh kết quả:** Xác nhận bản triển khai production và mở URL; nhánh preview là môi trường riêng.

**Giới hạn và xử lý lỗi:** Pages và Workers Builds là hai luồng khác nhau. Tải mã thô không biên dịch dự án framework. Tăng scope FlareArc không sửa quyền Git còn thiếu.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/pages/get-started/git-integration/), [Cloudflare 2](https://developers.cloudflare.com/pages/configuration/build-configuration/), [Cloudflare 3](https://developers.cloudflare.com/pages/configuration/git-integration/github-integration/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="pages-domain"></a>

## Gắn tên miền riêng cho Pages

**Trước khi bắt đầu:** Cần dự án Pages hoạt động và quyền với hostname/DNS cần dùng.

1. Chọn Workers & Pages → dự án Pages → Custom domains → Set up a custom domain.
2. Nhập site.example.com → Continue. Kiểm tra DNS hiện có trước khi chấp nhận thay đổi; tên miền gốc cần zone trong tài khoản dự án.
3. Với DNS tên miền phụ ở ngoài Cloudflare, gắn vào Pages trước rồi thêm CNAME tới hostname pages.dev của dự án tại nhà cung cấp DNS.

**Xác minh kết quả:** Chờ tên miền/chứng chỉ hoạt động rồi mở HTTPS.

**Giới hạn và xử lý lỗi:** Bản ghi DNS hiện có có thể thuộc dịch vụ khác. Kiểm tra trước khi thay thế.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/pages/configuration/custom-domains/), [Cloudflare 2](https://developers.cloudflare.com/pages/configuration/preview-deployments/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="pages-settings"></a>

## Kiểm tra môi trường và cài đặt Pages

**Trước khi bắt đầu:** Cần quyền với dự án và biết nhánh production.

1. Chọn dự án Pages → Settings. Trong Build, kiểm tra lệnh build, thư mục output/root và Branch control.
2. Cấu hình riêng môi trường production hoặc preview cần dùng. Dùng phần biến môi trường/binding theo tài liệu; mã hóa dữ liệu nhạy cảm thay vì commit vào Git.
3. Chỉ cấu hình Deploy hooks khi cần, giữ kín URL hook. Chủ động triển khai rồi xem log.

**Xác minh kết quả:** Xác minh đúng môi trường và kết quả build; lưu cài đặt không tự triển khai lại mã đã chạy.

**Giới hạn và xử lý lỗi:** Workers Builds có cài đặt khác. Dùng tài liệu riêng thay vì giả định có cùng nút Pages.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/pages/configuration/build-configuration/), [Cloudflare 2](https://developers.cloudflare.com/pages/functions/bindings/), [Cloudflare 3](https://developers.cloudflare.com/pages/configuration/deploy-hooks/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-create"></a>

## Tạo và xác minh Worker cơ bản

**Trước khi bắt đầu:** Cần quyền sửa Workers; không bắt buộc tên miền riêng.

1. Mở Workers & Pages → Create application. Learning path ghi Create Worker → Deploy; hướng dẫn Dashboard mới bắt đầu bằng template/Git. Dùng biến thể có trong tài liệu và tài khoản của bạn.
2. Với luồng trình sửa cơ bản/Hello World, đặt tên Worker và triển khai mã tĩnh: export default { fetch() { return Response.json({ ok: true }); } };. Nếu không có trình sửa, dùng hướng dẫn CLI chính thức.
3. Kiểm tra bản triển khai thật, mở URL workers.dev đã bật và xác minh JSON trả về. Với Worker quản lý bằng Git, sửa trong kho mã thay vì mã build tải xuống.

```
export default {
  fetch() { return Response.json({ ok: true }); }
};
```

**Xác minh kết quả:** Đọc lại lưu lượng đang hoạt động và chủ động gọi địa chỉ. Tải lên/lưu chưa đồng nghĩa triển khai production.

**Giới hạn và xử lý lỗi:** Tên nút tạo, template và trình sửa khác nhau giữa các tài liệu hiện tại; đợt cập nhật của Cloudflare có thể cần phương án CLI được liên kết.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/learning-paths/workers/get-started/first-worker/), [Cloudflare 2](https://developers.cloudflare.com/workers/get-started/dashboard/), [Cloudflare 3](https://developers.cloudflare.com/workers/get-started/guide/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-endpoint"></a>

## Cấu hình workers.dev và truy cập công khai

**Trước khi bắt đầu:** Cần Worker hiện có và quyền cài đặt tài khoản.

1. Mở Workers & Pages. Tại Your subdomain dùng Change để cấu hình tên miền phụ workers.dev; kiểm tra ảnh hưởng tới Worker hiện có trước khi đổi tên.
2. Với Worker hiện có, mở Workers & Pages → chọn Worker → Domains. Xem workers.dev và Preview URLs riêng. Thiết lập subdomain cấp tài khoản nằm trong phần subdomain của tài khoản Workers & Pages; không đổi tên địa chỉ tài khoản đã tồn tại.
3. Chủ động lưu cài đặt truy cập rồi đọc lại URL đã bật và kiểm tra truy cập.

**Xác minh kết quả:** Xác nhận cả bản triển khai hoạt động lẫn định tuyến được bật.

**Giới hạn và xử lý lỗi:** Đăng nhập FlareArc không bảo vệ yêu cầu HTTP tới Worker. Tắt workers.dev không tắt tên miền riêng hoặc route.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/routing/workers-dev/), [Cloudflare 2](https://developers.cloudflare.com/workers/versions-and-deployments/version-urls/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-binding"></a>

## Liên kết tài nguyên Cloudflare với Worker

**Trước khi bắt đầu:** Cần tài nguyên trong cùng tài khoản và quyền sửa Worker.

1. Chọn Workers & Pages → Worker → Bindings → Add binding. Chọn loại tài nguyên theo tài liệu của dịch vụ.
2. Với D1, chọn D1 database, nhập Variable name DB rồi chọn cơ sở dữ liệu. Với KV/R2, chọn đúng namespace/bucket; nếu chưa có, tạo tại sản phẩm tương ứng trước.
3. Xác nhận bằng nút lưu/triển khai binding đang hiển thị. Đọc lại liên kết và dùng env.DB trong mã; liên kết dịch vụ/email cần cấu hình và điều kiện riêng theo tài liệu.

**Xác minh kết quả:** Xác minh đúng tài nguyên và tên biến, rồi chủ động thực hiện thao tác ứng dụng dự kiến.

**Giới hạn và xử lý lỗi:** Binding cấp quyền tài nguyên cho mã. Gỡ binding không xóa dữ liệu. Cấu hình Git có thể ghi đè chỉnh sửa Dashboard.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/d1/get-started/), [Cloudflare 2](https://developers.cloudflare.com/workers/runtime-apis/bindings/), [Cloudflare 3](https://developers.cloudflare.com/kv/get-started/), [Cloudflare 4](https://developers.cloudflare.com/r2/get-started/workers-api/), [Cloudflare 5](https://developers.cloudflare.com/workers/runtime-apis/bindings/service-bindings/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-secret"></a>

## Đặt biến hoặc giá trị bí mật cho Worker

**Trước khi bắt đầu:** Cần biết giá trị nào nhạy cảm và môi trường nhận thay đổi.

1. Chọn Workers & Pages → Worker → Settings → Variables and Secrets → Add.
2. Chọn Secret cho khóa API/mật khẩu; nhập Variable name và Value trong UI Cloudflare. Biến văn bản thuần chỉ dùng cho cấu hình không nhạy cảm.
3. Chọn Deploy khi sẵn sàng. Cập nhật ứng dụng sử dụng nếu đổi khóa; không dán credential thật vào trợ giúp, Git hay ảnh chia sẻ.

**Xác minh kết quả:** Xác nhận tên đã tồn tại và ứng dụng dùng được mà không in giá trị.

**Giới hạn và xử lý lỗi:** Không thể đọc lại giá trị Secret. Thay đổi có thể tác động production ngay; hoàn tác mã không khôi phục Secret.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/secrets/), [Cloudflare 2](https://developers.cloudflare.com/workers/configuration/environment-variables/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-release"></a>

## Kiểm tra phiên bản và lưu lượng Worker

**Trước khi bắt đầu:** Cần Worker hiện có, phiên bản tốt đã biết và đánh giá tương thích dữ liệu.

1. Chọn Workers & Pages → Worker → Deployments. Kiểm tra ID phiên bản và phần trăm production hiện tại.
2. Với triển khai từng phần, làm theo luồng tài liệu để chọn hai phiên bản và tổng phần trăm bằng 100. Phương án CLI dùng wrangler versions upload rồi wrangler versions deploy.
3. Với chỉnh sửa qua editor, dùng Edit code → mũi tên cạnh Deploy → Save để tạo phiên bản chưa kích hoạt; rồi Deployments → Promote deployment. Kiểm tra trước khi đổi lưu lượng hoặc hoàn tác, sau đó đọc lại phiên bản/lỗi.

**Xác minh kết quả:** ID phiên bản hoạt động và lưu lượng phải khớp phương án đã duyệt.

**Giới hạn và xử lý lỗi:** Hoàn tác đổi lưu lượng mã, không khôi phục dữ liệu, cron hoặc tên miền. Nút Dashboard có thể khác; dùng hướng dẫn CLI nếu không có nút phù hợp.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/workers/versions-and-deployments/gradual-deployments/), [Cloudflare 2](https://developers.cloudflare.com/workers/versions-and-deployments/rollbacks/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-routing"></a>

## Gắn tên miền hoặc route Worker

**Trước khi bắt đầu:** Cần zone hoạt động phù hợp, không xung đột DNS/Tunnel/Pages.

1. Chọn Workers & Pages → Worker → Settings → Domains & Routes → Add. Chọn Custom Domain khi Worker là máy chủ gốc.
2. Nhập api.example.com, kiểm tra ảnh hưởng DNS/chứng chỉ rồi Add Custom Domain. Với route trước máy chủ có proxy hiện có, làm theo tài liệu Routes và dùng mẫu hẹp.
3. Đọc lại tên miền/route cùng trạng thái chứng chỉ trước khi chủ động gọi hostname.

**Xác minh kết quả:** Kiểm tra riêng định tuyến và phản hồi HTTP thực tế.

**Giới hạn và xử lý lỗi:** Không ghi đè hostname gắn với dịch vụ khác. Custom Domain và route xử lý máy chủ gốc khác nhau.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/), [Cloudflare 2](https://developers.cloudflare.com/workers/configuration/routing/routes/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-cron"></a>

## Cấu hình lịch Worker

**Trước khi bắt đầu:** Mô-đun đã triển khai phải xuất hàm xử lý scheduled.

1. Với Worker quản lý qua Dashboard, chọn Workers & Pages → Worker → Settings → Triggers → Cron Triggers.
2. Thêm biểu thức UTC năm trường, ví dụ 0 * * * * để chạy mỗi giờ, qua nút lịch đang hiển thị. Giữ các lịch còn cần.
3. Với dự án Wrangler/Git, quản lý triggers.crons trong cấu hình; chủ động triển khai và chờ thay đổi có hiệu lực.

**Xác minh kết quả:** Kiểm tra lịch và bằng chứng lần chạy sau trong Cron events/Logs.

**Giới hạn và xử lý lỗi:** Thêm lịch không chạy ngay. UTC khác múi giờ địa phương; có thể cần vài phút để áp dụng.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/workers/configuration/cron-triggers/), [Cloudflare 2](https://developers.cloudflare.com/workers/runtime-apis/handlers/scheduled/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-observe"></a>

## Xem nhật ký và hành vi HTTP Worker

**Trước khi bắt đầu:** Cần Worker đã triển khai; tránh ghi dữ liệu nhạy cảm vào log.

1. Mở Workers & Pages → Worker → Logs → Live theo hướng dẫn xem thời gian thực.
2. Chủ động gửi yêu cầu an toàn tới đúng địa chỉ rồi xem sự kiện tương ứng. Dùng mục số liệu Worker với đúng khoảng thời gian.
3. Nếu Playground trình duyệt không đọc được phản hồi, kiểm tra CORS, Access và chuyển hướng; dùng client phù hợp thay vì giảm xác thực.

**Xác minh kết quả:** Phản hồi chỉ chứng minh yêu cầu đó. Log trống hoặc được lấy mẫu không chứng minh dịch vụ hoạt động tốt.

**Giới hạn và xử lý lỗi:** Cloudflare áp dụng thời hạn lưu và lấy mẫu. Log trực tiếp FlareArc chỉ lưu tạm, việc che dữ liệu có thể bỏ sót.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/workers/observability/logs/real-time-logs/), [Cloudflare 2](https://developers.cloudflare.com/workers/observability/metrics-and-analytics/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="r2-bucket"></a>

## Tạo bucket R2 riêng tư và tải tệp

**Trước khi bắt đầu:** Cần R2 khả dụng và chủ động chấp nhận đăng ký/chi phí sử dụng nếu có.

1. Chọn Storage & databases → R2 → Overview. Nếu cần kích hoạt, tự xem và duyệt checkout trước khi tiếp tục.
2. Dùng Create bucket trong R2, chọn tên chữ thường duy nhất như app-files và kiểm tra vị trí/jurisdiction. Giữ tắt truy cập công khai. Nếu nút tạo khác, dùng tài liệu bucket/phương án CLI.
3. Mở bucket, dùng Upload để chọn tệp không nhạy cảm. Kiểm tra key và kích thước trong danh sách đối tượng.

**Xác minh kết quả:** Xác minh đối tượng hoàn tất, không chỉ tiến độ truyền byte.

**Giới hạn và xử lý lỗi:** R2 gốc không có Drive Trash tương đương. Không sửa metadata .flarearc/ hay bật công khai để sửa lỗi tải lên.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/r2/get-started/), [Cloudflare 2](https://developers.cloudflare.com/r2/buckets/create-buckets/), [Cloudflare 3](https://developers.cloudflare.com/r2/objects/upload-objects/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="r2-cors"></a>

## Cho phép origin trình duyệt cụ thể

**Trước khi bắt đầu:** Cần biết chính xác origin ứng dụng, phương thức và header cần dùng.

1. Mở R2 → bucket → Settings → CORS Policy → Add CORS policy → JSON.
2. Với ví dụ tải PUT, đặt AllowedOrigins ["https://app.example.com"], AllowedMethods ["PUT"], AllowedHeaders ["Content-Type"], ExposeHeaders ["ETag"]. Chỉ điều chỉnh theo yêu cầu thật của client.
3. Kiểm tra toàn bộ chính sách rồi Save. Thử lại yêu cầu từ đúng origin với URL ký còn hiệu lực.

```
[{
  "AllowedOrigins": ["https://app.example.com"],
  "AllowedMethods": ["PUT"],
  "AllowedHeaders": ["Content-Type"],
  "ExposeHeaders": ["ETag"]
}]
```

**Xác minh kết quả:** Xác minh preflight và thao tác dự kiến; lỗi CORS có thể che lỗi URL hết hạn.

**Giới hạn và xử lý lỗi:** CORS không phải xác thực. Không dùng origin wildcard hoặc bật bucket công khai để sửa mọi lỗi.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/r2/buckets/cors/), [Cloudflare 2](https://developers.cloudflare.com/r2/api/s3/presigned-urls/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="r2-keys"></a>

## Tạo quyền S3 có giới hạn

**Trước khi bắt đầu:** R2 đã kích hoạt; có quyền tạo token user/account phù hợp.

1. Mở R2 object storage → Account Details → API Tokens → Manage. Chọn Create User API token hoặc Create Account API token theo quyền của bạn.
2. Chọn Object Read hoặc Object Read and Write, chỉ chọn bucket cần dùng cùng hạn dùng nếu có, rồi chủ động tạo token.
3. Lưu Access Key ID và Secret Access Key chỉ hiển thị một lần tại backend tin cậy. Dùng S3 endpoint tài khoản; chọn endpoint jurisdiction theo tài liệu khi cần.

**Xác minh kết quả:** Dùng thao tác đọc quyền tối thiểu với bucket đã chọn và xác minh không truy cập được nơi ngoài phạm vi.

**Giới hạn và xử lý lỗi:** Credential S3 khác OAuth FlareArc. Không đưa secret vào mã trình duyệt hay tệp kết nối chia sẻ.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/r2/api/tokens/), [Cloudflare 2](https://developers.cloudflare.com/r2/get-started/s3/), [Cloudflare 3](https://developers.cloudflare.com/r2/reference/data-location/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="r2-presigned"></a>

## Chia sẻ tạm một đối tượng

**Trước khi bắt đầu:** Cần bucket riêng tư và bộ ký S3 ở máy chủ tin cậy.

1. Đọc đúng bucket và object key từ R2. Chọn GET để tải xuống, đúng đối tượng và thời hạn ngắn.
2. Tạo presigned URL bằng ví dụ S3 SDK chính thức với credential giới hạn ở backend; không giả định có nút chia sẻ gốc tương đương.
3. Chỉ gửi URL cho người nhận dự kiến; với yêu cầu trình duyệt, cấu hình đúng origin CORS nếu cần.

**Xác minh kết quả:** Kiểm tra đúng thao tác và hạn dùng; không dán URL ký thật vào nội dung trợ giúp.

**Giới hạn và xử lý lỗi:** Ai giữ URL đều có thể thực hiện thao tác được cấp đến khi hết hạn. URL không biến toàn bucket thành công khai.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/r2/api/s3/presigned-urls/), [Cloudflare 2](https://developers.cloudflare.com/r2/examples/aws/aws-sdk-js-v3/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="d1-query"></a>

## Tạo D1 và chạy truy vấn an toàn

**Trước khi bắt đầu:** Cần quyền sửa D1; chọn đúng cơ sở dữ liệu/vị trí trước khi ghi.

1. Chọn D1 SQL database trong Dashboard tài khoản → Create Database. Đặt tên app-db và kiểm tra tùy chọn vị trí/jurisdiction đang hiển thị.
2. Mở cơ sở dữ liệu đã chọn → Console. Nhập SELECT 1 AS ok; rồi chủ động thực thi.
3. Kiểm tra dòng trả về. Xem riêng thay đổi schema/cột/index; dùng tham số ràng buộc cho đầu vào ứng dụng.

```
SELECT 1 AS ok;
```

**Xác minh kết quả:** Kết quả cần có ok = 1; điều này chưa chứng minh bảng ứng dụng đã tồn tại.

**Giới hạn và xử lý lỗi:** D1 dùng ngữ nghĩa SQLite, không có TCP host/port chung hay DATABASE_URL PostgreSQL.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/d1/get-started/), [Cloudflare 2](https://developers.cloudflare.com/d1/configuration/data-location/), [Cloudflare 3](https://developers.cloudflare.com/d1/best-practices/query-d1/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="d1-connect"></a>

## Kết nối mã ứng dụng với D1

**Trước khi bắt đầu:** Cần xác định mã chạy trong Workers hay backend bên ngoài tin cậy.

1. Với Workers, chọn Worker → Bindings → Add binding → D1 database; đặt tên DB và chọn cơ sở dữ liệu cùng tài khoản. Lưu/triển khai theo UI.
2. Dùng env.DB.prepare("SELECT 1 AS ok").first() trong hàm xử lý có xác thực của bạn. Với backend bên ngoài, dùng REST API D1 theo tài liệu và token máy chủ giới hạn quyền.
3. Nếu dùng Worker proxy tự triển khai, tự triển khai và kiểm tra truy vấn được phép cùng xác thực. Xem dữ liệu trả về nhưng không lộ token.

**Xác minh kết quả:** Xác minh đúng binding/cơ sở dữ liệu và kết quả đọc chủ động.

**Giới hạn và xử lý lỗi:** Cloudflare không có mục gốc tương đương chính sách, khóa một lần và vòng đời Gateway FlareArc. Proxy là kiến trúc thay thế, không phải bản sao.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/d1/tutorials/build-an-api-to-access-d1/), [Cloudflare 2](https://developers.cloudflare.com/d1/get-started/), [Cloudflare 3](https://developers.cloudflare.com/api/resources/d1/subresources/database/methods/query/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="d1-restore"></a>

## Kiểm tra khôi phục D1 theo thời điểm

**Trước khi bắt đầu:** Cần đúng cơ sở dữ liệu, bản xuất hiện tại và thời điểm khôi phục đã duyệt.

1. Chọn cơ sở dữ liệu và xem lịch sử Time Travel/bookmark trong giao diện được hỗ trợ. Nếu không có nút Dashboard, dùng tài liệu Wrangler Time Travel chính thức.
2. Ghi lại ID cơ sở dữ liệu và timestamp UTC/bookmark đã chọn, xuất dữ liệu hiện tại rồi kiểm tra ảnh hưởng tới dữ liệu ghi sau thời điểm đó.
3. Sau khi kiểm tra, dùng wrangler d1 time-travel restore app-db --bookmark=&lt;reviewed-bookmark&gt; cho cơ sở dữ liệu đã chọn. Thay app-db và bookmark bằng đích đã duyệt; xem kết quả trước khi thử lại.

**Xác minh kết quả:** Đọc schema/dữ liệu đã khôi phục và xác minh ứng dụng.

**Giới hạn và xử lý lỗi:** Khôi phục thay đổi dữ liệu thật. Thời hạn tùy gói/phiên bản lưu trữ; trợ giúp không tự khôi phục.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/d1/reference/time-travel/), [Cloudflare 2](https://developers.cloudflare.com/d1/best-practices/import-export-data/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="d1-import"></a>

## Chủ động nhập SQL hoặc chuyển CSV

**Trước khi bắt đầu:** Cần bản sao lưu, schema đã kiểm tra và đúng cơ sở dữ liệu đích.

1. Kiểm tra câu SQL, encoding, phụ thuộc và thao tác phá hủy. Tệp nhị phân SQLite phải được chuyển sang SQL được hỗ trợ trước.
2. Dùng Wrangler d1 execute theo tài liệu với đúng cơ sở dữ liệu, --remote và --file đã kiểm tra. CSV cần chuyển đổi/ánh xạ cột chủ động; không giả định Cloudflare có bản sao tác vụ CSV FlareArc.
3. Xem kết quả câu lệnh/tác vụ rồi truy vấn bảng dự kiến. Nếu nhập bị gián đoạn, kiểm tra phần đã tồn tại trước khi tiếp tục.

**Xác minh kết quả:** Xác nhận schema và số dòng dự kiến; kết quả từng phần không phải thành công toàn bộ.

**Giới hạn và xử lý lỗi:** Giữ kín bản xuất dữ liệu. Sao lưu R2 cần đúng tài khoản và jurisdiction, khác với Time Travel.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/d1/best-practices/import-export-data/), [Cloudflare 2](https://developers.cloudflare.com/d1/platform/limits/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="mail-routing"></a>

## Chuyển tiếp mail tới hộp thư đã xác minh

**Trước khi bắt đầu:** Cần tên miền DNS Cloudflare và hộp thư bạn kiểm soát; kiểm tra DNS mail hiện có trước.

1. Chọn Compute → Email Service → Email Routing → Onboard Domain. Chọn tên miền, kiểm tra thay đổi MX/SPF/DKIM rồi Done sau khi xử lý xung đột mail hiện có.
2. Trong Destination Addresses, gửi địa chỉ hộp thư đích, mở email xác minh rồi chọn Verify email address.
3. Chọn tên miền → Routing Rules → Create routing rule. Nhập Email pattern support, Action Send to an email cùng Destination đã xác minh → Save.

**Xác minh kết quả:** Chủ động gửi thư từ hộp thư khác, kiểm tra hộp thư đích/thư rác và hoạt động Cloudflare.

**Giới hạn và xử lý lỗi:** Routing không tạo hộp thư. Kiểm tra phạm vi catch-all và địa chỉ có dấu cộng; bật chuyển tiếp chưa chứng minh giao thư.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/email-service/get-started/route-emails/), [Cloudflare 2](https://developers.cloudflare.com/email-service/configuration/email-routing-addresses/), [Cloudflare 3](https://developers.cloudflare.com/email-service/configuration/domains/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="mail-sending"></a>

## Xác minh tên miền gửi và gửi mail

**Trước khi bắt đầu:** Cần đủ điều kiện Email Sending, DNS Cloudflare và quyền sửa bản ghi mail.

1. Mở Compute → Email Service → Email Sending → Onboard Domain. Chọn tên miền và kiểm tra bản ghi gửi/bounce SPF, DKIM, MX, DMARC được tạo.
2. Giữ cấu hình MX/SPF/DMARC đang hoạt động; xử lý xung đột rồi Done. Xác nhận Cloudflare đã xác minh và người gửi/nhận được phép theo gói thật.
3. Dùng Worker binding, REST hoặc SMTP theo tài liệu với credential giới hạn. Chủ động gửi một thư tới người nhận đủ điều kiện, rồi xem kết quả và hoạt động.

**Xác minh kết quả:** Phân biệt đã nhận/đang chờ, đã giao, bị trả lại và bị chặn gửi.

**Giới hạn và xử lý lỗi:** Gói Free yêu cầu địa chỉ nhận đã xác minh. Tính năng không phải hộp thư và không bỏ qua chặn gửi hoặc giới hạn gói.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/email-service/get-started/send-emails/), [Cloudflare 2](https://developers.cloudflare.com/email-service/configuration/domains/), [Cloudflare 3](https://developers.cloudflare.com/email-service/configuration/destination-addresses/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="mail-credentials"></a>

## Kết nối backend qua SMTP hoặc REST

**Trước khi bắt đầu:** Cần tên miền gửi đã xác minh và backend tin cậy lưu token giới hạn.

1. Trong phần API token Cloudflare, tạo token có quyền Email Sending mà thao tác theo tài liệu yêu cầu, chỉ cho tài khoản cần dùng.
2. Với SMTP, dùng cài đặt TLS smtp.mx.cloudflare.net theo tài liệu, username api_token và token làm mật khẩu. Với REST, dùng endpoint gửi của tài khoản trong ví dụ chính thức.
3. Lưu credential trong môi trường/kho bí mật backend, rồi chủ động gửi tới người nhận đủ điều kiện và xem kết quả Cloudflare.

**Xác minh kết quả:** Đọc trạng thái giao/trả lại thật; kết nối thành công không bảo đảm giao thư.

**Giới hạn và xử lý lỗi:** Không đưa token vào JavaScript phía client hoặc tệp xuất công khai. Mở hướng dẫn không tạo credential.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/email-service/get-started/send-emails/), [Cloudflare 2](https://developers.cloudflare.com/fundamentals/api/get-started/create-token/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="access-app"></a>

## Bảo vệ ứng dụng tự lưu trữ

**Trước khi bắt đầu:** Cần zone hoạt động phù hợp và nhà cung cấp danh tính/tổ chức Access đã cấu hình.

1. Mở Zero Trust → Access controls → Applications → Create new application → Self-hosted and private → Add public hostname.
2. Chọn đúng domain/subdomain/path, thêm chính sách Access giới hạn, chọn nhà cung cấp danh tính và Session Duration, rồi Create.
3. Với origin nội bộ, cấu hình route Tunnel sau đó. Làm theo hướng dẫn kiểm tra token để ngăn đi thẳng vào origin bỏ qua Access.

**Xác minh kết quả:** Kiểm tra cả danh tính được phép lẫn bị từ chối; xem chính sách và hostname ứng dụng.

**Giới hạn và xử lý lỗi:** Tạo bảo vệ Access trước khi công khai dịch vụ riêng tư. Chính sách tồn tại chưa chứng minh đã gắn vào ứng dụng.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/self-hosted-public-app/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/policy-management/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="access-policy"></a>

## Tạo và gắn chính sách Access

**Trước khi bắt đầu:** Cần biết danh tính dự kiến cùng mọi ứng dụng dùng chung chính sách.

1. Mở Zero Trust → Access controls → Policies → Add a policy. Nhập Policy name, Action và Session duration.
2. Thêm Include hẹp, điều kiện Require bắt buộc và ngoại lệ Exclude khi cần. Chủ động xem Allow, Block, Bypass hoặc Service Auth, rồi Save.
3. Gắn chính sách vào ứng dụng Access dự kiến. Dùng Policy tester với danh tính hiện có đủ điều kiện, đồng thời kiểm tra truy cập được phép/bị từ chối thật.

**Xác minh kết quả:** Đọc lại liên kết ứng dụng và kết quả kiểm tra.

**Giới hạn và xử lý lỗi:** Bypass bỏ kiểm tra Access. Sửa chính sách dùng lại ảnh hưởng mọi ứng dụng đã gắn; chỉ tạo chính sách chưa cấp quyền cho ứng dụng.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/policy-management/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="redirect"></a>

## Tạo Single Redirect

**Trước khi bắt đầu:** Lưu lượng hostname nguồn phải qua proxy; bạn kiểm soát URL đích.

1. Chọn zone → Rules overview → Create rule → Redirect Rule. Nhập Rule name.
2. Chọn Custom filter expression hẹp cho old.example.com, đặt Target URL tĩnh https://new.example.com. Dùng 302 tạm thời khi phù hợp; kiểm tra giữ chuỗi truy vấn.
3. Kiểm tra vòng lặp và độ ưu tiên, rồi Deploy hoặc Save as Draft. Đặt quy tắc cụ thể trước quy tắc bao quát.

**Xác minh kết quả:** Chủ động gọi nguồn, kiểm tra HTTP status/Location trước khi dùng chuyển hướng vĩnh viễn.

**Giới hạn và xử lý lỗi:** Single Redirect không phải DNS hoặc Page Rules cũ. 307/308 giữ phương thức yêu cầu; cần xem kỹ yêu cầu có dữ liệu nhạy cảm.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/rules/url-forwarding/single-redirects/create-dashboard/), [Cloudflare 2](https://developers.cloudflare.com/rules/url-forwarding/single-redirects/settings/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="rdp-browser"></a>

## Kết nối RDP trong trình duyệt

**Trước khi bắt đầu:** Cần Windows RDP được hỗ trợ dùng TLS/Negotiate, tên miền phù hợp, Tunnel và danh tính Access.

1. Trong Networking → Routes tạo Tunnel CIDR cho máy chủ; tại Zero Trust → Access controls → Targets → Add a target, chọn IP cùng virtual network.
2. Theo tài liệu browser-RDP để tạo hostname/DNS công khai cùng ứng dụng Access tự lưu trữ. Bật Allow access through browser-based RDP, SSH, or VNC sessions → RDP; chọn đúng target/cổng và chính sách danh tính giới hạn.
3. Kiểm tra từng thay đổi Gateway dùng chung tại Zero Trust → Traffic controls → Firewall policies. Quy tắc cho phép Infrastructure Target có thể ảnh hưởng mọi target; không thay thế phân quyền Access.
4. Dùng App Launcher hoặc URL trực tiếp theo tài liệu, xác thực Access rồi tài khoản Windows. Không mở cổng RDP thô ra Internet.

**Xác minh kết quả:** Xác minh đúng desktop Windows bằng danh tính được phép.

**Giới hạn và xử lý lỗi:** RDP trình duyệt khác SSH/VNC và client gốc. Xem đủ điều kiện chính thức; Tunnel Healthy chưa phải phiên RDP thành công.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-browser/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="ssh-browser"></a>

## Mở SSH trong trình duyệt

**Trước khi bắt đầu:** Cần máy SSH truy cập được, tên miền phù hợp, Tunnel kết nối và chính sách Access giới hạn.

1. Trong Networking → Tunnels → Tunnel → Routes → Add route → Published application, chọn ssh.example.com. Dùng Service SSH, localhost:22 chỉ khi connector truy cập được dịch vụ đó.
2. Tạo ứng dụng Access tự lưu trữ khớp hostname trước để giới hạn truy cập. Sửa tại Zero Trust → Access controls → Applications; bật Allow access through browser-based RDP, SSH, or VNC sessions → SSH rồi lưu.
3. Xác nhận yêu cầu username/danh tính máy chủ trong tài liệu browser-rendering, rồi mở https://ssh.example.com và đăng nhập Access.

**Xác minh kết quả:** Xác minh terminal kết nối đúng máy chủ.

**Giới hạn và xử lý lỗi:** Đây là browser rendering Cloudflare, khác SSH tích hợp FlareArc. Browser rendering dùng hostname, không dùng đường dẫn riêng.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-browser-rendering/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="vnc-browser"></a>

## Mở desktop VNC trong trình duyệt

**Trước khi bắt đầu:** Cần máy VNC hoạt động và Access giới hạn trên hostname phù hợp.

1. Kiểm tra cổng VNC thật tại máy; display :1 thường dùng 5901. Giữ máy chủ ở mạng riêng.
2. Trong Networking → Tunnels → Tunnel → Routes → Add route → Published application, chọn vnc.example.com, Service TCP cùng địa chỉ/cổng máy VNC truy cập được.
3. Sửa ứng dụng Access tự lưu trữ khớp hostname → bật Allow access through browser-based RDP, SSH, or VNC sessions → VNC. Kiểm tra yêu cầu danh tính/username máy chủ, lưu rồi mở hostname.

**Xác minh kết quả:** Đăng nhập bằng danh tính dự kiến rồi xác minh desktop/credential VNC theo yêu cầu.

**Giới hạn và xử lý lỗi:** Không dùng loại route SSH hoặc RDP cho luồng VNC được mô tả. Cổng và bản triển khai máy chủ có thể khác.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/vnc-browser-rendering/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/non-http/browser-rendering/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="remote-native"></a>

## Kết nối bằng client SSH, RDP hoặc VNC

**Trước khi bắt đầu:** Chọn một phương thức gốc được hỗ trợ và giữ tiến trình connector/client hoạt động.

1. Với SSH gốc qua hostname được bảo vệ, dùng route Tunnel SSH cùng Access, cài cloudflared phía client và đặt SSH ProxyCommand với cloudflared access ssh --hostname %h theo tài liệu. Xác minh host key SSH.
2. Với RDP gốc qua hostname được bảo vệ, dùng Service RDP và Access. Chạy cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389 trên client rồi mở RDP tới localhost:13389 bằng credential Windows.
3. Với VNC gốc qua mạng riêng, tạo Tunnel CIDR cần dùng, đăng ký Cloudflare One Client và kiểm tra split tunnel/chính sách mạng. Mở VNC viewer tới IP riêng và cổng VNC thật bằng credential máy chủ.

**Xác minh kết quả:** Xác minh từng client gốc tới đúng máy và danh tính không được phép vẫn bị từ chối.

**Giới hạn và xử lý lỗi:** Đây là các phương án riêng. FlareArc có thể cung cấp cầu nối TCP localhost; dùng hướng dẫn kết nối đã kiểm tra cho phương thức đang chọn. Không cần mở cổng thô ra Internet.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-cloudflared-authentication/), [Cloudflare 3](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="ssh-operator"></a>

## Chuẩn bị SSH tích hợp FlareArc

**Trước khi bắt đầu:** Cần quyền vận hành máy FlareArc và máy SSH đích truy cập được.

Dashboard Cloudflare không có mục tương đương hoàn toàn cho luồng FlareArc này. Dùng hướng dẫn người vận hành hoặc phương án tài nguyên bên dưới.

1. Người vận hành đặt SSH_ALLOWED_TARGETS với từng mục dạng &lt;account_id&gt;@&lt;host&gt;:&lt;port&gt;, cách nhau bằng dấu chấm phẩy, rồi khởi động lại bình thường. Dùng ID tài khoản thật 32 ký tự và đích được phép; backend phải truy cập được đích.
2. Trong SSH, chọn đích được phép, nhập username máy chủ thật và phương thức khóa/mật khẩu. So sánh fingerprint host key với nguồn tin cậy trước khi chấp nhận.
3. Chủ động kết nối. Nếu FlareArc không hoạt động, dùng đường SSH gốc đã được phép hoặc hướng dẫn Cloudflare trình duyệt/client riêng.

**Xác minh kết quả:** Xác minh đúng máy và trạng thái kết nối trước khi chạy lệnh.

**Giới hạn và xử lý lỗi:** OAuth Cloudflare không phải xác thực SSH. Dashboard không tái tạo allowlist máy đích hay terminal tích hợp FlareArc.

[Runbook người vận hành](RUNBOOK.md) · [Cấu hình MCP](../README.md#access-and-security)

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="mcp"></a>

## Kết nối client MCP với FlareArc

**Trước khi bắt đầu:** Cần endpoint MCP FlareArc do người vận hành bật và client có xác thực được hỗ trợ.

Dashboard Cloudflare không có mục tương đương hoàn toàn cho luồng FlareArc này. Dùng hướng dẫn người vận hành hoặc phương án tài nguyên bên dưới.

1. Người vận hành đặt MCP_ENABLED=true rồi khởi động lại theo runbook MCP. Mở trợ giúp không bật dịch vụ.
2. Trong MCP Server → Integrations, chọn client được hỗ trợ và dùng endpoint/cấu hình thật. Hoàn tất OAuth từ client rồi kiểm tra tài khoản, zone, phạm vi công cụ và hạn dùng; mặc định chỉ đọc.
3. Tải lại Agents để xem quyền cấp thật. Kiểm tra từng kế hoạch thay đổi trước khi duyệt; chỉ áp dụng qua luồng hỗ trợ, thu hồi quyền khi không còn cần.

**Xác minh kết quả:** Xác nhận quyền cấp và lần đọc được phép trong Activity. Sao chép cấu hình chưa phải kết nối.

**Giới hạn và xử lý lỗi:** Không có mục Cloudflare gốc cho quyền cấp, phê duyệt hoặc plan/apply FlareArc. Khi FlareArc ngừng hoạt động, dùng hướng dẫn tài nguyên tương ứng.

[Runbook người vận hành](RUNBOOK.md) · [Cấu hình MCP](../README.md#access-and-security)

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-members/manage/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="preferences"></a>

## Kiểm tra tùy chọn và quyền truy cập

**Trước khi bắt đầu:** Cần phiên trình duyệt/tài khoản FlareArc hiện tại.

Dashboard Cloudflare không có mục tương đương hoàn toàn cho luồng FlareArc này. Dùng hướng dẫn người vận hành hoặc phương án tài nguyên bên dưới.

1. Dùng bộ chọn tài khoản và Settings để xem tài khoản hiện tại, scope đã cấp và ngôn ngữ/giao diện. Chỉ kết nối lại bằng luồng đăng nhập được hỗ trợ khi cần.
2. Tùy chọn hướng dẫn có thể ẩn lời mời/checklist nhưng vẫn dùng được trợ giúp thủ công. Reset chỉ đổi tùy chọn hướng dẫn của trình duyệt/tài khoản hiện tại.
3. Nếu thiếu quyền Cloudflare, nhờ quản trị viên kiểm tra quyền thành viên. Khi quay về, chủ động tải lại tài nguyên; mở Dashboard chưa chứng minh thành công.

**Xác minh kết quả:** Xác nhận tùy chọn có hiệu lực mà không đổi tài nguyên hay bản nháp.

**Giới hạn và xử lý lỗi:** Tùy chọn hướng dẫn dùng chung theo tài khoản/trình duyệt; không có danh tính người dùng đã xác minh hoặc đồng bộ trình duyệt. Dashboard Cloudflare không sửa tùy chọn FlareArc.

[Runbook người vận hành](RUNBOOK.md) · [Cấu hình MCP](../README.md#access-and-security)

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-members/manage/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="rdp-native"></a>

## Dùng client RDP gốc

**Trước khi bắt đầu:** Cần Windows RDP truy cập được, hostname có bảo vệ và cloudflared phía client.

1. Tạo/tái sử dụng Tunnel. Trong Routes → Add route → Published application, đặt rdp.example.com, Service RDP và địa chỉ origin, ví dụ localhost:3389 trên máy connector.
2. Gắn bảo vệ Access giới hạn cho hostname trước khi công khai máy chủ riêng tư. Cài cloudflared trên client.
3. Chạy lệnh client bên dưới và giữ tiến trình hoạt động. Trong client RDP gốc, kết nối localhost:13389, hoàn tất đăng nhập Access và dùng credential Windows của máy chủ.

```
cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389
```

**Xác minh kết quả:** Xác minh đúng desktop và kết quả chính sách Access.

**Giới hạn và xử lý lỗi:** 13389 là ví dụ cổng cục bộ còn trống. Cổng origin Tunnel vẫn là cổng máy chủ thật; không cần mở RDP thô công khai.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/rdp/rdp-cloudflared-authentication/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="ssh-native"></a>

## Dùng SSH gốc qua Access

**Trước khi bắt đầu:** Cần credential máy SSH, hostname có bảo vệ và cloudflared ở hai phía.

1. Tạo/tái sử dụng Tunnel. Trong Routes → Add route → Published application, đặt ssh.example.com, Service SSH cùng địa chỉ/cổng máy SSH truy cập được.
2. Tạo ứng dụng Access giới hạn cho hostname. Trên client, sửa ~/.ssh/config theo ví dụ bên dưới, dùng đúng đường dẫn cloudflared đã cài khi cần.
3. Chạy ssh username@ssh.example.com bằng username máy chủ thật. Hoàn tất đăng nhập Access, xác minh fingerprint máy đích và dùng credential SSH được cấp.

```
Host ssh.example.com
  ProxyCommand cloudflared access ssh --hostname %h
```

**Xác minh kết quả:** Xác nhận đúng máy đã kết nối trước khi chạy lệnh.

**Giới hạn và xử lý lỗi:** Phân quyền Access và xác thực máy SSH là hai phần riêng. Không tắt kiểm tra host key.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/use-cases/ssh/ssh-cloudflared-authentication/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="vnc-native"></a>

## Dùng VNC viewer gốc qua route riêng

**Trước khi bắt đầu:** Cần dịch vụ VNC hoạt động và cấu hình Cloudflare One Client/mạng đã được duyệt.

1. Tạo/tái sử dụng Tunnel rồi Networking → Routes → Create route → Tunnel CIDR. Nhập IP/CIDR máy chủ nhỏ nhất cần dùng, đúng connector/VNET, rồi Create route.
2. Triển khai Cloudflare One Client ở chế độ Traffic and DNS và đặt quy tắc đăng ký thiết bị theo tài liệu liên kết. Cấu hình Split Tunnels để đưa IP này vào; ở Exclude mode, giữ loại trừ cho mạng riêng không liên quan.
3. Kiểm tra thay đổi dùng chung trước khi bật Traffic controls → Traffic settings → Proxy and inspection → Allow Secure Web Gateway to proxy traffic → TCP. Giới hạn chính sách mạng tới danh tính và target/cổng VNC cần dùng.
4. Đăng ký/kết nối client dự kiến. Mở VNC viewer gốc tới IP riêng máy chủ và cổng đang lắng nghe thật, rồi xác thực bằng credential VNC.

**Xác minh kết quả:** Xác minh desktop, VNET đúng và hành vi với danh tính bị từ chối.

**Giới hạn và xử lý lỗi:** Phương án mạng riêng này khác cầu nối localhost do FlareArc tạo. Không trộn phương thức hoặc mở cổng VNC thô công khai.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/connect-cidr/), [Cloudflare 2](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/private-net/cloudflared/). Đã đối chiếu tài liệu: **2026-12-05**.

<a id="workers-kv"></a>

## Tạo namespace KV cho binding

**Trước khi bắt đầu:** Cần quyền Workers KV trong tài khoản dự kiến.

1. Trong Dashboard tài khoản mở Workers KV → Create instance. Đặt tên namespace app-cache rồi chọn Create.
2. Chọn Worker → Bindings → Add binding → KV namespace. Đặt tên biến CACHE và chọn app-cache, rồi triển khai/lưu theo yêu cầu.
3. Đọc lại đúng namespace và dùng env.CACHE trong mã ứng dụng. Chỉ chủ động đọc/ghi đã được duyệt để xác minh.

**Xác minh kết quả:** Xác minh riêng binding và thao tác chủ động.

**Giới hạn và xử lý lỗi:** FlareArc không có trang KV Manager riêng. Tính nhất quán/lưu trữ KV khác cơ sở dữ liệu SQL giao dịch.

**Nguồn tham khảo:** [Cloudflare 1](https://developers.cloudflare.com/kv/get-started/), [Cloudflare 2](https://developers.cloudflare.com/kv/concepts/kv-bindings/). Đã đối chiếu tài liệu: **2026-12-05**.

## Kiểm tra trước khi thử lại

Sau khi hết thời gian chờ hoặc có kết quả từng phần, kiểm tra tài nguyên đã tồn tại trước khi thử lại. Quay về từ Dashboard chưa xác nhận thành công; dùng nút tải lại của dịch vụ.

<a id="r2-activation"></a>

## Chỉ kích hoạt R2 khi cần lưu trữ

**Trước khi bắt đầu:** Tài khoản Cloudflare có quyền quản lý R2 và thông tin thanh toán nếu Cloudflare yêu cầu.

1. Tại dash.cloudflare.com, chọn tài khoản đang dùng trong FlareArc. Mở Storage & databases → R2 Object Storage → Overview. Nếu Cloudflare hiện bước kích hoạt hoặc thanh toán, xem gói, giá và thông tin thanh toán tại đó.
2. Chỉ hoàn tất kích hoạt khi bạn muốn dùng R2. Dung lượng miễn phí có giới hạn; FlareArc không đăng ký thay bạn. Không cần tên miền hay bucket công khai.
3. Quay lại FlareArc → R2 Cloud → Kiểm tra thiết lập khi cần → Kiểm tra lại. Đọc danh sách bucket thành công xác nhận quyền đọc ngay cả khi danh sách trống. Chỉ tạo bucket bằng thao tác tạo chủ động.

**Xác minh kết quả:** Đúng tài khoản trả về danh sách bucket thực tế hoặc danh sách trống thành công. Kiểm tra quyền truyền file và CORS của bucket được chọn riêng.

**Giới hạn và khôi phục:** Lỗi 403, phản hồi chưa rõ hoặc đọc thất bại không chứng minh R2 chưa kích hoạt. Nhờ quản trị viên tài khoản kiểm tra vai trò. Chỉ nhập thông tin thanh toán trên Cloudflare.

**Nguồn:** [Cloudflare 1](https://developers.cloudflare.com/r2/get-started/). Đối chiếu tài liệu: **2026-12-05**.

<a id="zero-trust"></a>

## Thiết lập tổ chức Zero Trust

**Trước khi bắt đầu:** Chỉ tác vụ phụ thuộc Access cần bước này. Pages, D1, R2 riêng tư và Worker thông thường không cần.

1. Tại dash.cloudflare.com, chọn đúng tài khoản và mở Zero Trust. Nếu hiện màn hình onboarding, chọn team name: tên này nhận diện tổ chức và tên miền Cloudflare Access. Giữ tổ chức hiện có thay vì tạo trùng.
2. Xem các gói đăng ký và thông tin thanh toán trên Cloudflare. Luồng hiện tại yêu cầu thông tin thanh toán cả với gói Free; kiểm tra gói và giới hạn đang hiển thị trước khi xác nhận. FlareArc không chọn gói hay thu thập thông tin thanh toán.
3. Hoàn tất onboarding trên Cloudflare rồi quay lại FlareArc → Ứng dụng Access → Kiểm tra thiết lập khi cần → Kiểm tra lại. Sau khi xác minh tổ chức, cấu hình ứng dụng và chính sách bằng luồng hiện có.

**Xác minh kết quả:** Lượt đọc tổ chức trả về auth domain của tài khoản đã chọn. Xác minh riêng ứng dụng, chính sách đăng nhập và connector thực tế trước khi truy cập dịch vụ được bảo vệ.

**Giới hạn và khôi phục:** Danh sách ứng dụng trống không chứng minh thiếu tổ chức. Lỗi 404, 403 hoặc phản hồi API lạ vẫn là chưa xác minh. Nếu quyền hiện tại không đọc được tổ chức, dùng Dashboard và nhờ quản trị viên tài khoản; kết nối lại không tăng vai trò thành viên.

**Nguồn:** [Cloudflare 1](https://developers.cloudflare.com/cloudflare-one/setup/), [Cloudflare 2](https://developers.cloudflare.com/api/resources/zero_trust/subresources/organizations/methods/list/). Đối chiếu tài liệu: **2026-12-05**.

<a id="domain-readiness"></a>

## Thêm hoặc kích hoạt tên miền cho tác vụ cần domain

**Trước khi bắt đầu:** Chỉ thêm tên miền bạn kiểm soát khi tác vụ cần DNS, hostname riêng, chuyển hướng hoặc email theo tên miền.

1. Kiểm tra tài khoản FlareArc đang chọn trước. Không thấy zone có thể do khác tài khoản hoặc quyền giới hạn; không chứng minh bạn không sở hữu tên miền. Pages, D1 và tác vụ cấp tài khoản vẫn dùng được khi chưa thêm domain.
2. Nếu cần zone mới, mở Cloudflare Dashboard → Onboard a domain, nhập tên miền đã đăng ký và chọn thiết lập/gói phù hợp. Xem lại bản ghi DNS được nhập trước khi thay đổi tại nhà đăng ký.
3. Với full setup, sao chép chính xác nameserver được chỉ định từ Overview của tên miền và cập nhật tại nhà đăng ký. Giữ các bản ghi mail đang dùng. Quay lại Overview của zone để kiểm tra kích hoạt, sau đó làm mới FlareArc và chọn đúng zone.

**Xác minh kết quả:** Zone được chọn phải báo active trước khi dùng proxy cho lưu lượng thực tế. Pending hoặc initializing là trạng thái đang chờ, chưa hoạt động. Có thể vẫn sửa được DNS khi đang pending.

**Giới hạn và khôi phục:** Xác minh nameserver cần thời gian. Không mua tên miền chỉ để hoàn thành onboarding. Lỗi quyền không phải danh sách zone trống; nhờ quản trị viên tài khoản kiểm tra quyền và vai trò.

**Nguồn:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/manage-domains/add-site/), [Cloudflare 2](https://developers.cloudflare.com/dns/zone-setups/full-setup/setup/), [Cloudflare 3](https://developers.cloudflare.com/dns/zone-setups/reference/domain-status/). Đối chiếu tài liệu: **2026-12-05**.

<a id="r2-transfers"></a>

## Cấp quyền truyền file cho FlareArc

**Trước khi bắt đầu:** Chọn đúng tài khoản và vai trò cho phép tạo thông tin xác thực R2 giới hạn phạm vi.

1. Trong FlareArc → R2 Cloud, mở kiểm tra quyền truyền file và chọn Kiểm tra lại. Nếu Account API Tokens Write đã được xác minh, không kết nối lại chỉ để đồng ý lần nữa.
2. Nếu thiếu quyền đã được cấu hình, chọn Cấp quyền truyền file. Thao tác dùng luồng đăng nhập Cloudflare hiện có. Xem Account API Tokens Write trong nhóm quyền nhạy cảm được yêu cầu và chỉ đồng ý nếu cần truyền file hoặc tạo thông tin xác thực. Hủy vẫn giữ quyền dùng dịch vụ khác.
3. Quay lại R2 Cloud, chọn đúng tài khoản và bucket rồi chủ động làm mới. Kiểm tra CORS của bucket trong Lưu trữ riêng. Chỉ tải lên/tải xuống khi sẵn sàng; không cần dán API key vào FlareArc.

**Xác minh:** Kiểm tra grant xác minh đúng scope nếu Cloudflare trả về danh sách quyền. Kết quả tạo thông tin xác thực và truyền file thực tế xác nhận riêng vai trò tài khoản và thao tác.

**Giới hạn:** Nếu chưa cấu hình scope tùy chọn, liên hệ quản trị viên máy chủ FlareArc. Bị từ chối do vai trò cần quản trị viên tài khoản Cloudflare, không phải đồng ý lại liên tục. Nếu scope chưa được xác nhận, không kết luận thiếu quyền.

**Nguồn:** [Cloudflare 1](https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/), [Cloudflare 2](https://developers.cloudflare.com/r2/api/tokens/). **2026-12-05**.

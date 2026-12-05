use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    (
        "help.manual.account.title",
        r###"Chọn tài khoản và công việc"###,
    ),
    (
        "help.manual.account.prereq",
        r###"Đăng nhập bằng tài khoản có quyền cho công việc cần làm."###,
    ),
    (
        "help.manual.account.verify",
        r###"Xác nhận thấy đúng tài khoản và tài nguyên; quay lại FlareArc và chủ động tải lại."###,
    ),
    (
        "help.manual.account.limit",
        r###"Quyền OAuth không vượt quyền thành viên Cloudflare. Số lượng chưa rõ không có nghĩa tài nguyên bằng không."###,
    ),
    (
        "help.manual.account.s0",
        r###"Tại dash.cloudflare.com, chọn tài khoản sở hữu tài nguyên. Zone là một tên miền; Workers, D1 và R2 không bắt buộc có zone."###,
    ),
    (
        "help.manual.account.s1",
        r###"Mở sản phẩm cần dùng. Nếu cần tên miền, chọn Onboard a domain và làm theo hướng dẫn DNS trước khi đổi nameserver."###,
    ),
    (
        "help.manual.account.s2",
        r###"Nếu thiếu quyền, nhờ quản trị viên kiểm tra Members cùng vai trò/phạm vi tài nguyên. Chỉ kết nối lại FlareArc bằng luồng đăng nhập hiện có."###,
    ),
    (
        "help.manual.dns-record.title",
        r###"Thêm hoặc sửa bản ghi DNS"###,
    ),
    (
        "help.manual.dns-record.prereq",
        r###"Cần zone phù hợp, quyền sửa DNS và đích thật do nhà cung cấp dịch vụ cấp."###,
    ),
    (
        "help.manual.dns-record.verify",
        r###"Xác minh loại/tên/giá trị đã lưu, phân giải DNS sau khi hết cache và dịch vụ thực tế riêng biệt."###,
    ),
    (
        "help.manual.dns-record.limit",
        r###"Proxy chỉ dành cho lưu lượng phù hợp; xác minh, mail và giao thức không hỗ trợ có thể cần DNS only."###,
    ),
    (
        "help.manual.dns-record.s0",
        r###"Chọn tài khoản và tên miền, rồi DNS → Records → Add record, hoặc Edit bản ghi trùng đã có."###,
    ),
    (
        "help.manual.dns-record.s1",
        r###"Với A, nhập Name api và IPv4 công khai thật; 203.0.113.10 chỉ để minh họa. AAAA nhận IPv6; CNAME nhận hostname, không nhận URL. MX cần độ ưu tiên mail; TXT cần đúng giá trị nhà cung cấp."###,
    ),
    (
        "help.manual.dns-record.s2",
        r###"Kiểm tra Proxy status và TTL; dùng Auto khi phù hợp. Bấm Save rồi kiểm tra bản ghi, không tạo trùng nếu thao tác hết thời gian chờ."###,
    ),
    (
        "help.manual.tunnel-connector.title",
        r###"Tạo Tunnel và kết nối máy chủ"###,
    ),
    (
        "help.manual.tunnel-connector.prereq",
        r###"Cần máy chủ kết nối ra ngoài và quyền sửa Tunnel; chỉ cần tên miền khi cung cấp hostname công khai."###,
    ),
    (
        "help.manual.tunnel-connector.verify",
        r###"Connector đã kết nối/trạng thái Healthy chứng minh kết nối Tunnel, chưa chứng minh dịch vụ gốc hoạt động."###,
    ),
    (
        "help.manual.tunnel-connector.limit",
        r###"Giữ kín token được tạo. Tunnel quản lý cục bộ dùng cấu hình trên máy connector; không thay bằng luồng ingress từ xa."###,
    ),
    (
        "help.manual.tunnel-connector.s0",
        r###"Chọn tài khoản → Networking → Tunnels → Create Tunnel. Đặt tên home-server rồi Create Tunnel; tái sử dụng Tunnel quản lý từ xa nếu phù hợp."###,
    ),
    (
        "help.manual.tunnel-connector.s1",
        r###"Trong Setup Environment chọn đúng OS và kiến trúc. Tự chạy lệnh được tạo ở Install and Run trên máy connector."###,
    ),
    (
        "help.manual.tunnel-connector.s2",
        r###"Chờ connector kết nối rồi chọn Continue. Kiểm tra trạng thái Tunnel và danh sách connector."###,
    ),
    (
        "help.manual.tunnel-public.title",
        r###"Kết nối dịch vụ qua hostname"###,
    ),
    (
        "help.manual.tunnel-public.prereq",
        r###"Cần dịch vụ cloudflared truy cập được, Tunnel đã kết nối và tên miền phù hợp."###,
    ),
    (
        "help.manual.tunnel-public.verify",
        r###"Mở hostname bằng danh tính dự kiến. Kiểm tra riêng DNS, Access, connector và origin; tải lại chẩn đoán FlareArc khi quay về."###,
    ),
    (
        "help.manual.tunnel-public.limit",
        r###"Kết nối nhanh là luồng phối hợp, không phải wizard Cloudflare. Nếu kết quả từng phần, kiểm tra ID đã có trước; không tạo trùng hoặc bỏ kiểm tra."###,
    ),
    (
        "help.manual.tunnel-public.s0",
        r###"Với dịch vụ riêng tư, tạo ứng dụng Access giới hạn cho app.example.com trước theo hướng dẫn Access bên dưới."###,
    ),
    (
        "help.manual.tunnel-public.s1",
        r###"Mở Networking → Tunnels → Tunnel → Routes → Add route → Published application. Nhập Hostname app và chọn example.com."###,
    ),
    (
        "help.manual.tunnel-public.s2",
        r###"Nhập Service URL mà connector truy cập được, ví dụ http://localhost:3000 chỉ khi cùng network namespace. Nếu UI tách Type và URL, chọn HTTP rồi nhập localhost:3000."###,
    ),
    (
        "help.manual.tunnel-public.s3",
        r###"Kiểm tra thứ tự route, xung đột và DNS. Tài liệu Tunnel ghi Add route, hướng dẫn Routes ghi Save; dùng nút cuối đang hiển thị, rồi đọc lại route và CNAME trước khi tạo thêm."###,
    ),
    (
        "help.manual.tunnel-private.title",
        r###"Định tuyến mạng IP riêng"###,
    ),
    (
        "help.manual.tunnel-private.prereq",
        r###"Cần Tunnel cloudflared đã kết nối và quyền truy cập mạng/client."###,
    ),
    (
        "help.manual.tunnel-private.verify",
        r###"Kết nối client được phép và kiểm tra dịch vụ đích, không chỉ mục route."###,
    ),
    (
        "help.manual.tunnel-private.limit",
        r###"Tạo route không tự đưa lưu lượng client vào Tunnel. Route CIDR khác hostname ứng dụng công khai."###,
    ),
    (
        "help.manual.tunnel-private.s0",
        r###"Mở Networking → Routes → Create route → Tunnel CIDR."###,
    ),
    (
        "help.manual.tunnel-private.s1",
        r###"Chọn connector, nhập IP/CIDR nhỏ nhất cần dùng. Chọn đúng virtual network nếu dải IP trùng nhau, rồi Create route."###,
    ),
    (
        "help.manual.tunnel-private.s2",
        r###"Cấu hình đăng ký Cloudflare One Client, split tunnel và chính sách mạng theo tài liệu mạng riêng; kiểm tra thay đổi chính sách toàn tài khoản trước."###,
    ),
    (
        "help.manual.pages-git.title",
        r###"Triển khai dự án Pages từ Git"###,
    ),
    (
        "help.manual.pages-git.prereq",
        r###"Cần kho mã bạn có thể cấp quyền cùng cấu hình build đúng framework."###,
    ),
    (
        "help.manual.pages-git.verify",
        r###"Xác nhận bản triển khai production và mở URL; nhánh preview là môi trường riêng."###,
    ),
    (
        "help.manual.pages-git.limit",
        r###"Pages và Workers Builds là hai luồng khác nhau. Tải mã thô không biên dịch dự án framework. Tăng scope FlareArc không sửa quyền Git còn thiếu."###,
    ),
    (
        "help.manual.pages-git.s0",
        r###"Mở Workers & Pages → Create application nếu có → Get started hoặc Continue to Pages → Import an existing Git repository."###,
    ),
    (
        "help.manual.pages-git.s1",
        r###"Cấp quyền GitHub/GitLab, chọn kho mã → Begin setup. Nếu thiếu kho mã, kiểm tra quyền Cloudflare GitHub App; nhà cung cấp hỗ trợ kho riêng không có nghĩa FlareArc tự tìm được kho riêng."###,
    ),
    (
        "help.manual.pages-git.s2",
        r###"Nhập tên dự án, Production branch và framework. Dùng đúng Build command, Build output directory, Root directory; Vite thường dùng npm run build và dist, không áp dụng cho mọi dự án."###,
    ),
    (
        "help.manual.pages-git.s3",
        r###"Chọn Save and deploy; xem log build và URL production. Sửa mã quản lý qua Git tại kho mã."###,
    ),
    (
        "help.manual.pages-domain.title",
        r###"Gắn tên miền riêng cho Pages"###,
    ),
    (
        "help.manual.pages-domain.prereq",
        r###"Cần dự án Pages hoạt động và quyền với hostname/DNS cần dùng."###,
    ),
    (
        "help.manual.pages-domain.verify",
        r###"Chờ tên miền/chứng chỉ hoạt động rồi mở HTTPS."###,
    ),
    (
        "help.manual.pages-domain.limit",
        r###"Bản ghi DNS hiện có có thể thuộc dịch vụ khác. Kiểm tra trước khi thay thế."###,
    ),
    (
        "help.manual.pages-domain.s0",
        r###"Chọn Workers & Pages → dự án Pages → Custom domains → Set up a custom domain."###,
    ),
    (
        "help.manual.pages-domain.s1",
        r###"Nhập site.example.com → Continue. Kiểm tra DNS hiện có trước khi chấp nhận thay đổi; tên miền gốc cần zone trong tài khoản dự án."###,
    ),
    (
        "help.manual.pages-domain.s2",
        r###"Với DNS tên miền phụ ở ngoài Cloudflare, gắn vào Pages trước rồi thêm CNAME tới hostname pages.dev của dự án tại nhà cung cấp DNS."###,
    ),
    (
        "help.manual.pages-settings.title",
        r###"Kiểm tra môi trường và cài đặt Pages"###,
    ),
    (
        "help.manual.pages-settings.prereq",
        r###"Cần quyền với dự án và biết nhánh production."###,
    ),
    (
        "help.manual.pages-settings.verify",
        r###"Xác minh đúng môi trường và kết quả build; lưu cài đặt không tự triển khai lại mã đã chạy."###,
    ),
    (
        "help.manual.pages-settings.limit",
        r###"Workers Builds có cài đặt khác. Dùng tài liệu riêng thay vì giả định có cùng nút Pages."###,
    ),
    (
        "help.manual.pages-settings.s0",
        r###"Chọn dự án Pages → Settings. Trong Build, kiểm tra lệnh build, thư mục output/root và Branch control."###,
    ),
    (
        "help.manual.pages-settings.s1",
        r###"Cấu hình riêng môi trường production hoặc preview cần dùng. Dùng phần biến môi trường/binding theo tài liệu; mã hóa dữ liệu nhạy cảm thay vì commit vào Git."###,
    ),
    (
        "help.manual.pages-settings.s2",
        r###"Chỉ cấu hình Deploy hooks khi cần, giữ kín URL hook. Chủ động triển khai rồi xem log."###,
    ),
    (
        "help.manual.workers-create.title",
        r###"Tạo và xác minh Worker cơ bản"###,
    ),
    (
        "help.manual.workers-create.prereq",
        r###"Cần quyền sửa Workers; không bắt buộc tên miền riêng."###,
    ),
    (
        "help.manual.workers-create.verify",
        r###"Đọc lại lưu lượng đang hoạt động và chủ động gọi địa chỉ. Tải lên/lưu chưa đồng nghĩa triển khai production."###,
    ),
    (
        "help.manual.workers-create.limit",
        r###"Tên nút tạo, template và trình sửa khác nhau giữa các tài liệu hiện tại; đợt cập nhật của Cloudflare có thể cần phương án CLI được liên kết."###,
    ),
    (
        "help.manual.workers-create.s0",
        r###"Mở Workers & Pages → Create application. Learning path ghi Create Worker → Deploy; hướng dẫn Dashboard mới bắt đầu bằng template/Git. Dùng biến thể có trong tài liệu và tài khoản của bạn."###,
    ),
    (
        "help.manual.workers-create.s1",
        r###"Với luồng trình sửa cơ bản/Hello World, đặt tên Worker và triển khai mã tĩnh: export default { fetch() { return Response.json({ ok: true }); } };. Nếu không có trình sửa, dùng hướng dẫn CLI chính thức."###,
    ),
    (
        "help.manual.workers-create.s2",
        r###"Kiểm tra bản triển khai thật, mở URL workers.dev đã bật và xác minh JSON trả về. Với Worker quản lý bằng Git, sửa trong kho mã thay vì mã build tải xuống."###,
    ),
    (
        "help.manual.workers-create.example",
        r###"export default {
  fetch() { return Response.json({ ok: true }); }
};"###,
    ),
    (
        "help.manual.workers-endpoint.title",
        r###"Cấu hình workers.dev và truy cập công khai"###,
    ),
    (
        "help.manual.workers-endpoint.prereq",
        r###"Cần Worker hiện có và quyền cài đặt tài khoản."###,
    ),
    (
        "help.manual.workers-endpoint.verify",
        r###"Xác nhận cả bản triển khai hoạt động lẫn định tuyến được bật."###,
    ),
    (
        "help.manual.workers-endpoint.limit",
        r###"Đăng nhập FlareArc không bảo vệ yêu cầu HTTP tới Worker. Tắt workers.dev không tắt tên miền riêng hoặc route."###,
    ),
    (
        "help.manual.workers-endpoint.s0",
        r###"Mở Workers & Pages. Tại Your subdomain dùng Change để cấu hình tên miền phụ workers.dev; kiểm tra ảnh hưởng tới Worker hiện có trước khi đổi tên."###,
    ),
    (
        "help.manual.workers-endpoint.s1",
        r###"Với Worker hiện có, mở Workers & Pages → chọn Worker → Domains. Xem workers.dev và Preview URLs riêng. Thiết lập subdomain cấp tài khoản nằm trong phần subdomain của tài khoản Workers & Pages; không đổi tên địa chỉ tài khoản đã tồn tại."###,
    ),
    (
        "help.manual.workers-endpoint.s2",
        r###"Chủ động lưu cài đặt truy cập rồi đọc lại URL đã bật và kiểm tra truy cập."###,
    ),
    (
        "help.manual.workers-binding.title",
        r###"Liên kết tài nguyên Cloudflare với Worker"###,
    ),
    (
        "help.manual.workers-binding.prereq",
        r###"Cần tài nguyên trong cùng tài khoản và quyền sửa Worker."###,
    ),
    (
        "help.manual.workers-binding.verify",
        r###"Xác minh đúng tài nguyên và tên biến, rồi chủ động thực hiện thao tác ứng dụng dự kiến."###,
    ),
    (
        "help.manual.workers-binding.limit",
        r###"Binding cấp quyền tài nguyên cho mã. Gỡ binding không xóa dữ liệu. Cấu hình Git có thể ghi đè chỉnh sửa Dashboard."###,
    ),
    (
        "help.manual.workers-binding.s0",
        r###"Chọn Workers & Pages → Worker → Bindings → Add binding. Chọn loại tài nguyên theo tài liệu của dịch vụ."###,
    ),
    (
        "help.manual.workers-binding.s1",
        r###"Với D1, chọn D1 database, nhập Variable name DB rồi chọn cơ sở dữ liệu. Với KV/R2, chọn đúng namespace/bucket; nếu chưa có, tạo tại sản phẩm tương ứng trước."###,
    ),
    (
        "help.manual.workers-binding.s2",
        r###"Xác nhận bằng nút lưu/triển khai binding đang hiển thị. Đọc lại liên kết và dùng env.DB trong mã; liên kết dịch vụ/email cần cấu hình và điều kiện riêng theo tài liệu."###,
    ),
    (
        "help.manual.workers-secret.title",
        r###"Đặt biến hoặc giá trị bí mật cho Worker"###,
    ),
    (
        "help.manual.workers-secret.prereq",
        r###"Cần biết giá trị nào nhạy cảm và môi trường nhận thay đổi."###,
    ),
    (
        "help.manual.workers-secret.verify",
        r###"Xác nhận tên đã tồn tại và ứng dụng dùng được mà không in giá trị."###,
    ),
    (
        "help.manual.workers-secret.limit",
        r###"Không thể đọc lại giá trị Secret. Thay đổi có thể tác động production ngay; hoàn tác mã không khôi phục Secret."###,
    ),
    (
        "help.manual.workers-secret.s0",
        r###"Chọn Workers & Pages → Worker → Settings → Variables and Secrets → Add."###,
    ),
    (
        "help.manual.workers-secret.s1",
        r###"Chọn Secret cho khóa API/mật khẩu; nhập Variable name và Value trong UI Cloudflare. Biến văn bản thuần chỉ dùng cho cấu hình không nhạy cảm."###,
    ),
    (
        "help.manual.workers-secret.s2",
        r###"Chọn Deploy khi sẵn sàng. Cập nhật ứng dụng sử dụng nếu đổi khóa; không dán credential thật vào trợ giúp, Git hay ảnh chia sẻ."###,
    ),
    (
        "help.manual.workers-release.title",
        r###"Kiểm tra phiên bản và lưu lượng Worker"###,
    ),
    (
        "help.manual.workers-release.prereq",
        r###"Cần Worker hiện có, phiên bản tốt đã biết và đánh giá tương thích dữ liệu."###,
    ),
    (
        "help.manual.workers-release.verify",
        r###"ID phiên bản hoạt động và lưu lượng phải khớp phương án đã duyệt."###,
    ),
    (
        "help.manual.workers-release.limit",
        r###"Hoàn tác đổi lưu lượng mã, không khôi phục dữ liệu, cron hoặc tên miền. Nút Dashboard có thể khác; dùng hướng dẫn CLI nếu không có nút phù hợp."###,
    ),
    (
        "help.manual.workers-release.s0",
        r###"Chọn Workers & Pages → Worker → Deployments. Kiểm tra ID phiên bản và phần trăm production hiện tại."###,
    ),
    (
        "help.manual.workers-release.s1",
        r###"Với triển khai từng phần, làm theo luồng tài liệu để chọn hai phiên bản và tổng phần trăm bằng 100. Phương án CLI dùng wrangler versions upload rồi wrangler versions deploy."###,
    ),
    (
        "help.manual.workers-release.s2",
        r###"Với chỉnh sửa qua editor, dùng Edit code → mũi tên cạnh Deploy → Save để tạo phiên bản chưa kích hoạt; rồi Deployments → Promote deployment. Kiểm tra trước khi đổi lưu lượng hoặc hoàn tác, sau đó đọc lại phiên bản/lỗi."###,
    ),
    (
        "help.manual.workers-routing.title",
        r###"Gắn tên miền hoặc route Worker"###,
    ),
    (
        "help.manual.workers-routing.prereq",
        r###"Cần zone hoạt động phù hợp, không xung đột DNS/Tunnel/Pages."###,
    ),
    (
        "help.manual.workers-routing.verify",
        r###"Kiểm tra riêng định tuyến và phản hồi HTTP thực tế."###,
    ),
    (
        "help.manual.workers-routing.limit",
        r###"Không ghi đè hostname gắn với dịch vụ khác. Custom Domain và route xử lý máy chủ gốc khác nhau."###,
    ),
    (
        "help.manual.workers-routing.s0",
        r###"Chọn Workers & Pages → Worker → Settings → Domains & Routes → Add. Chọn Custom Domain khi Worker là máy chủ gốc."###,
    ),
    (
        "help.manual.workers-routing.s1",
        r###"Nhập api.example.com, kiểm tra ảnh hưởng DNS/chứng chỉ rồi Add Custom Domain. Với route trước máy chủ có proxy hiện có, làm theo tài liệu Routes và dùng mẫu hẹp."###,
    ),
    (
        "help.manual.workers-routing.s2",
        r###"Đọc lại tên miền/route cùng trạng thái chứng chỉ trước khi chủ động gọi hostname."###,
    ),
    (
        "help.manual.workers-cron.title",
        r###"Cấu hình lịch Worker"###,
    ),
    (
        "help.manual.workers-cron.prereq",
        r###"Mô-đun đã triển khai phải xuất hàm xử lý scheduled."###,
    ),
    (
        "help.manual.workers-cron.verify",
        r###"Kiểm tra lịch và bằng chứng lần chạy sau trong Cron events/Logs."###,
    ),
    (
        "help.manual.workers-cron.limit",
        r###"Thêm lịch không chạy ngay. UTC khác múi giờ địa phương; có thể cần vài phút để áp dụng."###,
    ),
    (
        "help.manual.workers-cron.s0",
        r###"Với Worker quản lý qua Dashboard, chọn Workers & Pages → Worker → Settings → Triggers → Cron Triggers."###,
    ),
    (
        "help.manual.workers-cron.s1",
        r###"Thêm biểu thức UTC năm trường, ví dụ 0 * * * * để chạy mỗi giờ, qua nút lịch đang hiển thị. Giữ các lịch còn cần."###,
    ),
    (
        "help.manual.workers-cron.s2",
        r###"Với dự án Wrangler/Git, quản lý triggers.crons trong cấu hình; chủ động triển khai và chờ thay đổi có hiệu lực."###,
    ),
    (
        "help.manual.workers-observe.title",
        r###"Xem nhật ký và hành vi HTTP Worker"###,
    ),
    (
        "help.manual.workers-observe.prereq",
        r###"Cần Worker đã triển khai; tránh ghi dữ liệu nhạy cảm vào log."###,
    ),
    (
        "help.manual.workers-observe.verify",
        r###"Phản hồi chỉ chứng minh yêu cầu đó. Log trống hoặc được lấy mẫu không chứng minh dịch vụ hoạt động tốt."###,
    ),
    (
        "help.manual.workers-observe.limit",
        r###"Cloudflare áp dụng thời hạn lưu và lấy mẫu. Log trực tiếp FlareArc chỉ lưu tạm, việc che dữ liệu có thể bỏ sót."###,
    ),
    (
        "help.manual.workers-observe.s0",
        r###"Mở Workers & Pages → Worker → Logs → Live theo hướng dẫn xem thời gian thực."###,
    ),
    (
        "help.manual.workers-observe.s1",
        r###"Chủ động gửi yêu cầu an toàn tới đúng địa chỉ rồi xem sự kiện tương ứng. Dùng mục số liệu Worker với đúng khoảng thời gian."###,
    ),
    (
        "help.manual.workers-observe.s2",
        r###"Nếu Playground trình duyệt không đọc được phản hồi, kiểm tra CORS, Access và chuyển hướng; dùng client phù hợp thay vì giảm xác thực."###,
    ),
    (
        "help.manual.r2-bucket.title",
        r###"Tạo bucket R2 riêng tư và tải tệp"###,
    ),
    (
        "help.manual.r2-bucket.prereq",
        r###"Cần R2 khả dụng và chủ động chấp nhận đăng ký/chi phí sử dụng nếu có."###,
    ),
    (
        "help.manual.r2-bucket.verify",
        r###"Xác minh đối tượng hoàn tất, không chỉ tiến độ truyền byte."###,
    ),
    (
        "help.manual.r2-bucket.limit",
        r###"R2 gốc không có Drive Trash tương đương. Không sửa metadata .flarearc/ hay bật công khai để sửa lỗi tải lên."###,
    ),
    (
        "help.manual.r2-bucket.s0",
        r###"Chọn Storage & databases → R2 → Overview. Nếu cần kích hoạt, tự xem và duyệt checkout trước khi tiếp tục."###,
    ),
    (
        "help.manual.r2-bucket.s1",
        r###"Dùng Create bucket trong R2, chọn tên chữ thường duy nhất như app-files và kiểm tra vị trí/jurisdiction. Giữ tắt truy cập công khai. Nếu nút tạo khác, dùng tài liệu bucket/phương án CLI."###,
    ),
    (
        "help.manual.r2-bucket.s2",
        r###"Mở bucket, dùng Upload để chọn tệp không nhạy cảm. Kiểm tra key và kích thước trong danh sách đối tượng."###,
    ),
    (
        "help.manual.r2-cors.title",
        r###"Cho phép origin trình duyệt cụ thể"###,
    ),
    (
        "help.manual.r2-cors.prereq",
        r###"Cần biết chính xác origin ứng dụng, phương thức và header cần dùng."###,
    ),
    (
        "help.manual.r2-cors.verify",
        r###"Xác minh preflight và thao tác dự kiến; lỗi CORS có thể che lỗi URL hết hạn."###,
    ),
    (
        "help.manual.r2-cors.limit",
        r###"CORS không phải xác thực. Không dùng origin wildcard hoặc bật bucket công khai để sửa mọi lỗi."###,
    ),
    (
        "help.manual.r2-cors.s0",
        r###"Mở R2 → bucket → Settings → CORS Policy → Add CORS policy → JSON."###,
    ),
    (
        "help.manual.r2-cors.s1",
        r###"Với ví dụ tải PUT, đặt AllowedOrigins ["https://app.example.com"], AllowedMethods ["PUT"], AllowedHeaders ["Content-Type"], ExposeHeaders ["ETag"]. Chỉ điều chỉnh theo yêu cầu thật của client."###,
    ),
    (
        "help.manual.r2-cors.s2",
        r###"Kiểm tra toàn bộ chính sách rồi Save. Thử lại yêu cầu từ đúng origin với URL ký còn hiệu lực."###,
    ),
    (
        "help.manual.r2-cors.example",
        r###"[{
  "AllowedOrigins": ["https://app.example.com"],
  "AllowedMethods": ["PUT"],
  "AllowedHeaders": ["Content-Type"],
  "ExposeHeaders": ["ETag"]
}]"###,
    ),
    (
        "help.manual.r2-keys.title",
        r###"Tạo quyền S3 có giới hạn"###,
    ),
    (
        "help.manual.r2-keys.prereq",
        r###"R2 đã kích hoạt; có quyền tạo token user/account phù hợp."###,
    ),
    (
        "help.manual.r2-keys.verify",
        r###"Dùng thao tác đọc quyền tối thiểu với bucket đã chọn và xác minh không truy cập được nơi ngoài phạm vi."###,
    ),
    (
        "help.manual.r2-keys.limit",
        r###"Credential S3 khác OAuth FlareArc. Không đưa secret vào mã trình duyệt hay tệp kết nối chia sẻ."###,
    ),
    (
        "help.manual.r2-keys.s0",
        r###"Mở R2 object storage → Account Details → API Tokens → Manage. Chọn Create User API token hoặc Create Account API token theo quyền của bạn."###,
    ),
    (
        "help.manual.r2-keys.s1",
        r###"Chọn Object Read hoặc Object Read and Write, chỉ chọn bucket cần dùng cùng hạn dùng nếu có, rồi chủ động tạo token."###,
    ),
    (
        "help.manual.r2-keys.s2",
        r###"Lưu Access Key ID và Secret Access Key chỉ hiển thị một lần tại backend tin cậy. Dùng S3 endpoint tài khoản; chọn endpoint jurisdiction theo tài liệu khi cần."###,
    ),
    (
        "help.manual.r2-presigned.title",
        r###"Chia sẻ tạm một đối tượng"###,
    ),
    (
        "help.manual.r2-presigned.prereq",
        r###"Cần bucket riêng tư và bộ ký S3 ở máy chủ tin cậy."###,
    ),
    (
        "help.manual.r2-presigned.verify",
        r###"Kiểm tra đúng thao tác và hạn dùng; không dán URL ký thật vào nội dung trợ giúp."###,
    ),
    (
        "help.manual.r2-presigned.limit",
        r###"Ai giữ URL đều có thể thực hiện thao tác được cấp đến khi hết hạn. URL không biến toàn bucket thành công khai."###,
    ),
    (
        "help.manual.r2-presigned.s0",
        r###"Đọc đúng bucket và object key từ R2. Chọn GET để tải xuống, đúng đối tượng và thời hạn ngắn."###,
    ),
    (
        "help.manual.r2-presigned.s1",
        r###"Tạo presigned URL bằng ví dụ S3 SDK chính thức với credential giới hạn ở backend; không giả định có nút chia sẻ gốc tương đương."###,
    ),
    (
        "help.manual.r2-presigned.s2",
        r###"Chỉ gửi URL cho người nhận dự kiến; với yêu cầu trình duyệt, cấu hình đúng origin CORS nếu cần."###,
    ),
    (
        "help.manual.d1-query.title",
        r###"Tạo D1 và chạy truy vấn an toàn"###,
    ),
    (
        "help.manual.d1-query.prereq",
        r###"Cần quyền sửa D1; chọn đúng cơ sở dữ liệu/vị trí trước khi ghi."###,
    ),
    (
        "help.manual.d1-query.verify",
        r###"Kết quả cần có ok = 1; điều này chưa chứng minh bảng ứng dụng đã tồn tại."###,
    ),
    (
        "help.manual.d1-query.limit",
        r###"D1 dùng ngữ nghĩa SQLite, không có TCP host/port chung hay DATABASE_URL PostgreSQL."###,
    ),
    (
        "help.manual.d1-query.s0",
        r###"Chọn D1 SQL database trong Dashboard tài khoản → Create Database. Đặt tên app-db và kiểm tra tùy chọn vị trí/jurisdiction đang hiển thị."###,
    ),
    (
        "help.manual.d1-query.s1",
        r###"Mở cơ sở dữ liệu đã chọn → Console. Nhập SELECT 1 AS ok; rồi chủ động thực thi."###,
    ),
    (
        "help.manual.d1-query.s2",
        r###"Kiểm tra dòng trả về. Xem riêng thay đổi schema/cột/index; dùng tham số ràng buộc cho đầu vào ứng dụng."###,
    ),
    ("help.manual.d1-query.example", r###"SELECT 1 AS ok;"###),
    (
        "help.manual.d1-connect.title",
        r###"Kết nối mã ứng dụng với D1"###,
    ),
    (
        "help.manual.d1-connect.prereq",
        r###"Cần xác định mã chạy trong Workers hay backend bên ngoài tin cậy."###,
    ),
    (
        "help.manual.d1-connect.verify",
        r###"Xác minh đúng binding/cơ sở dữ liệu và kết quả đọc chủ động."###,
    ),
    (
        "help.manual.d1-connect.limit",
        r###"Cloudflare không có mục gốc tương đương chính sách, khóa một lần và vòng đời Gateway FlareArc. Proxy là kiến trúc thay thế, không phải bản sao."###,
    ),
    (
        "help.manual.d1-connect.s0",
        r###"Với Workers, chọn Worker → Bindings → Add binding → D1 database; đặt tên DB và chọn cơ sở dữ liệu cùng tài khoản. Lưu/triển khai theo UI."###,
    ),
    (
        "help.manual.d1-connect.s1",
        r###"Dùng env.DB.prepare("SELECT 1 AS ok").first() trong hàm xử lý có xác thực của bạn. Với backend bên ngoài, dùng REST API D1 theo tài liệu và token máy chủ giới hạn quyền."###,
    ),
    (
        "help.manual.d1-connect.s2",
        r###"Nếu dùng Worker proxy tự triển khai, tự triển khai và kiểm tra truy vấn được phép cùng xác thực. Xem dữ liệu trả về nhưng không lộ token."###,
    ),
    (
        "help.manual.d1-restore.title",
        r###"Kiểm tra khôi phục D1 theo thời điểm"###,
    ),
    (
        "help.manual.d1-restore.prereq",
        r###"Cần đúng cơ sở dữ liệu, bản xuất hiện tại và thời điểm khôi phục đã duyệt."###,
    ),
    (
        "help.manual.d1-restore.verify",
        r###"Đọc schema/dữ liệu đã khôi phục và xác minh ứng dụng."###,
    ),
    (
        "help.manual.d1-restore.limit",
        r###"Khôi phục thay đổi dữ liệu thật. Thời hạn tùy gói/phiên bản lưu trữ; trợ giúp không tự khôi phục."###,
    ),
    (
        "help.manual.d1-restore.s0",
        r###"Chọn cơ sở dữ liệu và xem lịch sử Time Travel/bookmark trong giao diện được hỗ trợ. Nếu không có nút Dashboard, dùng tài liệu Wrangler Time Travel chính thức."###,
    ),
    (
        "help.manual.d1-restore.s1",
        r###"Ghi lại ID cơ sở dữ liệu và timestamp UTC/bookmark đã chọn, xuất dữ liệu hiện tại rồi kiểm tra ảnh hưởng tới dữ liệu ghi sau thời điểm đó."###,
    ),
    (
        "help.manual.d1-restore.s2",
        r###"Sau khi kiểm tra, dùng wrangler d1 time-travel restore app-db --bookmark=<reviewed-bookmark> cho cơ sở dữ liệu đã chọn. Thay app-db và bookmark bằng đích đã duyệt; xem kết quả trước khi thử lại."###,
    ),
    (
        "help.manual.d1-import.title",
        r###"Chủ động nhập SQL hoặc chuyển CSV"###,
    ),
    (
        "help.manual.d1-import.prereq",
        r###"Cần bản sao lưu, schema đã kiểm tra và đúng cơ sở dữ liệu đích."###,
    ),
    (
        "help.manual.d1-import.verify",
        r###"Xác nhận schema và số dòng dự kiến; kết quả từng phần không phải thành công toàn bộ."###,
    ),
    (
        "help.manual.d1-import.limit",
        r###"Giữ kín bản xuất dữ liệu. Sao lưu R2 cần đúng tài khoản và jurisdiction, khác với Time Travel."###,
    ),
    (
        "help.manual.d1-import.s0",
        r###"Kiểm tra câu SQL, encoding, phụ thuộc và thao tác phá hủy. Tệp nhị phân SQLite phải được chuyển sang SQL được hỗ trợ trước."###,
    ),
    (
        "help.manual.d1-import.s1",
        r###"Dùng Wrangler d1 execute theo tài liệu với đúng cơ sở dữ liệu, --remote và --file đã kiểm tra. CSV cần chuyển đổi/ánh xạ cột chủ động; không giả định Cloudflare có bản sao tác vụ CSV FlareArc."###,
    ),
    (
        "help.manual.d1-import.s2",
        r###"Xem kết quả câu lệnh/tác vụ rồi truy vấn bảng dự kiến. Nếu nhập bị gián đoạn, kiểm tra phần đã tồn tại trước khi tiếp tục."###,
    ),
    (
        "help.manual.mail-routing.title",
        r###"Chuyển tiếp mail tới hộp thư đã xác minh"###,
    ),
    (
        "help.manual.mail-routing.prereq",
        r###"Cần tên miền DNS Cloudflare và hộp thư bạn kiểm soát; kiểm tra DNS mail hiện có trước."###,
    ),
    (
        "help.manual.mail-routing.verify",
        r###"Chủ động gửi thư từ hộp thư khác, kiểm tra hộp thư đích/thư rác và hoạt động Cloudflare."###,
    ),
    (
        "help.manual.mail-routing.limit",
        r###"Routing không tạo hộp thư. Kiểm tra phạm vi catch-all và địa chỉ có dấu cộng; bật chuyển tiếp chưa chứng minh giao thư."###,
    ),
    (
        "help.manual.mail-routing.s0",
        r###"Chọn Compute → Email Service → Email Routing → Onboard Domain. Chọn tên miền, kiểm tra thay đổi MX/SPF/DKIM rồi Done sau khi xử lý xung đột mail hiện có."###,
    ),
    (
        "help.manual.mail-routing.s1",
        r###"Trong Destination Addresses, gửi địa chỉ hộp thư đích, mở email xác minh rồi chọn Verify email address."###,
    ),
    (
        "help.manual.mail-routing.s2",
        r###"Chọn tên miền → Routing Rules → Create routing rule. Nhập Email pattern support, Action Send to an email cùng Destination đã xác minh → Save."###,
    ),
    (
        "help.manual.mail-sending.title",
        r###"Xác minh tên miền gửi và gửi mail"###,
    ),
    (
        "help.manual.mail-sending.prereq",
        r###"Cần đủ điều kiện Email Sending, DNS Cloudflare và quyền sửa bản ghi mail."###,
    ),
    (
        "help.manual.mail-sending.verify",
        r###"Phân biệt đã nhận/đang chờ, đã giao, bị trả lại và bị chặn gửi."###,
    ),
    (
        "help.manual.mail-sending.limit",
        r###"Gói Free yêu cầu địa chỉ nhận đã xác minh. Tính năng không phải hộp thư và không bỏ qua chặn gửi hoặc giới hạn gói."###,
    ),
    (
        "help.manual.mail-sending.s0",
        r###"Mở Compute → Email Service → Email Sending → Onboard Domain. Chọn tên miền và kiểm tra bản ghi gửi/bounce SPF, DKIM, MX, DMARC được tạo."###,
    ),
    (
        "help.manual.mail-sending.s1",
        r###"Giữ cấu hình MX/SPF/DMARC đang hoạt động; xử lý xung đột rồi Done. Xác nhận Cloudflare đã xác minh và người gửi/nhận được phép theo gói thật."###,
    ),
    (
        "help.manual.mail-sending.s2",
        r###"Dùng Worker binding, REST hoặc SMTP theo tài liệu với credential giới hạn. Chủ động gửi một thư tới người nhận đủ điều kiện, rồi xem kết quả và hoạt động."###,
    ),
    (
        "help.manual.mail-credentials.title",
        r###"Kết nối backend qua SMTP hoặc REST"###,
    ),
    (
        "help.manual.mail-credentials.prereq",
        r###"Cần tên miền gửi đã xác minh và backend tin cậy lưu token giới hạn."###,
    ),
    (
        "help.manual.mail-credentials.verify",
        r###"Đọc trạng thái giao/trả lại thật; kết nối thành công không bảo đảm giao thư."###,
    ),
    (
        "help.manual.mail-credentials.limit",
        r###"Không đưa token vào JavaScript phía client hoặc tệp xuất công khai. Mở hướng dẫn không tạo credential."###,
    ),
    (
        "help.manual.mail-credentials.s0",
        r###"Trong phần API token Cloudflare, tạo token có quyền Email Sending mà thao tác theo tài liệu yêu cầu, chỉ cho tài khoản cần dùng."###,
    ),
    (
        "help.manual.mail-credentials.s1",
        r###"Với SMTP, dùng cài đặt TLS smtp.mx.cloudflare.net theo tài liệu, username api_token và token làm mật khẩu. Với REST, dùng endpoint gửi của tài khoản trong ví dụ chính thức."###,
    ),
    (
        "help.manual.mail-credentials.s2",
        r###"Lưu credential trong môi trường/kho bí mật backend, rồi chủ động gửi tới người nhận đủ điều kiện và xem kết quả Cloudflare."###,
    ),
    (
        "help.manual.access-app.title",
        r###"Bảo vệ ứng dụng tự lưu trữ"###,
    ),
    (
        "help.manual.access-app.prereq",
        r###"Cần zone hoạt động phù hợp và nhà cung cấp danh tính/tổ chức Access đã cấu hình."###,
    ),
    (
        "help.manual.access-app.verify",
        r###"Kiểm tra cả danh tính được phép lẫn bị từ chối; xem chính sách và hostname ứng dụng."###,
    ),
    (
        "help.manual.access-app.limit",
        r###"Tạo bảo vệ Access trước khi công khai dịch vụ riêng tư. Chính sách tồn tại chưa chứng minh đã gắn vào ứng dụng."###,
    ),
    (
        "help.manual.access-app.s0",
        r###"Mở Zero Trust → Access controls → Applications → Create new application → Self-hosted and private → Add public hostname."###,
    ),
    (
        "help.manual.access-app.s1",
        r###"Chọn đúng domain/subdomain/path, thêm chính sách Access giới hạn, chọn nhà cung cấp danh tính và Session Duration, rồi Create."###,
    ),
    (
        "help.manual.access-app.s2",
        r###"Với origin nội bộ, cấu hình route Tunnel sau đó. Làm theo hướng dẫn kiểm tra token để ngăn đi thẳng vào origin bỏ qua Access."###,
    ),
    (
        "help.manual.access-policy.title",
        r###"Tạo và gắn chính sách Access"###,
    ),
    (
        "help.manual.access-policy.prereq",
        r###"Cần biết danh tính dự kiến cùng mọi ứng dụng dùng chung chính sách."###,
    ),
    (
        "help.manual.access-policy.verify",
        r###"Đọc lại liên kết ứng dụng và kết quả kiểm tra."###,
    ),
    (
        "help.manual.access-policy.limit",
        r###"Bypass bỏ kiểm tra Access. Sửa chính sách dùng lại ảnh hưởng mọi ứng dụng đã gắn; chỉ tạo chính sách chưa cấp quyền cho ứng dụng."###,
    ),
    (
        "help.manual.access-policy.s0",
        r###"Mở Zero Trust → Access controls → Policies → Add a policy. Nhập Policy name, Action và Session duration."###,
    ),
    (
        "help.manual.access-policy.s1",
        r###"Thêm Include hẹp, điều kiện Require bắt buộc và ngoại lệ Exclude khi cần. Chủ động xem Allow, Block, Bypass hoặc Service Auth, rồi Save."###,
    ),
    (
        "help.manual.access-policy.s2",
        r###"Gắn chính sách vào ứng dụng Access dự kiến. Dùng Policy tester với danh tính hiện có đủ điều kiện, đồng thời kiểm tra truy cập được phép/bị từ chối thật."###,
    ),
    ("help.manual.redirect.title", r###"Tạo Single Redirect"###),
    (
        "help.manual.redirect.prereq",
        r###"Lưu lượng hostname nguồn phải qua proxy; bạn kiểm soát URL đích."###,
    ),
    (
        "help.manual.redirect.verify",
        r###"Chủ động gọi nguồn, kiểm tra HTTP status/Location trước khi dùng chuyển hướng vĩnh viễn."###,
    ),
    (
        "help.manual.redirect.limit",
        r###"Single Redirect không phải DNS hoặc Page Rules cũ. 307/308 giữ phương thức yêu cầu; cần xem kỹ yêu cầu có dữ liệu nhạy cảm."###,
    ),
    (
        "help.manual.redirect.s0",
        r###"Chọn zone → Rules overview → Create rule → Redirect Rule. Nhập Rule name."###,
    ),
    (
        "help.manual.redirect.s1",
        r###"Chọn Custom filter expression hẹp cho old.example.com, đặt Target URL tĩnh https://new.example.com. Dùng 302 tạm thời khi phù hợp; kiểm tra giữ chuỗi truy vấn."###,
    ),
    (
        "help.manual.redirect.s2",
        r###"Kiểm tra vòng lặp và độ ưu tiên, rồi Deploy hoặc Save as Draft. Đặt quy tắc cụ thể trước quy tắc bao quát."###,
    ),
    (
        "help.manual.rdp-browser.title",
        r###"Kết nối RDP trong trình duyệt"###,
    ),
    (
        "help.manual.rdp-browser.prereq",
        r###"Cần Windows RDP được hỗ trợ dùng TLS/Negotiate, tên miền phù hợp, Tunnel và danh tính Access."###,
    ),
    (
        "help.manual.rdp-browser.verify",
        r###"Xác minh đúng desktop Windows bằng danh tính được phép."###,
    ),
    (
        "help.manual.rdp-browser.limit",
        r###"RDP trình duyệt khác SSH/VNC và client gốc. Xem đủ điều kiện chính thức; Tunnel Healthy chưa phải phiên RDP thành công."###,
    ),
    (
        "help.manual.rdp-browser.s0",
        r###"Trong Networking → Routes tạo Tunnel CIDR cho máy chủ; tại Zero Trust → Access controls → Targets → Add a target, chọn IP cùng virtual network."###,
    ),
    (
        "help.manual.rdp-browser.s1",
        r###"Theo tài liệu browser-RDP để tạo hostname/DNS công khai cùng ứng dụng Access tự lưu trữ. Bật Allow access through browser-based RDP, SSH, or VNC sessions → RDP; chọn đúng target/cổng và chính sách danh tính giới hạn."###,
    ),
    (
        "help.manual.rdp-browser.s2",
        r###"Kiểm tra từng thay đổi Gateway dùng chung tại Zero Trust → Traffic controls → Firewall policies. Quy tắc cho phép Infrastructure Target có thể ảnh hưởng mọi target; không thay thế phân quyền Access."###,
    ),
    (
        "help.manual.rdp-browser.s3",
        r###"Dùng App Launcher hoặc URL trực tiếp theo tài liệu, xác thực Access rồi tài khoản Windows. Không mở cổng RDP thô ra Internet."###,
    ),
    (
        "help.manual.ssh-browser.title",
        r###"Mở SSH trong trình duyệt"###,
    ),
    (
        "help.manual.ssh-browser.prereq",
        r###"Cần máy SSH truy cập được, tên miền phù hợp, Tunnel kết nối và chính sách Access giới hạn."###,
    ),
    (
        "help.manual.ssh-browser.verify",
        r###"Xác minh terminal kết nối đúng máy chủ."###,
    ),
    (
        "help.manual.ssh-browser.limit",
        r###"Đây là browser rendering Cloudflare, khác SSH tích hợp FlareArc. Browser rendering dùng hostname, không dùng đường dẫn riêng."###,
    ),
    (
        "help.manual.ssh-browser.s0",
        r###"Trong Networking → Tunnels → Tunnel → Routes → Add route → Published application, chọn ssh.example.com. Dùng Service SSH, localhost:22 chỉ khi connector truy cập được dịch vụ đó."###,
    ),
    (
        "help.manual.ssh-browser.s1",
        r###"Tạo ứng dụng Access tự lưu trữ khớp hostname trước để giới hạn truy cập. Sửa tại Zero Trust → Access controls → Applications; bật Allow access through browser-based RDP, SSH, or VNC sessions → SSH rồi lưu."###,
    ),
    (
        "help.manual.ssh-browser.s2",
        r###"Xác nhận yêu cầu username/danh tính máy chủ trong tài liệu browser-rendering, rồi mở https://ssh.example.com và đăng nhập Access."###,
    ),
    (
        "help.manual.vnc-browser.title",
        r###"Mở desktop VNC trong trình duyệt"###,
    ),
    (
        "help.manual.vnc-browser.prereq",
        r###"Cần máy VNC hoạt động và Access giới hạn trên hostname phù hợp."###,
    ),
    (
        "help.manual.vnc-browser.verify",
        r###"Đăng nhập bằng danh tính dự kiến rồi xác minh desktop/credential VNC theo yêu cầu."###,
    ),
    (
        "help.manual.vnc-browser.limit",
        r###"Không dùng loại route SSH hoặc RDP cho luồng VNC được mô tả. Cổng và bản triển khai máy chủ có thể khác."###,
    ),
    (
        "help.manual.vnc-browser.s0",
        r###"Kiểm tra cổng VNC thật tại máy; display :1 thường dùng 5901. Giữ máy chủ ở mạng riêng."###,
    ),
    (
        "help.manual.vnc-browser.s1",
        r###"Trong Networking → Tunnels → Tunnel → Routes → Add route → Published application, chọn vnc.example.com, Service TCP cùng địa chỉ/cổng máy VNC truy cập được."###,
    ),
    (
        "help.manual.vnc-browser.s2",
        r###"Sửa ứng dụng Access tự lưu trữ khớp hostname → bật Allow access through browser-based RDP, SSH, or VNC sessions → VNC. Kiểm tra yêu cầu danh tính/username máy chủ, lưu rồi mở hostname."###,
    ),
    (
        "help.manual.remote-native.title",
        r###"Kết nối bằng client SSH, RDP hoặc VNC"###,
    ),
    (
        "help.manual.remote-native.prereq",
        r###"Chọn một phương thức gốc được hỗ trợ và giữ tiến trình connector/client hoạt động."###,
    ),
    (
        "help.manual.remote-native.verify",
        r###"Xác minh từng client gốc tới đúng máy và danh tính không được phép vẫn bị từ chối."###,
    ),
    (
        "help.manual.remote-native.limit",
        r###"Đây là các phương án riêng. FlareArc có thể cung cấp cầu nối TCP localhost; dùng hướng dẫn kết nối đã kiểm tra cho phương thức đang chọn. Không cần mở cổng thô ra Internet."###,
    ),
    (
        "help.manual.remote-native.s0",
        r###"Với SSH gốc qua hostname được bảo vệ, dùng route Tunnel SSH cùng Access, cài cloudflared phía client và đặt SSH ProxyCommand với cloudflared access ssh --hostname %h theo tài liệu. Xác minh host key SSH."###,
    ),
    (
        "help.manual.remote-native.s1",
        r###"Với RDP gốc qua hostname được bảo vệ, dùng Service RDP và Access. Chạy cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389 trên client rồi mở RDP tới localhost:13389 bằng credential Windows."###,
    ),
    (
        "help.manual.remote-native.s2",
        r###"Với VNC gốc qua mạng riêng, tạo Tunnel CIDR cần dùng, đăng ký Cloudflare One Client và kiểm tra split tunnel/chính sách mạng. Mở VNC viewer tới IP riêng và cổng VNC thật bằng credential máy chủ."###,
    ),
    (
        "help.manual.ssh-operator.title",
        r###"Chuẩn bị SSH tích hợp FlareArc"###,
    ),
    (
        "help.manual.ssh-operator.prereq",
        r###"Cần quyền vận hành máy FlareArc và máy SSH đích truy cập được."###,
    ),
    (
        "help.manual.ssh-operator.verify",
        r###"Xác minh đúng máy và trạng thái kết nối trước khi chạy lệnh."###,
    ),
    (
        "help.manual.ssh-operator.limit",
        r###"OAuth Cloudflare không phải xác thực SSH. Dashboard không tái tạo allowlist máy đích hay terminal tích hợp FlareArc."###,
    ),
    (
        "help.manual.ssh-operator.s0",
        r###"Người vận hành đặt SSH_ALLOWED_TARGETS với từng mục dạng <account_id>@<host>:<port>, cách nhau bằng dấu chấm phẩy, rồi khởi động lại bình thường. Dùng ID tài khoản thật 32 ký tự và đích được phép; backend phải truy cập được đích."###,
    ),
    (
        "help.manual.ssh-operator.s1",
        r###"Trong SSH, chọn đích được phép, nhập username máy chủ thật và phương thức khóa/mật khẩu. So sánh fingerprint host key với nguồn tin cậy trước khi chấp nhận."###,
    ),
    (
        "help.manual.ssh-operator.s2",
        r###"Chủ động kết nối. Nếu FlareArc không hoạt động, dùng đường SSH gốc đã được phép hoặc hướng dẫn Cloudflare trình duyệt/client riêng."###,
    ),
    (
        "help.manual.mcp.title",
        r###"Kết nối client MCP với FlareArc"###,
    ),
    (
        "help.manual.mcp.prereq",
        r###"Cần endpoint MCP FlareArc do người vận hành bật và client có xác thực được hỗ trợ."###,
    ),
    (
        "help.manual.mcp.verify",
        r###"Xác nhận quyền cấp và lần đọc được phép trong Activity. Sao chép cấu hình chưa phải kết nối."###,
    ),
    (
        "help.manual.mcp.limit",
        r###"Không có mục Cloudflare gốc cho quyền cấp, phê duyệt hoặc plan/apply FlareArc. Khi FlareArc ngừng hoạt động, dùng hướng dẫn tài nguyên tương ứng."###,
    ),
    (
        "help.manual.mcp.s0",
        r###"Người vận hành đặt MCP_ENABLED=true rồi khởi động lại theo runbook MCP. Mở trợ giúp không bật dịch vụ."###,
    ),
    (
        "help.manual.mcp.s1",
        r###"Trong MCP Server → Integrations, chọn client được hỗ trợ và dùng endpoint/cấu hình thật. Hoàn tất OAuth từ client rồi kiểm tra tài khoản, zone, phạm vi công cụ và hạn dùng; mặc định chỉ đọc."###,
    ),
    (
        "help.manual.mcp.s2",
        r###"Tải lại Agents để xem quyền cấp thật. Kiểm tra từng kế hoạch thay đổi trước khi duyệt; chỉ áp dụng qua luồng hỗ trợ, thu hồi quyền khi không còn cần."###,
    ),
    (
        "help.manual.preferences.title",
        r###"Kiểm tra tùy chọn và quyền truy cập"###,
    ),
    (
        "help.manual.preferences.prereq",
        r###"Cần phiên trình duyệt/tài khoản FlareArc hiện tại."###,
    ),
    (
        "help.manual.preferences.verify",
        r###"Xác nhận tùy chọn có hiệu lực mà không đổi tài nguyên hay bản nháp."###,
    ),
    (
        "help.manual.preferences.limit",
        r###"Tùy chọn hướng dẫn dùng chung theo tài khoản/trình duyệt; không có danh tính người dùng đã xác minh hoặc đồng bộ trình duyệt. Dashboard Cloudflare không sửa tùy chọn FlareArc."###,
    ),
    (
        "help.manual.preferences.s0",
        r###"Dùng bộ chọn tài khoản và Settings để xem tài khoản hiện tại, scope đã cấp và ngôn ngữ/giao diện. Chỉ kết nối lại bằng luồng đăng nhập được hỗ trợ khi cần."###,
    ),
    (
        "help.manual.preferences.s1",
        r###"Tùy chọn hướng dẫn có thể ẩn lời mời/checklist nhưng vẫn dùng được trợ giúp thủ công. Reset chỉ đổi tùy chọn hướng dẫn của trình duyệt/tài khoản hiện tại."###,
    ),
    (
        "help.manual.preferences.s2",
        r###"Nếu thiếu quyền Cloudflare, nhờ quản trị viên kiểm tra quyền thành viên. Khi quay về, chủ động tải lại tài nguyên; mở Dashboard chưa chứng minh thành công."###,
    ),
    ("help.manual.rdp-native.title", r###"Dùng client RDP gốc"###),
    (
        "help.manual.rdp-native.prereq",
        r###"Cần Windows RDP truy cập được, hostname có bảo vệ và cloudflared phía client."###,
    ),
    (
        "help.manual.rdp-native.verify",
        r###"Xác minh đúng desktop và kết quả chính sách Access."###,
    ),
    (
        "help.manual.rdp-native.limit",
        r###"13389 là ví dụ cổng cục bộ còn trống. Cổng origin Tunnel vẫn là cổng máy chủ thật; không cần mở RDP thô công khai."###,
    ),
    (
        "help.manual.rdp-native.s0",
        r###"Tạo/tái sử dụng Tunnel. Trong Routes → Add route → Published application, đặt rdp.example.com, Service RDP và địa chỉ origin, ví dụ localhost:3389 trên máy connector."###,
    ),
    (
        "help.manual.rdp-native.s1",
        r###"Gắn bảo vệ Access giới hạn cho hostname trước khi công khai máy chủ riêng tư. Cài cloudflared trên client."###,
    ),
    (
        "help.manual.rdp-native.s2",
        r###"Chạy lệnh client bên dưới và giữ tiến trình hoạt động. Trong client RDP gốc, kết nối localhost:13389, hoàn tất đăng nhập Access và dùng credential Windows của máy chủ."###,
    ),
    (
        "help.manual.rdp-native.example",
        r###"cloudflared access rdp --hostname rdp.example.com --url rdp://localhost:13389"###,
    ),
    (
        "help.manual.ssh-native.title",
        r###"Dùng SSH gốc qua Access"###,
    ),
    (
        "help.manual.ssh-native.prereq",
        r###"Cần credential máy SSH, hostname có bảo vệ và cloudflared ở hai phía."###,
    ),
    (
        "help.manual.ssh-native.verify",
        r###"Xác nhận đúng máy đã kết nối trước khi chạy lệnh."###,
    ),
    (
        "help.manual.ssh-native.limit",
        r###"Phân quyền Access và xác thực máy SSH là hai phần riêng. Không tắt kiểm tra host key."###,
    ),
    (
        "help.manual.ssh-native.s0",
        r###"Tạo/tái sử dụng Tunnel. Trong Routes → Add route → Published application, đặt ssh.example.com, Service SSH cùng địa chỉ/cổng máy SSH truy cập được."###,
    ),
    (
        "help.manual.ssh-native.s1",
        r###"Tạo ứng dụng Access giới hạn cho hostname. Trên client, sửa ~/.ssh/config theo ví dụ bên dưới, dùng đúng đường dẫn cloudflared đã cài khi cần."###,
    ),
    (
        "help.manual.ssh-native.s2",
        r###"Chạy ssh username@ssh.example.com bằng username máy chủ thật. Hoàn tất đăng nhập Access, xác minh fingerprint máy đích và dùng credential SSH được cấp."###,
    ),
    (
        "help.manual.ssh-native.example",
        r###"Host ssh.example.com
  ProxyCommand cloudflared access ssh --hostname %h"###,
    ),
    (
        "help.manual.vnc-native.title",
        r###"Dùng VNC viewer gốc qua route riêng"###,
    ),
    (
        "help.manual.vnc-native.prereq",
        r###"Cần dịch vụ VNC hoạt động và cấu hình Cloudflare One Client/mạng đã được duyệt."###,
    ),
    (
        "help.manual.vnc-native.verify",
        r###"Xác minh desktop, VNET đúng và hành vi với danh tính bị từ chối."###,
    ),
    (
        "help.manual.vnc-native.limit",
        r###"Phương án mạng riêng này khác cầu nối localhost do FlareArc tạo. Không trộn phương thức hoặc mở cổng VNC thô công khai."###,
    ),
    (
        "help.manual.vnc-native.s0",
        r###"Tạo/tái sử dụng Tunnel rồi Networking → Routes → Create route → Tunnel CIDR. Nhập IP/CIDR máy chủ nhỏ nhất cần dùng, đúng connector/VNET, rồi Create route."###,
    ),
    (
        "help.manual.vnc-native.s1",
        r###"Triển khai Cloudflare One Client ở chế độ Traffic and DNS và đặt quy tắc đăng ký thiết bị theo tài liệu liên kết. Cấu hình Split Tunnels để đưa IP này vào; ở Exclude mode, giữ loại trừ cho mạng riêng không liên quan."###,
    ),
    (
        "help.manual.vnc-native.s2",
        r###"Kiểm tra thay đổi dùng chung trước khi bật Traffic controls → Traffic settings → Proxy and inspection → Allow Secure Web Gateway to proxy traffic → TCP. Giới hạn chính sách mạng tới danh tính và target/cổng VNC cần dùng."###,
    ),
    (
        "help.manual.vnc-native.s3",
        r###"Đăng ký/kết nối client dự kiến. Mở VNC viewer gốc tới IP riêng máy chủ và cổng đang lắng nghe thật, rồi xác thực bằng credential VNC."###,
    ),
    (
        "help.manual.workers-kv.title",
        r###"Tạo namespace KV cho binding"###,
    ),
    (
        "help.manual.workers-kv.prereq",
        r###"Cần quyền Workers KV trong tài khoản dự kiến."###,
    ),
    (
        "help.manual.workers-kv.verify",
        r###"Xác minh riêng binding và thao tác chủ động."###,
    ),
    (
        "help.manual.workers-kv.limit",
        r###"FlareArc không có trang KV Manager riêng. Tính nhất quán/lưu trữ KV khác cơ sở dữ liệu SQL giao dịch."###,
    ),
    (
        "help.manual.workers-kv.s0",
        r###"Trong Dashboard tài khoản mở Workers KV → Create instance. Đặt tên namespace app-cache rồi chọn Create."###,
    ),
    (
        "help.manual.workers-kv.s1",
        r###"Chọn Worker → Bindings → Add binding → KV namespace. Đặt tên biến CACHE và chọn app-cache, rồi triển khai/lưu theo yêu cầu."###,
    ),
    (
        "help.manual.workers-kv.s2",
        r###"Đọc lại đúng namespace và dùng env.CACHE trong mã ứng dụng. Chỉ chủ động đọc/ghi đã được duyệt để xác minh."###,
    ),
    (
        "help.topic.account.selection.title",
        r###"Tài khoản và zone"###,
    ),
    (
        "help.topic.account.selection.tip",
        r###"Tài khoản sở hữu tài nguyên; zone đại diện tên miền. Chọn đúng chủ sở hữu trước khi thay đổi."###,
    ),
    (
        "help.topic.account.selection.body",
        r###"Tài khoản sở hữu tài nguyên; zone đại diện tên miền. Chọn đúng chủ sở hữu trước khi thay đổi."###,
    ),
    (
        "help.topic.account.selection.caution",
        r###"Số lượng chưa rõ không phải bằng không. Tải lại trước khi kết luận thiếu tài nguyên."###,
    ),
    (
        "help.topic.account.permissions.title",
        r###"Quyền truy cập"###,
    ),
    (
        "help.topic.account.permissions.tip",
        r###"Scope OAuth và vai trò tài khoản đều phải cho phép thao tác. Kết nối lại không vượt quyền vai trò Cloudflare."###,
    ),
    (
        "help.topic.account.permissions.body",
        r###"Scope OAuth và vai trò tài khoản đều phải cho phép thao tác. Kết nối lại không vượt quyền vai trò Cloudflare."###,
    ),
    (
        "help.topic.settings.guidance.title",
        r###"Tùy chọn hướng dẫn"###,
    ),
    (
        "help.topic.settings.guidance.tip",
        r###"Tùy chọn áp dụng cho tài khoản trong trình duyệt này. Ẩn lời mời không tắt trợ giúp thủ công."###,
    ),
    (
        "help.topic.settings.guidance.body",
        r###"Tùy chọn áp dụng cho tài khoản trong trình duyệt này. Ẩn lời mời không tắt trợ giúp thủ công."###,
    ),
    (
        "help.topic.tunnels.management.title",
        r###"Quản lý Tunnel"###,
    ),
    (
        "help.topic.tunnels.management.tip",
        r###"Tunnel quản lý từ xa nhận cấu hình từ Cloudflare; ingress quản lý cục bộ được sửa trên máy connector."###,
    ),
    (
        "help.topic.tunnels.management.body",
        r###"Tunnel quản lý từ xa nhận cấu hình từ Cloudflare; ingress quản lý cục bộ được sửa trên máy connector."###,
    ),
    ("help.topic.tunnels.install.title", r###"Cài connector"###),
    (
        "help.topic.tunnels.install.tip",
        r###"Chọn OS và kiến trúc máy chạy cloudflared, không phải thiết bị đang mở trình duyệt."###,
    ),
    (
        "help.topic.tunnels.install.body",
        r###"Chọn OS và kiến trúc máy chạy cloudflared, không phải thiết bị đang mở trình duyệt."###,
    ),
    (
        "help.topic.tunnels.install.caution",
        r###"Lệnh được tạo chứa token bí mật. Sao chép lệnh chưa kết nối máy chủ."###,
    ),
    (
        "help.topic.tunnels.origin.title",
        r###"Địa chỉ dịch vụ gốc"###,
    ),
    (
        "help.topic.tunnels.origin.tip",
        r###"Nhập host dịch vụ cloudflared truy cập được. localhost chỉ đúng khi cùng network namespace."###,
    ),
    (
        "help.topic.tunnels.origin.body",
        r###"Nhập host dịch vụ cloudflared truy cập được. localhost chỉ đúng khi cùng network namespace."###,
    ),
    (
        "help.topic.tunnels.origin.example",
        r###"localhost + 3000"###,
    ),
    (
        "help.topic.tunnels.origin.caution",
        r###"Khớp giao thức và cổng với dịch vụ thật. Giữ kiểm tra TLS trừ khi đã xem xét ngoại lệ cụ thể."###,
    ),
    (
        "help.topic.tunnels.hostname.title",
        r###"Hostname công khai"###,
    ),
    (
        "help.topic.tunnels.hostname.tip",
        r###"Dùng hostname thuộc zone tài khoản dự kiến. Kiểm tra DNS và Access hiện có trước khi công khai dịch vụ riêng tư."###,
    ),
    (
        "help.topic.tunnels.hostname.body",
        r###"Dùng hostname thuộc zone tài khoản dự kiến. Kiểm tra DNS và Access hiện có trước khi công khai dịch vụ riêng tư."###,
    ),
    (
        "help.topic.tunnels.hostname.example",
        r###"app.example.com"###,
    ),
    ("help.topic.tunnels.order.title", r###"Thứ tự ingress"###),
    (
        "help.topic.tunnels.order.tip",
        r###"Quy tắc hostname/path cụ thể cần đứng trước quy tắc bao quát; giữ quy tắc catch-all cuối."###,
    ),
    (
        "help.topic.tunnels.order.body",
        r###"Quy tắc hostname/path cụ thể cần đứng trước quy tắc bao quát; giữ quy tắc catch-all cuối."###,
    ),
    ("help.topic.tunnels.network.title", r###"CIDR và mạng ảo"###),
    (
        "help.topic.tunnels.network.tip",
        r###"Chỉ định tuyến dải IP cần dùng. Mạng ảo tách các dải trùng địa chỉ; định tuyến và phân quyền phía client là phần riêng."###,
    ),
    (
        "help.topic.tunnels.network.body",
        r###"Chỉ định tuyến dải IP cần dùng. Mạng ảo tách các dải trùng địa chỉ; định tuyến và phân quyền phía client là phần riêng."###,
    ),
    (
        "help.topic.tunnels.network.example",
        r###"192.0.2.10/32 (example / ví dụ)"###,
    ),
    ("help.topic.tunnels.tls.title", r###"Tên TLS của origin"###),
    (
        "help.topic.tunnels.tls.tip",
        r###"SNI phải khớp tên trên chứng chỉ origin. Nó khác địa chỉ mà cloudflared kết nối."###,
    ),
    (
        "help.topic.tunnels.tls.body",
        r###"SNI phải khớp tên trên chứng chỉ origin. Nó khác địa chỉ mà cloudflared kết nối."###,
    ),
    (
        "help.topic.tunnels.tls.example",
        r###"origin.example.com"###,
    ),
    (
        "help.topic.tunnels.host-header.title",
        r###"Header Host HTTP"###,
    ),
    (
        "help.topic.tunnels.host-header.tip",
        r###"Chỉ ghi đè Host khi origin yêu cầu tên máy ảo cụ thể; nếu không, giữ nguyên."###,
    ),
    (
        "help.topic.tunnels.host-header.body",
        r###"Chỉ ghi đè Host khi origin yêu cầu tên máy ảo cụ thể; nếu không, giữ nguyên."###,
    ),
    (
        "help.topic.tunnels.host-header.example",
        r###"app.example.com"###,
    ),
    (
        "help.topic.tunnels.timeout.title",
        r###"Thời gian chờ kết nối origin"###,
    ),
    (
        "help.topic.tunnels.timeout.tip",
        r###"Giới hạn thời gian cloudflared chờ thiết lập kết nối origin. Tăng thời gian không sửa được dịch vụ không truy cập được."###,
    ),
    (
        "help.topic.tunnels.timeout.body",
        r###"Giới hạn thời gian cloudflared chờ thiết lập kết nối origin. Tăng thời gian không sửa được dịch vụ không truy cập được."###,
    ),
    ("help.topic.pages.repo.title", r###"Quyền kho mã"###),
    (
        "help.topic.pages.repo.tip",
        r###"Dùng URL kho mã mà luồng nhập hỗ trợ. Quyền GitHub App tách biệt với OAuth FlareArc."###,
    ),
    (
        "help.topic.pages.repo.body",
        r###"Dùng URL kho mã mà luồng nhập hỗ trợ. Quyền GitHub App tách biệt với OAuth FlareArc."###,
    ),
    (
        "help.topic.pages.repo.example",
        r###"https://github.com/owner/project"###,
    ),
    (
        "help.topic.pages.build.title",
        r###"Đầu vào và đầu ra build"###,
    ),
    (
        "help.topic.pages.build.tip",
        r###"Root là nơi bắt đầu dự án; output là thư mục web được tạo. Dùng lệnh và nhánh production đúng framework."###,
    ),
    (
        "help.topic.pages.build.body",
        r###"Root là nơi bắt đầu dự án; output là thư mục web được tạo. Dùng lệnh và nhánh production đúng framework."###,
    ),
    (
        "help.topic.pages.build.example",
        r###"Vite: npm run build → dist"###,
    ),
    (
        "help.topic.pages.settings.title",
        r###"Production và preview"###,
    ),
    (
        "help.topic.pages.settings.tip",
        r###"Cài đặt, biến và binding có thể khác giữa production và preview. URL deploy hook là credential."###,
    ),
    (
        "help.topic.pages.settings.body",
        r###"Cài đặt, biến và binding có thể khác giữa production và preview. URL deploy hook là credential."###,
    ),
    ("help.topic.pages.domain.title", r###"Tên miền riêng"###),
    (
        "help.topic.pages.domain.tip",
        r###"Gắn hostname vào dự án Pages trước khi đổi DNS bên ngoài. Kiểm tra bản ghi hiện có trước."###,
    ),
    (
        "help.topic.pages.domain.body",
        r###"Gắn hostname vào dự án Pages trước khi đổi DNS bên ngoài. Kiểm tra bản ghi hiện có trước."###,
    ),
    ("help.topic.pages.domain.example", r###"site.example.com"###),
    (
        "help.topic.workers.name.title",
        r###"Tên và mã nguồn Worker"###,
    ),
    (
        "help.topic.workers.name.tip",
        r###"Tên xác định Worker và URL workers.dev. Mô-đun JavaScript có thể chạy trực tiếp; dự án TypeScript/npm cần quy trình build phù hợp."###,
    ),
    (
        "help.topic.workers.name.body",
        r###"Tên xác định Worker và URL workers.dev. Mô-đun JavaScript có thể chạy trực tiếp; dự án TypeScript/npm cần quy trình build phù hợp."###,
    ),
    ("help.topic.workers.name.example", r###"api-service"###),
    (
        "help.topic.workers.template.title",
        r###"Ảnh hưởng của mẫu"###,
    ),
    (
        "help.topic.workers.template.tip",
        r###"Chọn mẫu theo thao tác thật. Kiểm tra yêu cầu tài nguyên, schema, secret và địa chỉ công khai trước khi triển khai."###,
    ),
    (
        "help.topic.workers.template.body",
        r###"Chọn mẫu theo thao tác thật. Kiểm tra yêu cầu tài nguyên, schema, secret và địa chỉ công khai trước khi triển khai."###,
    ),
    (
        "help.topic.workers.endpoint.title",
        r###"Khả năng truy cập địa chỉ"###,
    ),
    (
        "help.topic.workers.endpoint.tip",
        r###"workers.dev production và URL preview là cài đặt truy cập riêng. URL dự kiến chưa phải địa chỉ đang hoạt động."###,
    ),
    (
        "help.topic.workers.endpoint.body",
        r###"workers.dev production và URL preview là cài đặt truy cập riêng. URL dự kiến chưa phải địa chỉ đang hoạt động."###,
    ),
    (
        "help.topic.workers.endpoint.caution",
        r###"OAuth FlareArc không xác thực yêu cầu tới Worker của bạn."###,
    ),
    (
        "help.topic.workers.source.title",
        r###"Mô-đun sẵn sàng chạy"###,
    ),
    (
        "help.topic.workers.source.tip",
        r###"Nhập JavaScript/MJS chạy được cùng asset hỗ trợ. Gói tải xuống không phải dự án Git hoặc TypeScript gốc."###,
    ),
    (
        "help.topic.workers.source.body",
        r###"Nhập JavaScript/MJS chạy được cùng asset hỗ trợ. Gói tải xuống không phải dự án Git hoặc TypeScript gốc."###,
    ),
    (
        "help.topic.workers.entrypoint.title",
        r###"Điểm vào mô-đun"###,
    ),
    (
        "help.topic.workers.entrypoint.tip",
        r###"Chọn mô-đun tải lên có xuất hàm xử lý Worker. Đổi tên tệp không tự sửa import."###,
    ),
    (
        "help.topic.workers.entrypoint.body",
        r###"Chọn mô-đun tải lên có xuất hàm xử lý Worker. Đổi tên tệp không tự sửa import."###,
    ),
    (
        "help.topic.workers.entrypoint.example",
        r###"src/index.js"###,
    ),
    (
        "help.topic.workers.compatibility.title",
        r###"Ngày và cờ tương thích"###,
    ),
    (
        "help.topic.workers.compatibility.tip",
        r###"Ngày chọn bộ hành vi runtime tương thích. Kiểm tra thay đổi trước khi nâng ngày cho Worker đang chạy; cờ không đóng gói npm."###,
    ),
    (
        "help.topic.workers.compatibility.body",
        r###"Ngày chọn bộ hành vi runtime tương thích. Kiểm tra thay đổi trước khi nâng ngày cho Worker đang chạy; cờ không đóng gói npm."###,
    ),
    (
        "help.topic.workers.compatibility.example",
        r###"YYYY-MM-DD; nodejs_compat"###,
    ),
    (
        "help.topic.workers.binding.title",
        r###"Liên kết tài nguyên"###,
    ),
    (
        "help.topic.workers.binding.tip",
        r###"Chọn đúng tài nguyên cùng tài khoản và tên biến JavaScript dùng qua env. Gỡ binding vẫn giữ dữ liệu tài nguyên."###,
    ),
    (
        "help.topic.workers.binding.body",
        r###"Chọn đúng tài nguyên cùng tài khoản và tên biến JavaScript dùng qua env. Gỡ binding vẫn giữ dữ liệu tài nguyên."###,
    ),
    ("help.topic.workers.binding.example", r###"DB → env.DB"###),
    (
        "help.topic.workers.secrets.title",
        r###"Biến và giá trị bí mật chỉ ghi"###,
    ),
    (
        "help.topic.workers.secrets.tip",
        r###"Dùng secret cho credential, biến thuần cho cấu hình không nhạy cảm. Trợ giúp không đọc lại hoặc khôi phục được secret."###,
    ),
    (
        "help.topic.workers.secrets.body",
        r###"Dùng secret cho credential, biến thuần cho cấu hình không nhạy cảm. Trợ giúp không đọc lại hoặc khôi phục được secret."###,
    ),
    (
        "help.topic.workers.secrets.example",
        r###"API_KEY (name only / chỉ tên)"###,
    ),
    (
        "help.topic.workers.secrets.caution",
        r###"Ghi hoặc xóa secret có thể tác động production ngay."###,
    ),
    (
        "help.topic.workers.versions.title",
        r###"Lưu, triển khai và hoàn tác"###,
    ),
    (
        "help.topic.workers.versions.tip",
        r###"Lưu phiên bản chưa kích hoạt không chuyển lưu lượng tới nó. Triển khai chọn phiên bản và phần trăm production."###,
    ),
    (
        "help.topic.workers.versions.body",
        r###"Lưu phiên bản chưa kích hoạt không chuyển lưu lượng tới nó. Triển khai chọn phiên bản và phần trăm production."###,
    ),
    (
        "help.topic.workers.versions.caution",
        r###"Hoàn tác không khôi phục dữ liệu hoặc cấu hình không liên quan."###,
    ),
    (
        "help.topic.workers.routing.title",
        r###"Tên miền hoặc route"###,
    ),
    (
        "help.topic.workers.routing.tip",
        r###"Custom Domain dùng Worker làm máy chủ gốc. Route chạy trước máy chủ gốc có proxy hiện có."###,
    ),
    (
        "help.topic.workers.routing.body",
        r###"Custom Domain dùng Worker làm máy chủ gốc. Route chạy trước máy chủ gốc có proxy hiện có."###,
    ),
    (
        "help.topic.workers.routing.example",
        r###"api.example.com; api.example.com/*"###,
    ),
    ("help.topic.workers.cron.title", r###"Tác vụ theo lịch"###),
    (
        "help.topic.workers.cron.tip",
        r###"Dùng cron UTC năm trường và xuất hàm xử lý scheduled. Lịch mới không chạy tác vụ ngay."###,
    ),
    (
        "help.topic.workers.cron.body",
        r###"Dùng cron UTC năm trường và xuất hàm xử lý scheduled. Lịch mới không chạy tác vụ ngay."###,
    ),
    ("help.topic.workers.cron.example", r###"0 * * * *"###),
    (
        "help.topic.workers.playground.title",
        r###"Yêu cầu HTTP và CORS"###,
    ),
    (
        "help.topic.workers.playground.tip",
        r###"Yêu cầu đi trực tiếp từ trình duyệt tới Worker đã chọn. Access, CORS và chuyển hướng có thể ngăn đọc phản hồi."###,
    ),
    (
        "help.topic.workers.playground.body",
        r###"Yêu cầu đi trực tiếp từ trình duyệt tới Worker đã chọn. Access, CORS và chuyển hướng có thể ngăn đọc phản hồi."###,
    ),
    (
        "help.topic.workers.playground.caution",
        r###"Gửi POST hoặc phương thức thay đổi có thể sửa dữ liệu thật."###,
    ),
    (
        "help.topic.workers.logs.title",
        r###"Nhật ký trực tiếp và số liệu"###,
    ),
    (
        "help.topic.workers.logs.tip",
        r###"Log có thể được lấy mẫu hoặc bỏ bớt. Kết nối nhật ký hoặc log trống không chứng minh Worker hoạt động tốt."###,
    ),
    (
        "help.topic.workers.logs.body",
        r###"Log có thể được lấy mẫu hoặc bỏ bớt. Kết nối nhật ký hoặc log trống không chứng minh Worker hoạt động tốt."###,
    ),
    (
        "help.topic.workers.logs.caution",
        r###"Không ghi secret vào log; che tự động có thể bỏ sót dữ liệu nhạy cảm."###,
    ),
    ("help.topic.publish.tunnel.title", r###"Chọn Tunnel"###),
    (
        "help.topic.publish.tunnel.tip",
        r###"Tái sử dụng Tunnel quản lý từ xa cần dùng. Tunnel mới vẫn cần cài và kết nối cloudflared."###,
    ),
    (
        "help.topic.publish.tunnel.body",
        r###"Tái sử dụng Tunnel quản lý từ xa cần dùng. Tunnel mới vẫn cần cài và kết nối cloudflared."###,
    ),
    (
        "help.topic.publish.origin.title",
        r###"Giao thức dịch vụ từ xa"###,
    ),
    (
        "help.topic.publish.origin.tip",
        r###"Khớp giao thức, host và cổng origin thật mà cloudflared thấy. SSH/VNC trình duyệt và RDP trình duyệt có điều kiện khác nhau."###,
    ),
    (
        "help.topic.publish.origin.body",
        r###"Khớp giao thức, host và cổng origin thật mà cloudflared thấy. SSH/VNC trình duyệt và RDP trình duyệt có điều kiện khác nhau."###,
    ),
    (
        "help.topic.publish.origin.example",
        r###"HTTP + localhost + 3000"###,
    ),
    (
        "help.topic.publish.access.title",
        r###"Bảo vệ bằng Access"###,
    ),
    (
        "help.topic.publish.access.tip",
        r###"Giới hạn danh tính cho dịch vụ riêng tư. Nếu không bảo vệ bằng Access, hostname đã cung cấp có thể công khai."###,
    ),
    (
        "help.topic.publish.access.body",
        r###"Giới hạn danh tính cho dịch vụ riêng tư. Nếu không bảo vệ bằng Access, hostname đã cung cấp có thể công khai."###,
    ),
    (
        "help.topic.publish.preflight.title",
        r###"Kiểm tra trước và kết quả từng phần"###,
    ),
    (
        "help.topic.publish.preflight.tip",
        r###"Kiểm tra xem cấu hình và xung đột, chưa chứng minh kết nối. Sau kết quả từng phần, kiểm tra ID tài nguyên đã lưu trước khi thử lại."###,
    ),
    (
        "help.topic.publish.preflight.body",
        r###"Kiểm tra xem cấu hình và xung đột, chưa chứng minh kết nối. Sau kết quả từng phần, kiểm tra ID tài nguyên đã lưu trước khi thử lại."###,
    ),
    (
        "help.topic.drive.bucket.title",
        r###"Vị trí và chế độ bucket"###,
    ),
    (
        "help.topic.drive.bucket.tip",
        r###"Chọn đúng tài khoản/vị trí/jurisdiction. Bucket R2 thường và Drive FlareArc được quản lý có metadata và cách xóa khác nhau."###,
    ),
    (
        "help.topic.drive.bucket.body",
        r###"Chọn đúng tài khoản/vị trí/jurisdiction. Bucket R2 thường và Drive FlareArc được quản lý có metadata và cách xóa khác nhau."###,
    ),
    ("help.topic.drive.key.title", r###"Object key và tiền tố"###),
    (
        "help.topic.drive.key.tip",
        r###"Key R2 xác định đối tượng; tiền tố có dấu gạch chéo chỉ trông giống thư mục. Xác minh đầy đủ key trước khi di chuyển hoặc xóa."###,
    ),
    (
        "help.topic.drive.key.body",
        r###"Key R2 xác định đối tượng; tiền tố có dấu gạch chéo chỉ trông giống thư mục. Xác minh đầy đủ key trước khi di chuyển hoặc xóa."###,
    ),
    ("help.topic.drive.key.example", r###"reports/summary.pdf"###),
    (
        "help.topic.drive.trash.title",
        r###"Thùng rác và xóa vĩnh viễn"###,
    ),
    (
        "help.topic.drive.trash.tip",
        r###"Thùng rác Drive được quản lý phụ thuộc metadata FlareArc. Xóa trong bucket thường có thể vĩnh viễn; R2 gốc không có giao diện Drive Trash."###,
    ),
    (
        "help.topic.drive.trash.body",
        r###"Thùng rác Drive được quản lý phụ thuộc metadata FlareArc. Xóa trong bucket thường có thể vĩnh viễn; R2 gốc không có giao diện Drive Trash."###,
    ),
    (
        "help.topic.drive.cors.title",
        r###"Origin tải lên từ trình duyệt"###,
    ),
    (
        "help.topic.drive.cors.tip",
        r###"Cho phép đúng scheme, host và cổng ứng dụng cùng phương thức/header cần thiết. CORS không cấp quyền đối tượng."###,
    ),
    (
        "help.topic.drive.cors.body",
        r###"Cho phép đúng scheme, host và cổng ứng dụng cùng phương thức/header cần thiết. CORS không cấp quyền đối tượng."###,
    ),
    (
        "help.topic.drive.cors.example",
        r###"https://app.example.com"###,
    ),
    (
        "help.topic.drive.share.title",
        r###"Liên kết đối tượng có hạn"###,
    ),
    (
        "help.topic.drive.share.tip",
        r###"Liên kết ký cấp cho người giữ một thao tác trên một đối tượng tới khi hết hạn. Hãy coi đây là credential tạm thời."###,
    ),
    (
        "help.topic.drive.share.body",
        r###"Liên kết ký cấp cho người giữ một thao tác trên một đối tượng tới khi hết hạn. Hãy coi đây là credential tạm thời."###,
    ),
    ("help.topic.drive.credentials.title", r###"Credential S3"###),
    (
        "help.topic.drive.credentials.tip",
        r###"Dùng quyền giới hạn bucket, endpoint đúng jurisdiction và nơi lưu backend tin cậy cho secret chỉ hiện một lần."###,
    ),
    (
        "help.topic.drive.credentials.body",
        r###"Dùng quyền giới hạn bucket, endpoint đúng jurisdiction và nơi lưu backend tin cậy cho secret chỉ hiện một lần."###,
    ),
    (
        "help.topic.drive.transfer.title",
        r###"Hoàn tất truyền tệp"###,
    ),
    (
        "help.topic.drive.transfer.tip",
        r###"Byte đạt 100% chưa chứng minh multipart đã hoàn tất. Xem kết quả xác nhận và danh sách đối tượng trước khi thử lại."###,
    ),
    (
        "help.topic.drive.transfer.body",
        r###"Byte đạt 100% chưa chứng minh multipart đã hoàn tất. Xem kết quả xác nhận và danh sách đối tượng trước khi thử lại."###,
    ),
    (
        "help.topic.d1.name.title",
        r###"Cơ sở dữ liệu D1 và vị trí"###,
    ),
    (
        "help.topic.d1.name.tip",
        r###"Chỉ tạo khi cần cơ sở dữ liệu mới. Bảng/dữ liệu thuộc cơ sở dữ liệu và jurisdiction đang chọn."###,
    ),
    (
        "help.topic.d1.name.body",
        r###"Chỉ tạo khi cần cơ sở dữ liệu mới. Bảng/dữ liệu thuộc cơ sở dữ liệu và jurisdiction đang chọn."###,
    ),
    ("help.topic.d1.sql.title", r###"SQL và tham số"###),
    (
        "help.topic.d1.sql.tip",
        r###"Bắt đầu bằng truy vấn chỉ đọc chủ động. Ràng buộc đầu vào thành tham số thay vì nối vào SQL."###,
    ),
    (
        "help.topic.d1.sql.body",
        r###"Bắt đầu bằng truy vấn chỉ đọc chủ động. Ràng buộc đầu vào thành tham số thay vì nối vào SQL."###,
    ),
    ("help.topic.d1.sql.example", r###"SELECT 1 AS ok;"###),
    (
        "help.topic.d1.schema.title",
        r###"Schema và định danh dòng ổn định"###,
    ),
    (
        "help.topic.d1.schema.tip",
        r###"Khóa chính xác định dòng; kiểu, mặc định, index và khóa ngoại đổi hành vi dữ liệu. Kiểm tra trigger và cascade trước khi cho phép ghi."###,
    ),
    (
        "help.topic.d1.schema.body",
        r###"Khóa chính xác định dòng; kiểu, mặc định, index và khóa ngoại đổi hành vi dữ liệu. Kiểm tra trigger và cascade trước khi cho phép ghi."###,
    ),
    (
        "help.topic.d1.import.title",
        r###"Ánh xạ và kết quả nhập"###,
    ),
    (
        "help.topic.d1.import.tip",
        r###"Khớp cột và kiểu CSV với schema đích. Nhập SQL/CSV có thể chỉ hoàn thành một phần; xem lỗi và dòng đã có trước khi tiếp tục."###,
    ),
    (
        "help.topic.d1.import.body",
        r###"Khớp cột và kiểu CSV với schema đích. Nhập SQL/CSV có thể chỉ hoàn thành một phần; xem lỗi và dòng đã có trước khi tiếp tục."###,
    ),
    ("help.topic.d1.restore.title", r###"Đích Time Travel"###),
    (
        "help.topic.d1.restore.tip",
        r###"Chọn timestamp UTC hoặc bookmark dự kiến cho cơ sở dữ liệu đã chọn. Khôi phục thay đổi dữ liệu thật sau thời điểm đó."###,
    ),
    (
        "help.topic.d1.restore.body",
        r###"Chọn timestamp UTC hoặc bookmark dự kiến cho cơ sở dữ liệu đã chọn. Khôi phục thay đổi dữ liệu thật sau thời điểm đó."###,
    ),
    (
        "help.topic.d1.restore.caution",
        r###"Xuất dữ liệu hiện tại và kiểm tra ảnh hưởng trước khi xác nhận."###,
    ),
    ("help.topic.d1.backup.title", r###"Đích sao lưu R2"###),
    (
        "help.topic.d1.backup.tip",
        r###"Chọn bucket riêng tư đúng tài khoản/jurisdiction. Bản xuất được lưu và Time Travel là hai cách khôi phục khác nhau."###,
    ),
    (
        "help.topic.d1.backup.body",
        r###"Chọn bucket riêng tư đúng tài khoản/jurisdiction. Bản xuất được lưu và Time Travel là hai cách khôi phục khác nhau."###,
    ),
    (
        "help.topic.d1.gateway.title",
        r###"Binding, REST hoặc Gateway"###,
    ),
    (
        "help.topic.d1.gateway.tip",
        r###"Workers dùng binding gốc. Backend ngoài dùng REST giới hạn hoặc proxy của bạn; D1 không có chuỗi kết nối TCP chung."###,
    ),
    (
        "help.topic.d1.gateway.body",
        r###"Workers dùng binding gốc. Backend ngoài dùng REST giới hạn hoặc proxy của bạn; D1 không có chuỗi kết nối TCP chung."###,
    ),
    (
        "help.topic.d1.key.title",
        r###"Khóa Gateway chỉ hiện một lần"###,
    ),
    (
        "help.topic.d1.key.tip",
        r###"Khóa xác thực backend tin cậy với Gateway đã triển khai. Nó không phải mật khẩu database TCP hay danh tính người dùng."###,
    ),
    (
        "help.topic.d1.key.body",
        r###"Khóa xác thực backend tin cậy với Gateway đã triển khai. Nó không phải mật khẩu database TCP hay danh tính người dùng."###,
    ),
    (
        "help.topic.d1.key.caution",
        r###"Không đưa vào mã trình duyệt/di động. Đổi khóa làm khóa cũ hết hiệu lực."###,
    ),
    (
        "help.topic.d1.policy.title",
        r###"Danh sách cho phép Gateway"###,
    ),
    (
        "help.topic.d1.policy.tip",
        r###"Chỉ bảng, cột và thao tác được chọn rõ ràng được cung cấp. Kiểm tra định danh dòng và tác động ghi trước khi cho phép CRUD."###,
    ),
    (
        "help.topic.d1.policy.body",
        r###"Chỉ bảng, cột và thao tác được chọn rõ ràng được cung cấp. Kiểm tra định danh dòng và tác động ghi trước khi cho phép CRUD."###,
    ),
    ("help.topic.mail.dns.title", r###"DNS xác thực mail"###),
    (
        "help.topic.mail.dns.tip",
        r###"MX định tuyến mail; SPF cho phép máy gửi; DKIM ký thư; DMARC quy định xử lý. Dùng giá trị nhà cung cấp tạo, kiểm tra mail hiện có trước."###,
    ),
    (
        "help.topic.mail.dns.body",
        r###"MX định tuyến mail; SPF cho phép máy gửi; DKIM ký thư; DMARC quy định xử lý. Dùng giá trị nhà cung cấp tạo, kiểm tra mail hiện có trước."###,
    ),
    (
        "help.topic.mail.routing.title",
        r###"Routing và xác minh đích"###,
    ),
    (
        "help.topic.mail.routing.tip",
        r###"Chuyển tiếp cần hộp thư đích đã xác minh. Bí danh nhận không phải hộp thư mới hoặc danh tính gửi."###,
    ),
    (
        "help.topic.mail.routing.body",
        r###"Chuyển tiếp cần hộp thư đích đã xác minh. Bí danh nhận không phải hộp thư mới hoặc danh tính gửi."###,
    ),
    (
        "help.topic.mail.catchall.title",
        r###"Catch-all và địa chỉ có dấu cộng"###,
    ),
    (
        "help.topic.mail.catchall.tip",
        r###"Catch-all xử lý người nhận chưa khớp quy tắc khác. Kiểm tra ai nhận thư trước khi bật chuyển tiếp bao quát."###,
    ),
    (
        "help.topic.mail.catchall.body",
        r###"Catch-all xử lý người nhận chưa khớp quy tắc khác. Kiểm tra ai nhận thư trước khi bật chuyển tiếp bao quát."###,
    ),
    ("help.topic.mail.sending.title", r###"Điều kiện gửi mail"###),
    (
        "help.topic.mail.sending.tip",
        r###"Xác minh tên miền gửi và người gửi/nhận đủ điều kiện theo gói thật. Sending và Routing là hai dịch vụ riêng."###,
    ),
    (
        "help.topic.mail.sending.body",
        r###"Xác minh tên miền gửi và người gửi/nhận đủ điều kiện theo gói thật. Sending và Routing là hai dịch vụ riêng."###,
    ),
    (
        "help.topic.mail.credentials.title",
        r###"Credential SMTP và REST"###,
    ),
    (
        "help.topic.mail.credentials.tip",
        r###"Chỉ dùng token Email Sending giới hạn tại backend tin cậy. Đăng nhập OAuth không phải mật khẩu SMTP."###,
    ),
    (
        "help.topic.mail.credentials.body",
        r###"Chỉ dùng token Email Sending giới hạn tại backend tin cậy. Đăng nhập OAuth không phải mật khẩu SMTP."###,
    ),
    (
        "help.topic.mail.activity.title",
        r###"Đã nhận, đã giao hoặc chặn gửi"###,
    ),
    (
        "help.topic.mail.activity.tip",
        r###"API đã nhận vẫn có thể chờ gửi, trả lại hoặc chặn gửi. Kiểm tra riêng hoạt động Cloudflare và hộp thư nhận."###,
    ),
    (
        "help.topic.mail.activity.body",
        r###"API đã nhận vẫn có thể chờ gửi, trả lại hoặc chặn gửi. Kiểm tra riêng hoạt động Cloudflare và hộp thư nhận."###,
    ),
    (
        "help.topic.access.hostname.title",
        r###"Hostname và đường dẫn được bảo vệ"###,
    ),
    (
        "help.topic.access.hostname.tip",
        r###"Khớp hostname/path ứng dụng thật. Mẫu bao quát bảo vệ hoặc ảnh hưởng nhiều lưu lượng hơn; xác minh đúng phạm vi."###,
    ),
    (
        "help.topic.access.hostname.body",
        r###"Khớp hostname/path ứng dụng thật. Mẫu bao quát bảo vệ hoặc ảnh hưởng nhiều lưu lượng hơn; xác minh đúng phạm vi."###,
    ),
    (
        "help.topic.access.hostname.example",
        r###"app.example.com"###,
    ),
    (
        "help.topic.access.session.title",
        r###"Phiên và nhà cung cấp danh tính"###,
    ),
    (
        "help.topic.access.session.tip",
        r###"Thời lượng phiên kiểm soát xác thực lại token ứng dụng. Nó không nhất thiết kết thúc phiên điều khiển từ xa đang hoạt động."###,
    ),
    (
        "help.topic.access.session.body",
        r###"Thời lượng phiên kiểm soát xác thực lại token ứng dụng. Nó không nhất thiết kết thúc phiên điều khiển từ xa đang hoạt động."###,
    ),
    (
        "help.topic.policies.action.title",
        r###"Hành động và selector chính sách"###,
    ),
    (
        "help.topic.policies.action.tip",
        r###"Include chọn danh tính; Require thêm điều kiện bắt buộc; Exclude loại trừ danh tính. Bypass bỏ Access, không phải Allow thông thường."###,
    ),
    (
        "help.topic.policies.action.body",
        r###"Include chọn danh tính; Require thêm điều kiện bắt buộc; Exclude loại trừ danh tính. Bypass bỏ Access, không phải Allow thông thường."###,
    ),
    (
        "help.topic.policies.action.caution",
        r###"Sửa chính sách dùng chung ảnh hưởng mọi ứng dụng đã gắn."###,
    ),
    ("help.topic.dns.type.title", r###"Giá trị bản ghi DNS"###),
    (
        "help.topic.dns.type.tip",
        r###"A dùng IPv4, AAAA dùng IPv6, CNAME dùng hostname, MX dùng host mail cùng độ ưu tiên, TXT dùng nguyên văn nhà cung cấp."###,
    ),
    (
        "help.topic.dns.type.body",
        r###"A dùng IPv4, AAAA dùng IPv6, CNAME dùng hostname, MX dùng host mail cùng độ ưu tiên, TXT dùng nguyên văn nhà cung cấp."###,
    ),
    (
        "help.topic.dns.type.example",
        r###"A: 203.0.113.10; CNAME: target.example.com"###,
    ),
    ("help.topic.dns.name.title", r###"Tên bản ghi"###),
    (
        "help.topic.dns.name.tip",
        r###"Nhập tên miền phụ trong zone đang chọn; dùng @ cho gốc khi phù hợp. Kiểm tra hostname đầy đủ sau ghép."###,
    ),
    (
        "help.topic.dns.name.body",
        r###"Nhập tên miền phụ trong zone đang chọn; dùng @ cho gốc khi phù hợp. Kiểm tra hostname đầy đủ sau ghép."###,
    ),
    (
        "help.topic.dns.name.example",
        r###"api → api.example.com"###,
    ),
    ("help.topic.dns.ttl.title", r###"Thời gian lưu cache DNS"###),
    (
        "help.topic.dns.ttl.tip",
        r###"TTL kiểm soát cache của trình phân giải. Auto phù hợp đa số trường hợp; Cloudflare quản lý TTL cho bản ghi có proxy."###,
    ),
    (
        "help.topic.dns.ttl.body",
        r###"TTL kiểm soát cache của trình phân giải. Auto phù hợp đa số trường hợp; Cloudflare quản lý TTL cho bản ghi có proxy."###,
    ),
    ("help.topic.dns.ttl.example", r###"Auto"###),
    ("help.topic.dns.proxy.title", r###"Proxy và độ ưu tiên"###),
    (
        "help.topic.dns.proxy.tip",
        r###"Chỉ lưu lượng A/AAAA/CNAME phù hợp dùng proxy. MX ưu tiên số nhỏ trước; mail và bản ghi xác minh có thể cần DNS only."###,
    ),
    (
        "help.topic.dns.proxy.body",
        r###"Chỉ lưu lượng A/AAAA/CNAME phù hợp dùng proxy. MX ưu tiên số nhỏ trước; mail và bản ghi xác minh có thể cần DNS only."###,
    ),
    (
        "help.topic.dns.import.title",
        r###"Xung đột khi nhập DNS"###,
    ),
    (
        "help.topic.dns.import.tip",
        r###"Kiểm tra định dạng nhập được hỗ trợ và bản xem trước. So sánh loại/tên/giá trị đã có trước khi áp dụng; hết thời gian chờ vẫn có thể đã lưu bản ghi."###,
    ),
    (
        "help.topic.dns.import.body",
        r###"Kiểm tra định dạng nhập được hỗ trợ và bản xem trước. So sánh loại/tên/giá trị đã có trước khi áp dụng; hết thời gian chờ vẫn có thể đã lưu bản ghi."###,
    ),
    (
        "help.topic.rules.source.title",
        r###"Điều kiện chuyển hướng"###,
    ),
    (
        "help.topic.rules.source.tip",
        r###"Giới hạn hostname/path nguồn trước khi chọn đích. Chuyển hướng khớp đầu tiên được áp dụng; lưu lượng vào phải qua proxy."###,
    ),
    (
        "help.topic.rules.source.body",
        r###"Giới hạn hostname/path nguồn trước khi chọn đích. Chuyển hướng khớp đầu tiên được áp dụng; lưu lượng vào phải qua proxy."###,
    ),
    ("help.topic.rules.source.example", r###"old.example.com"###),
    (
        "help.topic.rules.destination.title",
        r###"Mã chuyển hướng và dữ liệu giữ lại"###,
    ),
    (
        "help.topic.rules.destination.tip",
        r###"301/308 là vĩnh viễn; 302/307 là tạm thời. 307/308 giữ phương thức. Kiểm tra giữ path/query và vòng lặp."###,
    ),
    (
        "help.topic.rules.destination.body",
        r###"301/308 là vĩnh viễn; 302/307 là tạm thời. 307/308 giữ phương thức. Kiểm tra giữ path/query và vòng lặp."###,
    ),
    (
        "help.topic.rules.destination.example",
        r###"https://new.example.com"###,
    ),
    (
        "help.topic.remote.name.title",
        r###"Phương thức truy cập từ xa"###,
    ),
    (
        "help.topic.remote.name.tip",
        r###"Chọn OS máy chủ thật và phương thức trình duyệt/client gốc. RDP, SSH, VNC có điều kiện client, danh tính, định tuyến khác nhau."###,
    ),
    (
        "help.topic.remote.name.body",
        r###"Chọn OS máy chủ thật và phương thức trình duyệt/client gốc. RDP, SSH, VNC có điều kiện client, danh tính, định tuyến khác nhau."###,
    ),
    (
        "help.topic.remote.origin.title",
        r###"Địa chỉ đích từ xa"###,
    ),
    (
        "help.topic.remote.origin.tip",
        r###"Dùng địa chỉ/cổng connector đã chọn truy cập được. localhost chỉ môi trường connector đó, không phải trình duyệt này."###,
    ),
    (
        "help.topic.remote.origin.body",
        r###"Dùng địa chỉ/cổng connector đã chọn truy cập được. localhost chỉ môi trường connector đó, không phải trình duyệt này."###,
    ),
    (
        "help.topic.remote.infrastructure.title",
        r###"Infrastructure target và Gateway"###,
    ),
    (
        "help.topic.remote.infrastructure.tip",
        r###"RDP trình duyệt có thể cần target IP/VNET cùng thứ tự Gateway đã kiểm tra. Chính sách mạng dùng chung có thể ảnh hưởng target khác."###,
    ),
    (
        "help.topic.remote.infrastructure.body",
        r###"RDP trình duyệt có thể cần target IP/VNET cùng thứ tự Gateway đã kiểm tra. Chính sách mạng dùng chung có thể ảnh hưởng target khác."###,
    ),
    ("help.topic.ssh.target.title", r###"Máy SSH được phép"###),
    (
        "help.topic.ssh.target.tip",
        r###"Allowlist người vận hành và mạng backend phải cho phép host/cổng này. OAuth Cloudflare không thay credential SSH."###,
    ),
    (
        "help.topic.ssh.target.body",
        r###"Allowlist người vận hành và mạng backend phải cho phép host/cổng này. OAuth Cloudflare không thay credential SSH."###,
    ),
    (
        "help.topic.ssh.credentials.title",
        r###"Xác thực SSH và host key"###,
    ),
    (
        "help.topic.ssh.credentials.tip",
        r###"Dùng username máy chủ cùng khóa/mật khẩu được cấp. Đối chiếu fingerprint host key với nguồn tin cậy trước khi chấp nhận."###,
    ),
    (
        "help.topic.ssh.credentials.body",
        r###"Dùng username máy chủ cùng khóa/mật khẩu được cấp. Đối chiếu fingerprint host key với nguồn tin cậy trước khi chấp nhận."###,
    ),
    (
        "help.topic.mcp.grants.title",
        r###"Phạm vi và phê duyệt MCP"###,
    ),
    (
        "help.topic.mcp.grants.tip",
        r###"Kiểm tra tài khoản, zone, công cụ được phép và hạn dùng. Quyền chỉ đọc tách biệt với phê duyệt và áp dụng kế hoạch thay đổi."###,
    ),
    (
        "help.topic.mcp.grants.body",
        r###"Kiểm tra tài khoản, zone, công cụ được phép và hạn dùng. Quyền chỉ đọc tách biệt với phê duyệt và áp dụng kế hoạch thay đổi."###,
    ),
    ("help.topic.workers.kv.title", r###"Namespace KV"###),
    (
        "help.topic.workers.kv.tip",
        r###"Namespace chứa dữ liệu khóa/giá trị. Gắn đúng namespace cùng tài khoản vào CACHE; khác D1 và không có trang FlareArc riêng."###,
    ),
    (
        "help.topic.workers.kv.body",
        r###"Namespace chứa dữ liệu khóa/giá trị. Gắn đúng namespace cùng tài khoản vào CACHE; khác D1 và không có trang FlareArc riêng."###,
    ),
    ("help.topic.workers.kv.example", r###"CACHE → env.CACHE"###),
    ("help.help", r###"Trợ giúp về {topic}"###),
    ("help.close", r###"Đóng trợ giúp"###),
    ("help.docs", r###"Tài liệu chính thức"###),
    ("help.manual", r###"Xem bước thiết lập"###),
    ("help.setup", r###"Thiết lập thủ công"###),
    ("help.back", r###"Về trợ giúp"###),
    ("help.example", r###"Ví dụ — thay bằng giá trị của bạn"###),
    ("help.verify", r###"Xác minh kết quả"###),
    ("help.prerequisites", r###"Trước khi bắt đầu"###),
    ("help.limits", r###"Giới hạn và xử lý lỗi"###),
    ("help.sources", r###"Nguồn tham khảo"###),
    ("help.reviewed", r###"Đã đối chiếu tài liệu"###),
    ("help.dashboard", r###"Mở Cloudflare Dashboard"###),
    ("help.index", r###"Hướng dẫn thiết lập thủ công"###),
    ("help.native_only", r###"Luồng riêng của FlareArc"###),
    (
        "help.recovery",
        r###"Sau khi hết thời gian chờ hoặc có kết quả từng phần, kiểm tra tài nguyên đã tồn tại trước khi thử lại. Quay về từ Dashboard chưa xác nhận thành công; dùng nút tải lại của dịch vụ."###,
    ),
    (
        "help.outage",
        r###"Nếu FlareArc không hoạt động, đăng nhập đúng tài khoản Cloudflare và kiểm tra tài nguyên hiện có trước khi thay đổi. Giữ kín credential. Dashboard cũng có thể bị ảnh hưởng bởi sự cố Cloudflare hoặc thiếu quyền."###,
    ),
    (
        "help.ui_variants",
        r###"Tên menu theo tài liệu tiếng Anh đã đối chiếu và có thể khác theo đợt cập nhật. Nếu nút khác, dùng quy trình chính thức được liên kết bên dưới."###,
    ),
    (
        "help.no_native",
        r###"Dashboard Cloudflare không có mục tương đương hoàn toàn cho luồng FlareArc này. Dùng hướng dẫn người vận hành hoặc phương án tài nguyên bên dưới."###,
    ),
    (
        "help.empty",
        r###"Không có hướng dẫn thủ công khớp tìm kiếm."###,
    ),
    ("help.operator_docs", r###"Tài liệu người vận hành"###),
];

use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    ("setup.title", r###"Kiểm tra dịch vụ"###),
    (
        "setup.intro",
        r###"Chỉ kiểm tra khi tác vụ đó cần. Việc kiểm tra không kích hoạt dịch vụ hay xin thêm quyền."###,
    ),
    (
        "setup.no_domain",
        r###"Chưa có tên miền? Bắt đầu không cần domain."###,
    ),
    ("setup.start_pages", r###"Deploy dự án Pages"###),
    ("setup.start_d1", r###"Tạo cơ sở dữ liệu D1"###),
    ("setup.show_confirmed", r###"Hiện mục đã xác nhận"###),
    (
        "setup.session_only",
        r###"Kiểm tra lại sau khi cập nhật trên Cloudflare."###,
    ),
    ("setup.workers", r###"Workers · địa chỉ workers.dev"###),
    ("setup.r2", r###"R2 · bộ nhớ tài khoản"###),
    (
        "setup.grant",
        r###"R2 · quyền tạo thông tin xác thực truyền file"###,
    ),
    ("setup.access", r###"Access · tổ chức Zero Trust"###),
    ("setup.domains", r###"Tên miền · zone khả dụng"###),
    ("setup.ssh", r###"SSH · cấu hình máy chủ"###),
    ("setup.mcp", r###"MCP · cấu hình máy chủ"###),
    ("setup.not_checked", r###"Chưa kiểm tra"###),
    ("setup.checking", r###"Đang kiểm tra…"###),
    ("setup.confirmed", r###"Đã xác nhận"###),
    ("setup.missing", r###"Cần thiết lập cho tác vụ này"###),
    ("setup.pending", r###"Đang chờ"###),
    ("setup.permission", r###"Cần kiểm tra lại quyền"###),
    ("setup.billing", r###"Cần thiết lập thanh toán"###),
    ("setup.operator", r###"Cần quản trị viên máy chủ"###),
    ("setup.unsupported", r###"Chưa hỗ trợ"###),
    ("setup.unavailable", r###"Chưa xác minh được"###),
    ("setup.error", r###"Kiểm tra thất bại"###),
    ("setup.unverified", r###"Kiểm tra khi bạn cần dùng."###),
    ("setup.read_only", r###"Đã xác nhận."###),
    (
        "setup.address_missing",
        r###"Chỉ thiết lập workers.dev khi cần endpoint công khai. Sửa và xuất mã không cần địa chỉ này."###,
    ),
    (
        "setup.storage_inactive",
        r###"Kích hoạt R2 trên Cloudflare, xem giá và thanh toán, rồi quay lại kiểm tra. Không cần tên miền."###,
    ),
    (
        "setup.grant_present",
        r###"Quyền truyền file đã được cấp."###,
    ),
    (
        "setup.grant_missing",
        r###"Cần cấp thêm quyền để truyền file."###,
    ),
    (
        "setup.grant_unknown",
        r###"Thực hiện thao tác để xác nhận quyền."###,
    ),
    (
        "setup.scope_unconfigured",
        r###"Liên hệ quản trị viên để bật tính năng này."###,
    ),
    (
        "setup.role_denied",
        r###"Không đủ quyền. Liên hệ quản trị viên tài khoản."###,
    ),
    (
        "setup.organization_confirmed",
        r###"Đã xác nhận tổ chức Zero Trust."###,
    ),
    (
        "setup.no_zones",
        r###"Không thấy zone. Pages, D1 và các tác vụ cấp tài khoản vẫn dùng được mà không cần thêm domain."###,
    ),
    (
        "setup.zone_pending",
        r###"Zone đang chờ Cloudflare kích hoạt. DNS có thể sửa được; chưa sẵn sàng cho lưu lượng qua proxy."###,
    ),
    ("setup.zone_active", r###"Zone đang hoạt động."###),
    ("setup.operator_enabled", r###"Đã bật."###),
    (
        "setup.operator_disabled",
        r###"Máy chủ FlareArc chưa bật chức năng này cho tài khoản. Liên hệ quản trị viên; thay đổi Cloudflare không bật được."###,
    ),
    (
        "setup.rate_limited",
        r###"Đang giới hạn tốc độ. Vui lòng thử lại sau."###,
    ),
    (
        "setup.session_expired",
        r###"Phiên cần kết nối lại. Kết quả cũ đã xóa."###,
    ),
    (
        "setup.provider_unknown",
        r###"Chưa xác minh được. Thử kiểm tra lại."###,
    ),
    ("setup.inspect", r###"Kiểm tra khi cần"###),
    ("setup.stale", r###"Kết quả cũ: "###),
    ("setup.check", r###"Kiểm tra lại"###),
    ("setup.authorize", r###"Cấp quyền truyền file"###),
    ("setup.open", r###"Mở dịch vụ"###),
    ("setup.cors_origin", r###"Origin ứng dụng cho bucket này"###),
    ("setup.cors_confirmed", r###"CORS đã cấu hình."###),
    ("setup.cors_unknown", r###"Chưa cấu hình CORS."###),
    (
        "setup.cors_missing",
        r###"Bucket cần quy tắc CORS để truyền file từ origin ứng dụng. Quy tắc hiện có được giữ nguyên."###,
    ),
    (
        "setup.transfer_locked",
        r###"Cần cấp quyền để truyền file trực tiếp."###,
    ),
    (
        "setup.managed_bucket",
        r###"Khởi tạo làm Drive do FlareArc quản lý"###,
    ),
    (
        "setup.ordinary_bucket",
        r###"Bỏ chọn để tạo bucket thông thường không cần thông tin xác thực truyền file. Drive do FlareArc quản lý ghi marker riêng tư bằng luồng xác thực hiện có."###,
    ),
    (
        "help.manual.r2-activation.title",
        r###"Chỉ kích hoạt R2 khi cần lưu trữ"###,
    ),
    (
        "help.manual.r2-activation.prereq",
        r###"Tài khoản Cloudflare có quyền quản lý R2 và thông tin thanh toán nếu Cloudflare yêu cầu."###,
    ),
    (
        "help.manual.r2-activation.s0",
        r###"Tại dash.cloudflare.com, chọn tài khoản dùng trong FlareArc. Mở Storage & databases → R2 Object Storage → Overview. Nếu Cloudflare yêu cầu kích hoạt hay thanh toán, xem gói và giá tại đó."###,
    ),
    (
        "help.manual.r2-activation.s1",
        r###"Chỉ kích hoạt khi thực sự cần R2. Dung lượng miễn phí có giới hạn; FlareArc không đăng ký thay bạn. Không cần domain hay bucket công khai."###,
    ),
    (
        "help.manual.r2-activation.s2",
        r###"Quay lại FlareArc → R2 Cloud → Kiểm tra khi cần → Kiểm tra lại. Danh sách bucket trả về thành công xác nhận quyền đọc dù danh sách rỗng."###,
    ),
    (
        "help.manual.r2-activation.verify",
        r###"Đúng tài khoản trả về danh sách bucket hoặc danh sách rỗng thành công. Kiểm tra quyền truyền file và CORS riêng."###,
    ),
    (
        "help.manual.r2-activation.limit",
        r###"Lỗi 403 hay đọc thất bại không chứng minh R2 chưa kích hoạt. Không nhập thông tin thanh toán ngoài Cloudflare."###,
    ),
    (
        "help.manual.zero-trust.title",
        r###"Thiết lập tổ chức Zero Trust"###,
    ),
    (
        "help.manual.zero-trust.prereq",
        r###"Chỉ tác vụ phụ thuộc Access mới cần bước này. Pages, D1, R2 và Worker thông thường không cần."###,
    ),
    (
        "help.manual.zero-trust.s0",
        r###"Tại dash.cloudflare.com, chọn đúng tài khoản và mở Zero Trust. Nếu có màn hình thiết lập, chọn team name. Giữ tổ chức hiện có, không tạo trùng."###,
    ),
    (
        "help.manual.zero-trust.s1",
        r###"Xem gói đăng ký và thanh toán trên Cloudflare. Luồng hiện tại yêu cầu thông tin thanh toán kể cả gói Free. FlareArc không chọn gói hay thu thập thanh toán."###,
    ),
    (
        "help.manual.zero-trust.s2",
        r###"Hoàn tất trên Cloudflare rồi quay lại FlareArc → Ứng dụng Access → Kiểm tra khi cần → Kiểm tra lại."###,
    ),
    (
        "help.manual.zero-trust.verify",
        r###"Lượt đọc tổ chức trả về auth domain. Xác minh ứng dụng, chính sách và connector thực tế riêng."###,
    ),
    (
        "help.manual.zero-trust.limit",
        r###"Danh sách ứng dụng rỗng không chứng minh thiếu tổ chức. Kết nối lại không tăng vai trò thành viên."###,
    ),
    (
        "help.manual.domain-readiness.title",
        r###"Thêm hoặc kích hoạt domain"###,
    ),
    (
        "help.manual.domain-readiness.prereq",
        r###"Chỉ thêm domain khi tác vụ cần DNS, hostname riêng, chuyển hướng hoặc email."###,
    ),
    (
        "help.manual.domain-readiness.s0",
        r###"Kiểm tra tài khoản đang chọn trước. Không thấy zone có thể do khác tài khoản. Pages, D1 và Workers cấp tài khoản vẫn dùng được."###,
    ),
    (
        "help.manual.domain-readiness.s1",
        r###"Nếu cần zone mới: mở Cloudflare Dashboard → Onboard a domain, nhập tên miền đã đăng ký và chọn thiết lập phù hợp."###,
    ),
    (
        "help.manual.domain-readiness.s2",
        r###"Sao chép đúng nameserver từ Overview domain và cập nhật tại nhà đăng ký. Giữ bản ghi mail hiện có. Chờ zone kích hoạt rồi làm mới FlareArc."###,
    ),
    (
        "help.manual.domain-readiness.verify",
        r###"Zone phải báo active trước khi dùng proxy. Pending là trạng thái chờ, chưa sẵn sàng."###,
    ),
    (
        "help.manual.domain-readiness.limit",
        r###"Xác minh nameserver cần thời gian. Không mua domain chỉ để hoàn thành kiểm tra."###,
    ),
    ("setup.reconnect", "Kết nối lại"),
    ("setup.dashboard", "Mở Cloudflare"),
    (
        "help.manual.r2-transfers.title",
        r###"Cấp quyền truyền file cho FlareArc"###,
    ),
    (
        "help.manual.r2-transfers.prereq",
        r###"Tài khoản với vai trò cho phép tạo thông tin xác thực R2."###,
    ),
    (
        "help.manual.r2-transfers.s0",
        r###"Trong FlareArc → R2 Cloud, mở kiểm tra quyền truyền file và chọn Kiểm tra lại. Nếu đã xác nhận, không cần kết nối lại."###,
    ),
    (
        "help.manual.r2-transfers.s1",
        r###"Nếu thiếu quyền, chọn Cấp quyền truyền file. Xem Account API Tokens Write trong quyền nhạy cảm và chỉ đồng ý nếu cần."###,
    ),
    (
        "help.manual.r2-transfers.s2",
        r###"Quay lại R2 Cloud, chọn đúng tài khoản và bucket rồi làm mới. Kiểm tra CORS trong Lưu trữ riêng. Không cần dán API key vào FlareArc."###,
    ),
    (
        "help.manual.r2-transfers.verify",
        r###"Kiểm tra grant xác minh scope nếu Cloudflare trả về. Kết quả tạo thông tin xác thực và truyền file xác nhận vai trò riêng."###,
    ),
    (
        "help.manual.r2-transfers.limit",
        r###"Nếu chưa cấu hình scope, liên hệ quản trị viên máy chủ FlareArc. Bị từ chối do vai trò cần quản trị viên Cloudflare."###,
    ),
    (
        "srv.setup.transfer_locked",
        r###"Vẫn có thể quản lý bucket. Kiểm tra quyền truyền file trước khi duyệt file hoặc tạo thông tin xác thực."###,
    ),
    (
        "srv.setup.cors_readback",
        r###"Đã gửi thay đổi CORS nhưng chưa xác minh. Làm mới bucket này trước khi thử lại."###,
    ),
    // F04: Per-requirement hints in Details disclosure
    (
        "setup.workers_hint",
        r###"Dùng cho endpoint Workers công khai qua workers.dev. Sửa code và xuất mã không cần địa chỉ này."###,
    ),
    (
        "setup.r2_hint",
        r###"Dùng cho bộ nhớ R2, bucket và truyền file trực tiếp từ trình duyệt."###,
    ),
    (
        "setup.grant_hint",
        r###"Dùng cho truyền file qua trình duyệt và tạo thông tin xác thực S3. Quản lý bucket vẫn hoạt động mà không cần."###,
    ),
    (
        "setup.access_hint",
        r###"Dùng cho ứng dụng Access, chính sách đăng nhập và Zero Trust. Pages, D1 và Workers thông thường không cần."###,
    ),
    (
        "setup.domains_hint",
        r###"Dùng cho DNS, chuyển hướng URL, hostname riêng và email. Pages, D1 và Workers cấp tài khoản độc lập."###,
    ),
    (
        "setup.ssh_hint",
        r###"Dùng cho terminal SSH tích hợp. Do quản trị viên máy chủ FlareArc cấu hình, không liên quan đến Cloudflare."###,
    ),
    (
        "setup.mcp_hint",
        r###"Dùng cho máy chủ MCP trên instance FlareArc này. Do quản trị viên máy chủ cấu hình."###,
    ),
];

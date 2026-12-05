use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    ("setup.title", r###"Thiết lập không gian làm việc"###),
    (
        "setup.intro",
        r###"Chỉ kiểm tra những gì tác vụ tiếp theo cần. Việc kiểm tra không kích hoạt dịch vụ hay xin thêm quyền."###,
    ),
    (
        "setup.no_domain",
        r###"Chưa có tên miền? Bắt đầu tại đây."###,
    ),
    ("setup.start_pages", r###"Triển khai dự án Pages"###),
    ("setup.start_d1", r###"Tạo cơ sở dữ liệu D1"###),
    ("setup.show_confirmed", r###"Hiện điều kiện đã xác minh"###),
    (
        "setup.session_only",
        r###"Kết quả thuộc tài khoản và phiên hiện tại. Kiểm tra lại sau khi thay đổi trên Cloudflare. Quyền đọc không đảm bảo quyền ghi."###,
    ),
    (
        "setup.workers",
        r###"Workers · địa chỉ workers.dev công khai"###,
    ),
    ("setup.r2", r###"R2 · lưu trữ tài khoản"###),
    (
        "setup.grant",
        r###"R2 · quyền tạo thông tin xác thực truyền file"###,
    ),
    ("setup.access", r###"Access · tổ chức Zero Trust"###),
    ("setup.domains", r###"Tên miền · zone có thể xem"###),
    ("setup.ssh", r###"SSH · cấu hình máy chủ"###),
    ("setup.mcp", r###"MCP · cấu hình máy chủ"###),
    ("setup.not_checked", r###"Chưa kiểm tra"###),
    ("setup.checking", r###"Đang kiểm tra…"###),
    ("setup.confirmed", r###"Đã xác minh"###),
    ("setup.missing", r###"Tác vụ này cần thiết lập"###),
    ("setup.pending", r###"Đang chờ"###),
    ("setup.permission", r###"Cần xem lại quyền truy cập"###),
    ("setup.billing", r###"Cần thiết lập thanh toán"###),
    ("setup.operator", r###"Cần quản trị viên máy chủ"###),
    ("setup.unsupported", r###"Chưa hỗ trợ"###),
    ("setup.unavailable", r###"Chưa xác minh được"###),
    ("setup.error", r###"Kiểm tra thất bại"###),
    (
        "setup.unverified",
        r###"Kiểm tra khi bạn cần chức năng này."###,
    ),
    (
        "setup.read_only",
        r###"Cloudflare đã xác nhận lượt đọc này. Thay đổi vẫn cần quyền phù hợp."###,
    ),
    (
        "setup.address_missing",
        r###"Chỉ thiết lập workers.dev nếu bạn muốn endpoint công khai. Sửa và xuất mã không cần địa chỉ này."###,
    ),
    (
        "setup.storage_inactive",
        r###"Kích hoạt lưu trữ trên Cloudflare, xem giá và thông tin thanh toán tại đó, rồi quay lại kiểm tra. Không cần tên miền."###,
    ),
    (
        "setup.grant_present",
        r###"Phiên đã được cấp Account API Tokens Write. Vai trò tài khoản cũng phải cho phép tạo thông tin xác thực; lượt kiểm tra này không tạo token."###,
    ),
    (
        "setup.grant_missing",
        r###"Chỉ cấp Account API Tokens Write cho luồng truyền file và tạo thông tin xác thực cần quyền này. Quản lý bucket và dịch vụ khác vẫn dùng quyền riêng."###,
    ),
    (
        "setup.grant_unknown",
        r###"Nhà cung cấp chưa xác nhận danh sách scope đã cấp. Kiểm tra kết quả thao tác truyền file chủ động; không suy đoán thiếu quyền hay kết nối lại liên tục."###,
    ),
    (
        "setup.scope_unconfigured",
        r###"Quản trị viên máy chủ cần cấu hình scope tùy chọn Account API Tokens Write hiện có. Kết nối lại không thể thêm scope chưa được cấu hình."###,
    ),
    (
        "setup.role_denied",
        r###"Cloudflare từ chối lượt đọc. Kiểm tra quyền đã cấp và nhờ quản trị viên tài khoản xác minh vai trò. Điều này không có nghĩa dịch vụ chưa kích hoạt."###,
    ),
    (
        "setup.organization_confirmed",
        r###"Cloudflare đã trả về tổ chức Zero Trust. Thao tác ứng dụng và chính sách vẫn cần quyền Access tương ứng."###,
    ),
    (
        "setup.no_zones",
        r###"Không thấy zone trong tài khoản và quyền hiện tại. Bạn vẫn có thể dùng Pages, D1 và các luồng cấp tài khoản được hỗ trợ mà không thêm tên miền."###,
    ),
    (
        "setup.zone_pending",
        r###"Có zone đang chờ Cloudflare kích hoạt. Có thể vẫn sửa được DNS; chưa xác nhận sẵn sàng proxy lưu lượng thực tế."###,
    ),
    (
        "setup.zone_active",
        r###"Có ít nhất một zone đang hoạt động. Chọn đúng zone và xác minh quyền cho từng tác vụ."###,
    ),
    (
        "setup.operator_enabled",
        r###"Máy chủ đã bật khả năng này. Quyền tài nguyên, kết nối mạng và kết quả thao tác vẫn được kiểm tra riêng."###,
    ),
    (
        "setup.operator_disabled",
        r###"Máy chủ FlareArc chưa cấu hình khả năng này cho tài khoản. Liên hệ quản trị viên máy chủ; thay đổi đồng ý trên Cloudflare không bật được chức năng này."###,
    ),
    (
        "setup.rate_limited",
        r###"Cloudflare yêu cầu tạm dừng. Chờ hết thời gian thử lại trước khi kiểm tra; kết quả trước có thể đã cũ."###,
    ),
    (
        "setup.session_expired",
        r###"Phiên cần được kết nối lại. Các kết quả trước đã được xóa."###,
    ),
    (
        "setup.provider_unknown",
        r###"Chưa xác minh được thiết lập này. Xem hướng dẫn thủ công hoặc kiểm tra lại. Chưa rõ không có nghĩa chưa kích hoạt."###,
    ),
    ("setup.inspect", r###"Kiểm tra thiết lập khi cần"###),
    ("setup.stale", r###"Kết quả trước (đã cũ): "###),
    ("setup.check", r###"Kiểm tra lại"###),
    ("setup.authorize", r###"Cấp quyền truyền file"###),
    ("setup.open", r###"Mở dịch vụ"###),
    ("setup.cors_origin", r###"Origin ứng dụng cho bucket này"###),
    (
        "setup.cors_confirmed",
        r###"Đã đọc xác nhận CORS cho bucket và origin này. Kết quả truyền file được xác minh riêng."###,
    ),
    (
        "setup.cors_unknown",
        r###"Chưa xác minh được CORS. Điều này không có nghĩa lưu trữ chưa kích hoạt."###,
    ),
    (
        "setup.cors_missing",
        r###"Bucket này cần quy tắc CORS để truyền file trực tiếp từ origin ứng dụng. Các quy tắc hiện có sẽ được giữ lại."###,
    ),
    (
        "setup.transfer_locked",
        r###"Bạn vẫn có thể quản lý bucket. Kiểm tra quyền truyền file trước khi duyệt file hoặc tạo thông tin xác thực."###,
    ),
    (
        "setup.managed_bucket",
        r###"Khởi tạo làm Drive do FlareArc quản lý"###,
    ),
    (
        "setup.ordinary_bucket",
        r###"Bỏ chọn để tạo bucket thông thường mà không tạo thông tin xác thực truyền file. Drive do FlareArc quản lý ghi marker riêng tư bằng luồng xác thực hiện có."###,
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
        r###"Tại dash.cloudflare.com, chọn tài khoản đang dùng trong FlareArc. Mở Storage & databases → R2 Object Storage → Overview. Nếu Cloudflare hiện bước kích hoạt hoặc thanh toán, xem gói, giá và thông tin thanh toán tại đó."###,
    ),
    (
        "help.manual.r2-activation.s1",
        r###"Chỉ hoàn tất kích hoạt khi bạn muốn dùng R2. Dung lượng miễn phí có giới hạn; FlareArc không đăng ký thay bạn. Không cần tên miền hay bucket công khai."###,
    ),
    (
        "help.manual.r2-activation.s2",
        r###"Quay lại FlareArc → R2 Cloud → Kiểm tra thiết lập khi cần → Kiểm tra lại. Đọc danh sách bucket thành công xác nhận quyền đọc ngay cả khi danh sách trống. Chỉ tạo bucket bằng thao tác tạo chủ động."###,
    ),
    (
        "help.manual.r2-activation.verify",
        r###"Đúng tài khoản trả về danh sách bucket thực tế hoặc danh sách trống thành công. Kiểm tra quyền truyền file và CORS của bucket được chọn riêng."###,
    ),
    (
        "help.manual.r2-activation.limit",
        r###"Lỗi 403, phản hồi chưa rõ hoặc đọc thất bại không chứng minh R2 chưa kích hoạt. Nhờ quản trị viên tài khoản kiểm tra vai trò. Chỉ nhập thông tin thanh toán trên Cloudflare."###,
    ),
    (
        "help.manual.zero-trust.title",
        r###"Thiết lập tổ chức Zero Trust"###,
    ),
    (
        "help.manual.zero-trust.prereq",
        r###"Chỉ tác vụ phụ thuộc Access cần bước này. Pages, D1, R2 riêng tư và Worker thông thường không cần."###,
    ),
    (
        "help.manual.zero-trust.s0",
        r###"Tại dash.cloudflare.com, chọn đúng tài khoản và mở Zero Trust. Nếu hiện màn hình onboarding, chọn team name: tên này nhận diện tổ chức và tên miền Cloudflare Access. Giữ tổ chức hiện có thay vì tạo trùng."###,
    ),
    (
        "help.manual.zero-trust.s1",
        r###"Xem các gói đăng ký và thông tin thanh toán trên Cloudflare. Luồng hiện tại yêu cầu thông tin thanh toán cả với gói Free; kiểm tra gói và giới hạn đang hiển thị trước khi xác nhận. FlareArc không chọn gói hay thu thập thông tin thanh toán."###,
    ),
    (
        "help.manual.zero-trust.s2",
        r###"Hoàn tất onboarding trên Cloudflare rồi quay lại FlareArc → Ứng dụng Access → Kiểm tra thiết lập khi cần → Kiểm tra lại. Sau khi xác minh tổ chức, cấu hình ứng dụng và chính sách bằng luồng hiện có."###,
    ),
    (
        "help.manual.zero-trust.verify",
        r###"Lượt đọc tổ chức trả về auth domain của tài khoản đã chọn. Xác minh riêng ứng dụng, chính sách đăng nhập và connector thực tế trước khi truy cập dịch vụ được bảo vệ."###,
    ),
    (
        "help.manual.zero-trust.limit",
        r###"Danh sách ứng dụng trống không chứng minh thiếu tổ chức. Lỗi 404, 403 hoặc phản hồi API lạ vẫn là chưa xác minh. Nếu quyền hiện tại không đọc được tổ chức, dùng Dashboard và nhờ quản trị viên tài khoản; kết nối lại không tăng vai trò thành viên."###,
    ),
    (
        "help.manual.domain-readiness.title",
        r###"Thêm hoặc kích hoạt tên miền cho tác vụ cần domain"###,
    ),
    (
        "help.manual.domain-readiness.prereq",
        r###"Chỉ thêm tên miền bạn kiểm soát khi tác vụ cần DNS, hostname riêng, chuyển hướng hoặc email theo tên miền."###,
    ),
    (
        "help.manual.domain-readiness.s0",
        r###"Kiểm tra tài khoản FlareArc đang chọn trước. Không thấy zone có thể do khác tài khoản hoặc quyền giới hạn; không chứng minh bạn không sở hữu tên miền. Pages, D1 và tác vụ cấp tài khoản vẫn dùng được khi chưa thêm domain."###,
    ),
    (
        "help.manual.domain-readiness.s1",
        r###"Nếu cần zone mới, mở Cloudflare Dashboard → Onboard a domain, nhập tên miền đã đăng ký và chọn thiết lập/gói phù hợp. Xem lại bản ghi DNS được nhập trước khi thay đổi tại nhà đăng ký."###,
    ),
    (
        "help.manual.domain-readiness.s2",
        r###"Với full setup, sao chép chính xác nameserver được chỉ định từ Overview của tên miền và cập nhật tại nhà đăng ký. Giữ các bản ghi mail đang dùng. Quay lại Overview của zone để kiểm tra kích hoạt, sau đó làm mới FlareArc và chọn đúng zone."###,
    ),
    (
        "help.manual.domain-readiness.verify",
        r###"Zone được chọn phải báo active trước khi dùng proxy cho lưu lượng thực tế. Pending hoặc initializing là trạng thái đang chờ, chưa hoạt động. Có thể vẫn sửa được DNS khi đang pending."###,
    ),
    (
        "help.manual.domain-readiness.limit",
        r###"Xác minh nameserver cần thời gian. Không mua tên miền chỉ để hoàn thành onboarding. Lỗi quyền không phải danh sách zone trống; nhờ quản trị viên tài khoản kiểm tra quyền và vai trò."###,
    ),
    ("setup.reconnect", "Kết nối lại"),
    ("setup.dashboard", "Mở Cloudflare"),
    (
        "help.manual.r2-transfers.title",
        r###"Cấp quyền truyền file cho FlareArc"###,
    ),
    (
        "help.manual.r2-transfers.prereq",
        r###"Chọn đúng tài khoản và vai trò cho phép tạo thông tin xác thực R2 giới hạn phạm vi."###,
    ),
    (
        "help.manual.r2-transfers.s0",
        r###"Trong FlareArc → R2 Cloud, mở kiểm tra quyền truyền file và chọn Kiểm tra lại. Nếu Account API Tokens Write đã được xác minh, không kết nối lại chỉ để đồng ý lần nữa."###,
    ),
    (
        "help.manual.r2-transfers.s1",
        r###"Nếu thiếu quyền đã được cấu hình, chọn Cấp quyền truyền file. Thao tác dùng luồng đăng nhập Cloudflare hiện có. Xem Account API Tokens Write trong nhóm quyền nhạy cảm được yêu cầu và chỉ đồng ý nếu cần truyền file hoặc tạo thông tin xác thực. Hủy vẫn giữ quyền dùng dịch vụ khác."###,
    ),
    (
        "help.manual.r2-transfers.s2",
        r###"Quay lại R2 Cloud, chọn đúng tài khoản và bucket rồi chủ động làm mới. Kiểm tra CORS của bucket trong Lưu trữ riêng. Chỉ tải lên/tải xuống khi sẵn sàng; không cần dán API key vào FlareArc."###,
    ),
    (
        "help.manual.r2-transfers.verify",
        r###"Kiểm tra grant xác minh đúng scope nếu Cloudflare trả về danh sách quyền. Kết quả tạo thông tin xác thực và truyền file thực tế xác nhận riêng vai trò tài khoản và thao tác."###,
    ),
    (
        "help.manual.r2-transfers.limit",
        r###"Nếu chưa cấu hình scope tùy chọn, liên hệ quản trị viên máy chủ FlareArc. Bị từ chối do vai trò cần quản trị viên tài khoản Cloudflare, không phải đồng ý lại liên tục. Nếu scope chưa được xác nhận, không kết luận thiếu quyền."###,
    ),
    (
        "srv.setup.transfer_locked",
        r###"Bạn vẫn có thể quản lý bucket. Kiểm tra quyền truyền file trước khi duyệt file hoặc tạo thông tin xác thực."###,
    ),
    (
        "srv.setup.cors_readback",
        r###"Đã gửi thay đổi CORS nhưng chưa xác minh được. Hãy làm mới bucket này trước khi thử lại."###,
    ),
];

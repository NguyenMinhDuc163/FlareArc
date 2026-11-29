use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("srv.deploy.choose_zone", r##"Hãy chọn một Zone."##),
    (
        "srv.deploy.fix_checks",
        r##"Hãy sửa các mục kiểm tra đánh dấu đỏ rồi triển khai lại."##,
    ),
    (
        "srv.deploy.not_zone",
        r##"{host} không nằm trong Zone {zone}."##,
    ),
    (
        "srv.deploy.protocol",
        r##"Hãy chọn giao thức: http, https, ssh, rdp, tcp hoặc vnc."##,
    ),
    (
        "srv.deploy.pick_tunnel",
        r##"Hãy chọn một Tunnel hoặc đặt tên cho Tunnel mới."##,
    ),
    (
        "srv.deploy.need_allow",
        r##"Dịch vụ được bảo vệ cần ít nhất một email, tên miền hoặc chính sách có sẵn được phép truy cập."##,
    ),
    (
        "srv.deploy.browser_proto",
        r##"Truy cập qua trình duyệt chỉ dùng được với Origin SSH và VNC."##,
    ),
    (
        "srv.deploy.browser_protect",
        r##"Truy cập qua trình duyệt cần bật bảo vệ Access."##,
    ),
    ("srv.deploy.step_tunnel", r##"Tạo Tunnel"##),
    ("srv.deploy.step_access", r##"Bảo vệ bằng Access"##),
    (
        "srv.deploy.step_ingress",
        r##"Định tuyến Hostname tới Origin"##,
    ),
    ("srv.deploy.step_dns", r##"Xuất bản bản ghi DNS"##),
    (
        "srv.deploy.not_run",
        r##"Không chạy vì bước "{step}" bị lỗi."##,
    ),
    (
        "srv.deploy.local_tunnel",
        r##"Tunnel này được quản lý cục bộ. Hãy chọn Tunnel được quản lý từ xa hoặc tạo Tunnel mới."##,
    ),
    (
        "srv.deploy.dns_blocked",
        r##"{host} đã có bản ghi {rtype}. Hãy xóa nó trước; CNAME không thể dùng chung tên với bản ghi khác."##,
    ),
    (
        "srv.deploy.dns_conflict",
        r##"{host} đã có CNAME trỏ tới {content}. Hãy bật "thay thế bản ghi hiện có" để trỏ lại."##,
    ),
    (
        "srv.deploy.dns_exists",
        r##"{host} đã có bản ghi {rtype}. Hãy bật "thay thế bản ghi hiện có" với CNAME, hoặc xóa bản ghi đó trước."##,
    ),
    (
        "srv.deploy.app_exists",
        r##"Ứng dụng Access ("{name}") đã bao phủ {host}. Hãy sửa nó trong mục Ứng dụng."##,
    ),
    ("srv.deploy.tunnel_created", r##"Đã tạo "{name}""##),
    (
        "srv.deploy.app_created",
        r##"Đã tạo ứng dụng Access "{name}""##,
    ),
    (
        "srv.deploy.already_routed",
        r##"Đã được định tuyến tới Origin này"##,
    ),
    (
        "srv.deploy.route_exists",
        r##"{host} đã định tuyến tới {service}. Hãy sửa trong mục Tunnel."##,
    ),
    ("srv.deploy.dns_created", r##"Đã tạo bản ghi DNS"##),
    ("srv.deploy.dns_updated", r##"Đã cập nhật bản ghi DNS"##),
    (
        "srv.deploy.dns_unchanged",
        r##"Bản ghi DNS không thay đổi"##,
    ),
    ("srv.deploy.dns_skipped", r##"Đã bỏ qua bản ghi DNS"##),
    ("srv.ssh.enter_user", r##"Hãy nhập tên người dùng."##),
    ("srv.ssh.enter_pass", r##"Hãy nhập mật khẩu."##),
    ("srv.ssh.paste_key", r##"Hãy dán khóa riêng tư."##),
    (
        "srv.ssh.confirm_key",
        r##"Hãy xác nhận khóa host để tiếp tục."##,
    ),
    ("srv.ssh.load_failed", r##"Không thể tải terminal."##),
    ("srv.ssh.bad_request", r##"Yêu cầu không hợp lệ."##),
    ("srv.ssh.unreachable", r##"Không thể kết nối tới máy chủ."##),
    ("srv.ssh.conn_closed", r##"Kết nối đã đóng"##),
    ("srv.ssh.disconnected_cap", r##"Đã ngắt kết nối"##),
    ("srv.ssh.too_large", r##"Tin nhắn quá lớn."##),
    ("srv.ssh.malformed", r##"Tin nhắn không đúng định dạng."##),
    (
        "srv.ssh.size_range",
        r##"Kích thước terminal nằm ngoài phạm vi cho phép."##,
    ),
    (
        "srv.ssh.user_chars",
        r##"Tên người dùng chỉ được chứa chữ cái, chữ số và các ký tự _ - . @"##,
    ),
    ("srv.ssh.resolve", r##"Không thể phân giải {host}."##),
    (
        "srv.ssh.blocked_loopback",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ loopback."##,
    ),
    (
        "srv.ssh.blocked_linklocal_meta",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ link-local và địa chỉ metadata."##,
    ),
    (
        "srv.ssh.blocked_unspecified",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ không xác định."##,
    ),
    (
        "srv.ssh.blocked_multicast",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ multicast và broadcast."##,
    ),
    (
        "srv.ssh.blocked_cloudmeta",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ metadata của đám mây."##,
    ),
    (
        "srv.ssh.blocked_unspec_multi",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ không xác định và multicast."##,
    ),
    (
        "srv.ssh.blocked_linklocal",
        r##"{host} phân giải ra địa chỉ bị chặn: không cho phép địa chỉ link-local."##,
    ),
    (
        "srv.ssh.blocked_none",
        r##"{host} phân giải ra địa chỉ bị chặn: không có địa chỉ nào dùng được."##,
    ),
    ("srv.ssh.limit", r##"Máy chủ đã đạt giới hạn số terminal."##),
    ("srv.ssh.expected_connect", r##"Cần một yêu cầu kết nối."##),
    (
        "srv.ssh.forbidden",
        r##"Đích này không khả dụng cho tài khoản này."##,
    ),
    (
        "srv.ssh.hostkey_mismatch",
        r##"Khóa host không khớp với known_hosts. Kết nối bị từ chối."##,
    ),
    (
        "srv.ssh.hostkey_unsupported",
        r##"Chứng chỉ host không được hỗ trợ."##,
    ),
    ("srv.ssh.timeout", r##"Kết nối đã hết thời gian chờ."##),
    (
        "srv.ssh.connect_failed",
        r##"Không thể kết nối tới máy chủ SSH."##,
    ),
    (
        "srv.ssh.key_unreadable",
        r##"Không đọc được khóa riêng tư này. Hãy kiểm tra cụm mật khẩu và định dạng."##,
    ),
    (
        "srv.ssh.rejected",
        r##"Máy chủ đã từ chối thông tin đăng nhập này."##,
    ),
    ("srv.ssh.auth_failed", r##"Xác thực thất bại."##),
    ("srv.ssh.no_session", r##"Không thể mở phiên."##),
    ("srv.ssh.no_shell", r##"Máy chủ đã từ chối mở shell."##),
    ("srv.ssh.r_time", r##"đã hết thời gian tối đa của phiên"##),
    (
        "srv.ssh.r_idle",
        r##"hết thời gian chờ do không hoạt động"##,
    ),
    ("srv.ssh.r_frame", r##"khung dữ liệu quá lớn"##),
    ("srv.ssh.r_lost", r##"mất kết nối"##),
    ("srv.ssh.r_disconnected", r##"đã ngắt kết nối"##),
    ("srv.ssh.r_protocol", r##"lỗi giao thức"##),
    ("srv.ssh.r_browser", r##"trình duyệt đã đóng"##),
    ("srv.ssh.r_remote", r##"phía máy chủ đã đóng"##),
];

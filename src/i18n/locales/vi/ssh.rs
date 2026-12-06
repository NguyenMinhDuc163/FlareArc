use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("ssh.title", r##"SSH"##),
    (
        "ssh.sub",
        r##"Terminal ngay trong trình duyệt cho các host mà quản trị viên đã duyệt. Thông tin đăng nhập đi thẳng tới máy chủ SSH và không bao giờ được lưu."##,
    ),
    ("ssh.none_title", r##"Tài khoản này chưa bật đích SSH nào"##),
    (
        "ssh.none_body",
        r##"Terminal tích hợp chỉ kết nối tới các host mà quản trị viên máy chủ liệt kê trong SSH_ALLOWED_TARGETS cho tài khoản Cloudflare của bạn. Mặc định không có gì được mở và bạn không thể thêm host từ trình duyệt. Nếu bạn tự chạy máy chủ này, hãy xem README, mục Web SSH."##,
    ),
    (
        "ssh.browser_title",
        r##"SSH qua Cloudflare Browser"##,
    ),
    (
        "ssh.browser_none_title",
        r##"Chưa có ứng dụng SSH trên trình duyệt"##,
    ),
    (
        "ssh.browser_none_body",
        r##"Tạo ứng dụng Access loại SSH và Cloudflare sẽ cung cấp terminal tại Hostname của ứng dụng, không cần Connector nào khác ngoài Tunnel."##,
    ),
    ("ssh.add_app", r##"Thêm ứng dụng"##),
    ("ssh.open_browser", r##"SSH Browser"##),
    ("ssh.target", r##"Đích kết nối"##),
    ("ssh.username", r##"Tên người dùng"##),
    ("ssh.auth", r##"Xác thực"##),
    ("ssh.password", r##"Mật khẩu"##),
    ("ssh.private_key", r##"Khóa riêng tư"##),
    (
        "ssh.key_hint",
        r##"Định dạng OpenSSH, PEM hoặc PuTTY. Chỉ dùng một lần, chỉ giữ trong bộ nhớ."##,
    ),
    ("ssh.passphrase", r##"Cụm mật khẩu (nếu có)"##),
    ("ssh.disconnect", r##"Ngắt kết nối"##),
    ("ssh.connect", r##"Kết nối"##),
    (
        "ssh.hostkey_note",
        r##"Máy chủ đối chiếu khóa host với tệp known_hosts. Host mới sẽ yêu cầu bạn xác nhận dấu vân tay, còn khóa bị thay đổi sẽ bị từ chối."##,
    ),
    ("ssh.terminal", r##"Terminal"##),
    ("ssh.st_connected", r##"Đã kết nối"##),
    ("ssh.st_connecting", r##"Đang kết nối…"##),
    ("ssh.st_idle", r##"Chưa kết nối"##),
    ("ssh.copy_sel", r##"Sao chép phần đã chọn"##),
    ("ssh.paste", r##"Dán"##),
    ("ssh.fullscreen", r##"Bật/tắt toàn màn hình"##),
    ("ssh.trust_title", r##"Tin cậy khóa host này?"##),
    ("ssh.trust_confirm", r##"Tin cậy và kết nối"##),
    (
        "ssh.trust_body",
        r##"Host này chưa có trong known_hosts của máy chủ. Hãy so sánh dấu vân tay với dấu vân tay bạn lấy từ nguồn đáng tin cậy, chẳng hạn bảng điều khiển của host hoặc ghi chú cấp phát."##,
    ),
    (
        "ssh.trust_pin",
        r##"Chỉ kết nối này được ghim. Hãy thêm khóa vào known_hosts trên máy chủ để ghi nhớ lâu dài."##,
    ),

    // Form validation errors
    ("ssh.err_username", r##"Hãy nhập tên người dùng."##),
    ("ssh.err_password", r##"Hãy nhập mật khẩu."##),
    ("ssh.err_key", r##"Hãy dán khóa riêng tư."##),

    ("ssh.terminal_error", r###"Không thể tải terminal."###),
];

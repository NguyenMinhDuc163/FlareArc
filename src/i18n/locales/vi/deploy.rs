use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("deploy.title", r##"Kết nối nhanh"##),
    (
        "deploy.sub",
        r##"Thiết lập Tunnel, Access, route và DNS để truy cập dịch vụ từ xa."##,
    ),
    ("deploy.service", r##"Tên dịch vụ"##),
    ("deploy.tunnel", r##"Tunnel"##),
    ("deploy.tunnel_new", r##"Tạo Tunnel mới"##),
    ("deploy.new_tunnel", r##"Tên Tunnel mới"##),
    ("deploy.hostname", r##"Hostname"##),
    (
        "deploy.hostname_hint",
        r##"Địa chỉ đầy đủ mà mọi người sẽ truy cập. Zone được tự động tìm giúp bạn."##,
    ),
    ("deploy.protocol", r##"Giao thức"##),
    ("deploy.origin_host", r##"Host hoặc IP của Origin"##),
    ("deploy.origin_port", r##"Cổng Origin"##),
    ("deploy.self_signed", r##"Origin dùng chứng chỉ tự ký"##),
    ("deploy.protect", r##"Bảo vệ bằng Cloudflare Access"##),
    (
        "deploy.public_warn",
        r##"Bất kỳ ai trên internet đều có thể truy cập Hostname này. Chỉ chọn cách này cho các dịch vụ dành cho công khai."##,
    ),
    ("deploy.emails", r##"Email được phép"##),
    (
        "deploy.emails_hint",
        r##"Phân tách bằng dấu phẩy hoặc xuống dòng."##,
    ),
    ("deploy.domains", r##"Tên miền email được phép"##),
    ("deploy.domains_hint", r##"Ví dụ: example.com"##),
    ("deploy.policies", r##"Gắn thêm các chính sách có sẵn"##),
    (
        "deploy.no_policies",
        r##"Tài khoản này chưa có chính sách dùng lại được."##,
    ),
    ("deploy.session", r##"Thời lượng phiên"##),
    ("deploy.dur.1h", r##"1 giờ"##),
    ("deploy.dur.6h", r##"6 giờ"##),
    ("deploy.dur.12h", r##"12 giờ"##),
    ("deploy.dur.24h", r##"24 giờ"##),
    ("deploy.dur.168h", r##"1 tuần"##),
    (
        "deploy.browser",
        r##"Mở trong trình duyệt (Access browser rendering)"##,
    ),
    (
        "deploy.replace_dns",
        r##"Nếu Hostname đã có bản ghi CNAME, hãy thay thế nó"##,
    ),
    ("deploy.deploy", r##"Thiết lập kết nối"##),
    ("deploy.run_checks", r##"Chạy kiểm tra"##),
    ("deploy.plan", r##"Những gì sẽ diễn ra"##),
    (
        "deploy.preflight_aria",
        r##"Kiểm tra trước khi triển khai"##,
    ),
    ("deploy.result", r##"Kết quả"##),
    ("deploy.badge_ok", r##"Đã thiết lập kết nối"##),
    ("deploy.badge_stopped", r##"Đã dừng"##),
    ("deploy.open", r##"Mở {host}"##),
    (
        "deploy.not_rolled_back",
        r##"Không có bước nào đã chạy được bị hoàn tác và không có gì đã tồn tại trước đó bị xóa. Hãy sửa bước bị lỗi rồi bấm Thiết lập kết nối lại; các bước đã khớp sẽ được nhận diện."##,
    ),
    (
        "deploy.no_connector",
        r##"Tunnel này mới tạo và chưa có Connector. Mở Tunnel, chọn Tunnel đó và dùng tab Cài đặt để chạy cloudflared."##,
    ),
    ("deploy.go_tunnels", r##"Đến trang Tunnel"##),
    ("deploy.deployed", r##"Đã thiết lập kết nối"##),
    (
        "deploy.stopped_toast",
        r##"Thiết lập kết nối dừng giữa chừng. Xem các bước bên dưới."##,
    ),
    ("deploy.tag.create", r##"Tạo"##),
    ("deploy.tag.attach", r##"Gắn"##),
    ("deploy.tag.skip", r##"Bỏ qua"##),
    ("deploy.tag.route", r##"Route"##),
    ("deploy.tag.dns", r##"DNS"##),
    (
        "deploy.pv.tunnel_new",
        r##"Một Tunnel mới (đặt tên ở trên)"##,
    ),
    ("deploy.pv.tunnel", r##"Tunnel "{name}""##),
    (
        "deploy.pv.policy",
        r##"Chính sách Access "{name} allow list" ({emails} email, {domains} tên miền)"##,
    ),
    ("deploy.pv.attach.one", r##"{n} chính sách có sẵn"##),
    ("deploy.pv.attach.other", r##"{n} chính sách có sẵn"##),
    ("deploy.pv.app", r##"Ứng dụng Access cho {host} ({kind})"##),
    ("deploy.pv.kind_browser", r##"{proto} trong trình duyệt"##),
    ("deploy.pv.kind_web", r##"ứng dụng web"##),
    (
        "deploy.pv.public",
        r##"Không có bảo vệ Access: Hostname sẽ công khai"##,
    ),
    ("deploy.pv.route", r##"{host} tới {origin}"##),
    (
        "deploy.pv.dns",
        r##"CNAME có proxy cho {host} trỏ tới Tunnel"##,
    ),

    ("deploy.choose_zone", r###"Hãy chọn zone."###),

    ("deploy.fix_checks", r###"Sửa các mục bị đánh dấu đỏ rồi triển khai lại."###),

        ("deploy.err_email", r###"Phải chứa @"###),
];

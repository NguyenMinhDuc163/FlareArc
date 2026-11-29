use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("srv.core.network", "Lỗi mạng: {m}"),
    ("srv.core.session_store", "Lỗi kho phiên."),
    ("srv.core.session_id", "Thiếu mã phiên."),
    (
        "srv.core.renew",
        "Không thể gia hạn ủy quyền Cloudflare. Hãy thử lại sau giây lát.",
    ),
    ("srv.core.state", "Trạng thái máy chủ không khả dụng."),
    (
        "srv.core.stale_page",
        "Trang đã cũ. Hãy tải lại và thử lại.",
    ),
    (
        "srv.core.account_not_covered",
        "Tài khoản này không nằm trong ủy quyền Cloudflare của bạn.",
    ),
    (
        "srv.core.zone_not_in_account",
        "Zone đó không thuộc tài khoản đã chọn.",
    ),
    (
        "srv.core.unexpected_shape",
        "Cloudflare trả về dữ liệu có cấu trúc không mong đợi: {e}",
    ),
    (
        "srv.core.no_permission",
        "Ủy quyền của bạn chưa gồm quyền này. Hãy kết nối lại để cấp quyền.",
    ),
    ("srv.core.resource_not_found", "Không tìm thấy tài nguyên."),
    ("srv.core.conflict", "Xung đột với cấu hình hiện có."),
    ("srv.core.http_status", "Cloudflare trả về HTTP {s}."),
    (
        "srv.core.unreadable",
        "Cloudflare trả về phản hồi không đọc được (HTTP {status}).",
    ),
    ("srv.core.timeout", "Cloudflare không phản hồi kịp."),
    ("srv.core.unreachable", "Không thể kết nối đến Cloudflare."),
    (
        "srv.core.cut_off",
        "Phản hồi từ Cloudflare bị cắt giữa chừng.",
    ),
    ("srv.core.hostname_required", "Cần nhập hostname."),
    ("srv.core.hostname_long", "Hostname dài hơn 253 ký tự."),
    (
        "srv.core.hostname_full",
        "Hãy dùng hostname đầy đủ, ví dụ app.example.com.",
    ),
    (
        "srv.core.hostname_label",
        "\"{label}\" không phải nhãn hostname hợp lệ.",
    ),
    (
        "srv.core.port_range",
        "Port phải nằm trong khoảng 1 đến 65535.",
    ),
    ("srv.core.ipv4", "\"{ip}\" không phải địa chỉ IPv4 hợp lệ."),
    ("srv.core.ipv6", "\"{ip}\" không phải địa chỉ IPv6 hợp lệ."),
    ("srv.core.ip", "\"{ip}\" không phải địa chỉ IP hợp lệ."),
    ("srv.core.prefix_number", "Độ dài prefix phải là một số."),
    ("srv.core.prefix_max", "Độ dài prefix tối đa là {max}."),
    (
        "srv.core.url_scheme",
        "Đích đến phải bắt đầu bằng http:// hoặc https://.",
    ),
    ("srv.core.url_host", "URL đích không có host."),
    (
        "srv.core.url_chars",
        "URL đích không được chứa dấu cách hoặc ký tự điều khiển.",
    ),
];

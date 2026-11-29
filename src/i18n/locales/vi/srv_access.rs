use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    (
        "srv.access.path_spaces",
        "Đường dẫn không được chứa khoảng trắng.",
    ),
    (
        "srv.access.choose_type",
        "Hãy chọn Self-hosted, SSH hoặc VNC.",
    ),
    ("srv.access.add_hostname", "Hãy thêm ít nhất một hostname."),
    (
        "srv.access.app_created_unexpected",
        "Đã tạo ứng dụng nhưng phản hồi không như mong đợi. Hãy tải lại danh sách.",
    ),
    (
        "srv.access.app_saved_unexpected",
        "Đã lưu ứng dụng nhưng phản hồi không như mong đợi. Hãy tải lại danh sách.",
    ),
    (
        "srv.access.app_read_only",
        r#"Ứng dụng loại "{t}" chỉ được xem ở đây. Hãy sửa trong bảng điều khiển Cloudflare."#,
    ),
    (
        "srv.access.policy_created_unexpected",
        "Đã tạo chính sách nhưng phản hồi không như mong đợi.",
    ),
    (
        "srv.access.policy_saved_unexpected",
        "Đã lưu chính sách nhưng phản hồi không như mong đợi.",
    ),
    ("srv.access.app_name_required", "Cần nhập tên ứng dụng."),
    ("srv.access.app_name_max", "Tên ứng dụng tối đa 100 ký tự."),
    (
        "srv.access.policy_name_required",
        "Cần nhập tên chính sách.",
    ),
    (
        "srv.access.policy_name_max",
        "Tên chính sách tối đa 100 ký tự.",
    ),
    ("srv.access.group_required", "Cần chọn nhóm."),
    ("srv.access.token_required", "Cần chọn service token."),
    (
        "srv.access.policy_bad_id",
        "ID chính sách không phải ID Cloudflare hợp lệ.",
    ),
    (
        "srv.access.app_bad_id",
        "ID ứng dụng không phải ID Cloudflare hợp lệ.",
    ),
    (
        "srv.access.bad_email_domain",
        r#""{d}" không phải tên miền email hợp lệ."#,
    ),
    (
        "srv.access.country_code",
        "Quốc gia phải là mã hai chữ cái, ví dụ VN.",
    ),
    (
        "srv.access.choose_decision",
        "Hãy chọn Allow, Block, Bypass hoặc Service Auth.",
    ),
    (
        "srv.access.need_include",
        "Hãy thêm ít nhất một quy tắc Include. Chính sách không có quy tắc này sẽ không khớp ai.",
    ),
    (
        "srv.access.service_auth_tokens_only",
        "Chính sách Service Auth chỉ có thể include service token.",
    ),
    (
        "srv.access.tokens_need_service_auth",
        "Service token cần đặt trong chính sách Service Auth.",
    ),
    (
        "srv.access.open_needs_confirm",
        "Chính sách này cho phép vào mà không kiểm tra danh tính. Hãy xác nhận nếu bạn muốn dùng.",
    ),
];

use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    ("settings.title", "Cài đặt"),
    ("settings.page_title", "Cài đặt | FlareArc"),
    ("settings.sub", "Kết nối và tuỳ chọn."),
    ("settings.connection", "Kết nối"),
    ("settings.account", "Tài khoản"),
    ("settings.account_id", "ID tài khoản"),
    ("settings.accounts_granted", "Tài khoản được cấp quyền"),
    ("settings.renewal", "Gia hạn"),
    // Simplified: removed token implementation details
    ("settings.refresh_held", "Phiên tự gia hạn"),
    ("settings.no_refresh", "Phiên kết thúc sau ~{minutes} phút"),
    // Removed: token_note was pure implementation disclosure
    ("settings.token_note", ""),
    ("settings.disconnect", "Ngắt kết nối"),
    ("settings.manage", "Quản lý tại Cloudflare"),
    ("settings.permissions", "Quyền đã cấp"),
    // Simplified: removed error code jargon
    ("settings.no_scopes", "Không xác định được quyền."),
    // Removed: scopes_note was for developers only
    ("settings.scopes_note", ""),
    ("settings.zones", "Zone trong tài khoản"),
    ("settings.col_zone", "Zone"),
    ("settings.col_status", "Trạng thái"),
    ("settings.col_id", "ID"),
    ("settings.no_zones", "Chưa có zone"),
    ("settings.no_zones_body", "Tài khoản chưa có domain được cấu hình."),
    ("settings.language", "Ngôn ngữ"),
    // Removed cookie/session explanation - users don't need to know
    ("settings.language_note", ""),
    ("settings.preferences", "Tuỳ chọn"),
    ("settings.appearance", "Giao diện"),
    ("settings.theme", "Chủ đề"),
    // Privacy section removed: implementation disclosure
    ("settings.privacy", ""),
    ("settings.privacy1", ""),
    ("settings.privacy2", ""),
    ("settings.privacy3", ""),
    // About panel
    ("settings.about_title", "Về FlareArc"),
    ("settings.about_badge", "Mã nguồn mở"),
    ("settings.about_tagline", "Kết nối. Kiểm soát. Đơn giản."),
    (
        "settings.about_desc",
        "Bảng điều khiển Cloudflare mã nguồn mở: tunnel, Zero Trust, DNS và quản lý hạ tầng. Nếu FlareArc có ích, một ngôi sao hoặc tài trợ giúp duy trì dự án.",
    ),
    ("settings.sponsor", "Tài trợ"),
    ("settings.star_github", "Star trên GitHub"),
    ("settings.view_source", "Mã nguồn"),
    ("settings.live_demo", "Demo"),
    ("settings.report_issue", "Báo lỗi"),
    ("settings.not_affiliated", "Không liên kết với Cloudflare"),
];

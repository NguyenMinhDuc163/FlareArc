use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    // ── Lỗi hệ thống (không đổi) ─────────────────────────────────────────────
    ("login.msg.loggedout", "Đã ngắt kết nối thành công."),
    ("login.msg.revoke", "Đã ngắt kết nối tại đây. Để chắc chắn, hãy gỡ FlareArc trong mục Manage OAuth authorizations trên hồ sơ Cloudflare."),
    ("login.msg.expired", "Phiên đã hết hạn. Vui lòng kết nối lại."),
    ("login.msg.denied", "Cloudflare từ chối quyền truy cập. Hãy kết nối lại và chấp thuận các quyền cần thiết."),
    ("login.msg.state", "Không xác minh được phản hồi đăng nhập. Vui lòng thử lại."),
    ("login.msg.exchange", "Cloudflare không hoàn tất đăng nhập. Kiểm tra client secret và redirect URL của OAuth client."),
    ("login.msg.scope", "Thiếu quyền đọc tài khoản. Hãy kết nối lại và chấp thuận đầy đủ quyền."),
    ("login.msg.accounts", "Đã xác thực nhưng không đọc được danh sách tài khoản. Vui lòng thử lại."),
    ("login.msg.noaccount", "Chưa có tài khoản nào được cấp quyền. Kết nối lại và chọn ít nhất một tài khoản."),
    ("login.msg.slow", "Vui lòng đợi một chút trước khi thử lại."),
    ("login.msg.busy", "Máy chủ đang bận. Vui lòng thử lại sau."),
    ("login.msg.internal", "Máy chủ gặp sự cố. Vui lòng thử lại."),

    // ── Nav ───────────────────────────────────────────────────────────────────
    ("login.nav_page", "Trang chủ"),
    ("login.nav_how", "Cơ chế hoạt động"),
    ("login.connect", "Kết nối"),

    // ── Hero ──────────────────────────────────────────────────────────────────
    ("login.hero1", "Vận hành Cloudflare"),
    ("login.hero2", "tunnel, Access và DNS"),
    ("login.hero3", "trong một giao diện duy nhất."),
    ("login.lead", "FlareArc là console dành cho kỹ sư hạ tầng — xuất bản hostname, kiểm soát truy cập và quản lý DNS từ một nơi duy nhất."),
    ("login.connect_cf", "Kết nối với Cloudflare"),
    ("login.see_more", "Xem chi tiết"),

    // ── Điểm nổi bật ─────────────────────────────────────────────────────────
    ("login.fact1", "Xác thực OAuth 2.0"),
    ("login.fact2", "Không lưu password hay API key"),
    ("login.fact3", "Mã nguồn mở · Tự triển khai"),

    // ── Preview ───────────────────────────────────────────────────────────────
    ("login.preview_label", "Xem trước giao diện Tunnel của FlareArc"),
    ("login.preview_routes", "Route đã xuất bản"),
    ("login.preview_healthy", "3 hoạt động"),
    ("login.preview_access", "Access"),
    ("login.preview_ssh", "SSH trình duyệt"),
    ("login.preview_public", "Công khai"),
    ("login.preview_cname", "CNAME đến tunnel, có proxy"),
    ("login.preview_created", "đã tạo"),

    // ── Cơ chế hoạt động ─────────────────────────────────────────────────────
    ("login.how_title", "Bạn ủy quyền. Máy chủ lưu giữ. Bạn thu hồi."),
    ("login.how1_title", "Ủy quyền tại Cloudflare"),
    ("login.how1_body", "Bạn xác thực trực tiếp trên dash.cloudflare.com, chọn tài khoản và xem đầy đủ danh sách quyền trước khi đồng ý. FlareArc không bao giờ nhận mật khẩu hay API key."),
    ("login.how2_title", "Token trong bộ nhớ"),
    ("login.how2_body", "Access token chỉ tồn tại trong RAM, sau một session cookie được mã hóa. Không có gì được ghi xuống disk. Khởi động lại máy chủ hoặc ngắt kết nối sẽ xóa sạch."),
    ("login.how3_title", "Thu hồi bất kỳ lúc nào"),
    ("login.how3_body", "Nhấn Ngắt kết nối để thu hồi quyền tại Cloudflare. Bạn cũng có thể gỡ FlareArc trong mục Manage OAuth authorizations trên trang Cloudflare."),
    ("login.trust", "Khi kết nối, người vận hành máy chủ có thể thực hiện thao tác trong phạm vi quyền bạn đã cấp. Nếu đây là rủi ro không thể chấp nhận, hãy tự triển khai FlareArc."),

    // ── Footer ────────────────────────────────────────────────────────────────
    ("login.foot_tagline", "FlareArc — Kết nối. Kiểm soát. Đơn giản."),
    ("login.foot_manage", "Quản lý ủy quyền tại Cloudflare"),
    ("login.foot_copyright", "© 2026 Nguyễn Minh Đức"),
    ("login.foot_github", "GitHub"),
];

use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    ("mcp.title","Máy chủ MCP"),("mcp.subtitle","Kết nối AI Agent với hạ tầng của bạn"),("mcp.disabled","MCP đang bị quản trị viên tắt. Đặt MCP_ENABLED=true và khởi động lại FlareArc để nhận kết nối."),
    ("mcp.tab.overview","Tổng quan"),("mcp.tab.integrations","Tích hợp"),("mcp.tab.agents","Agent"),("mcp.tab.approvals","Phê duyệt"),("mcp.tab.tools","Công cụ"),("mcp.tab.activity","Hoạt động"),
    ("mcp.endpoint","Endpoint máy chủ"),("mcp.copy_endpoint","Sao chép endpoint"),("mcp.status.available","Khả dụng"),("mcp.status.disabled","Đã tắt"),("mcp.connect","Kết nối Agent"),
    ("mcp.overview.body","OAuth giữ thông tin đăng nhập Cloudflare bên trong FlareArc. Mỗi Agent chỉ nhận tài khoản, zone và nhóm công cụ bạn phê duyệt."),
    ("mcp.integrations.title","Chọn MCP client"),("mcp.integrations.body","Sao chép lệnh hoặc cấu hình, sau đó hoàn tất đăng nhập trong trình duyệt."),("mcp.setup","Thiết lập"),("mcp.command","Lệnh"),("mcp.config","Cấu hình"),("mcp.auth_note","Client sẽ mở FlareArc để đăng nhập OAuth. Không dán Cloudflare token vào client."),
    ("mcp.agents.title","Agent đã cấp quyền"),("mcp.agents.empty","Chưa có quyền Agent. Hãy thêm một client để tạo quyền đầu tiên."),("mcp.revoke","Thu hồi quyền"),("mcp.revoked","Đã thu hồi quyền Agent."),("mcp.read_only","Chỉ đọc"),("mcp.approval","Cần phê duyệt"),
    ("mcp.approvals.title","Phê duyệt thay đổi"),("mcp.approvals.empty","Không có kế hoạch nào đang chờ xem xét."),("mcp.approve","Phê duyệt kế hoạch"),("mcp.deny","Từ chối kế hoạch"),("mcp.plan_decided","Đã lưu quyết định cho kế hoạch."),("mcp.destructive","Có tính phá hủy"),
    ("mcp.tools.title","Danh mục công cụ hiệu lực"),("mcp.tools.body","Máy chủ chỉ liệt kê công cụ được grant cho phép. Công cụ apply vẫn kiểm tra tài khoản, zone và phê duyệt."),("mcp.read","Đọc"),("mcp.mutation","Thay đổi"),
    ("mcp.activity.title","Hoạt động gần đây"),("mcp.activity.body","Hoạt động grant được giữ trong RAM và bị xóa khi FlareArc khởi động lại."),("mcp.activity.empty","Chưa có hoạt động nào trong phiên trình duyệt này."),
    ("mcp.prompt.title","Prompt mẫu"),("mcp.prompt.one","Liệt kê tunnel của tôi và giải thích connector nào đang offline."),("mcp.prompt.two","Xem trước một deployment được bảo vệ cho api.example.com. Không áp dụng."),("mcp.prompt.three","Chẩn đoán thiết bị Remote Access tên home-pc và đề xuất bước an toàn tiếp theo."),
    ("mcp.consent.authorize","Cấp quyền cho"),("mcp.consent.body","Chọn chính xác phạm vi Cloudflare mà Agent này được phép sử dụng."),("mcp.consent.account","Tài khoản Cloudflare"),("mcp.consent.zones","ID zone"),("mcp.consent.zones_hint","Các ID phân cách bằng dấu phẩy, hoặc * cho mọi zone trong tài khoản"),("mcp.consent.mode","Chế độ thực thi"),("mcp.consent.read_only","Chỉ đọc"),("mcp.consent.approval","Cần phê duyệt"),("mcp.consent.lifetime","Thời hạn quyền"),("mcp.consent.hour","1 giờ"),("mcp.consent.hours8","8 giờ"),("mcp.consent.hours24","24 giờ"),("mcp.consent.groups","Nhóm công cụ"),("mcp.consent.view","Xem hạ tầng"),("mcp.consent.diagnose","Chẩn đoán"),("mcp.consent.deploy","Triển khai dịch vụ"),("mcp.consent.remote","Thiết bị truy cập từ xa"),("mcp.consent.tunnels","Quản lý tunnel và mạng"),("mcp.consent.dns","Quản lý DNS và chuyển hướng"),("mcp.consent.access","Quản lý Access"),("mcp.consent.delete","Xóa tài nguyên"),("mcp.consent.allow","Cấp quyền Agent"),("mcp.consent.deny","Từ chối yêu cầu"),
    ("mcp.consent.workers","Đọc metadata Workers"),
    ("mcp.consent.pages","Đọc metadata Pages"),
    ("mcp.consent.r2","Đọc metadata bucket R2"),
    ("mcp.consent.d1","Đọc metadata và schema D1"),
    ("mcp.consent.mail","Đọc cấu hình Mail"),
];

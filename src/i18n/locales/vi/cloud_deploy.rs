use crate::i18n::locales::Entries;

pub const ENTRIES: Entries = &[
    // ── Page head ──────────────────────────────────────────────────────────────
    ("cloud_deploy.title", "Pages · FlareArc"),
    ("cloud_deploy.page_heading", "Pages"),
    (
        "cloud_deploy.page_sub",
        "Xây dựng và chạy website trên tài khoản Cloudflare của bạn. Cloudflare là nguồn thông tin chính.",
    ),
    ("cloud_deploy.new_project", "Dự án mới"),
    // ── List toolbar ───────────────────────────────────────────────────────────
    ("cloud_deploy.search", "Tìm kiếm dự án"),
    ("cloud_deploy.filter_aria", "Lọc dự án"),
    ("cloud_deploy.filter_all", "Tất cả"),
    ("cloud_deploy.sort_aria", "Sắp xếp dự án"),
    ("cloud_deploy.sort_updated", "Triển khai gần nhất"),
    ("cloud_deploy.sort_name", "Tên"),
    ("cloud_deploy.refresh_aria", "Làm mới danh sách"),
    // ── Project list ───────────────────────────────────────────────────────────
    ("cloud_deploy.empty_title", "Chưa có dự án triển khai nào"),
    (
        "cloud_deploy.empty_body",
        "Nhập một Git repository hoặc xem hướng dẫn tải tệp tĩnh. Không có gì được tạo cho đến khi bạn xác nhận cấu hình nhà cung cấp.",
    ),
    ("cloud_deploy.import_git", "Nhập Git repository"),
    ("cloud_deploy.upload_static", "Tải lên tệp tĩnh"),
    ("cloud_deploy.cf_managed", "Tài nguyên do Cloudflare quản lý"),
    ("cloud_deploy.no_branch", "Không có nhánh Git"),
    ("cloud_deploy.no_deploy_time", "Chưa có thời gian triển khai"),
    ("cloud_deploy.open_prod_aria", "Mở trang production"),
    // suffix appended after the platform label: "{platform} không khả dụng"
    ("cloud_deploy.platform_unavailable", " không khả dụng"),
    // ── Import wizard ──────────────────────────────────────────────────────────
    ("cloud_deploy.back", "Quay lại"),
    ("cloud_deploy.import_title", "Nhập Git repository"),
    (
        "cloud_deploy.import_sub",
        "Kiểm tra cấu hình mà không cần sao chép hoặc thực thi mã nguồn của repository.",
    ),
    ("cloud_deploy.steps_aria", "Tiến trình nhập"),
    ("cloud_deploy.step_repo", "Repository"),
    ("cloud_deploy.step_configure", "Cấu hình"),
    ("cloud_deploy.step_review", "Xem lại"),
    // ── Step 1 – Repository ────────────────────────────────────────────────────
    ("cloud_deploy.repo_hero_title", "Mang repository vào. Giữ nguyên quá trình build."),
    (
        "cloud_deploy.repo_hero_body",
        "FlareArc chỉ đọc một tập hợp giới hạn siêu dữ liệu và tệp cấu hình công khai. Cloudflare thực hiện toàn bộ công việc build, triển khai và HTTPS.",
    ),
    (
        "cloud_deploy.pipeline_aria",
        "GitHub repository qua phát hiện framework đến Cloudflare",
    ),
    ("cloud_deploy.url_label", "URL GitHub repository công khai"),
    (
        "cloud_deploy.url_hint",
        "Repository riêng tư cần cấp quyền GitHub App của operator và Cloudflare GitHub App.",
    ),
    ("cloud_deploy.root_label", "Thư mục gốc"),
    ("cloud_deploy.root_hint", "Đường dẫn tương đối tùy chọn cho monorepo."),
    (
        "cloud_deploy.security_note",
        "Không có mã nguồn nào được sao chép, build hoặc thực thi trên FlareArc. Repository riêng tư không bao giờ được tải từ URL khi chưa được cấp quyền.",
    ),
    ("cloud_deploy.inspect_btn", "Kiểm tra repository"),
    // ── Step 2 – Configure ─────────────────────────────────────────────────────
    ("cloud_deploy.detected_config", "Cấu hình được phát hiện"),
    ("cloud_deploy.compatible", "Tương thích"),
    ("cloud_deploy.needs_work", "Cần chỉnh sửa repository"),
    ("cloud_deploy.pkg_manager", "Trình quản lý gói"),
    (
        "cloud_deploy.pkg_manager_hint",
        "Phát hiện từ repository. Các phụ thuộc được cài đặt tự động.",
    ),
    ("cloud_deploy.project_name", "Tên dự án"),
    ("cloud_deploy.platform", "Nền tảng"),
    ("cloud_deploy.prod_branch", "Nhánh production"),
    ("cloud_deploy.output_dir", "Thư mục đầu ra"),
    ("cloud_deploy.build_cmd", "Lệnh build"),
    ("cloud_deploy.advanced", "Cài đặt nâng cao"),
    ("cloud_deploy.pkg_version", "Phiên bản package manager"),
    (
        "cloud_deploy.pkg_version_hint",
        "Ghim tự động khi được khai báo trong repository.",
    ),
    ("cloud_deploy.node_version", "Phiên bản Node.js"),
    (
        "cloud_deploy.node_version_hint",
        "Để trống để dùng giá trị mặc định của Cloudflare.",
    ),
    ("cloud_deploy.deploy_cmd", "Lệnh deploy"),
    (
        "cloud_deploy.deploy_cmd_hint",
        "Chỉ dành cho Workers; repository phải khai báo hợp đồng deploy được hỗ trợ.",
    ),
    ("cloud_deploy.auto_production", "Triển khai khi đẩy lên nhánh production"),
    ("cloud_deploy.auto_preview", "Build các nhánh preview"),
    (
        "cloud_deploy.publish_note",
        "Triển khai sẽ tạo tài nguyên Cloudflare công khai và có thể sử dụng quota hoặc dịch vụ tính phí trong gói của bạn. Không có tệp nào trong repository bị thay đổi.",
    ),
    ("cloud_deploy.review_btn", "Xem lại triển khai"),
    // ── Step 3 – Review ────────────────────────────────────────────────────────
    ("cloud_deploy.deploy_review", "Xem lại cấu hình triển khai"),
    ("cloud_deploy.connect_github", "Cần cấp quyền GitHub"),
    (
        "cloud_deploy.connect_github_body",
        r###"Cloudflare cần quyền truy cập vào tài khoản GitHub của bạn trước khi có thể build. Các cài đặt trong form được giữ nguyên."###,
    ),
    (
        "cloud_deploy.connect_github_steps",
        r###"1. Nhấn "Mở Cloudflare". 2. Nhấn "+ Create application". 3. Chọn "From Git repository" → "Continue with GitHub". 4. Cho phép GitHub App khi được yêu cầu. 5. Quay lại đây và nhấn Thử lại."###,
    ),
    ("cloud_deploy.setup_github", "Mở Cloudflare → Workers & Pages"),
    ("cloud_deploy.retry_deploy", "Thử triển khai lại"),
    ("cloud_deploy.deploy_btn", "Triển khai dự án"),
    // ── Delete project (simple modal from list) ────────────────────────────────
    ("cloud_deploy.delete_btn", "Xóa dự án"),
    ("cloud_deploy.delete_title", "Xóa dự án?"),
    ("cloud_deploy.delete_confirm", "Xóa dự án"),
    (
        "cloud_deploy.delete_body",
        "Xóa {platform} {name} cùng toàn bộ bản triển khai? Ứng dụng đang chạy sẽ bị đưa về trạng thái ngoại tuyến.",
    ),
    ("cloud_deploy.type_name_label", "Nhập chính xác tên dự án"),
    ("cloud_deploy.expected_name", "Yêu cầu nhập: {name}"),
    // ── Toasts ─────────────────────────────────────────────────────────────────
    (
        "cloud_deploy.created_toast",
        "Dự án đã được tạo. Theo dõi build đầu tiên bên dưới.",
    ),
    ("cloud_deploy.deleted_toast", "Dự án đã được xóa."),
    // ── Workspace header ───────────────────────────────────────────────────────
    ("cloud_deploy.projects_back", "Dự án"),
    // appended after platform label: "{platform} dự án trên tài khoản Cloudflare đã chọn"
    (
        "cloud_deploy.project_on_account",
        "dự án trên tài khoản Cloudflare đã chọn",
    ),
    ("cloud_deploy.refresh_project_aria", "Làm mới dự án"),
    // ── Workspace tabs ─────────────────────────────────────────────────────────
    ("cloud_deploy.tab_build", "Build"),
    ("cloud_deploy.tab_overview", "Tổng quan"),
    ("cloud_deploy.tab_deployments", "Triển khai"),
    ("cloud_deploy.tab_settings", "Cài đặt"),
    ("cloud_deploy.tabs_aria", "Các mục dự án"),
    // ── Build view ─────────────────────────────────────────────────────────────
    ("cloud_deploy.latest_build", "Build mới nhất"),
    (
        "cloud_deploy.latest_build_sub",
        "Đầu ra build và trạng thái triển khai từ Cloudflare.",
    ),
    ("cloud_deploy.pause_updates", "Tạm dừng cập nhật"),
    ("cloud_deploy.resume_updates", "Tiếp tục cập nhật"),
    ("cloud_deploy.refresh", "Làm mới"),
    ("cloud_deploy.retry_update", "Thử lại cập nhật"),
    ("cloud_deploy.no_build", "Chưa có build nào bắt đầu"),
    (
        "cloud_deploy.no_build_body",
        "Dự án đã tồn tại. Bắt đầu build đầu tiên từ nhánh production.",
    ),
    ("cloud_deploy.start_build", "Bắt đầu build"),
    // Build stage labels
    ("cloud_deploy.stage_queued", "Đang chờ"),
    ("cloud_deploy.stage_initialize", "Khởi tạo"),
    ("cloud_deploy.stage_clone", "Tải kho mã"),
    ("cloud_deploy.stage_build", "Build"),
    ("cloud_deploy.stage_deploy", "Triển khai"),
    // Build action buttons
    ("cloud_deploy.open_deployment", "Mở bản triển khai"),
    ("cloud_deploy.retry_build", "Thử lại build"),
    // Build log toolbar
    ("cloud_deploy.search_logs_aria", "Tìm kiếm log build"),
    ("cloud_deploy.search_logs_ph", "Tìm lỗi hoặc văn bản trong log build"),
    ("cloud_deploy.copy_logs", "Sao chép log build"),
    ("cloud_deploy.waiting_logs", "Đang chờ log build\u{2026}"),
    ("cloud_deploy.truncated_logs", "Hiển thị các dòng log mới nhất hiện có."),
    // ── Overview ───────────────────────────────────────────────────────────────
    ("cloud_deploy.production_eyebrow", "Production"),
    (
        "cloud_deploy.cf_direct",
        "Tài nguyên này được quản lý trực tiếp trong Cloudflare.",
    ),
    ("cloud_deploy.visit_site", "Truy cập trang"),
    ("cloud_deploy.copy_url", "Sao chép URL production"),
    ("cloud_deploy.live_state", "Trạng thái trực tiếp"),
    ("cloud_deploy.provider_reported", "Báo cáo từ nhà cung cấp"),
    ("cloud_deploy.last_deployment", "Triển khai gần nhất"),
    ("cloud_deploy.unavailable", "Không khả dụng"),
    ("cloud_deploy.no_duration", "Không có thời gian"),
    ("cloud_deploy.source", "Nguồn"),
    ("cloud_deploy.direct_unknown", "Trực tiếp / không rõ"),
    ("cloud_deploy.no_git_branch", "Không có nhánh Git gốc"),
    ("cloud_deploy.recent_deployments", "Các bản triển khai gần đây"),
    (
        "cloud_deploy.deployments_note",
        "Trạng thái build và traffic trực tiếp là hai khái niệm riêng biệt.",
    ),
    ("cloud_deploy.see_deployments", "Xem triển khai"),
    ("cloud_deploy.project_config", "Cấu hình dự án"),
    ("cloud_deploy.open_settings", "Mở cài đặt"),
    // Deployment short-id heading
    ("cloud_deploy.deployment_id", "Triển khai {short_id}"),
    // Fallback commit message
    ("cloud_deploy.commit_fallback", "Triển khai"),
    // ── Deployments view ───────────────────────────────────────────────────────
    ("cloud_deploy.deployments_title", "Lịch sử triển khai"),
    (
        "cloud_deploy.deployments_sub",
        "Lịch sử nhà cung cấp, context commit và trạng thái traffic trực tiếp.",
    ),
    ("cloud_deploy.env_deployment", "Triển khai {environment}"),
    ("cloud_deploy.live_badge", "Đang chạy"),
    ("cloud_deploy.view_logs", "Xem log"),
    ("cloud_deploy.cancel", "Hủy"),
    ("cloud_deploy.retry", "Thử lại"),
    ("cloud_deploy.rollback", "Khôi phục"),
    ("cloud_deploy.logs_drawer_fallback", "Log triển khai"),
    // ── Log drawer ─────────────────────────────────────────────────────────────
    ("cloud_deploy.find_in_logs", "Tìm trong log"),
    ("cloud_deploy.auto_scroll", "Tự cuộn"),
    ("cloud_deploy.copy_redacted", "Sao chép log đã che"),
    (
        "cloud_deploy.logs_truncated",
        "Cloudflare báo cáo log bị cắt ngắn. Các dòng cũ hơn có thể nằm ngoài thời gian lưu trữ của nhà cung cấp.",
    ),
    // ── Settings nav ───────────────────────────────────────────────────────────
    ("cloud_deploy.settings_nav_aria", "Mục cài đặt"),
    ("cloud_deploy.nav_git", "Git & Build"),
    ("cloud_deploy.nav_env", "Môi trường"),
    ("cloud_deploy.nav_domains", "Tên miền"),
    ("cloud_deploy.nav_bindings", "Bindings"),
    ("cloud_deploy.nav_hooks", "Hooks"),
    ("cloud_deploy.nav_danger", "Vùng nguy hiểm"),
    // ── Git & Build settings ───────────────────────────────────────────────────
    ("cloud_deploy.git_title", "Git & Build"),
    (
        "cloud_deploy.git_sub",
        "Cấu hình nhà cung cấp gốc vẫn hoạt động khi FlareArc ngoại tuyến.",
    ),
    ("cloud_deploy.git_repo", "Repository"),
    ("cloud_deploy.git_prod_branch", "Nhánh production"),
    ("cloud_deploy.git_auto", "Tự động triển khai"),
    ("cloud_deploy.git_connected", "Đã kết nối tại nhà cung cấp"),
    ("cloud_deploy.git_none", "Không có nguồn Git được báo cáo"),
    (
        "cloud_deploy.git_note",
        "Cloudflare quản lý quyền repository và trigger build. FlareArc không nhận thông tin xác thực Cloudflare GitHub App.",
    ),
    ("cloud_deploy.git_open", "Mở cấu hình nhà cung cấp"),
    ("cloud_deploy.git_repo_none", "Chưa kết nối hoặc không khả dụng"),
    ("cloud_deploy.git_branch_none", "Không khả dụng"),
    // ── Environment settings ───────────────────────────────────────────────────
    ("cloud_deploy.env_title", "Biến môi trường"),
    (
        "cloud_deploy.env_sub",
        "Secret chỉ ghi và sẽ bị xóa khỏi form này sau khi lưu.",
    ),
    ("cloud_deploy.var_name", "Tên biến"),
    ("cloud_deploy.var_env", "Môi trường"),
    ("cloud_deploy.var_production", "Production"),
    ("cloud_deploy.var_preview", "Preview"),
    ("cloud_deploy.var_value", "Giá trị mới"),
    ("cloud_deploy.var_secret", "Lưu dưới dạng secret chỉ ghi"),
    ("cloud_deploy.save_var", "Lưu biến"),
    ("cloud_deploy.var_saved", "Đã lưu biến môi trường."),
    ("cloud_deploy.var_type_secret", "Secret"),
    ("cloud_deploy.var_type_plain", "Văn bản thô"),
    // ── Domains settings ───────────────────────────────────────────────────────
    ("cloud_deploy.domains_title", "Tên miền và HTTPS"),
    (
        "cloud_deploy.domains_sub",
        "Trạng thái đến từ nhà cung cấp; chỉ có DNS tồn tại không có nghĩa là chứng chỉ đã sẵn sàng.",
    ),
    ("cloud_deploy.domain_label", "Hostname tùy chỉnh"),
    ("cloud_deploy.domain_remove", "Xóa"),
    ("cloud_deploy.domain_add", "Thêm tên miền"),
    ("cloud_deploy.domain_validation", "Xác thực nhà cung cấp"),
    // ── Bindings settings ──────────────────────────────────────────────────────
    ("cloud_deploy.bindings_title", "Bindings tài nguyên"),
    (
        "cloud_deploy.bindings_sub",
        "Các bindings D1, R2 và KV hiện tại được đọc mà không truy cập nội dung.",
    ),
    ("cloud_deploy.binding_managed", "Do nhà cung cấp quản lý"),
    // ── Hooks settings ─────────────────────────────────────────────────────────
    ("cloud_deploy.hooks_title", "Hook triển khai"),
    (
        "cloud_deploy.hooks_sub",
        "URL hook là thông tin xác thực kích hoạt. FlareArc không nhúng hay ghi log chúng.",
    ),
    ("cloud_deploy.hook_name", "Tên hook"),
    ("cloud_deploy.hook_branch", "Nhánh"),
    ("cloud_deploy.hook_revoke", "Thu hồi"),
    ("cloud_deploy.hook_create", "Tạo deploy hook"),
    (
        "cloud_deploy.hook_created",
        "Deploy hook đã được tạo. Chỉ sao chép URL bí mật từ phản hồi nhà cung cấp khi có.",
    ),
    // ── Danger zone ────────────────────────────────────────────────────────────
    ("cloud_deploy.danger_title", "Vùng nguy hiểm"),
    (
        "cloud_deploy.danger_sub",
        "Xóa tài nguyên này không xóa Git repository, zone, database, bucket hoặc token dùng chung của nó.",
    ),
    ("cloud_deploy.danger_delete_h", "Xóa dự án"),
    (
        "cloud_deploy.danger_delete_body",
        "Các bản triển khai hiện có và cấu hình nhà cung cấp cho tài nguyên này sẽ bị xóa theo hành vi của Cloudflare.",
    ),
    // ── Settings delete confirm ────────────────────────────────────────────────
    ("cloud_deploy.settings_delete_title", "Xóa dự án triển khai này?"),
    (
        "cloud_deploy.settings_delete_body",
        "Hành động này thay đổi tài khoản Cloudflare đang hoạt động và không thể hoàn tác trong FlareArc.",
    ),
    (
        "cloud_deploy.settings_deleted_toast",
        "Dự án triển khai đã được xóa. Các repository và bộ nhớ liên quan không bị xóa.",
    ),
    // ── Capability note ────────────────────────────────────────────────────────
    (
        "cloud_deploy.capability_note",
        "Tính năng này không khả dụng với hợp đồng nhà cung cấp hiện tại.",
    ),
    ("cloud_deploy.open_dashboard", "Mở Cloudflare Dashboard"),

    // ── GitHub authorization step-by-step guidance ─────────────────────────────
    ("cloud_deploy.git_step1_title", r###"Mở Cloudflare Dashboard"###),
    (
        "cloud_deploy.git_step1_body",
        r###"Nhấn nút bên dưới để mở Workers & Pages trên Cloudflare Dashboard."###,
    ),
    ("cloud_deploy.git_step2_title", r###"Nhấn \"+ Create application\""###),
    (
        "cloud_deploy.git_step2_body",
        r###"Bạn sẽ thấy nút \"+ Create application\" màu xanh ở góc trên bên phải."###,
    ),
    ("cloud_deploy.git_step3_title", r###"Chọn \"From Git repository\" → \"Continue with GitHub\""###),
    (
        "cloud_deploy.git_step3_body",
        r###"Chọn \"From Git repository\" trong menu, sau đó nhấn \"Continue with GitHub\" (hoặc \"Connect with GitLab\" nếu dùng GitLab). Cho phép GitHub App trên màn hình tiếp theo."###,
    ),
    ("cloud_deploy.git_step4_title", r###"Quay lại đây và nhấn Thử lại"###),
    (
        "cloud_deploy.git_step4_body",
        r###"Sau khi hoàn tất trên Cloudflare, quay lại tab này. Form của bạn vẫn còn — chỉ cần nhấn Thử lại."###,
    ),
    (
        "cloud_deploy.git_auth_note",
        r###"Việc cấp quyền do Cloudflare xử lý hoàn toàn. FlareArc không nhận thông tin xác thực GitHub của bạn."###,
    ),
];

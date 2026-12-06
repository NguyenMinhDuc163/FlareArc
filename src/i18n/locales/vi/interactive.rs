use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    (
        "onboarding.task.overview.find-service.choose.title",
        r###"Chọn việc cần làm"###,
    ),
    (
        "onboarding.task.overview.find-service.choose.body",
        r###"Chọn việc bạn muốn làm. Hướng dẫn sẽ chỉ ngay vào các nút thật."###,
    ),
    (
        "onboarding.task.overview.find-service.task.title",
        r###"Bắt đầu một việc"###,
    ),
    (
        "onboarding.task.overview.find-service.task.body",
        r###"Chọn một việc để bắt đầu hướng dẫn. Nhiều dịch vụ không cần tên miền riêng."###,
    ),
    (
        "onboarding.task.account.switch.select.title",
        r###"Chọn tài khoản"###,
    ),
    (
        "onboarding.task.account.switch.select.body",
        r###"Chọn tài khoản sở hữu tài nguyên. Đổi tài khoản sẽ dừng hướng dẫn hiện tại."###,
    ),
    (
        "onboarding.task.settings.guidance.preferences.title",
        r###"Tùy chỉnh hướng dẫn"###,
    ),
    (
        "onboarding.task.settings.guidance.preferences.body",
        r###"Bật hoặc tắt gợi ý tại đây. Bạn vẫn có thể chủ động mở hướng dẫn."###,
    ),
    (
        "onboarding.task.settings.guidance.reset.title",
        r###"Đặt lại tiến trình hướng dẫn"###,
    ),
    (
        "onboarding.task.settings.guidance.reset.body",
        r###"Chỉ chọn Đặt lại khi muốn bắt đầu từ đầu. Tài nguyên và bản nháp được giữ nguyên."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.open.title",
        r###"Tạo tunnel"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.open.body",
        r###"Bấm Tạo tunnel."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.name.title",
        r###"Đặt tên tunnel"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.name.body",
        r###"Dùng tên dễ nhớ, ví dụ home-server. Rời ô nhập khi đã sẵn sàng."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.create.title",
        r###"Tạo tunnel của bạn"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.create.body",
        r###"Bấm Tạo. Chờ Cloudflare trả về tunnel mới."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.install.title",
        r###"Cài connector"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.install.body",
        r###"Chọn hệ điều hành rồi chạy lệnh hiển thị trên máy chủ đó. Giữ kín token."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.connectors.title",
        r###"Kiểm tra connector"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.connectors.body",
        r###"Mở Connector để kiểm tra tunnel này."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.verify.title",
        r###"Làm mới trạng thái kết nối"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.verify.body",
        r###"Làm mới sau khi cài. Chỉ tiếp tục khi tunnel này có connector hoạt động."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.select.title",
        r###"Chọn tunnel"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.select.body",
        r###"Mở tunnel bạn muốn dùng để công khai dịch vụ."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.routes.title",
        r###"Mở tuyến công khai"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.routes.body",
        r###"Chọn Tuyến công khai."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.add.title",
        r###"Thêm hostname công khai"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.add.body",
        r###"Bấm Thêm tuyến."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.host.title",
        r###"Chọn hostname"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.host.body",
        r###"Chọn zone có thể truy cập và nhập tên miền phụ."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.origin.title",
        r###"Đặt địa chỉ ứng dụng"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.origin.body",
        r###"Nhập host và cổng cloudflared truy cập được, ví dụ localhost và 3000 nếu cùng máy chủ."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.save.title",
        r###"Lưu tuyến"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.save.body",
        r###"Xem lại hostname và origin rồi lưu. Thay đổi DNS có thể cần xác nhận."###,
    ),
    (
        "onboarding.task.tunnels.private-route.open.title",
        r###"Thêm tuyến riêng"###,
    ),
    (
        "onboarding.task.tunnels.private-route.open.body",
        r###"Bấm Thêm tuyến. Không cần tên miền riêng."###,
    ),
    (
        "onboarding.task.tunnels.private-route.cidr.title",
        r###"Nhập mạng riêng"###,
    ),
    (
        "onboarding.task.tunnels.private-route.cidr.body",
        r###"Dùng CIDR như 192.0.2.0/24 rồi chọn tunnel và mạng ảo."###,
    ),
    (
        "onboarding.task.tunnels.private-route.save.title",
        r###"Lưu tuyến riêng"###,
    ),
    (
        "onboarding.task.tunnels.private-route.save.body",
        r###"Kiểm tra mạng rồi lưu. Cấu hình client và định tuyến vẫn là bước riêng."###,
    ),
    (
        "onboarding.task.pages.first-site.open.title",
        r###"Nhập dự án"###,
    ),
    (
        "onboarding.task.pages.first-site.open.body",
        r###"Bấm Dự án mới."###,
    ),
    (
        "onboarding.task.pages.first-site.repository.title",
        r###"Chọn kho mã"###,
    ),
    (
        "onboarding.task.pages.first-site.repository.body",
        r###"Nhập URL kho Git và nhánh muốn triển khai."###,
    ),
    (
        "onboarding.task.pages.first-site.inspect.title",
        r###"Kiểm tra dự án"###,
    ),
    (
        "onboarding.task.pages.first-site.inspect.body",
        r###"Kiểm tra kho mã. Nếu thiếu quyền Git, cấp quyền trên Cloudflare trước."###,
    ),
    (
        "onboarding.task.pages.first-site.config.title",
        r###"Xem cấu hình build"###,
    ),
    (
        "onboarding.task.pages.first-site.config.body",
        r###"Kiểm tra framework, thư mục gốc, lệnh build và thư mục đầu ra của kho mã."###,
    ),
    (
        "onboarding.task.pages.first-site.preflight.title",
        r###"Kiểm tra triển khai"###,
    ),
    (
        "onboarding.task.pages.first-site.preflight.body",
        r###"Tiếp tục kiểm tra quyền và kế hoạch build thực tế."###,
    ),
    (
        "onboarding.task.pages.first-site.deploy.title",
        r###"Tạo dự án"###,
    ),
    (
        "onboarding.task.pages.first-site.deploy.body",
        r###"Xem lại kế hoạch rồi tạo và triển khai. Kết quả này chưa đảm bảo production sẵn sàng."###,
    ),
    (
        "onboarding.task.pages.first-site.status.title",
        r###"Kiểm tra bản triển khai"###,
    ),
    (
        "onboarding.task.pages.first-site.status.body",
        r###"Xem trạng thái, log và URL production trước khi mở website."###,
    ),
    (
        "onboarding.task.pages.existing-project.select.title",
        r###"Mở dự án"###,
    ),
    (
        "onboarding.task.pages.existing-project.select.body",
        r###"Chọn dự án muốn kiểm tra."###,
    ),
    (
        "onboarding.task.pages.existing-project.deployments.title",
        r###"Mở bản triển khai"###,
    ),
    (
        "onboarding.task.pages.existing-project.deployments.body",
        r###"Chọn Bản triển khai để xem build thực tế."###,
    ),
    (
        "onboarding.task.pages.existing-project.logs.title",
        r###"Kiểm tra build"###,
    ),
    (
        "onboarding.task.pages.existing-project.logs.body",
        r###"Mở log của bản triển khai. Chỉ thử lại hoặc rollback khi bạn chọn và đã xem xác nhận."###,
    ),
    (
        "onboarding.task.pages.custom-domain.select.title",
        r###"Mở dự án"###,
    ),
    (
        "onboarding.task.pages.custom-domain.select.body",
        r###"Chọn dự án sẽ phục vụ tên miền này."###,
    ),
    (
        "onboarding.task.pages.custom-domain.domains.title",
        r###"Mở Tên miền"###,
    ),
    (
        "onboarding.task.pages.custom-domain.domains.body",
        r###"Chọn Tên miền. pages.dev vẫn dùng được mà không cần bước tùy chọn này."###,
    ),
    (
        "onboarding.task.pages.custom-domain.name.title",
        r###"Nhập tên miền"###,
    ),
    (
        "onboarding.task.pages.custom-domain.name.body",
        r###"Nhập hostname bạn kiểm soát. Xem yêu cầu DNS hoặc zone hiển thị tại đây."###,
    ),
    (
        "onboarding.task.pages.custom-domain.save.title",
        r###"Thêm tên miền"###,
    ),
    (
        "onboarding.task.pages.custom-domain.save.body",
        r###"Thêm hostname rồi chờ trạng thái xác minh. Đang chờ chưa phải đã hoạt động."###,
    ),
    (
        "onboarding.task.workers.first-api.open.title",
        r###"Tạo API"###,
    ),
    (
        "onboarding.task.workers.first-api.open.body",
        r###"Bấm Tạo Worker."###,
    ),
    (
        "onboarding.task.workers.first-api.name.title",
        r###"Đặt tên Worker"###,
    ),
    (
        "onboarding.task.workers.first-api.name.body",
        r###"Dùng tên ngắn, ví dụ my-api. URL dự kiến chưa hoạt động."###,
    ),
    (
        "onboarding.task.workers.first-api.template.title",
        r###"Chọn mẫu khởi đầu"###,
    ),
    (
        "onboarding.task.workers.first-api.template.body",
        r###"Chọn mẫu API rồi xem các tài nguyên mẫu cần dùng."###,
    ),
    (
        "onboarding.task.workers.first-api.endpoint.title",
        r###"Chọn truy cập công khai"###,
    ),
    (
        "onboarding.task.workers.first-api.endpoint.body",
        r###"Bật workers.dev cho API công khai. Nếu thiếu địa chỉ tài khoản, dùng Thiết lập workers.dev bên dưới."###,
    ),
    (
        "onboarding.task.workers.first-api.deploy.title",
        r###"Triển khai API"###,
    ),
    (
        "onboarding.task.workers.first-api.deploy.body",
        r###"Xem cấu hình rồi bấm Triển khai. Chỉ xác nhận công khai khi bạn muốn."###,
    ),
    (
        "onboarding.task.workers.first-api.verify.title",
        r###"Kiểm tra endpoint thực tế"###,
    ),
    (
        "onboarding.task.workers.first-api.verify.body",
        r###"URL hoạt động cần phiên bản đang triển khai và endpoint đã bật. Kiểm tra ứng dụng riêng."###,
    ),
    (
        "onboarding.task.workers.bind-resource.select.title",
        r###"Chọn Worker"###,
    ),
    (
        "onboarding.task.workers.bind-resource.select.body",
        r###"Mở Worker muốn cấu hình."###,
    ),
    (
        "onboarding.task.workers.bind-resource.bindings.title",
        r###"Mở Bindings"###,
    ),
    (
        "onboarding.task.workers.bind-resource.bindings.body",
        r###"Chọn Bindings."###,
    ),
    (
        "onboarding.task.workers.bind-resource.add.title",
        r###"Chọn tài nguyên"###,
    ),
    (
        "onboarding.task.workers.bind-resource.add.body",
        r###"Thêm binding rồi chọn loại, tên và tài nguyên."###,
    ),
    (
        "onboarding.task.workers.bind-resource.configure.title",
        r###"Kiểm tra binding"###,
    ),
    (
        "onboarding.task.workers.bind-resource.configure.body",
        r###"Dùng tên mà mã của bạn sử dụng. Quyền tài nguyên được kiểm tra lại khi lưu."###,
    ),
    (
        "onboarding.task.workers.bind-resource.save.title",
        r###"Lưu cấu hình"###,
    ),
    (
        "onboarding.task.workers.bind-resource.save.body",
        r###"Lưu phiên bản mới. Triển khai phiên bản đó riêng nếu muốn kích hoạt."###,
    ),
    (
        "onboarding.task.workers.edit-version.select.title",
        r###"Chọn Worker"###,
    ),
    (
        "onboarding.task.workers.edit-version.select.body",
        r###"Mở Worker muốn sửa."###,
    ),
    (
        "onboarding.task.workers.edit-version.code.title",
        r###"Mở trình soạn thảo"###,
    ),
    (
        "onboarding.task.workers.edit-version.code.body",
        r###"Chọn Mã nguồn. Bản nháp được giữ trong không gian này."###,
    ),
    (
        "onboarding.task.workers.edit-version.edit.title",
        r###"Sửa mã của bạn"###,
    ),
    (
        "onboarding.task.workers.edit-version.edit.body",
        r###"Tự sửa hoặc nhập mã. Hướng dẫn không đọc hay thay đổi trình soạn thảo."###,
    ),
    (
        "onboarding.task.workers.edit-version.save.title",
        r###"Lưu phiên bản chưa kích hoạt"###,
    ),
    (
        "onboarding.task.workers.edit-version.save.body",
        r###"Bấm Lưu phiên bản. Lưu chưa chuyển lưu lượng production sang phiên bản đó."###,
    ),
    (
        "onboarding.task.workers.edit-version.versions.title",
        r###"Xem các phiên bản"###,
    ),
    (
        "onboarding.task.workers.edit-version.versions.body",
        r###"Mở Triển khai. Chỉ triển khai phiên bản hoặc rollback sau khi bạn kiểm tra."###,
    ),
    (
        "onboarding.task.workers.inspect.select.title",
        r###"Chọn Worker"###,
    ),
    (
        "onboarding.task.workers.inspect.select.body",
        r###"Mở Worker muốn kiểm tra."###,
    ),
    (
        "onboarding.task.workers.inspect.playground.title",
        r###"Mở HTTP Playground"###,
    ),
    (
        "onboarding.task.workers.inspect.playground.body",
        r###"Chọn tùy chọn request tại đây. Bạn tự quyết định có gửi request hay không."###,
    ),
    (
        "onboarding.task.workers.inspect.request.title",
        r###"Gửi request khi sẵn sàng"###,
    ),
    (
        "onboarding.task.workers.inspect.request.body",
        r###"Xem phương thức, URL và nội dung trước khi gửi. Request có thể thay đổi dữ liệu ứng dụng."###,
    ),
    (
        "onboarding.task.workers.inspect.logs.title",
        r###"Xem log"###,
    ),
    (
        "onboarding.task.workers.inspect.logs.body",
        r###"Mở Log rồi bắt đầu phiên nếu cần xem sự kiện. Không có sự kiện không chứng minh ứng dụng ổn định."###,
    ),
    (
        "onboarding.task.publish.first-service.zone.title",
        r###"Chọn zone"###,
    ),
    (
        "onboarding.task.publish.first-service.zone.body",
        r###"Chọn zone cho hostname công khai này. Dịch vụ cấp tài khoản khác không cần zone."###,
    ),
    (
        "onboarding.task.publish.first-service.hostname.title",
        r###"Chọn hostname"###,
    ),
    (
        "onboarding.task.publish.first-service.hostname.body",
        r###"Nhập tên miền phụ bạn muốn người khác truy cập."###,
    ),
    (
        "onboarding.task.publish.first-service.origin.title",
        r###"Đặt origin"###,
    ),
    (
        "onboarding.task.publish.first-service.origin.body",
        r###"Nhập host và cổng mà connector truy cập được. Chọn giao thức riêng."###,
    ),
    (
        "onboarding.task.publish.first-service.access.title",
        r###"Chọn bảo vệ truy cập"###,
    ),
    (
        "onboarding.task.publish.first-service.access.body",
        r###"Bật Access nếu người truy cập cần đăng nhập. Xem lại người được phép trước khi triển khai."###,
    ),
    (
        "onboarding.task.publish.first-service.preflight.title",
        r###"Kiểm tra kế hoạch"###,
    ),
    (
        "onboarding.task.publish.first-service.preflight.body",
        r###"Chạy kiểm tra và chỉ xử lý điều kiện được báo cho tác vụ này."###,
    ),
    (
        "onboarding.task.publish.first-service.deploy.title",
        r###"Triển khai dịch vụ"###,
    ),
    (
        "onboarding.task.publish.first-service.deploy.body",
        r###"Xem lại rồi xác nhận. Kết quả một phần vẫn là một phần; không chạy lại bước đã thành công một cách mù quáng."###,
    ),
    (
        "onboarding.task.publish.first-service.report.title",
        r###"Xem kết quả"###,
    ),
    (
        "onboarding.task.publish.first-service.report.body",
        r###"Xem từng kết quả, cài connector nếu cần rồi chẩn đoán khả năng truy cập."###,
    ),
    (
        "onboarding.task.drive.first-file.bucket.title",
        r###"Chọn bucket"###,
    ),
    (
        "onboarding.task.drive.first-file.bucket.body",
        r###"Chọn bucket để tải lên, hoặc dùng Tạo bucket trước."###,
    ),
    (
        "onboarding.task.drive.first-file.upload.title",
        r###"Tải file lên"###,
    ),
    (
        "onboarding.task.drive.first-file.upload.body",
        r###"Chọn file. Chờ kết quả xác nhận, không chỉ thanh tiến độ 100%."###,
    ),
    (
        "onboarding.task.drive.first-file.transfers.title",
        r###"Kiểm tra truyền file"###,
    ),
    (
        "onboarding.task.drive.first-file.transfers.body",
        r###"Mở Truyền file để xem kết quả thực tế."###,
    ),
    (
        "onboarding.task.drive.share-file.object.title",
        r###"Chọn file"###,
    ),
    (
        "onboarding.task.drive.share-file.object.body",
        r###"Mở file muốn chia sẻ. Hướng dẫn không chọn file thay bạn."###,
    ),
    (
        "onboarding.task.drive.share-file.share.title",
        r###"Mở Chia sẻ"###,
    ),
    (
        "onboarding.task.drive.share-file.share.body",
        r###"Bấm Chia sẻ cho file này."###,
    ),
    (
        "onboarding.task.drive.share-file.expiry.title",
        r###"Chọn thời hạn"###,
    ),
    (
        "onboarding.task.drive.share-file.expiry.body",
        r###"Chọn thời gian liên kết còn hiệu lực. Người có liên kết có thể truy cập đối tượng này."###,
    ),
    (
        "onboarding.task.drive.share-file.create.title",
        r###"Tạo liên kết"###,
    ),
    (
        "onboarding.task.drive.share-file.create.body",
        r###"Chủ động tạo liên kết. Giữ kín URL đã ký được tạo ra."###,
    ),
    (
        "onboarding.task.drive.connect-app.bucket.title",
        r###"Chọn bucket"###,
    ),
    (
        "onboarding.task.drive.connect-app.bucket.body",
        r###"Chọn bucket ứng dụng cần dùng."###,
    ),
    (
        "onboarding.task.drive.connect-app.api.title",
        r###"Mở truy cập API"###,
    ),
    (
        "onboarding.task.drive.connect-app.api.body",
        r###"Mở Truy cập API để tạo thông tin xác thực giới hạn phạm vi."###,
    ),
    (
        "onboarding.task.drive.connect-app.scope.title",
        r###"Giới hạn quyền"###,
    ),
    (
        "onboarding.task.drive.connect-app.scope.body",
        r###"Chọn tên, quyền và thời hạn. Chỉ cấp quyền ghi khi ứng dụng cần."###,
    ),
    (
        "onboarding.task.drive.connect-app.create.title",
        r###"Tạo thông tin xác thực"###,
    ),
    (
        "onboarding.task.drive.connect-app.create.body",
        r###"Chỉ tạo sau khi kiểm tra. Bí mật chỉ hiện một lần; hướng dẫn không đọc hay sao chép chúng."###,
    ),
    (
        "onboarding.task.d1.first-query.create.title",
        r###"Tạo cơ sở dữ liệu"###,
    ),
    (
        "onboarding.task.d1.first-query.create.body",
        r###"Bấm Tạo cơ sở dữ liệu, hoặc bỏ qua các bước tạo để dùng cơ sở dữ liệu hiện có."###,
    ),
    (
        "onboarding.task.d1.first-query.name.title",
        r###"Đặt tên cơ sở dữ liệu"###,
    ),
    (
        "onboarding.task.d1.first-query.name.body",
        r###"Dùng tên ngắn, ví dụ app-data."###,
    ),
    (
        "onboarding.task.d1.first-query.save.title",
        r###"Tạo cơ sở dữ liệu"###,
    ),
    (
        "onboarding.task.d1.first-query.save.body",
        r###"Bấm Tạo rồi chờ Cloudflare xác nhận."###,
    ),
    (
        "onboarding.task.d1.first-query.select.title",
        r###"Mở cơ sở dữ liệu"###,
    ),
    (
        "onboarding.task.d1.first-query.select.body",
        r###"Chọn cơ sở dữ liệu muốn truy vấn."###,
    ),
    ("onboarding.task.d1.first-query.sql.title", r###"Mở SQL"###),
    (
        "onboarding.task.d1.first-query.sql.body",
        r###"Mở SQL rồi tự nhập truy vấn. SELECT 1 là ví dụ đọc đơn giản."###,
    ),
    (
        "onboarding.task.d1.first-query.run.title",
        r###"Chạy truy vấn"###,
    ),
    (
        "onboarding.task.d1.first-query.run.body",
        r###"Xem lại truy vấn rồi bấm Chạy. Hướng dẫn không tự thực thi SQL."###,
    ),
    (
        "onboarding.task.d1.first-query.result.title",
        r###"Xem kết quả"###,
    ),
    (
        "onboarding.task.d1.first-query.result.body",
        r###"Xem các dòng kết quả hoặc lỗi. Truy vấn thành công không có nghĩa đã tạo schema."###,
    ),
    (
        "onboarding.task.d1.connect-app.select.title",
        r###"Chọn cơ sở dữ liệu"###,
    ),
    (
        "onboarding.task.d1.connect-app.select.body",
        r###"Mở cơ sở dữ liệu ứng dụng sẽ dùng."###,
    ),
    (
        "onboarding.task.d1.connect-app.connect.title",
        r###"Mở Kết nối"###,
    ),
    (
        "onboarding.task.d1.connect-app.connect.body",
        r###"Chọn Kết nối."###,
    ),
    (
        "onboarding.task.d1.connect-app.method.title",
        r###"Chọn phương thức kết nối"###,
    ),
    (
        "onboarding.task.d1.connect-app.method.body",
        r###"Dùng hướng dẫn binding, REST, Gateway hoặc ORM được hỗ trợ. D1 không có host và cổng TCP."###,
    ),
    (
        "onboarding.task.d1.connect-app.application.title",
        r###"Cấu hình ứng dụng"###,
    ),
    (
        "onboarding.task.d1.connect-app.application.body",
        r###"Làm theo phương thức đã chọn. Chủ động tạo thông tin xác thực nếu phương thức đó yêu cầu."###,
    ),
    (
        "onboarding.task.mail.first-route.zone.title",
        r###"Chọn zone mail"###,
    ),
    (
        "onboarding.task.mail.first-route.zone.body",
        r###"Chọn tên miền muốn định tuyến mail."###,
    ),
    (
        "onboarding.task.mail.first-route.routing.title",
        r###"Mở Email Routing"###,
    ),
    (
        "onboarding.task.mail.first-route.routing.body",
        r###"Mở Định tuyến và xem cảnh báo DNS trước khi bật."###,
    ),
    (
        "onboarding.task.mail.first-route.destination.title",
        r###"Thêm địa chỉ đích"###,
    ),
    (
        "onboarding.task.mail.first-route.destination.body",
        r###"Nhập hộp thư bạn kiểm soát. Thêm địa chỉ rồi tự xác minh qua email."###,
    ),
    (
        "onboarding.task.mail.first-route.verify.title",
        r###"Xác minh hộp thư"###,
    ),
    (
        "onboarding.task.mail.first-route.verify.body",
        r###"Thêm địa chỉ nếu cần rồi làm theo email xác minh của Cloudflare. Quay lại và làm mới trạng thái."###,
    ),
    (
        "onboarding.task.mail.first-route.rule.title",
        r###"Đặt quy tắc chuyển tiếp"###,
    ),
    (
        "onboarding.task.mail.first-route.rule.body",
        r###"Chọn địa chỉ tùy chỉnh và địa chỉ đích đã xác minh."###,
    ),
    (
        "onboarding.task.mail.first-route.save.title",
        r###"Lưu tuyến mail"###,
    ),
    (
        "onboarding.task.mail.first-route.save.body",
        r###"Lưu quy tắc rồi kiểm tra trạng thái thực tế. Thay đổi DNS cần bạn xem lại."###,
    ),
    (
        "onboarding.task.mail.first-send.sending.title",
        r###"Thiết lập danh tính gửi"###,
    ),
    (
        "onboarding.task.mail.first-send.sending.body",
        r###"Mở Gửi mail và chọn tên miền bạn kiểm soát."###,
    ),
    (
        "onboarding.task.mail.first-send.dns.title",
        r###"Xác minh tên miền"###,
    ),
    (
        "onboarding.task.mail.first-send.dns.body",
        r###"Xem đúng các bản ghi DNS rồi xác minh. Không ghi đè bản ghi mail đang dùng khi chưa kiểm tra."###,
    ),
    (
        "onboarding.task.mail.first-send.compose.title",
        r###"Soạn mail từ danh tính đã xác minh"###,
    ),
    (
        "onboarding.task.mail.first-send.compose.body",
        r###"Dùng trình soạn này sau khi danh tính gửi đã được xác minh."###,
    ),
    (
        "onboarding.task.mail.first-send.message.title",
        r###"Soạn nội dung"###,
    ),
    (
        "onboarding.task.mail.first-send.message.body",
        r###"Tự chọn người gửi đã xác minh, người nhận, tiêu đề và nội dung."###,
    ),
    (
        "onboarding.task.mail.first-send.send.title",
        r###"Gửi khi sẵn sàng"###,
    ),
    (
        "onboarding.task.mail.first-send.send.body",
        r###"Xem lại rồi xác nhận gửi. Được chấp nhận chưa có nghĩa đã đến người nhận."###,
    ),
    (
        "onboarding.task.mail.connect-app.integrations.title",
        r###"Mở tích hợp"###,
    ),
    (
        "onboarding.task.mail.connect-app.integrations.body",
        r###"Chọn Tích hợp."###,
    ),
    (
        "onboarding.task.mail.connect-app.method.title",
        r###"Chọn phương thức được hỗ trợ"###,
    ),
    (
        "onboarding.task.mail.connect-app.method.body",
        r###"Xem hỗ trợ API hoặc SMTP rồi chọn quyền tối thiểu ứng dụng cần."###,
    ),
    (
        "onboarding.task.mail.connect-app.credentials.title",
        r###"Chủ động tạo thông tin xác thực"###,
    ),
    (
        "onboarding.task.mail.connect-app.credentials.body",
        r###"Nếu được hỗ trợ, tạo thông tin xác thực sau khi kiểm tra rồi cấu hình ứng dụng bên ngoài. Hướng dẫn không đọc bí mật."###,
    ),
    (
        "onboarding.task.access.first-app.open.title",
        r###"Tạo ứng dụng Access"###,
    ),
    (
        "onboarding.task.access.first-app.open.body",
        r###"Bấm Tạo ứng dụng."###,
    ),
    (
        "onboarding.task.access.first-app.name.title",
        r###"Đặt tên ứng dụng"###,
    ),
    (
        "onboarding.task.access.first-app.name.body",
        r###"Dùng tên người truy cập dễ nhận ra khi đăng nhập."###,
    ),
    (
        "onboarding.task.access.first-app.hostname.title",
        r###"Đặt hostname được bảo vệ"###,
    ),
    (
        "onboarding.task.access.first-app.hostname.body",
        r###"Nhập hostname và đường dẫn tùy chọn cần bảo vệ."###,
    ),
    (
        "onboarding.task.access.first-app.policy.title",
        r###"Chọn quy tắc truy cập"###,
    ),
    (
        "onboarding.task.access.first-app.policy.body",
        r###"Đặt thời lượng phiên và chính sách phù hợp trước khi lưu."###,
    ),
    (
        "onboarding.task.access.first-app.save.title",
        r###"Lưu ứng dụng"###,
    ),
    (
        "onboarding.task.access.first-app.save.body",
        r###"Kiểm tra ứng dụng rồi lưu. Xác minh chính sách và truy cập thực tế riêng."###,
    ),
    (
        "onboarding.task.access.first-policy.open.title",
        r###"Tạo chính sách"###,
    ),
    (
        "onboarding.task.access.first-policy.open.body",
        r###"Bấm Tạo chính sách."###,
    ),
    (
        "onboarding.task.access.first-policy.name.title",
        r###"Đặt tên chính sách"###,
    ),
    (
        "onboarding.task.access.first-policy.name.body",
        r###"Dùng tên mô tả người được phép truy cập."###,
    ),
    (
        "onboarding.task.access.first-policy.decision.title",
        r###"Chọn hành động"###,
    ),
    (
        "onboarding.task.access.first-policy.decision.body",
        r###"Chọn Cho phép hoặc hành động chính sách cần. Bypass bỏ kiểm tra Access; cần xem kỹ."###,
    ),
    (
        "onboarding.task.access.first-policy.selectors.title",
        r###"Chọn danh tính"###,
    ),
    (
        "onboarding.task.access.first-policy.selectors.body",
        r###"Đặt điều kiện Include, Exclude và Require. Tránh cấp quyền rộng hơn dự định."###,
    ),
    (
        "onboarding.task.access.first-policy.save.title",
        r###"Lưu chính sách"###,
    ),
    (
        "onboarding.task.access.first-policy.save.body",
        r###"Kiểm tra toàn bộ quy tắc rồi lưu. Chính sách dùng chung có thể ảnh hưởng nhiều ứng dụng."###,
    ),
    (
        "onboarding.task.dns.first-record.zone.title",
        r###"Chọn zone"###,
    ),
    (
        "onboarding.task.dns.first-record.zone.body",
        r###"Chọn tên miền muốn thay đổi DNS."###,
    ),
    (
        "onboarding.task.dns.first-record.open.title",
        r###"Thêm bản ghi DNS"###,
    ),
    (
        "onboarding.task.dns.first-record.open.body",
        r###"Bấm Thêm bản ghi."###,
    ),
    (
        "onboarding.task.dns.first-record.type.title",
        r###"Chọn loại bản ghi"###,
    ),
    (
        "onboarding.task.dns.first-record.type.body",
        r###"Chọn loại bản ghi dịch vụ yêu cầu."###,
    ),
    (
        "onboarding.task.dns.first-record.name.title",
        r###"Nhập tên bản ghi"###,
    ),
    (
        "onboarding.task.dns.first-record.name.body",
        r###"Dùng @ cho tên miền gốc hoặc tên như app."###,
    ),
    (
        "onboarding.task.dns.first-record.content.title",
        r###"Nhập giá trị"###,
    ),
    (
        "onboarding.task.dns.first-record.content.body",
        r###"Nhập địa chỉ hoặc đích phù hợp với loại bản ghi."###,
    ),
    (
        "onboarding.task.dns.first-record.options.title",
        r###"Xem proxy và TTL"###,
    ),
    (
        "onboarding.task.dns.first-record.options.body",
        r###"Chỉ dùng proxy với dịch vụ tương thích. Xem TTL trước khi lưu."###,
    ),
    (
        "onboarding.task.dns.first-record.save.title",
        r###"Lưu bản ghi"###,
    ),
    (
        "onboarding.task.dns.first-record.save.body",
        r###"Lưu rồi chờ kết quả API. Đồng bộ DNS là quá trình riêng."###,
    ),
    (
        "onboarding.task.rules.first-redirect.zone.title",
        r###"Chọn zone"###,
    ),
    (
        "onboarding.task.rules.first-redirect.zone.body",
        r###"Chọn tên miền sẽ nhận request."###,
    ),
    (
        "onboarding.task.rules.first-redirect.open.title",
        r###"Thêm chuyển hướng"###,
    ),
    (
        "onboarding.task.rules.first-redirect.open.body",
        r###"Bấm Thêm chuyển hướng."###,
    ),
    (
        "onboarding.task.rules.first-redirect.name.title",
        r###"Đặt tên chuyển hướng"###,
    ),
    (
        "onboarding.task.rules.first-redirect.name.body",
        r###"Chọn tên ngắn cho quy tắc này."###,
    ),
    (
        "onboarding.task.rules.first-redirect.match.title",
        r###"Khớp request"###,
    ),
    (
        "onboarding.task.rules.first-redirect.match.body",
        r###"Đặt host hoặc đường dẫn cần khớp rồi xem kết quả xem trước."###,
    ),
    (
        "onboarding.task.rules.first-redirect.destination.title",
        r###"Đặt địa chỉ đích"###,
    ),
    (
        "onboarding.task.rules.first-redirect.destination.body",
        r###"Nhập địa chỉ đích rồi xem mã trạng thái và cách giữ query. Tránh vòng lặp chuyển hướng."###,
    ),
    (
        "onboarding.task.rules.first-redirect.save.title",
        r###"Lưu chuyển hướng"###,
    ),
    (
        "onboarding.task.rules.first-redirect.save.body",
        r###"Chủ động kiểm tra rồi lưu quy tắc."###,
    ),
    (
        "onboarding.task.remote.first-device.open.title",
        r###"Kết nối thiết bị"###,
    ),
    (
        "onboarding.task.remote.first-device.open.body",
        r###"Bấm Thêm thiết bị."###,
    ),
    (
        "onboarding.task.remote.first-device.name.title",
        r###"Đặt tên thiết bị"###,
    ),
    (
        "onboarding.task.remote.first-device.name.body",
        r###"Dùng tên bạn dễ nhận ra sau này."###,
    ),
    (
        "onboarding.task.remote.first-device.method.title",
        r###"Chọn cách kết nối"###,
    ),
    (
        "onboarding.task.remote.first-device.method.body",
        r###"Chọn hệ điều hành, phương thức trình duyệt hoặc native, host và danh tính được phép. Mỗi phương thức có điều kiện riêng."###,
    ),
    (
        "onboarding.task.remote.first-device.preview.title",
        r###"Kiểm tra kế hoạch"###,
    ),
    (
        "onboarding.task.remote.first-device.preview.body",
        r###"Xem kế hoạch thực tế và chỉ xử lý điều kiện đang thiếu."###,
    ),
    (
        "onboarding.task.remote.first-device.deploy.title",
        r###"Triển khai sau khi kiểm tra"###,
    ),
    (
        "onboarding.task.remote.first-device.deploy.body",
        r###"Xem từng thay đổi và quyền Gateway nếu có trước khi xác nhận."###,
    ),
    (
        "onboarding.task.remote.first-device.instructions.title",
        r###"Hoàn tất trên thiết bị"###,
    ),
    (
        "onboarding.task.remote.first-device.instructions.body",
        r###"Làm theo hướng dẫn connector và client của phương thức đã chọn. Triển khai chưa chứng minh kết nối thành công."###,
    ),
    (
        "onboarding.task.ssh.first-session.target.title",
        r###"Chọn máy chủ được phép"###,
    ),
    (
        "onboarding.task.ssh.first-session.target.body",
        r###"Chọn đích do quản trị viên FlareArc cấu hình."###,
    ),
    (
        "onboarding.task.ssh.first-session.auth.title",
        r###"Nhập thông tin đăng nhập"###,
    ),
    (
        "onboarding.task.ssh.first-session.auth.body",
        r###"Nhập tên người dùng và phương thức xác thực. Hướng dẫn không đọc thông tin xác thực."###,
    ),
    (
        "onboarding.task.ssh.first-session.connect.title",
        r###"Kết nối máy chủ"###,
    ),
    (
        "onboarding.task.ssh.first-session.connect.body",
        r###"Kết nối rồi xác minh host key trong hộp xác nhận thật. Hướng dẫn không gửi lệnh."###,
    ),
    (
        "onboarding.task.ssh.first-session.terminal.title",
        r###"Phiên đã sẵn sàng"###,
    ),
    (
        "onboarding.task.ssh.first-session.terminal.body",
        r###"Tự thao tác trong terminal. Đóng phiên bình thường khi hoàn tất."###,
    ),
    (
        "onboarding.task.mcp.first-client.integrations.title",
        r###"Chọn MCP client"###,
    ),
    (
        "onboarding.task.mcp.first-client.integrations.body",
        r###"Mở Tích hợp rồi chọn client được hỗ trợ."###,
    ),
    (
        "onboarding.task.mcp.first-client.config.title",
        r###"Cấu hình client"###,
    ),
    (
        "onboarding.task.mcp.first-client.config.body",
        r###"Dùng cấu hình hiển thị tại đây. Sao chép chưa có nghĩa client đã kết nối."###,
    ),
    (
        "onboarding.task.mcp.first-client.authorize.title",
        r###"Cấp quyền từ client"###,
    ),
    (
        "onboarding.task.mcp.first-client.authorize.body",
        r###"Bắt đầu OAuth từ client. Xem tài khoản, zone và quyền trước khi đồng ý trên Cloudflare/FlareArc."###,
    ),
    (
        "onboarding.task.mcp.first-client.agents.title",
        r###"Kiểm tra quyền đã cấp"###,
    ),
    (
        "onboarding.task.mcp.first-client.agents.body",
        r###"Mở Agent rồi làm mới để xem quyền thực tế."###,
    ),
    (
        "onboarding.task.mcp.first-client.verify.title",
        r###"Làm mới quyền truy cập"###,
    ),
    (
        "onboarding.task.mcp.first-client.verify.body",
        r###"Làm mới sau khi cấp quyền. Chỉ grant thực tế còn hiệu lực mới xác nhận kết nối."###,
    ),
    (
        "onboarding.task.mcp.approval-guide.approvals.title",
        r###"Mở yêu cầu chờ duyệt"###,
    ),
    (
        "onboarding.task.mcp.approval-guide.approvals.body",
        r###"Mở Phê duyệt. Nếu không có yêu cầu, không có gì cần duyệt."###,
    ),
    (
        "onboarding.task.mcp.approval-guide.inspect.title",
        r###"Kiểm tra kế hoạch thực tế"###,
    ),
    (
        "onboarding.task.mcp.approval-guide.inspect.body",
        r###"Chọn kế hoạch thực tế đang chờ rồi xem từng hành động và ảnh hưởng. Hướng dẫn không phê duyệt."###,
    ),
    (
        "onboarding.task.mcp.approval-guide.activity.title",
        r###"Xem thực thi riêng"###,
    ),
    (
        "onboarding.task.mcp.approval-guide.activity.body",
        r###"Mở Hoạt động để xem kết quả. Phê duyệt chưa có nghĩa client đã thực thi kế hoạch."###,
    ),
    (
        "onboarding.task.tunnels.private-route.open-open.title",
        r###"Mở Tuyến riêng"###,
    ),
    (
        "onboarding.task.tunnels.private-route.open-open.body",
        r###"Chọn Tuyến riêng. Không cần tên miền riêng."###,
    ),
    (
        "onboarding.task.pages.custom-domain.open-domains.title",
        r###"Mở Cài đặt"###,
    ),
    (
        "onboarding.task.pages.custom-domain.open-domains.body",
        r###"Chọn Cài đặt rồi Tên miền."###,
    ),
    (
        "onboarding.task.pages.first-site.open-status.title",
        r###"Mở tổng quan dự án"###,
    ),
    (
        "onboarding.task.pages.first-site.open-status.body",
        r###"Chọn Tổng quan để xem trạng thái và URL production."###,
    ),
    (
        "onboarding.task.setup.workers-address.open.title",
        r###"Chọn địa chỉ Workers"###,
    ),
    (
        "onboarding.task.setup.workers-address.open.body",
        r###"Bấm Thiết lập workers.dev. Mã và binding vẫn được giữ trong bản nháp."###,
    ),
    (
        "onboarding.task.setup.workers-address.name.title",
        r###"Đặt tên địa chỉ tài khoản"###,
    ),
    (
        "onboarding.task.setup.workers-address.name.body",
        r###"Chọn tên ngắn như my-workspace. URL ví dụ chưa hoạt động."###,
    ),
    (
        "onboarding.task.setup.workers-address.review.title",
        r###"Kiểm tra truy cập công khai"###,
    ),
    (
        "onboarding.task.setup.workers-address.review.body",
        r###"Tiếp tục đến xác nhận thật rồi xem địa chỉ công khai."###,
    ),
    (
        "onboarding.task.setup.workers-address.confirm.title",
        r###"Xác nhận địa chỉ"###,
    ),
    (
        "onboarding.task.setup.workers-address.confirm.body",
        r###"Chỉ xác nhận khi muốn tạo địa chỉ tài khoản này. Địa chỉ hiện có không bị đổi tên."###,
    ),
    (
        "onboarding.task.setup.r2-storage.open.title",
        r###"Kiểm tra thiết lập R2"###,
    ),
    (
        "onboarding.task.setup.r2-storage.open.body",
        r###"Mở điều kiện này. Chỉ cần kích hoạt khi đã xác nhận dịch vụ chưa bật."###,
    ),
    (
        "onboarding.task.setup.r2-storage.dashboard.title",
        r###"Kích hoạt trên Cloudflare"###,
    ),
    (
        "onboarding.task.setup.r2-storage.dashboard.body",
        r###"Mở Cloudflare, xem gói R2, mức sử dụng và thanh toán trước khi kích hoạt. Sau đó quay lại đây."###,
    ),
    (
        "onboarding.task.setup.r2-storage.verify.title",
        r###"Kiểm tra lại"###,
    ),
    (
        "onboarding.task.setup.r2-storage.verify.body",
        r###"Kiểm tra lại sau khi kích hoạt. Danh sách bucket trống thành công vẫn hợp lệ; quyền được kiểm tra riêng."###,
    ),
    (
        "onboarding.task.setup.r2-grant.open.title",
        r###"Kiểm tra quyền truyền file"###,
    ),
    (
        "onboarding.task.setup.r2-grant.open.body",
        r###"Mở điều kiện Account API Tokens Write. Quyền dịch vụ khác được giữ riêng."###,
    ),
    (
        "onboarding.task.setup.r2-grant.authorize.title",
        r###"Chỉ cấp quyền khi cần"###,
    ),
    (
        "onboarding.task.setup.r2-grant.authorize.body",
        r###"Dùng luồng đồng ý hiện có. Xem Account API Tokens Write trong Sensitive scopes; hủy nếu không cần truyền file."###,
    ),
    (
        "onboarding.task.setup.r2-grant.verify.title",
        r###"Kiểm tra quyền đã cấp"###,
    ),
    (
        "onboarding.task.setup.r2-grant.verify.body",
        r###"Sau khi quay lại, kiểm tra grant thực tế. Đồng ý chưa đảm bảo vai trò tài khoản cho phép thao tác."###,
    ),
    (
        "onboarding.task.setup.domain.open.title",
        r###"Kiểm tra zone cần dùng"###,
    ),
    (
        "onboarding.task.setup.domain.open.body",
        r###"Mở điều kiện này. Không thấy zone khác với lỗi quyền."###,
    ),
    (
        "onboarding.task.setup.domain.dashboard.title",
        r###"Hoàn tất thiết lập tên miền"###,
    ),
    (
        "onboarding.task.setup.domain.dashboard.body",
        r###"Mở Cloudflare cho tên miền bạn kiểm soát. Xem DNS và nameserver được chỉ định. Quay lại sau xác minh; hướng dẫn không bắt mua tên miền."###,
    ),
    (
        "onboarding.task.setup.domain.verify.title",
        r###"Làm mới trạng thái zone"###,
    ),
    (
        "onboarding.task.setup.domain.verify.body",
        r###"Kiểm tra lại. Đang chờ chưa phải hoạt động; chọn đúng zone trước khi dùng proxy cho lưu lượng thực tế."###,
    ),
    (
        "onboarding.task.setup.zero-trust.open.title",
        r###"Kiểm tra điều kiện Access"###,
    ),
    (
        "onboarding.task.setup.zero-trust.open.body",
        r###"Chỉ mở điều kiện này cho tác vụ cần Zero Trust."###,
    ),
    (
        "onboarding.task.setup.zero-trust.dashboard.title",
        r###"Thiết lập trên Cloudflare"###,
    ),
    (
        "onboarding.task.setup.zero-trust.dashboard.body",
        r###"Nếu đã xác nhận thiếu tổ chức, mở Zero Trust, chọn team name rồi xem bước gói và thanh toán. Sau đó quay lại."###,
    ),
    (
        "onboarding.task.setup.zero-trust.verify.title",
        r###"Xác minh tổ chức"###,
    ),
    (
        "onboarding.task.setup.zero-trust.verify.body",
        r###"Kiểm tra lại. Ứng dụng và chính sách vẫn cần quyền riêng; chưa rõ không có nghĩa chưa kích hoạt."###,
    ),
    (
        "onboarding.task.setup.r2-cors.open.title",
        r###"Mở Lưu trữ của bucket"###,
    ),
    (
        "onboarding.task.setup.r2-cors.open.body",
        r###"Mở Lưu trữ của bucket đã chọn rồi xem đúng origin ứng dụng."###,
    ),
    (
        "onboarding.task.setup.r2-cors.enable.title",
        r###"Bật truyền file trực tiếp"###,
    ),
    (
        "onboarding.task.setup.r2-cors.enable.body",
        r###"Bật CORS cho đúng bucket và origin này. Quy tắc hiện có được giữ và đọc lại sau khi lưu."###,
    ),
    (
        "onboarding.task.setup.pages-git.authorize.title",
        r###"Cho phép GitHub truy cập repository"###,
    ),
    (
        "onboarding.task.setup.pages-git.authorize.body",
        r###"Mở Cloudflare Dashboard → Workers & Pages. Nhấn \"+ Create application\" → \"From Git repository\" → \"Continue with GitHub\". Cho phép GitHub khi được yêu cầu. Quay lại đây và nhấn Thử lại — form của bạn vẫn còn."###,
    ),
    (
        "onboarding.task.setup.r2-bucket.open.title",
        r###"Tạo bucket đầu tiên"###,
    ),
    (
        "onboarding.task.setup.r2-bucket.open.body",
        r###"Bấm Tạo bucket. Danh sách trống không có nghĩa R2 chưa kích hoạt."###,
    ),
    (
        "onboarding.task.setup.r2-bucket.name.title",
        r###"Đặt tên bucket"###,
    ),
    (
        "onboarding.task.setup.r2-bucket.name.body",
        r###"Chọn tên bucket duy nhất. Bỏ chọn Drive được quản lý nếu chỉ cần bucket thông thường."###,
    ),
    (
        "onboarding.task.setup.r2-bucket.create.title",
        r###"Tạo sau khi kiểm tra"###,
    ),
    (
        "onboarding.task.setup.r2-bucket.create.body",
        r###"Xem loại bucket rồi xác nhận tạo. Hướng dẫn không tạo tài nguyên thay bạn."###,
    ),
    (
        "onboarding.task.setup.domain-hostname.dashboard.title",
        r###"Thêm tên miền phù hợp"###,
    ),
    (
        "onboarding.task.setup.domain-hostname.dashboard.body",
        r###"Mở Cloudflare cho tên miền bạn kiểm soát rồi hoàn tất xác minh DNS/nameserver. Quay lại để kiểm tra hostname này."###,
    ),
    (
        "onboarding.task.setup.domain-hostname.verify.title",
        r###"Kiểm tra lại hostname"###,
    ),
    (
        "onboarding.task.setup.domain-hostname.verify.body",
        r###"Kiểm tra lại sau xác minh. Zone được chọn phải bao phủ hostname này và đang hoạt động."###,
    ),
    ("onboarding.show_me", r###"Hướng dẫn"###),
    ("onboarding.reference", r###"Trợ giúp và tài liệu"###),
    ("onboarding.choose_task", r###"Bạn muốn làm gì?"###),
    ("onboarding.more_tasks", r###"Tác vụ khác"###),
    ("onboarding.your_tasks", r###"Việc của bạn"###),
    (
        "onboarding.guide_viewed",
        r###"Đã xem hướng dẫn · xác minh kết quả thực tế riêng"###,
    ),
    ("onboarding.guide_progress", r###"Tiến trình hướng dẫn"###),
    ("onboarding.done", r###"Hoàn tất"###),
    ("onboarding.not_started", r###"Bắt đầu khi bạn cần"###),
    (
        "onboarding.manuals",
        r###"Thiết lập thủ công và tham khảo"###,
    ),
    (
        "onboarding.use_selection",
        r###"Tiếp tục với lựa chọn này"###,
    ),
    ("onboarding.wait_result", r###"Đang chờ kết quả thực tế…"###),
    (
        "onboarding.act_here",
        r###"Điền vào ô bên trên để tiếp tục."###,
    ),
    (
        "onboarding.open_needed",
        r###"Mở giao diện này để tiếp tục"###,
    ),
    (
        "onboarding.open_hint",
        r###"Mở bảng hoặc form được chỉ dẫn. Tác vụ vẫn được giữ tại đây."###,
    ),
    (
        "onboarding.target_unavailable",
        r###"Control này chưa có tại đây. Thử lại, bỏ qua chỉ dẫn hoặc mở tài liệu tham khảo."###,
    ),
    ("onboarding.retry_target", r###"Tìm lại control"###),
    ("onboarding.guide_setup", r###"Hướng dẫn tôi"###),
    (
        "onboarding.setup_needed",
        r###"Tác vụ này cần thêm một bước thiết lập. Thao tác hiện tại vẫn được giữ tại đây."###,
    ),
    ("onboarding.details", r###"Chi tiết"###),
    (
        "onboarding.task.drive.first-file.storage.title",
        r###"Kiểm tra truyền file của bucket"###,
    ),
    (
        "onboarding.task.drive.first-file.storage.body",
        r###"Mở Lưu trữ để đọc cấu hình CORS của bucket này. Kiểm tra không tạo thông tin xác thực."###,
    ),
    (
        "onboarding.task.drive.first-file.cors.title",
        r###"Dùng đúng origin ứng dụng"###,
    ),
    (
        "onboarding.task.drive.first-file.cors.body",
        r###"Nếu thiếu CORS, chọn Hướng dẫn tôi. Chưa rõ CORS không có nghĩa R2 chưa kích hoạt."###,
    ),
    (
        "onboarding.task.drive.first-file.files.title",
        r###"Quay lại danh sách file"###,
    ),
    (
        "onboarding.task.drive.first-file.files.body",
        r###"Mở Tất cả file. Bucket đã chọn được giữ nguyên."###,
    ),
    (
        "onboarding.task.pages.custom-domain.verify.title",
        r###"Xác minh trạng thái tên miền"###,
    ),
    (
        "onboarding.task.pages.custom-domain.verify.body",
        r###"Làm mới rồi xem trạng thái trả về. Đang chờ xác minh chưa phải tên miền riêng đã hoạt động."###,
    ),
];

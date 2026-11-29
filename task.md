# Nhiệm vụ: Triển khai đa ngôn ngữ (i18n) cho FlareArc

Hãy đọc kỹ `SPEC.md`, `README.md` và toàn bộ source code hiện tại của dự án FlareArc để hiểu kiến trúc, hệ thống component, UI/UX và luồng xử lý trước khi chỉnh sửa.

## 1. Mục tiêu

Tích hợp hệ thống Internationalization (i18n) hoàn chỉnh vào ứng dụng FlareArc.

Hỗ trợ hai ngôn ngữ ban đầu:

- English (`en`) — ngôn ngữ mặc định.
- Tiếng Việt (`vi`).

Thiết kế hệ thống dịch thuật có khả năng mở rộng để sau này bổ sung ngôn ngữ mới dễ dàng mà không phải sửa lại toàn bộ component hoặc kiến trúc ứng dụng.

## 2. Yêu cầu kỹ thuật

- Giữ nguyên tech stack Rust, Leptos, Axum, Tokio, SSR, WebAssembly và Tailwind CSS hiện tại.
- Nghiên cứu giải pháp i18n tương thích với phiên bản Leptos đang sử dụng trong `Cargo.toml`.
- Ưu tiên giải pháp native Rust và Leptos, nhẹ, đơn giản, dễ bảo trì.
- Tổ chức nội dung dịch thuật tập trung, phân nhóm theo module và chức năng.
- Không hardcode bản dịch rải rác trong các component.
- Hỗ trợ reactive language switching, cập nhật toàn bộ giao diện khi đổi ngôn ngữ mà không cần reload trang.
- Đảm bảo tương thích giữa SSR và WASM hydration, tránh hydration mismatch hoặc hiện sai ngôn ngữ khi tải trang.
- Có cơ chế fallback về tiếng Anh khi thiếu translation key.
- Hỗ trợ nội suy biến, số lượng, ngày giờ và nội dung động phù hợp với từng ngôn ngữ.
- Không sử dụng dịch vụ dịch thuật bên ngoài hoặc gọi API để dịch nội dung trong runtime.
- Không bổ sung database, Redis hoặc infrastructure không cần thiết.
- Hạn chế dependencies mới nếu có thể triển khai tốt bằng kiến trúc hiện tại.

## 3. Lựa chọn và lưu ngôn ngữ

Bổ sung Language Switcher với hai lựa chọn:

- English
- Tiếng Việt

Cho phép chuyển đổi ngôn ngữ ngay cả khi người dùng chưa đăng nhập.

Thiết kế vị trí Language Switcher hợp lý trên trang Login và giao diện chính của ứng dụng. Có thể tích hợp thêm vào Settings nếu phù hợp với trải nghiệm hiện tại.

Thứ tự xác định ngôn ngữ:

1. Ngôn ngữ người dùng đã lựa chọn.
2. Ngôn ngữ trình duyệt nếu nằm trong danh sách được hỗ trợ.
3. English mặc định.

Lưu lựa chọn ngôn ngữ bằng cookie không chứa thông tin nhạy cảm, để SSR và trình duyệt có thể sử dụng cùng một ngôn ngữ ngay từ lần render đầu tiên.

Việc lưu ngôn ngữ phải độc lập hoàn toàn với OAuth, session và token vault. Không làm thay đổi cơ chế xác thực hiện tại.

Cập nhật thuộc tính `lang` của HTML document theo ngôn ngữ đang sử dụng.

## 4. Phạm vi dịch thuật

Triển khai đa ngôn ngữ trên toàn bộ giao diện ứng dụng, bao gồm:

- Login và Landing Page.
- Overview Dashboard.
- Sidebar và Navigation.
- Tunnel Manager.
- Connectors.
- Tunnel Installation.
- Published Hostnames.
- Private Network Routes.
- Access Applications.
- Access Policies.
- DNS Manager.
- Redirect Rules.
- Quick Deploy.
- Web SSH.
- Settings.
- Automatic Zone Detection.
- Permission Preflight.
- Connection Diagnostics.
- Dialog, Modal và Dropdown.
- Button, Label, Placeholder và Tooltip.
- Toast Notification.
- Loading, Empty State và Error State.
- Validation Message.
- Confirmation Dialog.
- Success, Warning và Error Message.
- Page Title và Metadata phù hợp.
- Các nội dung hỗ trợ accessibility như `aria-label`.

Kiểm tra tất cả component dùng chung để đảm bảo không bỏ sót nội dung tiếng Anh được hardcode.

Đối với lỗi nội bộ do FlareArc tạo ra, ưu tiên sử dụng mã lỗi hoặc translation key ổn định, kết hợp tham số động để hiển thị thông báo đúng ngôn ngữ.

Không dịch máy hoặc làm sai lệch thông báo lỗi gốc từ Cloudflare API. Giữ nguyên thông tin kỹ thuật cần thiết để người dùng có thể chẩn đoán lỗi.

## 5. Quy tắc dịch thuật

Bản dịch tiếng Việt phải tự nhiên, chính xác về mặt kỹ thuật, ngắn gọn và phù hợp với một ứng dụng quản trị hạ tầng.

Không dịch từng từ một cách máy móc.

Giữ nguyên các thuật ngữ kỹ thuật phổ biến khi việc dịch sang tiếng Việt làm giảm khả năng hiểu hoặc gây nhầm lẫn, ví dụ:

- Cloudflare
- Tunnel
- DNS
- SSH
- OAuth
- Zero Trust
- Connector
- Hostname
- Ingress
- Token
- API
- CIDR
- HTTP/HTTPS

Không dịch hoặc thay đổi:

- Tên thương hiệu FlareArc.
- Command và shell script.
- API endpoint.
- Environment variable.
- JSON field.
- Enum value.
- Protocol.
- Domain, hostname và địa chỉ IP.
- ID tài nguyên Cloudflare.
- Token và credential.
- Nội dung terminal SSH.
- Dữ liệu do người dùng nhập.
- Raw configuration và API response.
- Giá trị thực tế được gửi đến Cloudflare API.

Phân biệt rõ nội dung hiển thị cho người dùng và giá trị được sử dụng trong logic nghiệp vụ.

## 6. Yêu cầu UI/UX

Bắt buộc đọc và sử dụng Taste Skill đã được cài đặt trong dự án:

https://github.com/Leonxlnx/taste-skill

Giữ nguyên chất lượng thiết kế, nhận diện thương hiệu và design language hiện tại của FlareArc.

Không đơn giản hóa giao diện chỉ để hỗ trợ đa ngôn ngữ.

Chủ động điều chỉnh những thành phần cần thiết để đảm bảo giao diện đẹp ở cả tiếng Anh và tiếng Việt:

- Typography.
- Font weight.
- Font size.
- Line height.
- Letter spacing.
- Padding và spacing.
- Button width.
- Form layout.
- Responsive layout.
- Table column.
- Sidebar.
- Dialog.
- Badge.
- Tooltip.
- Text wrapping và truncation.

Đảm bảo font chữ hiện tại hỗ trợ đầy đủ dấu tiếng Việt. Nếu pipeline font chỉ sao chép Latin subset, hãy sửa source code hoặc asset configuration để bổ sung Vietnamese subset phù hợp, tránh lỗi dấu hoặc font fallback không đồng nhất.

Không để xảy ra tình trạng:

- Chữ tràn khỏi button.
- Text bị cắt mất nội dung quan trọng.
- Layout bị vỡ khi chuyển ngôn ngữ.
- Các thành phần bị chồng lên nhau.
- Sidebar mất cân đối.
- Dialog không đủ không gian.
- Typography tiếng Việt thiếu nhất quán.
- Giao diện mobile bị tràn chiều ngang.
- Animation hoặc interaction hiện có bị mất.

Language Switcher phải có thiết kế tinh tế, đồng nhất với các component hiện tại. Không sử dụng kiểu thiết kế sơ sài hoặc thiếu nhất quán.

Giữ nguyên animation, transition, hiệu ứng hình ảnh, theme, responsive behavior và các micro-interaction hiện có.

Không redesign toàn bộ ứng dụng. Chỉ điều chỉnh những phần cần thiết để đa ngôn ngữ hoạt động đẹp và chính xác.

## 7. Bảo toàn logic nghiệp vụ

Đây là nhiệm vụ bổ sung đa ngôn ngữ, không phải refactor hoặc thay đổi chức năng.

Tuyệt đối không thay đổi hành vi nghiệp vụ hiện tại của:

- Cloudflare OAuth.
- Session Management.
- Token Vault.
- Cloudflare API Client.
- Tunnel Management.
- Connector Management.
- Access Applications và Policies.
- DNS Management.
- Redirect Rules.
- Quick Deploy.
- Web SSH.
- Permission Preflight.
- Automatic Zone Detection.
- Connection Diagnostics.
- Validation.
- Security Middleware.
- Authorization Guard.
- CSRF Protection.

Không thay đổi API contract, payload, endpoint, identifier hoặc giá trị nghiệp vụ chỉ để phục vụ dịch thuật.

Nếu cần điều chỉnh cấu trúc thông báo lỗi hoặc validation message để hỗ trợ i18n, chỉ thay đổi ở mức presentation hoặc bổ sung thông tin dịch thuật, giữ nguyên điều kiện kiểm tra và kết quả nghiệp vụ.

Không bổ sung chức năng ngoài phạm vi i18n.

## 8. Giới hạn môi trường thực hiện — BẮT BUỘC

Máy tính hiện tại không được cài đặt đầy đủ môi trường development của dự án. Việc build và kiểm thử sẽ được thực hiện riêng trên GitHub Actions hoặc môi trường phù hợp.

Nhiệm vụ của bạn chỉ là đọc, phân tích và chỉnh sửa source code cùng các file cấu hình thực sự cần thiết cho i18n.

TUYỆT ĐỐI KHÔNG:

- Cài đặt compiler hoặc toolchain.
- Cài đặt dependencies.
- Chạy `cargo build`.
- Chạy `cargo check`.
- Chạy `cargo test`.
- Chạy `cargo run`.
- Chạy `cargo fmt`.
- Chạy `cargo clippy`.
- Chạy `cargo leptos build`.
- Chạy `cargo leptos watch`.
- Chạy `npm install` hoặc `npm ci`.
- Chạy `npm run build`.
- Chạy asset generation.
- Chạy Docker build hoặc Docker Compose.
- Khởi động development server.
- Chạy bất kỳ script kiểm thử, lint, format, compile hoặc build nào.
- Thực hiện E2E hoặc browser automation.
- Tự động regenerate lockfile bằng command.

Được phép đọc và tìm kiếm source code, đọc tài liệu kỹ thuật, chỉnh sửa các file cần thiết và rà soát mã nguồn bằng phân tích tĩnh.

Có thể chỉnh sửa dependency declaration nếu thực sự cần thiết, nhưng không được chạy lệnh cài đặt. Nếu lockfile cần cập nhật, hãy ghi rõ trong báo cáo bàn giao thay vì tự ý chạy công cụ.

Hãy tự kiểm tra cú pháp, type compatibility, import, lifetime, ownership, feature flags, Leptos signals, reactive context, SSR và WASM compatibility bằng cách đọc code và đối chiếu tài liệu chính thức.

Không vì không thể build mà bỏ qua chất lượng code hoặc tạo implementation chưa hoàn chỉnh.

Không tuyên bố đã build thành công hoặc đã vượt qua test khi chưa thực hiện các thao tác đó.

## 9. Quy định Git — BẮT BUỘC

Giữ nguyên nhánh Git hiện tại.

Dự án đang đứng ở nhánh nào thì tiếp tục chỉnh sửa trên chính nhánh đó.

TUYỆT ĐỐI KHÔNG:

- Tạo branch mới.
- Chuyển branch.
- Checkout branch khác.
- Tạo worktree.
- Merge.
- Rebase.
- Reset.
- Stash.
- Commit.
- Push.
- Pull.
- Khôi phục hoặc ghi đè những thay đổi có sẵn của người dùng.
- Thay đổi Git history.

Chỉ được sử dụng các thao tác Git chỉ đọc khi cần kiểm tra trạng thái hoặc diff.

Mọi thay đổi phải nằm trong working tree hiện tại để người dùng tự review, commit và push.

## 10. Quy trình triển khai

Trước khi chỉnh sửa, đọc và hiểu:

- Kiến trúc hiện tại.
- Cargo features `ssr` và `hydrate`.
- Hệ thống component.
- Application Context.
- Server Functions.
- CSS và typography.
- Font asset pipeline.
- Taste Skill.
- Các nguồn tạo thông báo lỗi.
- Toàn bộ nội dung giao diện cần dịch.

Sau đó triển khai liên tục hệ thống i18n trên toàn bộ ứng dụng.

Không chia phase, không dừng lại sau khi chỉ xây dựng skeleton i18n, không chỉ dịch một vài màn hình làm ví dụ.

Viết đầy đủ bản dịch tiếng Anh và tiếng Việt.

Nếu bổ sung unit test cho logic i18n, chỉ viết source code của test, tuyệt đối không chạy test.

Tự rà soát toàn bộ thay đổi bằng cách đọc source code để phát hiện translation key bị thiếu, lỗi cú pháp, import sai, nội dung hardcode còn sót và các thay đổi ngoài phạm vi.

## 11. Tiêu chí hoàn thành

- Toàn bộ giao diện hỗ trợ English và Tiếng Việt.
- Chuyển đổi ngôn ngữ có tính reactive.
- Lựa chọn ngôn ngữ được ghi nhớ.
- SSR và WASM sử dụng ngôn ngữ nhất quán.
- Bản dịch đầy đủ và tự nhiên.
- Typography tiếng Việt được hỗ trợ đúng.
- UI/UX vẫn đẹp, đồng nhất và responsive.
- Logic nghiệp vụ không thay đổi.
- Cloudflare API contract không thay đổi.
- Cơ chế bảo mật không bị suy giảm.
- Có thể mở rộng thêm ngôn ngữ mới dễ dàng.
- Không có thay đổi ngoài phạm vi nhiệm vụ.
- Không build, không cài đặt dependencies, không chạy test.
- Không thay đổi nhánh Git.

## 12. Báo cáo bàn giao

Sau khi hoàn thành chỉnh sửa, báo cáo ngắn gọn:

- Kiến trúc i18n đã sử dụng.
- Danh sách file được thêm hoặc chỉnh sửa.
- Các màn hình và component đã được dịch.
- Cơ chế chuyển đổi và lưu ngôn ngữ.
- Cách bổ sung ngôn ngữ mới trong tương lai.
- Những điều chỉnh UI/UX và typography.
- Dependencies mới hoặc lockfile cần cập nhật nếu có.
- Những vấn đề còn cần xác minh khi build.
- Xác nhận không thay đổi logic nghiệp vụ.
- Xác nhận không chạy build, test hoặc cài đặt.
- Xác nhận giữ nguyên nhánh Git ban đầu.

Hãy trực tiếp đọc và chỉnh sửa source code ngay trên nhánh hiện tại. Không chỉ đưa ra đề xuất hoặc kế hoạch. Hoàn thành toàn bộ nhiệm vụ trong phạm vi chỉnh sửa mã nguồn đã quy định.
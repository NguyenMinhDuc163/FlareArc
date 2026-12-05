# Báo cáo E2E FlareArc

Thời điểm: 2026-12-05 18:20:07 (Asia/Ho_Chi_Minh). Target: https://flarearc.ndtech.io.vn. Browser: Chromium.

Kết quả runner: **passed**. PASS: **2** · FAIL: **0** · BLOCKED: **50**.

Version UI quan sát được: **chưa quan sát được trong nhóm chạy này**.

Đánh giá phạm vi chạy: **CHƯA ĐỦ ĐIỀU KIỆN kết luận toàn bộ chức năng**.

Không sửa lỗi ứng dụng, không build và không thay đổi CI/CD trong lần kiểm tra này.

Mutation: **tắt**. Auth state local: **có file; không chứng minh session còn hạn**.

## Kết quả từng ca

| Ca kiểm tra | Kết quả | Ghi nhận |
| --- | --- | --- |
| lifecycle.spec.ts › CRUD \| DNS: tạo TXT, đọc lại, sửa và xóa record thử | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| lifecycle.spec.ts › CRUD \| Workers: deploy Hello World, gọi endpoint, xem Code và xóa Worker thử | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| lifecycle.spec.ts › CRUD \| D1: tạo database thử, SQL ghi/đọc và xóa database | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| lifecycle.spec.ts › CRUD \| R2: upload, download đúng nội dung và xóa file thử | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Overview: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Tunnels: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Pages: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Workers: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Publish: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| SSH: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Remote Access: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| MCP Server: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| R2 Cloud: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Databases: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Applications: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Policies: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| DNS: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Mail: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Rules: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Settings: mở qua navigation và tải nội dung | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| /tunnels: mở và hủy form tạo, không ghi dữ liệu | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| /applications: mở và hủy form tạo, không ghi dữ liệu | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| /policies: mở và hủy form tạo, không ghi dữ liệu | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| /dns: mở và hủy form tạo, không ghi dữ liệu | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| /rules: mở và hủy form tạo, không ghi dữ liệu | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| /databases: mở và hủy form tạo, không ghi dữ liệu | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| Pages: mở Git import, chưa deploy | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| Remote Access: mở wizard và chọn phương thức, chưa deploy | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| Publish: form origin và preview hiện diện, chưa deploy | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| Mail: OVERVIEW, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| Mail: ROUTING, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| Mail: SENDING, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| Mail: ACTIVITY, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| Mail: INTEGRATIONS, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| Mail: SETTINGS, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| MCP: Overview, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| MCP: Integrations, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| MCP: Agents, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| MCP: Approvals, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| MCP: Tools, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| MCP: Activity, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: All files, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: Recent, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: Starred, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: Trash, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: Transfers, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: API Access, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › TAB \| R2 Cloud: Storage, chỉ đọc | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › UI \| Settings: theme đổi và giữ sau reload | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| modules.spec.ts › FORM \| Workers: chọn từng template, chưa upload/deploy | BLOCKED | BLOCKED: cần đăng nhập bằng npm run e2e:login; session đã thiếu/hết hạn. |
| public.spec.ts › PUBLIC-01 \| Login: tải trang và đổi ngôn ngữ bằng browser | PASS | Assertions của ca test đã đạt. |
| public.spec.ts › PUBLIC-02 \| Chưa login: màn hình bảo vệ quay về Login | PASS | Assertions của ca test đã đạt. |

## Giới hạn đánh giá

- Xem [ghi nhận và phân loại vấn đề](E2E-FINDINGS.md) để phân biệt lỗi ứng dụng với điều kiện môi trường hoặc kịch bản.
- PASS màn hình/form/tab chỉ xác nhận đúng phạm vi đó; không chứng nhận CRUD/deployment/delivery/remote connection của cả module.
- BLOCKED chưa được kiểm tra, không tính là PASS. Quyền Cloudflare/setup cần xác minh riêng với grant hiện tại.
- Bộ test không tự build hoặc khởi động ứng dụng. Image đang deploy có thể khác source checkout.
- Các ca cần xác minh ngoài browser và phạm vi chưa tự động hóa được liệt kê trong [ma trận kịch bản](../../e2e/README.md).
- Trace, screenshot, HTML report và auth state chỉ lưu local trong thư mục đã gitignore; có thể chứa dữ liệu nhạy cảm. Report Markdown lược thông tin lỗi, dùng artifact local để điều tra.

## Xử lý tiếp

Chưa ghi nhận FAIL trong các ca thực sự đã chạy; không suy ra các ca BLOCKED hoạt động đúng.

Hoàn tất điều kiện của các ca BLOCKED rồi chạy lại theo module. Không tăng phạm vi mutation trên production chỉ để làm báo cáo xanh.

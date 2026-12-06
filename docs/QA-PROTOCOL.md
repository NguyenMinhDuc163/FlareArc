# QA Protocol — FlareArc

Tài liệu này mô tả 3 loại test cần chạy sau mỗi lần deploy hoặc khi người dùng yêu cầu kiểm tra.
Agent đọc file này không cần người dùng nhắc lại quy trình.

## Trước khi chạy

```bash
# 1. Đảm bảo đang trên main và đã pull
git checkout main && git pull origin main

# 2. Session còn hợp lệ không (cookies cho flarearc.ndtech.io.vn)
#    Nếu server vừa restart/redeploy → session bị xóa → phải login lại
E2E_BASE_URL=https://flarearc.ndtech.io.vn npm run e2e:login
# Mở browser riêng → người dùng login thủ công → đóng window → auth lưu vào playwright/.auth/user.json

# 3. Export biến môi trường
export E2E_BASE_URL=https://flarearc.ndtech.io.vn
export E2E_AUTH_STATE=playwright/.auth/user.json
```

---

## Test 1 — Nghiệp vụ (Business/Module)

**Mục đích:** Phát hiện regression sau mỗi thay đổi code.

**Chạy:**
```bash
npx playwright test e2e/modules.spec.ts e2e/public.spec.ts --reporter=list
```

**Tiêu chí pass:**
- Mọi module (Tunnels, DNS, Mail, Workers, Settings, ...) mở được và load nội dung
- Form tạo mở/đóng không submit dữ liệu thật
- Settings: version hiện đúng, theme toggle hoạt động và giữ sau reload
- Publish page: form có input, nút "Run checks" và "Set up connection" hiển thị
- Không có lỗi JS/WASM unhandled trong console

**Skipped cho phép:**
- R2 Cloud: cần bucket được cấu hình sẵn
- Mutations: `E2E_ALLOW_MUTATIONS=false` by default

---

## Test 2 — Onboarding & Guidance Pointer

**Mục đích:** Xác nhận hệ thống onboarding hoạt động đúng và pointer chỉ đúng vị trí.

**Chạy:**
```bash
npx playwright test e2e/onboarding.spec.ts e2e/onboarding-tour.spec.ts --reporter=list
```

**Tiêu chí pass — Chức năng onboarding:**
- Guide launcher (nút "Hướng dẫn") xuất hiện trên các trang có guide
- Help drawer mở được, có search, có manual articles
- Coachmark hiển thị đúng step title/body/counter
- Nút Next luôn enabled với Open/Select steps; disabled khi outcome mode
- Guide resume khi quay lại trang đúng route
- Guide pause/close dọn sạch coachmark và pointer

**Tiêu chí pass — Guidance Pointer (`.fa-guide-pointer`):**
- Pointer xuất hiện khi guide đang active (không phải outcome/pending mode)
- **Button/Tab/Checkbox**: icon hand (`data-kind=button/check/tab/file`)
  - Đặt bên trái target → hand rotate 90° (chỉ sang phải →)
  - Đặt bên phải target → hand rotate -90° (chỉ sang trái ←)
  - Đặt bên trên target → hand rotate 180° (chỉ xuống ↓)
  - Đặt bên dưới target → hand không rotate (chỉ lên ↑) — natural
- **Input/Textarea/Select/TagInput**: icon arrow (`data-kind=input/textarea/tag/select`)
  - Arrow luôn hướng VỀ PHÍA target
- Pointer KHÔNG hiện khi: fallback target, outcome mode, sensitive area
- Pointer tự dọn khi guide đóng/pause/đổi route
- `pointer-events: none` — không block click của người dùng
- Animation: bounce 5px về phía target, 1.15s

**Check thủ công trên UI (không tự động hóa được đầy đủ):**
- Mở một guide bất kỳ, quan sát pointer có chỉ đúng element cần tương tác không
- Trỏ ra ngoài = bug cần fix rotation CSS

---

## Test 3 — Responsive & Chất lượng ngôn ngữ

**Mục đích:** Phát hiện layout bị vỡ trên mobile và copy tiếng Việt chưa chuyên nghiệp.

### 3a — Responsive

**Chạy:**
```bash
npx playwright test e2e/mobile.spec.ts --reporter=list
```

**Tiêu chí pass:**
- MOB-N01: Mobile menu (hamburger) mở/đóng được — `data-open="true/false"` đúng
- MOB-N02: Nav links height ≥ 40px (Math.round để tránh fractional pixels)
- Mọi trang chính không có horizontal overflow (scrollWidth ≤ innerWidth)
- Form, table, panel không bị cắt nội dung quan trọng
- Topbar: 3 element (hamburger, brand, HelpLauncher) không đè lên nhau

**Lỗi thường gặp:**
- `width: 100%` trên button trong flex container → đè lên element khác
- CSS scoped cho sidebar nhưng vô tình áp lên topbar

### 3b — Chất lượng copy tiếng Việt

**Không có automated test** — cần review thủ công hoặc AI audit.

**Tiêu chí:**
- **Chuyên nghiệp, không trẻ con**: Không dùng "bô bã", không viết kiểu kể chuyện, không word-by-word dịch
- **Súc tích**: Mỗi chuỗi làm đúng 1 việc, không rườm rà
- **Thuật ngữ nhất quán**:
  - "Triển khai" thay cho "host/deploy" khi dịch
  - "Xác thực" thay cho "đăng nhập" khi nói về OAuth
  - "Token" giữ nguyên tiếng Anh (không dịch)
  - "Tunnel/Access/Worker" giữ nguyên tiếng Anh
- **Ví dụ cần sửa** (đã fix, dùng làm mẫu):
  - ❌ `"Mã nguồn mở, tự host được"` → ✅ `"Mã nguồn mở · Tự triển khai"`
  - ❌ `"Đăng nhập qua Cloudflare OAuth"` → ✅ `"Xác thực OAuth 2.0"`
  - ❌ `"Quyền của bạn, bạn kiểm soát."` → ✅ `"Bạn ủy quyền. Máy chủ lưu giữ. Bạn thu hồi."`

**Files cần review:**
```
src/i18n/locales/vi/login.rs      ← landing page, public facing
src/i18n/locales/vi/settings.rs   ← settings page
src/i18n/locales/vi/onboarding.rs ← guide UI text
src/i18n/locales/vi/common.rs     ← shared UI strings
```

---

## Lệnh tổng hợp — chạy cả 3 loại cùng lúc

```bash
export E2E_BASE_URL=https://flarearc.ndtech.io.vn
export E2E_AUTH_STATE=playwright/.auth/user.json
npx playwright test e2e/modules.spec.ts e2e/public.spec.ts e2e/mobile.spec.ts e2e/onboarding.spec.ts --reporter=list
```

## Sau khi sửa bug

1. `cargo check --lib` — 0 errors
2. Commit trên branch riêng (không push thẳng lên `main` nếu có rủi ro)
3. Merge vào `main` → CI build Docker image mới (~15-20 phút)
4. Sau khi CI xong, login lại (session bị xóa khi container restart) và chạy lại tests

---

*Cập nhật lần cuối: sau khi implement Guidance Pointer + fix mobile topbar layout bug*

# QA Protocol — FlareArc

Tài liệu này mô tả 3 loại test cần chạy sau mỗi lần deploy hoặc khi người dùng yêu cầu kiểm tra.
Agent đọc file này không cần người dùng nhắc lại quy trình.

---

## Trước khi chạy

```bash
# 1. Đảm bảo đang trên main và đã pull
git checkout main && git pull origin main

# 2. Session còn hợp lệ không (cookies cho flarearc.ndtech.io.vn)
#    Nếu server vừa restart/redeploy → session bị xóa → phải login lại
#    Script tự kiểm tra session; nếu còn hợp lệ sẽ exit ngay
E2E_BASE_URL=https://flarearc.ndtech.io.vn npm run e2e:login
# → Mở browser riêng → người dùng login thủ công → đóng window → auth lưu vào playwright/.auth/user.json

# 3. Export biến môi trường
export E2E_BASE_URL=https://flarearc.ndtech.io.vn
export E2E_AUTH_STATE=playwright/.auth/user.json
```

> **Lưu ý Cloudflare DDoS protection:**
> Nếu Cloudflare Bot Management đang bật, headless browser bị chặn (trả 403 + "Just a moment...").
> Yêu cầu người dùng tắt rule hoặc whitelist IP test trước khi chạy E2E.

---

## Test 1 — Nghiệp vụ (Business/Module)

**Mục đích:** Phát hiện regression sau mỗi thay đổi code.

```bash
npx playwright test e2e/modules.spec.ts e2e/public.spec.ts --reporter=list
```

**Tiêu chí pass:**
- 16 modules load OK: Tunnels, DNS, Mail, Workers, Settings, R2 Cloud, Databases, ...
- Form tạo mở/đóng không submit dữ liệu thật (Tunnels, Applications, Policies, DNS, Rules, Databases)
- Pages: Git import form hiện đúng
- Remote Access: wizard mở, chọn được phương thức
- Publish: form input + nút "Run checks" + nút **"Set up connection"** (không phải "Deploy")
- Mail tabs: 6 tabs (OVERVIEW → SETTINGS) load không lỗi
- MCP tabs: 6 tabs load không lỗi
- Settings: version khớp giữa `about-meta` và `rail__version`, theme toggle đổi và giữ sau reload
- Workers: 13 templates load, session không bị mất sau lỗi quyền resource
- Không có lỗi JS/WASM unhandled

**Skipped có thể chấp nhận:**
| Test | Lý do skip | Cách fix |
|---|---|---|
| R2 Cloud (9 cases) | Thiếu scope `account-api-tokens.write` | Xem mục "R2 Cloud permission flow" bên dưới |
| Mutations | `E2E_ALLOW_MUTATIONS=false` by default | Chủ đích, không cần fix |

---

## Test 2 — Onboarding & Guidance Pointer

```bash
npx playwright test e2e/onboarding.spec.ts --reporter=list
```

**Tiêu chí pass (27/36 tests — 9 OB-S01/02/03 skip có chủ đích):**
- Settings: Guide button, Guidance preferences toggle, Reset button hoạt động
- Workers readiness: "Set up workers.dev" CTA đúng URL
- R2 readiness: "Enable R2 Cloud" CTA đúng, transfer permission CTA không nhầm API key
- Access readiness: "Open Cloudflare Zero Trust" CTA đúng URL
- Overview: invite panel hiện, task buttons có label đúng, dismiss hoạt động
- Guide button hiện ở Tunnels, Workers, R2 Cloud, Databases
- Language tests (EN/VI): không hiện raw key
- Service isolation: SSH không ép Zero Trust, Workers không ép R2

**Tests được skip có chủ đích:**
| Test | Lý do | Khi nào test lại |
|---|---|---|
| OB-S01: "Workspace setup" section hiện trong Settings | Component `WorkspaceSetup()` chưa được tích hợp vào Settings page | Khi owner thêm `<crate::onboarding::readiness::WorkspaceSetup/>` vào settings.rs |
| OB-S02: Liệt kê 7 mục readiness | Phụ thuộc OB-S01 | Như trên |
| OB-S03: Nút Details/Check again | Phụ thuộc OB-S01 | Như trên |

**Guidance Pointer — kiểm tra thủ công:**
- Mở guide bất kỳ, quan sát `.fa-guide-pointer`:
  - **Button/tab/checkbox/file**: hand icon, bounce hướng vào target
    - Pointer bên trái target → hand xoay 90° (→)
    - Pointer bên phải → hand xoay -90° (←)
    - Pointer bên trên → hand xoay 180° (↓)
    - Pointer bên dưới → hand không xoay (↑)
  - **Input/textarea/select/tag**: arrow icon, chỉ hướng về target
  - Pointer KHÔNG hiện: outcome/pending mode, fallback target, sensitive area
  - Pointer biến mất khi guide đóng/pause/đổi route

---

## Test 3 — Responsive & Ngôn ngữ

### 3a — Responsive (mobile 390px)

```bash
npx playwright test e2e/mobile.spec.ts --reporter=list
```

**Tiêu chí pass:**
- MOB-N01: Mobile hamburger menu mở/đóng — click scrim tại x>320 (rail chiếm 0–320px)
- MOB-N02: Nav links height ≥ 40px — đo sau 400ms (đợi CSS transition 200ms hoàn tất)
- MOB-O01: 13 pages không có horizontal overflow ở 390px
- MOB-I01–I08: Settings, Tunnels, Workers, R2, SSH, page-head, D1, Mail usable on mobile
- MOB-G01: Coachmark không vượt viewport trên mobile
- MOB-T01: Overview stat grid 2 cột ở 768px

**Lỗi phổ biến cần kiểm tra:**
- `width: 100%` trên button trong flex container → đè lên element khác (xảy ra với `.fa-onboarding-launcher` trong topbar)
- CSS selector `html:not(:lang(en))` → Chromium apply kể cả khi `lang="en"` → dùng `html:lang(vi)` thay thế

### 3b — Chất lượng copy tiếng Việt

**Thuật ngữ chuẩn:**
- "Xác thực OAuth 2.0" (không phải "Đăng nhập qua OAuth")
- "Mã nguồn mở · Tự triển khai" (không phải "tự host được")
- "Bạn ủy quyền. Máy chủ lưu giữ. Bạn thu hồi." (không phải dịch word-by-word)
- Token/Tunnel/Access/Worker giữ nguyên tiếng Anh

**Files cần review:**
```
src/i18n/locales/vi/login.rs      ← landing page (public facing — quan trọng nhất)
src/i18n/locales/vi/settings.rs
src/i18n/locales/vi/onboarding.rs
src/i18n/locales/vi/common.rs
```

---

## R2 Cloud permission flow

R2 file browser cần scope `account-api-tokens.write` (optional scope, không có trong login thường).

**Dấu hiệu thiếu scope:** R2 Cloud page hiện banner "Transfer permission needed" với nút "Reconnect Cloudflare".

**Cách grant:**
1. Vào R2 Cloud (`/drive`) → nhấn **"Reconnect Cloudflare"**
2. Hoặc: truy cập trực tiếp `https://flarearc.ndtech.io.vn/auth/login?access=r2`
3. Cloudflare consent screen → Allow
4. R2 file browser hoạt động

**Sau khi grant, test R2:**
```bash
npx playwright test e2e/modules.spec.ts --grep "R2" --reporter=list
# Expected: 9 tests pass (không còn skip)
```

---

## Lệnh tổng hợp

```bash
export E2E_BASE_URL=https://flarearc.ndtech.io.vn
export E2E_AUTH_STATE=playwright/.auth/user.json
npx playwright test e2e/modules.spec.ts e2e/public.spec.ts e2e/mobile.spec.ts e2e/onboarding.spec.ts --reporter=list
```

**Kết quả baseline hiện tại (sau deploy `873ca9d`):**
- Plan 1: ~52 passed, 9 skipped (R2 scope)
- Plan 2: 24 passed, 1 skipped/fail (MOB-N02 — pending CSS deploy) → pass sau deploy
- Plan 3: 27 passed, 9 skipped (OB-S01/02/03 — WorkspaceSetup chưa tích hợp)

---

## Sau khi sửa bug

1. `cargo check --lib` — 0 errors
2. Commit → push lên `main` trực tiếp hoặc qua branch
3. CI build Docker image (~15–20 phút)
4. Login lại (session mất khi container restart): `npm run e2e:login`
5. Nếu thay đổi optional OAuth scopes → user cần disconnect + reconnect trên app
6. Chạy lại test plan liên quan

---

## Bugs đã tìm thấy trong session này (ghi nhớ cho tương lai)

| Bug | Root cause | Fix |
|---|---|---|
| MOB-N01: Scrim click timeout | Playwright click tại center viewport (x=195) nhưng rail chiếm 0–320px | `scrim.click({ position: { x:360, y:400 } })` |
| MOB-N02: Nav height 24px | `html:not(:lang(en))` apply cả khi `lang=en` trong Chromium | Đổi thành `html:lang(vi)` |
| Settings nav link not found | Settings link chuyển vào `rail__foot`, không còn trong `.nav` | `openModule()` dùng `.rail a[href]` thay vì `.rail .nav a[href]` |
| Settings theme test fail | `.rail__foot-row button[aria-label]` không còn tồn tại | Dùng `[aria-labelledby="st-appearance"] button.btn--secondary` |
| Publish test fail | Button text "Deploy" đã đổi thành "Set up connection" | Cập nhật test selector |
| R2 Cloud "Retry" only | Thiếu reconnect link khi `account-api-tokens.write` scope missing | Thêm inline notice + `/auth/login?access=r2` button |
| Mobile topbar blocked | `.fa-onboarding-launcher { width:100% }` áp lên cả topbar | Scope thành `.rail__foot .fa-onboarding-launcher` |

*Cập nhật: session QA full sau deploy bản thay đổi kiến trúc env*

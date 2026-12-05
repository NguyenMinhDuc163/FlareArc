# Build và chạy FlareArc

## Cài công cụ (một lần)

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sudo apt-get install -y binaryen   # cung cấp wasm-opt
npm ci
```

## Build

```bash
npm run build:assets            # Tailwind, xterm.js, font
cargo leptos build --release    # server + WASM
```

## Chạy

```bash
./target/release/flarearc
```

Chạy trong thư mục dự án: app đọc `.env` ở thư mục hiện tại (cổng lấy từ `LEPTOS_SITE_ADDR`, hiện là 3333).

Mở https://flarearc.ndtech.io.vn/login (tunnel trỏ tới `http://127.0.0.1:3333`) hoặc http://127.0.0.1:3333/login.

Chạy nền và xem log:

```bash
nohup ./target/release/flarearc > flarearc.log 2>&1 &
tail -f flarearc.log
```

Dừng:

```bash
pkill -f target/release/flarearc
```

## Chạy dev (hot reload)

```bash
npm run watch:css &
cargo leptos watch
```

## Test

```bash
cargo test --locked --no-default-features --features ssr
cargo fmt --all
```

## Docker (chạy image từ Docker Hub)

```bash
docker compose pull && docker compose up -d
docker compose logs -f
docker compose down
```

Cổng `3334`. Compose dùng `nguyenduc1603/flarearc:latest`.

## Build và push image (GitHub Actions)

Version phát hành được cấu hình tại một chỗ: file [`VERSION`](../VERSION) ở thư mục gốc. Tự tăng giá trị trong file này trước mỗi bản phát hành, ví dụ `1.0.0` → `1.0.1`. Không thêm tiền tố `v`; có thể dùng prerelease như `1.1.0-rc.1`. Không cần đổi `Cargo.toml` hay cấu hình Compose.

Workflow `.github/workflows/ci.yml` đọc và kiểm tra file này thành biến `FLAREARC_VERSION`. Ví dụ `VERSION` là `1.0.1`, cùng một image build được push với đúng hai tag:

- `nguyenduc1603/flarearc:1.0.1`
- `nguyenduc1603/flarearc:latest`

Sidebar và Settings cùng hiển thị `v1.0.1`; OCI label `org.opencontainers.image.version` là `1.0.1`. Version được nhúng lúc biên dịch vào cả server và WASM; đổi `.env` hoặc runtime environment không thay version của image đã build. File `/app/VERSION` cũng được đóng gói trong image để đối chiếu. Build local và Docker từ source dùng cùng file `VERSION`.

CI chạy khi push `main` (bỏ qua thay đổi chỉ có file `.md`), push tag `v*`, hoặc chạy tay ở Actions → ci → Run workflow. Bật/tắt build/test bằng các switch sẵn có ở đầu workflow. Nếu tạo Git tag, tên tag phải khớp file `VERSION`, ví dụ `v1.0.1`; workflow từ chối tag không khớp thay vì phát hành version khác UI. Version không tự tăng; mỗi build phát hành dùng giá trị anh đã đặt trong file.

Cần secret `DOCKERHUB_USERNAME` và `DOCKERHUB_TOKEN` trong Settings → Secrets and variables → Actions.

```bash
git add -A && git commit -m "..." && git push origin main
```

Cập nhật bản mới trên máy chạy:

```bash
docker compose pull && docker compose up -d
```

Job `image` build Rust ngay trên runner (có cache, lần sau chỉ biên dịch phần thay đổi) rồi đóng gói bằng `Dockerfile.ci`. `Dockerfile` là bản tự build từ source, dùng khi muốn build image ở máy.

## GitHub Release

Workflow `.github/workflows/release.yml` tự chạy khi push tag dạng `v*`. Workflow kiểm tra tên tag khớp `v` + nội dung file `VERSION`, rồi tạo GitHub Release, file `linux-amd64.tar.gz` và checksum SHA-256; tag có hậu tố như `v0.1.0-rc.1` được đánh dấu prerelease.

```bash
# Với VERSION đang là 1.0.0
git tag v1.0.0
git push origin v1.0.0
```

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

## CI: version, Docker và GitHub Release

Chỉ cấu hình tại khối `env:` đầu [`.github/workflows/ci.yml`](../.github/workflows/ci.yml):

```yaml
env:
  FLAREARC_VERSION: "1.0.0"       # Anh tự đặt và sửa khi muốn phát hành version khác.
  CI_BUILD_ENABLED: "true"       # Build/push Docker image.
  CI_TEST_ENABLED: "false"       # Format, unit test và kiểm tra WASM.
  CI_RELEASE_ENABLED: "false"    # Đổi thành true để đăng GitHub Release.
```

**Version không tự tăng.** Muốn phát hành `1.0.1`, sửa tay `FLAREARC_VERSION: "1.0.1"` ngay trong `ci.yml`. Không còn file `VERSION` làm cấu hình, không đọc version từ `Cargo.toml`, không có workflow release riêng và không cần tạo/push Git tag trước.

CI chạy khi push `main` hoặc chạy tay ở Actions → ci → Run workflow. Pull request chỉ chạy kiểm tra nếu bật test; không publish image/release. Các switch hoạt động độc lập:

| Build | Release | Kết quả |
| --- | --- | --- |
| true | false | Docker image `:<version>` và `:latest` |
| true | true | Hai tag Docker và GitHub Release; dùng chung một lần build SSR/WASM |
| false | true | Build và đăng GitHub Release; không đăng nhập Docker Hub |
| false | false | Bỏ qua build/publish; test vẫn chạy nếu được bật |

Nếu bật test, test lỗi sẽ chặn publish. Test tắt không làm job publish bị skip nhầm.

Ví dụ version `1.0.1`:

- Docker: `nguyenduc1603/flarearc:1.0.1` và `nguyenduc1603/flarearc:latest`.
- Sidebar/Settings: `v1.0.1`; version được nhúng lúc biên dịch vào cả server và WASM qua `FLAREARC_VERSION`.
- OCI label `org.opencontainers.image.version`: `1.0.1`.
- Khi `CI_RELEASE_ENABLED: "true"`: GitHub Release `v1.0.1`, file `flarearc-v1.0.1-linux-amd64.tar.gz` và checksum SHA-256, cùng commit/cùng artifact với image.

CI tự tạo tag release tại commit đang build. Version prerelease như `1.1.0-rc.1` được đánh dấu prerelease. Chạy lại đúng commit có thể cập nhật assets của release đó; nếu tag đã thuộc commit khác, CI dừng và yêu cầu anh chọn version khác trong `ci.yml`, không tự tăng hoặc chuyển tag.

Docker Hub cần hai secret `DOCKERHUB_USERNAME`, `DOCKERHUB_TOKEN` khi bật build image. GitHub Release dùng `GITHUB_TOKEN` sẵn có với `contents: write` trong job publish; không cần PAT mới. Workflow mặc định giữ release ở `false` để anh chủ động bật.

Compose vẫn dùng `latest`. Sau CI cập nhật image:

```bash
docker compose pull && docker compose up -d
```

File `/app/VERSION` trong image và `VERSION` trong release archive chỉ là thông tin được sinh từ biến CI, không phải nơi cấu hình. Đổi runtime `.env` không đổi version đã nhúng trong binary/WASM.

Build local với version tự đặt:

```bash
FLAREARC_VERSION=1.0.1 cargo leptos build --release
# Hoặc Docker từ source:
docker build --build-arg FLAREARC_VERSION=1.0.1 -t flarearc:1.0.1 .
```

Nếu không truyền version khi build local, UI hiển thị `dev`; không lấy số `0.1.0` trong Cargo làm version phát hành.

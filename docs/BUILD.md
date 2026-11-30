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

Cổng `3334`. Compose lấy `nguyenduc1603/flarearc:1.0.0`.

## Build và push image (GitHub Actions)

Workflow `.github/workflows/ci.yml` (job `test` rồi job `image`) tự chạy khi push lên `main` (bỏ qua thay đổi chỉ có file `.md`) và khi push tag `v*`. Mỗi lần push `:latest` và `:sha-<commit>`; tag `v*` thêm `:<tag>`. Chạy tay: tab Actions → ci → Run workflow.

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

Workflow `.github/workflows/release.yml` tự chạy khi push tag dạng `v*`. Workflow dùng tên tag làm version, tạo GitHub Release, file `linux-amd64.tar.gz` và checksum SHA-256; tag có hậu tố như `v0.1.0-rc.1` được đánh dấu prerelease.

```bash
git tag v0.1.0
git push origin v0.1.0
```

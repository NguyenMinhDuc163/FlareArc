# Build và chạy FlareArc

[Cấu hình OAuth](README.vi.md) · [Vận hành Docker](RUNBOOK.md) · [Tính năng](FEATURES.md)

## Công cụ và dependencies

Dùng Rust stable, Node.js 22/npm và các thư viện hệ thống theo [Dockerfile](../Dockerfile). CI pin cargo-leptos tại `CARGO_LEPTOS_VERSION` trong [ci.yml](../.github/workflows/ci.yml); khi cập nhật toolchain, giữ local/CI/Docker nhất quán.

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --version 0.3.12 --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked
sudo apt-get install -y binaryen
npm ci
```

Version wasm-bindgen-cli phải khớp dependency trong [Cargo.lock](../Cargo.lock). Node chỉ dùng tạo assets, không cần Node server trong production.

## Build source và chạy native

Tạo `.env` từ mẫu khi setup lần đầu và điền OAuth theo [setup guide](README.vi.md). Production cần public HTTPS origin/callback; native HTTP loopback chỉ dùng để phát triển.

```bash
npm run build:assets
FLAREARC_VERSION=1.0.1 cargo leptos build --release
./target/release/flarearc
```

Asset pipeline tạo Tailwind CSS, font, terminal xterm.js, D1 CodeMirror và Workers Studio/Monaco. Không bỏ qua bước assets khi thay JS/editor hoặc cài checkout mới. `cargo leptos` tạo server SSR cùng browser WASM và site assets; deploy chúng từ **cùng một build**.

Binary đọc `.env` từ working directory. Native dùng `LEPTOS_SITE_ROOT=target/site`; địa chỉ lấy từ `LEPTOS_SITE_ADDR` (mẫu là `0.0.0.0:8080`). Để dùng cổng local 3333, cấu hình `127.0.0.1:3333` và điều chỉnh reverse proxy/tunnel, origin/callback nếu cần. Không dùng hostname của một instance khác để kiểm tra local.

GitHub Release Linux AMD64 chứa binary, `target/site`, hash, version và mẫu cấu hình. Giải nén giữ nguyên cấu trúc, cấu hình `.env` rồi chạy binary từ thư mục đó; môi trường host cần thư viện runtime phù hợp.

## Dev

Chạy assets một lần trước, sau đó mở hai terminal:

```bash
npm run watch:css
```

```bash
cargo leptos watch
```

CSS watch không bundle lại JavaScript. Sau khi sửa editor/terminal JS hoặc dependencies, chạy lại `npm run build:assets` hoặc script bundle tương ứng trong [package.json](../package.json). Live reload dùng kết nối riêng; truy cập local hoặc cấu hình proxy cho dev thay vì dùng cấu hình production.

## Kiểm tra khi phát triển

Các lệnh dưới đây dành cho người chủ động kiểm tra source; unit test và WASM check có phát sinh biên dịch:

```bash
cargo fmt --all -- --check
cargo test --locked --no-default-features --features ssr
cargo check --locked --target wasm32-unknown-unknown --no-default-features --features hydrate
npm run test:worker
```

`test:worker` kiểm tra D1 Gateway bằng Node. CI test switch hiện chạy format, server unit tests và WASM check; không tự chạy browser/E2E hay thay thế kiểm tra Cloudflare account thực tế.

## Docker

```bash
docker compose pull
docker compose up -d
docker compose logs -f flarearc
```

[Compose](../docker-compose.yml) dùng `nguyenduc1603/flarearc:latest`, host `3334` → container `8080`, site root `/app/site`. Xem [runbook](RUNBOOK.md) để cập nhật/rollback, quản lý `.env`, HTTPS và kiểm tra sau deploy.

## CI: version, Docker và GitHub Release

Chỉ cấu hình tại khối `env:` đầu [`.github/workflows/ci.yml`](../.github/workflows/ci.yml):

```yaml
env:
  FLAREARC_VERSION: "1.0.0"
  CI_BUILD_ENABLED: "true"
  CI_TEST_ENABLED: "false"
  CI_RELEASE_ENABLED: "false"
```

**Version không tự tăng.** Muốn phát hành `1.0.1`, sửa tay `FLAREARC_VERSION: "1.0.1"` ngay trong `ci.yml`. Không còn file `VERSION` làm cấu hình, không đọc version từ `Cargo.toml`, không có workflow release riêng và không cần tạo/push Git tag trước.

CI chạy khi push `main` hoặc chạy tay ở Actions → ci → Run workflow. Push chỉ thay Markdown bị `paths-ignore` bỏ qua. Pull request chỉ chạy kiểm tra nếu bật test; không publish image/release. Các switch hoạt động độc lập:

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
docker build --build-arg FLAREARC_VERSION=1.0.1 -t flarearc:1.0.1 .
```

Nếu không truyền version khi build local, UI hiển thị `dev`; không lấy số `0.1.0` trong Cargo làm version phát hành.

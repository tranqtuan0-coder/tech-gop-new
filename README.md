tech-gop-app

Ứng dụng Rust full-stack dùng **Leptos 0.8 + Axum + SQLx + PostgreSQL (Neon)**. Hai phân hệ chạy trong cùng một server, cùng một Router, cùng một database và cùng một hệ thống đăng nhập.

## Phân hệ

- **Bảo trì:** dashboard, thiết bị, kế hoạch năm/tháng, lịch sử, nhập/xuất và quản trị tài khoản.
- **Sự kiện:** lịch tiệc theo tuần, chi tiết sự kiện, lưu/xem PDF gốc, mô phỏng sân khấu, quét mail POP3 và đồng bộ BANQUET từ Google Sheets.

## Đăng nhập và phân quyền

- Một bảng `users`, một bảng `sessions`, cookie `md_session` và cơ chế xác thực của Maintenance Dashboard.
- Vai trò chung: `ADMIN`, `EDITOR`, `VIEWER`. Event Visual dùng chung tài khoản; thao tác quản trị Event Visual yêu cầu `ADMIN`.
- Khi database chưa có người dùng, server tạo tài khoản ADMIN đầu tiên từ `ADMIN_USERNAME` và `ADMIN_PASSWORD`. Mật khẩu phải đáp ứng chính sách tối thiểu 10 ký tự và các quy tắc trong mã nguồn.
- Đổi mật khẩu tạm theo luồng của phân hệ Bảo trì trước khi truy cập chức năng nghiệp vụ.

## Cấu trúc URL

| URL | Nội dung |
|---|---|
| `/` | Trang chủ — bảng điều khiển (thẻ/ô sửa ở `src/home/config.rs`) |
| `/login` | Đăng nhập chung |
| `/dashboard` | Tổng quan bảo trì |
| `/equipment` | Thiết bị |
| `/maintenance/annual` | Kế hoạch bảo trì năm |
| `/maintenance/monthly` | Lịch bảo trì tháng |
| `/maintenance/history` | Lịch sử bảo trì |
| `/settings` | Quản trị tài khoản chung |
| `/events` | Lịch sự kiện |
| `/events/:id` | Chi tiết sự kiện |
| `/events/:id/stage` | Mô phỏng sân khấu |
| `/events/banquet` | Lịch BANQUET |
| `/events/admin` | Quản trị quét mail |

## Chạy cục bộ

Yêu cầu: Rust nightly (theo `rust-toolchain.toml`), target `wasm32-unknown-unknown`, `cargo-leptos` 0.3.12.

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --version 0.3.12
cp .env.example .env
# Điền DATABASE_URL, ADMIN_USERNAME, ADMIN_PASSWORD.
cargo leptos watch
```

Khi khởi động, ứng dụng tự chạy các migration trong `migrations/`. Migration `0008_event_visual.sql` chỉ tạo các bảng nghiệp vụ Event Visual; không tạo bảng tài khoản/phiên đăng nhập thứ hai.

## Đồng bộ code về máy

Dùng khi có bản code mới trên GitHub và muốn xem trên máy mình. Chọn **một** trong ba cách.

### Trước khi kéo code

1. Nếu bạn có sửa gì trên máy mà chưa commit, hãy commit hoặc gửi cho nhóm trước.
2. Không chắc thì nhắn bot trong nhóm Code Together, đừng kéo vội.

### Cách 1 — GitHub Desktop

1. Mở GitHub Desktop, chọn repo `tech-gop-new`.
2. Bấm **Fetch origin**.
3. Nếu nút đổi thành **Pull origin** thì bấm tiếp.

### Cách 2 — VS Code

1. Mở thư mục repo bằng VS Code.
2. Góc dưới bên trái (cạnh tên nhánh `main`) bấm **Sync Changes**.
3. Hoặc mở Source Control (Ctrl+Shift+G), bấm `…` rồi chọn **Pull**.

### Cách 3 — dòng lệnh

1. Mở terminal, `cd` vào thư mục repo.
2. Chạy `git pull`.

### Chạy lại app

1. Nếu `cargo leptos watch` đang chạy, nó tự build lại. Đợi dòng "listening on" rồi tải lại trình duyệt.
2. Nếu báo lỗi hoặc chưa chạy: bấm Ctrl+C rồi chạy lại `cargo leptos watch`.
3. Mở `http://127.0.0.1:3000`.

### Khi bị báo xung đột

1. Nếu thấy chữ "conflict", "would be overwritten" hoặc "diverged" thì dừng lại.
2. **Không xoá file, không bấm Discard.**
3. Chụp màn hình rồi gửi vào nhóm Code Together.

## Neon + Render

**Khuyến nghị tạo database Neon mới, trống, dành riêng cho bản hợp nhất.** Hai dự án gốc có lịch sử SQLx migration và bảng `users/sessions` khác cấu trúc. Không trỏ bản hợp nhất vào database Event Visual cũ hoặc database đang có migration history chưa đối chiếu; làm vậy có thể gây xung đột migration. Dữ liệu cũ cần được sao lưu và chuyển riêng sau khi đối chiếu schema.

1. Tạo PostgreSQL project/database mới trên Neon và lấy connection string từ mục **Connect**.
2. Tạo một Web Service trên Render từ repository này, runtime Docker.
3. Render đọc `render.yaml`. Đặt `DATABASE_URL`, `ADMIN_USERNAME`, `ADMIN_PASSWORD` trong Environment.
4. Nếu dùng quét mail, điền `MAIL_HOST`, `MAIL_PORT`, `MAIL_TLS`, `MAIL_USER`, `MAIL_PASSWORD`.
5. Nếu dùng đồng bộ BANQUET, điền `GOOGLE_SHEET_ID`, `GOOGLE_SHEET_RANGE`, `GOOGLE_SA_KEY_JSON`.
6. Đặt `COOKIE_SECURE=true` trên Render HTTPS.

**Bảo mật:** không commit `.env`, không đưa Google Service Account JSON/private key vào frontend, không gửi `DATABASE_URL` hoặc mật khẩu mail cho người khác. `GOOGLE_SA_KEY_JSON` chỉ được cấu hình trong biến môi trường backend của Render.

## Kiểm thử

```bash
cargo test --features ssr
cargo leptos build --release
```

Kiểm thử tích hợp cần Neon/PostgreSQL và các biến môi trường tương ứng. Các chức năng POP3 và Google Sheets cần máy chủ mail/Google Service Account hợp lệ để kiểm thử đầu-cuối.

## Trạng thái xác minh của gói mã nguồn

Mã nguồn đã được ghép ở cấp cấu trúc, routes, server modules, schema migration và cấu hình triển khai. Môi trường tạo gói hiện tại không có `rustc`/`cargo`, vì vậy **chưa thể xác nhận biên dịch hoặc chạy test Rust** tại đây. Cần chạy hai lệnh trong mục Kiểm thử hoặc build Docker trên Render trước khi đưa vào vận hành.

## Nhật ký thay đổi giao diện

Mỗi lần đẩy code thêm một dòng ở **trên cùng** của bảng.

| Ngày | Task | Màn | Thay đổi nhìn thấy | File chính | Cách kiểm nhanh |
|---|---|---|---|---|---|
| 2026-12-06 | TASK-090 | http://127.0.0.1:3000/ | Trang chủ mới kiểu bảng điều khiển tối: thanh trên, menu, 4 thẻ số, 6 ô "Sắp có", thanh đáy; đăng nhập xong vào trang chủ; menu trái phần Bảo trì có "Trang chủ" | `src/home/*`, `src/app.rs`, `src/components/nav.rs` | Đăng nhập → thấy trang chủ; so 4 số với trang `/dashboard`; thu nhỏ cửa sổ → xếp 1 cột |

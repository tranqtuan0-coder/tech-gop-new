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
| `/settings` | Quản trị tài khoản chung, nhật ký, nguồn Google Sheet (tab cuối, chỉ ADMIN) |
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

## Cách đổi giao diện

Phần này dành cho việc tự sửa chữ, màu, thứ tự thẻ… trên máy mình. Trước khi sửa, hãy **kéo code mới về** (xem [Đồng bộ code về máy](#đồng-bộ-code-về-máy)) và báo nhóm để bot không sửa cùng file lúc đó.

Mẹo tìm nhanh: trong VS Code bấm **Ctrl+P** gõ tên file để mở; trong file bấm **Ctrl+F** gõ tên (vd `APP_NAME`). Số dòng ghi bên dưới chỉ để tham khảo, có thể lệch khi code đổi.

### Giao diện hiện tại

- **Một thanh tiêu đề chung** (nền tối) ở mọi trang sau khi đăng nhập: logo, tên app, giờ (chỉ hiện trên màn hình rộng), tên người dùng (bấm vào để mở Cài đặt), Đăng xuất. **Không còn hiển thị "Kỳ" và ô chọn năm ở thanh này**: năm mặc định là năm hiện tại; trang nào cần đổi năm có ô chọn "Năm" riêng (xem mục 8). Code: `src/components/app_header.rs`.
- **Menu chính**: TRANG CHỦ · BẢO TRÌ · LỊCH · BANQUET · QUẢN TRỊ (chỉ quản trị viên). **Menu con** hiện dưới menu chính khi ở BẢO TRÌ (Tổng quan, Thiết bị, Kế hoạch năm, Lịch tháng, Lịch sử, Sửa chữa, Nhập / Xuất) và QUẢN TRỊ (các tab của Cài đặt: Tài khoản của tôi, Người dùng, 3 loại Nhật ký, **Nguồn dữ liệu**, Ứng dụng; chọn tab bằng `?tab=` trên đường dẫn, ví dụ `/settings?tab=sources`). Chữ và thứ tự menu: `src/components/nav.rs`. **Trên điện thoại** (màn hình hẹp hơn 768 px) hai hàng menu này ẩn đi và thay bằng một thanh nằm ngang ở dòng cuối màn hình (mục 8).
- **Trang chủ** `/` nền tối. **Bảo trì, Lịch, Banquet, Quản trị** nền **trắng ấm** `#faf7f2`.
- Màu phần Bảo trì: bảng `.theme-warm` trong `style/tailwind.css`. Màu phần Sự kiện: biến `--bg`, `--text`… trong `public/event-visual.css` (khối "giao diện sáng").
- Trang Đăng nhập / Đổi mật khẩu giữ nền tối, không có thanh tiêu đề.

### Bảng tra nhanh

Muốn đổi gì thì tìm dòng tương ứng: mở file (VS Code **Ctrl+P** gõ tên file), bấm **Ctrl+F** dán đoạn ở cột "Tìm đoạn này", sửa theo cột "Sửa thành", lưu (Ctrl+S) rồi xem lại ở `http://127.0.0.1:3000`. Số dòng chỉ để tham khảo.

**Cách đọc tên lớp màu (Tailwind).** Màu, nền và cỡ chữ được viết bằng các "lớp" trong `class="…"`:
- `text-…` = màu chữ, `bg-…` = màu nền, `border-…` = màu viền, `stroke-…` / `fill-…` = màu nét / màu tô của hình vẽ.
- Tên màu + độ đậm: `text-cyan-300` = chữ **xanh ngọc** độ đậm 300. Số càng nhỏ càng nhạt (50, 100 … 900, 950). Màu hay dùng: `slate` (xám xanh), `white`, `cyan` (xanh ngọc), `sky` (xanh trời), `blue`, `emerald` (xanh lá), `orange` (cam), `amber` (vàng cam), `rose` (đỏ hồng), `violet` (tím).
- `/60` ở cuối = độ đậm 60% (trong suốt 40%). Vd `bg-slate-900/60`.
Trong phần Bảo trì (nền sáng), tên màu trong code vẫn là tên cũ của giao diện tối; màu thật xem bảng `.theme-warm` trong `style/tailwind.css`.
- `bg-[#0a0f1c]` = nền theo **mã màu hex** tự chọn (`#` + 6 ký tự). Chọn mã ở trang tìm "color picker" bất kỳ.
- Bảng màu đầy đủ: https://tailwindcss.com/docs/colors
- Cỡ chữ: `text-[11px]`, `text-xs`, `text-sm`, `text-base`, `text-xl`, `text-3xl` (to dần). `uppercase` = chữ IN HOA, `tracking-[0.2em]` / `tracking-widest` = giãn chữ, `font-semibold` = chữ đậm.

#### A. Nền

| Muốn đổi gì | Mở file (dòng) | Tìm đoạn này (Ctrl+F) | Sửa thành (ví dụ) | Ảnh hưởng tới đâu |
|---|---|---|---|---|
| Màu nền toàn trang chủ | `src/home/mod.rs` (39) | `bg-[#0a0f1c] text-slate-100` | `bg-[#0b1530] text-slate-100` | Chỉ trang chủ `/` |
| Màu nền các trang Bảo trì | `src/components/layout.rs` (23) | `min-h-screen bg-[#faf7f2]` | `min-h-screen bg-[#fffaf0]` | Mọi trang Bảo trì (`/dashboard`, `/equipment`…) |
| Bảng màu sáng phần Bảo trì (thẻ, chữ, viền, màu nhấn) | `style/tailwind.css` (34) | `.theme-warm {` | `--color-slate-900: #fffaf3;` | Mọi trang Bảo trì |
| Màu nền trang Đăng nhập / Đổi mật khẩu | `src/components/auth_shell.rs` (12) | `bg-[#0a0f1c] px-4 py-10` | `bg-[#0b1530] px-4 py-10` | `/login`, `/change-password` |
| Màu nền lót dưới cùng (lúc trang đang tải) | `style/tailwind.css` (12) | `background-color: #0a0f1c;` | `background-color: #0b1530;` | Mọi trang |
| Nền 4 thẻ số trang chủ | `src/home/kpi.rs` (152) | `rounded-xl border border-white/10 bg-slate-900/60 p-4` | đổi `bg-slate-900/60` → `bg-slate-800/70` | 4 thẻ số trang chủ |
| Nền 6 ô (a)…(f) trang chủ | `src/home/widgets.rs` (79) | `flex min-h-64 flex-col rounded-xl` | đổi `bg-slate-900/60` cùng dòng → `bg-slate-800/70` | 6 ô trang chủ |
| Nền thanh tiêu đề chung (logo, tên app, kỳ, menu) | `src/components/app_header.rs` (29) | `shrink-0 bg-[#0a0f1c] text-slate-100` | `shrink-0 bg-[#0b1530] text-slate-100` | Thanh tiêu đề ở **mọi trang** |
| Nền viên trạng thái "HOẠT ĐỘNG •" | `src/components/app_header.rs` (107) | `border-cyan-400/40 bg-cyan-400/5` | `border-sky-400/40 bg-sky-400/5` | Thanh tiêu đề (mọi trang) |
| Nền mục menu chính đang chọn | `src/components/app_header.rs` (151) | `"bg-cyan-400/20 text-white"` | `"bg-orange-400/20 text-white"` | Hàng menu chính (mọi trang) |
| Nền viên so sánh trong thẻ số | `src/home/kpi.rs` (134–135) | `bg-emerald-400/15` / `bg-orange-400/15` | `bg-green-400/15` / `bg-amber-400/15` | 4 thẻ số trang chủ |
| Nền thẻ số trang Tổng quan | `src/components/cards.rs` (15) | `rounded-2xl border border-white/10 bg-slate-900/60 p-5` | `bg-slate-900/60` → `bg-slate-900/90` (màu thật theo `.theme-warm`) | Thẻ số `/dashboard` |
| Nền các trang `/events` (trắng ấm) | `public/event-visual.css` (332–333) | `--bg: #faf7f2;` / `--bg2: #faf7f2;` | `--bg: #fffaf0;` (đổi cả `--bg2` cho khớp) | Lịch, Banquet, Quản trị, chi tiết, sân khấu `/events…` |

#### B. Font chữ

| Muốn đổi gì | Mở file (dòng) | Tìm đoạn này (Ctrl+F) | Sửa thành (ví dụ) | Ảnh hưởng tới đâu |
|---|---|---|---|---|
| Font chung (hiện là font mặc định của máy) | `style/tailwind.css` (16) | `@theme {` | **Thêm** một dòng ngay dưới: `  --font-sans: "Chakra Petch", system-ui, sans-serif;` | Trang chủ, Bảo trì, Đăng nhập |
| Font các trang `/events` | `public/event-visual.css` (14) | `--font: "Chakra Petch"` | `--font: system-ui, sans-serif;` | Chỉ `/events…` |
| Font số (giờ trên thanh trên) | `src/components/app_header.rs` (98) | `font-mono text-slate-400` | bỏ `font-mono` | Đồng hồ (mọi trang) |
| Tên app IN HOA + giãn chữ | `src/components/app_header.rs` (86) | `uppercase tracking-[0.2em] text-cyan-300` | bỏ `uppercase` = chữ thường; `tracking-[0.1em]` = giãn ít hơn | Tên app (mọi trang) |
| Cỡ chữ tên app | `src/components/app_header.rs` (86) | `text-sm font-semibold uppercase` | `text-base font-semibold uppercase` | Tên app (mọi trang) |
| Chữ mục menu chính (cỡ, IN HOA, giãn) | `src/components/app_header.rs` (158) | `text-xs font-semibold uppercase tracking-[0.18em]` | `text-sm font-semibold uppercase tracking-[0.1em]` | Hàng menu chính (mọi trang) |
| Cỡ số lớn trong thẻ | `src/home/kpi.rs` (123, 125) | `"text-3xl font-semibold` (2 chỗ) | `"text-4xl font-semibold` | 4 thẻ số |
| Nhãn thẻ số (cỡ, giãn) | `src/home/kpi.rs` (154) | `text-[11px] uppercase tracking-[0.18em] text-slate-400` | `text-xs uppercase tracking-[0.1em] text-slate-400` | 4 thẻ số |
| Tiêu đề 6 ô (cỡ, giãn) | `src/home/widgets.rs` (80) | `text-[12px] font-semibold uppercase tracking-[0.18em]` | `text-sm font-semibold uppercase tracking-[0.1em]` | 6 ô |

Lưu ý font: chỉ dùng được font **máy đã có** hoặc font **app đã nạp sẵn** (hiện có "Chakra Petch" và "JetBrains Mono", nạp ở `src/app.rs` dòng 30). Muốn font khác (vd "Be Vietnam Pro") thì nhờ bot thêm link nạp font.

#### C. Tên / chữ hiển thị

| Muốn đổi gì | Mở file (dòng) | Tìm đoạn này (Ctrl+F) | Sửa thành (ví dụ) | Ảnh hưởng tới đâu |
|---|---|---|---|---|
| Tên app góc trái thanh tiêu đề | `src/home/config.rs` (8) | `"TECH // VẬN HÀNH"` | `"KỸ THUẬT // KHÁCH SẠN"` | Thanh tiêu đề (mọi trang) |
| Phụ đề cạnh tên app | `src/home/config.rs` (9) | `"// BẢO TRÌ & SỰ KIỆN"` | `"// PHÒNG KỸ THUẬT"` | Thanh tiêu đề, mọi trang (ẩn trên điện thoại) |
| Chữ góc phải thanh đáy | `src/home/config.rs` (10) | `"TECH-GOP-NEW // TRANG CHỦ"` | `"KỸ THUẬT // TRANG CHỦ"` | Thanh đáy trang chủ |
| Chữ góc trái thanh đáy | `src/home/mod.rs` (66) | `HỆ THỐNG ỔN ĐỊNH • CẬP NHẬT` | `ĐANG HOẠT ĐỘNG • CẬP NHẬT` (giữ nguyên `{}`) | Thanh đáy trang chủ |
| Chữ "HOẠT ĐỘNG •" trên viên trạng thái | `src/components/app_header.rs` (110) | `"HOẠT ĐỘNG • "` | `"XIN CHÀO • "` | Thanh tiêu đề (mọi trang) |
| Nhãn thẻ số 1 | `src/home/kpi.rs` (37) | `"THIẾT BỊ ĐANG QUẢN LÝ"` | `"TỔNG THIẾT BỊ"` | Thẻ số 1 |
| Nhãn thẻ số 2 | `src/home/kpi.rs` (48) | `"CẦN BẢO TRÌ THÁNG {m}/{y}"` | `"BẢO TRÌ THÁNG {m}/{y}"` (giữ `{m}/{y}`) | Thẻ số 2 (test sẽ báo, xem cảnh báo mục 2) |
| Nhãn thẻ số 3 | `src/home/kpi.rs` (70) | `"CÔNG VIỆC QUÁ HẠN"` | `"VIỆC TRỄ HẠN"` | Thẻ số 3 |
| Nhãn thẻ số 4 | `src/home/kpi.rs` (90) | `"TỈ LỆ HOÀN THÀNH NĂM {y}"` | `"HOÀN THÀNH NĂM {y}"` | Thẻ số 4 |
| Chữ viên so sánh trong thẻ | `src/home/kpi.rs` (40, 65, 85, 104) | `"{} NHÓM"`, `"ĐÃ LÀM: {} / {}"`, `"CHƯA XONG: {}"`, `"{} / {} VIỆC"` | vd `"{} NHÓM THIẾT BỊ"` (giữ `{}`) | Thẻ số (test có thể báo) |
| Chữ khi chưa có dữ liệu | `src/home/kpi.rs` (53, 75, 95) | `"Chưa có thiết bị nào có tần suất bảo trì"`, `"Chưa có công việc năm {y}"` | `"Chưa có dữ liệu"` | Thẻ số 2–4 khi trống (test có thể báo) |
| Tiêu đề / mô tả / dòng đáy 6 ô | `src/home/config.rs` (37–42) | vd `"PHỄU BẢO TRÌ NĂM"`, `"Số thiết bị và tỉ trọng từng nhóm"`, `"SẮP CÓ: TASK-091"` | sửa chữ trong ngoặc kép | Từng ô (đổi dòng đáy thì test có thể báo) |
| Chữ "SẮP CÓ" giữa ô | `src/home/widgets.rs` (85) | `"SẮP CÓ"` | `"ĐANG XÂY DỰNG"` | 6 ô |
| Mục menu chính (TRANG CHỦ · BẢO TRÌ · LỊCH · BANQUET · QUẢN TRỊ) | `src/components/nav.rs` (10–14) | `label: "BẢO TRÌ"` | `label: "BẢO DƯỠNG"` (không đổi `href`) | Hàng menu chính ở mọi trang |
| Mục menu con (BẢO TRÌ: Tổng quan, Thiết bị…) | `src/components/nav.rs` (28) | `label: "Lịch sử"` | `label: "Thực hiện"` (không đổi `href`) | Hàng menu con |
| Tiêu đề tab trình duyệt | `src/app.rs` (52) | `<Title text="Quản lý bảo trì thiết bị"/>` | `<Title text="Kỹ thuật — Vận hành"/>` | Tên trên tab trình duyệt, mọi trang |
| Tiêu đề lớn các trang Bảo trì | xem mục **5. Đổi chữ ở các trang khác** bên dưới | `title="Tổng quan"`… | | Từng trang |

#### D. Màu chữ

| Muốn đổi gì | Mở file (dòng) | Tìm đoạn này (Ctrl+F) | Sửa thành (ví dụ) | Ảnh hưởng tới đâu |
|---|---|---|---|---|
| Màu chữ chung trang chủ | `src/home/mod.rs` (39) | `bg-[#0a0f1c] text-slate-100` | `bg-[#0a0f1c] text-slate-200` | Chữ mặc định trang chủ |
| Màu chữ chung phần Bảo trì | `src/components/layout.rs` (26) | `theme-warm relative overflow-x-hidden text-slate-100` | `… text-slate-300` (trong khung sáng, `text-slate-100` = chữ đậm, xem `.theme-warm`) | Mọi trang Bảo trì |
| Màu tên app | `src/components/app_header.rs` (86) | `tracking-[0.2em] text-cyan-300` | `tracking-[0.2em] text-orange-300` | Tên app (mọi trang) |
| Màu logo tròn | `src/components/app_header.rs` (83–84) | `stroke-cyan-400` / `fill-cyan-400` | `stroke-orange-400` / `fill-orange-400` | Logo (mọi trang) |
| Màu phụ đề + kỳ/giờ | `src/components/app_header.rs` (87, 89) | `tracking-widest text-slate-400`, `tracking-widest text-slate-300` | `text-slate-300`, `text-white` | Thanh tiêu đề (mọi trang) |
| Màu nhãn thẻ số | `src/home/kpi.rs` (154) | `tracking-[0.18em] text-slate-400` | `tracking-[0.18em] text-slate-300` | 4 thẻ số |
| Màu số lớn (thẻ 1–3) | `src/home/kpi.rs` (125) | `"text-3xl font-semibold text-white"` | `"text-3xl font-semibold text-sky-200"` | Thẻ số 1–3 |
| Màu số % (thẻ 4) | `src/home/kpi.rs` (123) | `"text-3xl font-semibold text-cyan-300"` | `"text-3xl font-semibold text-emerald-300"` | Thẻ số 4 |
| Màu viên so sánh tốt / cảnh báo | `src/home/kpi.rs` (134–135) | `text-emerald-300` / `text-orange-300` | `text-green-300` / `text-rose-300` | Thẻ số |
| Màu thanh tiến độ tốt / cảnh báo | `src/home/widgets.rs` (47–48) | `"bg-cyan-400"` / `"bg-orange-400"` | `"bg-sky-400"` / `"bg-rose-400"` | Thẻ số 2, 3 |
| Màu đường xu hướng (thẻ 1) | `src/home/widgets.rs` (38–39) | `fill-cyan-400/10`, `stroke-cyan-400` | `fill-sky-400/10`, `stroke-sky-400` | Thẻ số 1 |
| Màu vòng tròn % (thẻ 4) | `src/home/widgets.rs` (66) | `class="stroke-cyan-400"` | `class="stroke-emerald-400"` | Thẻ số 4 |
| Màu tiêu đề / mô tả 6 ô | `src/home/widgets.rs` (80, 83) | `tracking-[0.18em] text-slate-200`, `text-xs text-slate-400` | `text-white`, `text-slate-300` | 6 ô |
| Màu chữ menu chính (thường / đang chọn) | `src/components/app_header.rs` (151, 153) | `"bg-cyan-400/20 text-white"` / `"text-slate-400 hover:text-white"` | `"text-slate-300 hover:text-white"` | Hàng menu chính (mọi trang) |
| Màu chữ thanh đáy | `src/home/mod.rs` (63) | `tracking-widest text-slate-500` | `tracking-widest text-slate-400` | Thanh đáy trang chủ |
| Màu nhấn **xanh ngọc** trong thẻ/ô trang chủ | cả thư mục `src/home` | `cyan-` | dùng **Ctrl+Shift+H**: Find `cyan-`, Replace `sky-`, files to include `src/home` | Thẻ số, ô trang chủ (5 dòng), không đụng thanh tiêu đề và Bảo trì |
| Màu nhấn **xanh ngọc** của thanh tiêu đề chung | `src/components/app_header.rs` | `cyan-` | như trên, files to include `src/components/app_header.rs` | Thanh tiêu đề ở **mọi trang** (6 dòng) |
| Màu chữ `/events` | `public/event-visual.css` (336–339) | `--text: #1c1917;`, `--cyan: #0369a1;`, `--pink: #1d4ed8;` | `--text: #111827;` | `/events…` |

### 1. Đổi chữ trên trang chủ

File: `src/home/config.rs`

| Chữ trên màn | Sửa ở |
|---|---|
| Tên góc trái thanh tiêu đề "TECH // VẬN HÀNH" | `APP_NAME` (khoảng dòng 8) |
| Dòng phụ "// BẢO TRÌ & SỰ KIỆN" | `SUBTITLE` (dòng 9) |
| Chữ góc phải thanh đáy | `FOOTER_RIGHT` (dòng 10) |
| Tiêu đề, mô tả, dòng đáy của 6 ô (a)…(f) | `PANELS` (dòng 36–43), các trường `title`, `description`, `footer` |
| Nhãn 4 thẻ số ("THIẾT BỊ ĐANG QUẢN LÝ"…) | file khác: `src/home/kpi.rs`, hàm `kpi_view` (dòng 32–108), vì nhãn có kèm tháng/năm |

Ví dụ đổi tên app:

```rust
// trước
pub const APP_NAME: &str = "TECH // VẬN HÀNH";
// sau
pub const APP_NAME: &str = "KỸ THUẬT // KHÁCH SẠN";
```

Ví dụ đổi tiêu đề ô (b): trong `PANELS` tìm dòng có `tag: "(b)"`, sửa phần trong ngoặc kép sau `title:`:

```rust
// trước
Panel { tag: "(b)", title: "KẾ HOẠCH & HOÀN THÀNH THEO THÁNG", ...
// sau
Panel { tag: "(b)", title: "BẢO TRÌ TỪNG THÁNG", ...
```

Lưu ý: chỉ sửa chữ **bên trong** ngoặc kép `"…"`. Giữ nguyên dấu ngoặc, dấu phẩy và dấu `;` ở cuối.

### 2. Thêm / bớt / đổi thứ tự thẻ số và ô

File: `src/home/config.rs`

- **4 thẻ số** nằm trong `KPIS` (dòng 21–26). Mỗi dòng là một thẻ, thứ tự từ trái sang phải.
  - Ẩn một thẻ: xoá dòng đó. Ví dụ ẩn thẻ "Công việc quá hạn":
    ```rust
    // trước
    pub const KPIS: &[KpiKind] = &[
        KpiKind::Equipment,
        KpiKind::MonthDue,
        KpiKind::Overdue,
        KpiKind::CompletionRate,
    ];
    // sau
    pub const KPIS: &[KpiKind] = &[
        KpiKind::Equipment,
        KpiKind::MonthDue,
        KpiKind::CompletionRate,
    ];
    ```
  - Đổi thứ tự: đổi chỗ các dòng. Ví dụ muốn "Tỉ lệ hoàn thành" đứng đầu thì chuyển dòng `KpiKind::CompletionRate,` lên trên cùng.
  - Tên 4 thẻ: `Equipment` = Thiết bị đang quản lý, `MonthDue` = Cần bảo trì tháng này, `Overdue` = Công việc quá hạn, `CompletionRate` = Tỉ lệ hoàn thành năm.
- **6 ô** nằm trong `PANELS` (dòng 36–43). Mỗi dòng `Panel { … },` là một ô, thứ tự là trái → phải, trên → dưới.
  - Ẩn một ô: xoá cả dòng `Panel { … },` của ô đó.
  - Đổi thứ tự: đổi chỗ các dòng.
- **Thêm loại thẻ/ô mới** (số liệu mới) thì cần viết code và lấy dữ liệu: hãy nhờ bot.

⚠️ Sau khi bớt thẻ/ô, đổi thứ tự hoặc dòng đáy của 6 ô, hay đổi nhãn thẻ "CẦN BẢO TRÌ THÁNG" / chữ viên so sánh trong `kpi.rs`, chữ khi chưa có dữ liệu (`Chưa có…`), app vẫn chạy bình thường, nhưng **bộ kiểm tra tự động** (`cargo test`) **có thể** báo sai vì nó đang ghi nhớ cách sắp xếp cũ (test ở `src/home/config.rs` dòng 49–62 và `src/home/kpi.rs` dòng 184–210). Đổi thứ tự 4 thẻ số hay đổi các nhãn khác thường không bị báo. Nếu bị báo thì là chuyện bình thường: khi đẩy code, nhắn bot "cập nhật test trang chủ".

### 3. Đổi màu, cỡ chữ, khoảng cách

App dùng **Tailwind**: màu, cỡ và khoảng cách viết thẳng trong chữ `class="…"` của từng khối. Ví dụ `text-cyan-300` = chữ xanh ngọc, `bg-slate-900/60` = nền xám đậm trong suốt 60%, `text-3xl` = chữ rất to, `p-4` = khoảng đệm, `gap-4` = khoảng cách giữa các ô. Bảng màu tham khảo: https://tailwindcss.com/docs/colors

| Muốn đổi | Sửa ở |
|---|---|
| Màu nền tối toàn trang chủ | `src/home/mod.rs` dòng 39: `bg-[#0a0f1c]` (mã màu hex) |
| Khung 4 thẻ số (viền, nền, bo góc) | `src/home/kpi.rs` dòng 152 (`rounded-xl border border-white/10 bg-slate-900/60 p-4`) |
| Cỡ/màu con số lớn trong thẻ | `src/home/kpi.rs` dòng 123–125 (`text-3xl …`) |
| Khung 6 ô | `src/home/widgets.rs` dòng 79 |
| Đường xu hướng, vòng tròn % | `src/home/widgets.rs` dòng 38–39 và 66 (`stroke-cyan-400`, `fill-cyan-400/10`) |
| Màu nhãn xanh/cam trong thẻ | `src/home/kpi.rs` khoảng dòng 134–135 (`emerald` = xanh lá, `orange` = cam) |
| Nền sáng phần Bảo trì | `src/components/layout.rs` dòng 23 (nền), `style/tailwind.css` khối `.theme-warm` (bảng màu) |
| Nền thanh tiêu đề chung | `src/components/app_header.rs` dòng 29 |
| Màu phần Sự kiện `/events` | `public/event-visual.css`: giao diện sáng (trắng ấm, luôn dùng) từ dòng 328, giao diện tối dòng 2–17 (vd `--cyan`, `--pink`) |

Ví dụ đổi màu nhấn **xanh ngọc → xanh dương** chỉ ở trang chủ:

1. VS Code: **Ctrl+Shift+H** (tìm và thay trong nhiều file).
2. Ô "Find": `cyan-`. Ô "Replace": `sky-`. Ô "files to include": `src/home`.
3. Xem trước danh sách rồi bấm **Replace All**.

Chỉ thay trong `src/home` để không đổi màu thanh tiêu đề và phần Bảo trì (phần Bảo trì cũng dùng `cyan-` ở nhiều chỗ khác).

Ví dụ đổi màu nền trang chủ: `bg-[#0a0f1c]` → `bg-[#0b1530]`.

### 4. Đổi mục menu

| Menu | Sửa ở |
|---|---|
| Chữ và đường dẫn: menu chính (TRANG CHỦ · BẢO TRÌ · LỊCH · BANQUET · QUẢN TRỊ) và menu con (BẢO TRÌ) | `src/components/nav.rs`: `SECTIONS` (dòng 9–15), `MAINTENANCE_SUB` (dòng 23–30) |
| Giao diện menu (màu, cỡ chữ, khối xiên) và thanh tiêu đề | `src/components/app_header.rs`: `MainMenu` (khoảng dòng 136), `SubMenu` (khoảng dòng 172), `TopRow` (khoảng dòng 38) |

Cả hai hàng menu và thanh tiêu đề dùng chung cho **mọi trang** (trang chủ, Bảo trì, Lịch, Banquet, Quản trị).

Ví dụ đổi chữ một mục menu con:

```rust
// trước
SubItem { label: "Lịch sử", href: "/maintenance/history" },
// sau
SubItem { label: "Thực hiện", href: "/maintenance/history" },
```

Chỉ đổi chữ hiển thị (phần trong ngoặc kép sau `label:`). **Không đổi** phần `href: "/…"` (đường dẫn trang). Muốn thêm hoặc xoá mục menu thì nhờ bot, vì mảng có ghi sẵn số mục (vd `[SubItem; 6]`) và bộ kiểm tra tự động đếm số mục.

### 5. Đổi chữ ở các trang khác

Tiêu đề lớn mỗi trang nằm ở chữ `title="…"`:

| Trang | File (dòng) |
|---|---|
| Tổng quan `/dashboard` | `src/pages/dashboard.rs` (48) |
| Thiết bị `/equipment` | `src/pages/equipment.rs` (150) |
| Kế hoạch năm | `src/pages/annual.rs` (103) |
| Lịch tháng | `src/pages/monthly.rs` (137) |
| Thực hiện / Lịch sử | `src/pages/history.rs` (159) |
| Nhập / Xuất | `src/pages/import_export.rs` (31) |
| Cài đặt | `src/pages/settings.rs` (26) |
| Đăng nhập | `src/pages/login.rs` (41) |
| Các trang `/events` (Lịch, Banquet, chi tiết tiệc) | `src/event_visual/app.rs` |

Chữ khác trên trang: mở file của trang đó, **Ctrl+F** gõ đúng chữ đang thấy trên màn để tìm.

### 6. Sau khi sửa

1. **Xem kết quả**: nếu `cargo leptos watch` đang chạy, lưu file (Ctrl+S) là nó tự build lại. Đợi dòng "listening on" rồi tải lại `http://127.0.0.1:3000`.
2. **Thấy chữ đỏ "error" trong terminal**: thường do thiếu hoặc thừa dấu `"`, `,`, `;`. Sửa lại, hoặc hoàn tác (bước 3).
3. **Hoàn tác** (bỏ sửa, quay về như cũ): VS Code → Source Control (Ctrl+Shift+G) → chuột phải tên file → **Discard Changes**. Không chắc thì chụp màn hình nhắn bot.
4. **Giữ lại và gửi cho nhóm**: trong Source Control, gõ nội dung ngắn vào ô Message (vd "Đổi tên app trên trang chủ") → bấm **Commit** → bấm **Sync Changes** (hoặc GitHub Desktop: **Commit to main** → **Push origin**). Sau đó nhắn nhóm "đã đẩy sửa giao diện" để bot kéo về và thêm dòng vào Nhật ký thay đổi giao diện.
5. **Tránh sửa cùng lúc với bot**: luôn kéo code mới trước khi sửa (mục [Đồng bộ code về máy](#đồng-bộ-code-về-máy)), và nhắn nhóm trước khi sửa file mà bot đang làm.

### 7. Khi nào nên nhờ bot thay vì tự sửa

Nhắn bot trong nhóm Code Together khi muốn:

- thêm **loại** thẻ số hay ô biểu đồ mới (cần lấy số liệu mới);
- thêm trang mới, hoặc thêm/xoá mục menu;
- đổi cách tính số liệu, dữ liệu hiển thị, nhập/xuất file;
- đổi quyền (ai thấy nút gì: ADMIN / EDITOR / VIEWER), đăng nhập, mật khẩu;
- bất cứ gì liên quan database, file `.env`, Render/Neon;
- terminal báo lỗi đỏ mà hoàn tác vẫn không hết.

Khi nhắn, gửi kèm: ảnh chụp màn hình, đường dẫn trang (vd `127.0.0.1:3000/maintenance/monthly`), tên khối (vd "thẻ số thứ 2", "ô (c)"), muốn thành thế nào, và tài khoản đang đăng nhập là ADMIN/EDITOR/VIEWER.

### 8. Giao diện điện thoại, thanh ứng dụng dưới cùng, ô chọn năm

**Mốc điện thoại / máy tính.** Tailwind dùng tiền tố để chia cỡ màn hình: không tiền tố = áp dụng mọi cỡ; `sm:` = từ 640 px trở lên; `md:` = từ 768 px trở lên; `lg:` = từ 1024 px trở lên. Trong code "điện thoại" nghĩa là **dưới 768 px**. Ví dụ `hidden md:flex` = ẩn trên điện thoại, hiện từ 768 px trở lên.

**Cách dùng trên điện thoại:**
1. Trang chủ `/` là Tổng quan (các thẻ số). Danh sách ứng dụng đầy đủ ở `/apps`.
2. Dòng cuối màn hình là một thanh nằm ngang. **Nút bên trái** ghi tên ứng dụng đang mở (kèm mũi tên): bấm vào để mở danh sách ứng dụng, chọn một ứng dụng để chuyển; bấm ra ngoài hoặc chọn xong thì danh sách đóng. Cuối danh sách có "Tất cả ứng dụng" (đi tới `/apps`).
3. **Bên phải nút** là các mục con của ứng dụng đang mở (ví dụ Bảo trì: Tổng quan, Thiết bị, Kế hoạch năm…). Vuốt ngang để xem hết.
4. Ứng dụng bị tắt hoặc người dùng không đủ quyền thì không hiện trong danh sách. Quy tắc bật/tắt và riêng quản trị viên: xem `read.md` (mục 1 và 3).
5. Trang Thiết bị trên điện thoại hiện dạng **danh sách thẻ** (mỗi thiết bị một thẻ) thay cho bảng.
6. Khi trang tải chậm (hơn 2 giây) có **vòng tròn xoay ở góc phải dưới**.

**Mỗi phần nằm ở đâu:**

| Chức năng | File / tên trong code | Ghi chú |
|---|---|---|
| Thanh ứng dụng dưới cùng + danh sách chọn ứng dụng | `src/components/app_header.rs`, hàm `BottomNav` | Chỉ hiện dưới 768 px (`md:hidden`) |
| Tên, chữ, biểu tượng và thứ tự các ứng dụng | `src/components/nav.rs`, mảng `SECTIONS` (`label`, `icon`) | Không đổi `href` |
| Các mục con (hàng tab bên phải nút) | `src/components/nav.rs`, `MAINTENANCE_SUB` | Chữ `label` sửa tự do. QUẢN TRỊ không có mục con |
| Tab của Cài đặt = hàng menu con dưới QUẢN TRỊ (Tài khoản của tôi, Người dùng, 3 Nhật ký, Nguồn dữ liệu, Ứng dụng) | `src/components/nav.rs`: `SETTINGS_TABS` (chữ + khóa `?tab=`) và `src/pages/settings.rs`: khối `match` theo khóa | Đổi chữ tab: sửa `label`. Thêm tab: thêm một dòng vào `SETTINGS_TABS` (đổi số phần tử `[SubItem; 7]`) và một nhánh `match` cùng khóa. Tab Nguồn dữ liệu: `src/components/settings_sources.rs` (Google Sheet + Mail), panel Mail: `settings_mail.rs` |
| Biểu tượng | `src/components/icons.rs`, `IconKind` | Thêm biểu tượng mới: thêm một dòng vào `IconKind` và đường vẽ tương ứng |
| Thanh tiêu đề mỏng (logo, giờ, tên, Đăng xuất) | `src/components/app_header.rs`, hàm `TopRow` | |
| Menu ngang trên máy tính | `MainMenu`, `SubMenu` (cùng file) | Ẩn trên điện thoại (`hidden … md:flex`) |
| Khung trang (lề, bo góc) | `src/components/layout.rs`, `Frame` | Điện thoại: tràn hết bề ngang, không viền; từ 640 px: khung bo tròn |
| Tiêu đề trang gọn | `src/components/page.rs`, `PageHeader` | Điện thoại: chữ nhỏ hơn, ẩn dòng mô tả |
| Ô chọn **Năm** của từng trang | `src/components/year_select.rs`, `YearSelect` | Đặt ở đầu Tổng quan `/`, Tổng quan bảo trì, Kế hoạch năm, Lịch sử |
| Danh sách năm và năm mặc định | `src/state.rs`: `YEARS`, `current_year()` | Mặc định = năm hiện tại theo giờ Việt Nam |
| Thanh tab Cài đặt, kéo ngang được | `src/components/segmented.rs`, `Segmented` | Quá bề ngang màn hình thì vuốt ngang |
| Bảng thiết bị ↔ thẻ trên điện thoại | `src/components/equipment_table.rs` | |
| Vòng tròn tải chậm (chỉ MỘT vòng cho cả ứng dụng) | `src/components/slow_hint.rs`: `SlowSpinner` (đặt một lần trong `app.rs`) hiện khi trang có phần tử `data-slow-hint` (khung xương `TableSkeleton`, `RoutingMarker`) nằm đó liên tục ≥ 2 giây; kiểu dáng `.slow-spinner` trong style/tailwind.css | Muốn chỗ nào hiện vòng khi chờ lâu thì gắn `data-slow-hint=""` vào phần tử đang hiện lúc chờ. Đừng vẽ `.slow-spinner` bên trong khung có `backdrop-blur`: vòng sẽ bị kẹt vào góc khung |

**Cách đổi giao diện (ví dụ):**
- **Đổi chữ hoặc thứ tự ứng dụng trong thanh dưới:** sửa `label` trong `SECTIONS` ở `nav.rs`. Thanh trên máy tính dùng chung mảng này nên đổi một chỗ là đổi cả hai.
- **Đổi biểu tượng của một ứng dụng:** trong `SECTIONS`, đổi `icon: IconKind::…` sang biểu tượng khác đã có trong `icons.rs`.
- **Thêm năm vào ô chọn:** sửa `YEARS` trong `src/state.rs`, ví dụ `[i32; 4] = [2026, 2027, 2028, 2029]` (số trong `[i32; 4]` phải bằng số năm). Rồi chạy test (mục Kiểm thử), vì test năm đọc từ mảng này.
- **Bỏ ô chọn năm ở một trang:** xoá dòng `<YearSelect />` trong file trang đó (`src/home/mod.rs`, `src/pages/dashboard.rs`, `annual.rs`, `history.rs`). Khi đó trang dùng năm mặc định (năm hiện tại).
- **Đổi độ cao thanh dưới:** hai chỗ phải đổi **cùng lúc**: `h-14` trong `BottomNav` (`app_header.rs`) và số `3.5rem` trong `style/tailwind.css` (khối `body:has(.bottom-nav)` và `.slow-spinner`). Quên một chỗ thì thanh che mất cuối trang hoặc vòng tròn tải đè lên thanh.
- **Đổi mốc điện thoại / máy tính (768 px):** phải đổi đồng bộ các `md:` ở `BottomNav` (`md:hidden`), `MainMenu` và `SubMenu` (`md:flex`), và hai khối `@media` 768 px / 767 px trong `style/tailwind.css`. Nếu không chắc thì nhờ bot.
- **Đổi màu thanh dưới:** `bg-[#0a0f1c]` trong `BottomNav`. Màu nền trang: `bg-[#faf7f2]` trong `layout.rs`.
- **Đổi khoảng cách / cỡ chữ trên điện thoại:** sửa lớp không có tiền tố (ví dụ `px-2`, `text-xl`); lớp có `sm:` hoặc `md:` là của màn hình rộng hơn.
- **Nhãn cột mã thiết bị:** giá trị đang hiển thị là **Mã tài sản** (mã do kế toán quyết định), nhãn ở `equipment_table.rs`, `equipment_form.rs`, `equipment_detail.rs`. Tên cột trong database (`model_code`) và tiêu đề "MÃ THIẾT BỊ" trong file xuất/nhập CSV giữ nguyên để việc nhập lại file đã xuất vẫn chạy.

Mọi chỉnh sửa dùng quy trình ở mục 6 (xem kết quả, hoàn tác, giữ lại). Để xem đúng giao diện điện thoại ngay trên máy: mở trang trong Chrome, bấm **F12**, bấm biểu tượng điện thoại / máy tính bảng (Toggle device toolbar) rồi chọn cỡ máy.

## Kế hoạch bảo trì tự động — hướng dẫn sử dụng

**Chức năng.** Kế hoạch năm (`/maintenance/annual`), Lịch tháng (`/maintenance/monthly`), thẻ "Cần bảo trì" ở Tổng quan, mục "Sắp đến hạn" và khung "Kế hoạch bảo trì" ở trang chi tiết thiết bị đều được **tự tính mỗi lần xem**, không nhập tay và không lưu lại. Hai trang chỉ để xem và xuất Excel/CSV (không còn nút Lưu, "Tạo từ năm trước", "Đối soát").

**Quy tắc tính** (code: `src/server/auto_plan.rs`, mọi quy tắc có test):
1. Chỉ thiết bị đang quản lý **có tần suất bảo trì** (1 tháng, 3 tháng, 6 tháng, 1 năm...) mới được lên kế hoạch. "Không áp dụng" và "Chưa đặt" thì bỏ qua.
2. Lấy **ngày bảo trì gần nhất** của thiết bị trong Lịch sử bảo trì (dữ liệu đồng bộ từ Google Sheet, khớp theo ID thiết bị, không phân biệt hoa thường). Kỳ đến hạn = ngày gần nhất + 1 × tần suất, + 2 × tần suất... Ví dụ gần nhất 01/01/2026, tần suất 6 tháng: đến hạn 01/07/2026, rồi 01/01/2027.
3. Mỗi ô (tháng ở Kế hoạch năm, tuần ISO ở Lịch tháng): nếu Lịch sử bảo trì **đã có ngày bảo trì trong ô** thì hiện **ngày đó** (xanh, dd/mm); chưa có mà có kỳ đến hạn rơi vào ô thì hiện **X** (vàng = chưa quá hạn, đỏ = ngày dự kiến đã qua); còn lại để trống.
4. Kỳ đã quá hạn mà chưa làm thì các kỳ sau cộng dồn theo chuỗi (ngày gần nhất + 1×, 2×, 3×... tần suất), kỳ nào chưa làm đều hiện X.
5. Thiết bị có tần suất nhưng **chưa có dòng nào** trong Lịch sử bảo trì: không lên lịch, hiện ghi chú "Chưa bảo trì". Bộ lọc Trạng thái có mục "Chưa bảo trì" để tìm các thiết bị này.
6. Kỳ đến hạn **trước** ngày bảo trì gần nhất không được dựng lại (không có căn cứ), nên quá khứ chỉ hiện những lần bảo trì có thật.
7. "Quá hạn" = ngày dự kiến nhỏ hơn hôm nay (giờ Việt Nam). Dòng Lịch sử bảo trì có ngày SAU hôm nay (nhập trước, gõ nhầm năm) **không được tính là đã bảo trì**: không hiện ngày xanh và không làm lệch kỳ kế tiếp.
8. Lịch tháng chia theo tuần thứ Hai đến Chủ nhật (số tuần theo ISO 8601). Tuần vắt qua hai tháng hiện ở cả hai tháng, mỗi tháng chỉ tính các ngày thuộc tháng đó, nên 02/01/2027 chỉ nằm ở tháng 1/2027 (tuần 53), cùng kết quả với Kế hoạch năm.

**Cách dùng.** Để kế hoạch đúng, cần (a) đặt tần suất cho thiết bị (trang Thiết bị → Sửa, hoặc cột TẦN SUẤT BẢO TRÌ trong sheet danh sách thiết bị), (b) đồng bộ sheet Lịch sử bảo trì ở Cài đặt → Nguồn dữ liệu. Bộ lọc ở hai trang: nhóm và trạng thái, chọn xong bấm "Xem kết quả" mới áp dụng ("Có kỳ chưa làm", "Đã quá hạn", "Chưa có lịch sử bảo trì").

**Cách đổi.**

| Muốn đổi | Sửa ở đâu |
|---|---|
| Công thức, cách tính quá hạn, ô trống/X/ngày | `src/server/auto_plan.rs` (hàm `due_dates`, `compute_cells`, `stats`) |
| Màu ô ngày (xanh), X vàng, X đỏ, chú thích | `src/components/plan_cell.rs` (`PlanCellView`, `PlanLegend`) |
| Dòng tóm tắt "đã làm / chưa làm / quá hạn" | `src/components/plan_cell.rs` (`PlanSummary`) |
| Tên mục lọc Trạng thái | `src/pages/annual.rs`, `src/pages/monthly.rs` (mảng `STATUS_OPTIONS`) |
| Thẻ "Cần bảo trì" ở Tổng quan | `src/components/cards.rs` (`PlanLines`), `src/pages/dashboard.rs` |
| Mục "Sắp đến hạn" (30 ngày tới) | `src/api/dashboard.rs` (`horizon`) |
| Thẻ "Quá hạn" ở trang chủ (kỳ trong năm đang chọn đã đến hạn mà chưa thực hiện; hiện 3 dòng, trễ lâu nhất trước) | `src/server/auto_plan.rs` (`overdue_dues`), `src/api/dashboard.rs` (`overdue`), `src/pages/dashboard.rs` (`overdue_list`), `src/home/blocks.rs` |
| Nội dung file xuất | `src/server/export/data.rs` (`annual`, `monthly`) |

**Việc không còn dùng nữa.** Các bảng cũ `maintenance_plans`, `plan_months`, `maintenance_schedules`, `maintenance_executions` vẫn nằm trong database (dữ liệu nhập tay cũ) nhưng không còn được đọc hay hiển thị ở đâu. Trang Lịch sử, ba thẻ công việc ở Tổng quan, Nhập / Xuất và file xuất Lịch sử đều đã chuyển sang dùng Lịch sử bảo trì (bảng `maintenance_log_entries`).

## Lịch sử bảo trì, nhập file dự phòng, thêm tay — hướng dẫn sử dụng

**Lịch sử bảo trì** (`/maintenance/history`) liệt kê các lần bảo trì đã thực hiện. Mỗi dòng có **Nguồn**: *Google Sheet* (đồng bộ ở Cài đặt → Nguồn dữ liệu), *File nhập* (nhập CSV ở Nhập / Xuất) hoặc *Nhập tay* (nút "Thêm lần bảo trì"). Cả ba nguồn cùng đổ vào một bảng nên Kế hoạch năm, Lịch tháng và Tổng quan tự cập nhật. Cột "Kỳ kế tiếp" = ngày bảo trì gần nhất của thiết bị + tần suất, chỉ hiện ở dòng gần nhất của mỗi thiết bị có tần suất.  Mọi dòng có ngày đều được tính là đã thực hiện (kể cả ngày sau hôm nay). ID chưa có trong danh sách thiết bị hiện màu vàng (vẫn lưu, tự khớp khi thiết bị được thêm).

**Thêm tay** (Biên tập viên trở lên): bấm "Thêm lần bảo trì", chọn thiết bị, ngày (không được sau hôm nay), hình thức, nội dung. Trùng một dòng đã có (cùng ngày, ID, hình thức, nội dung, kể cả từ sheet) thì bị từ chối. **Xóa** chỉ áp dụng cho dòng nhập tay và dòng từ file (dòng từ Google Sheet sẽ được đồng bộ lại nên không xóa ở đây, hãy sửa trong sheet). Mỗi lần thêm/xóa ghi vào Nhật ký thay đổi (đối tượng "Lịch sử bảo trì").

**Nhập từ file CSV** (Nhập / Xuất, chỉ quản trị viên; dùng khi chưa đồng bộ được Google Sheet): tải file mẫu, điền, chọn file, xem trước (chưa ghi gì), rồi xác nhận. Cột giống sheet Lịch sử bảo trì: NGÀY BẢO TRÌ, ID THIẾT BỊ (bắt buộc), HÌNH THỨC, NỘI DUNG BẢO TRÌ, NGƯỜI THỰC HIỆN, NGƯỜI HỖ TRỢ, GHI CHÚ... Dòng lỗi (ngày sai, thiếu ID, ngày tương lai) bị bỏ qua, các dòng hợp lệ vẫn nhập. Dòng đã có thì bỏ qua nên nhập lại cùng file không nhân đôi. Loại nhập Kế hoạch năm và Lịch tuần cũ đã bỏ.

| Muốn đổi | Sửa ở đâu |
|---|---|
| Cột, bộ lọc, "Kỳ kế tiếp" của bảng Lịch sử | `src/components/history_table.rs`, `src/pages/history.rs`, truy vấn ở `src/server/history.rs` (`list`) |
| Biểu mẫu thêm tay, xác nhận xóa | `src/components/history_forms.rs`; kiểm tra dữ liệu ở `src/server/history.rs` (`add_entry`, `delete_entry`) |
| Quy tắc nhập file (cột, dòng lỗi, ID lạ) | `src/server/history.rs` (`import_file`) dùng `parse_maintenance` của `src/server/sheet_sync/parse.rs` |
| File CSV mẫu | `src/api/import.rs` (`TEMPLATE_CSV`) |
| Khung xem trước nhập file | `src/components/import_panels.rs`, `src/pages/import_export.rs` |
| Nội dung file xuất Lịch sử | `src/server/export/data.rs` (`history`) |

## Nguồn dữ liệu (Cài đặt) — hướng dẫn sử dụng

Tab này là nơi **duy nhất** lấy dữ liệu vào ứng dụng, chia hai nhóm: **Google Sheet** (danh sách thiết bị, lịch sử bảo trì, sửa chữa và **lịch Banquet**) và **Mail** (quét hộp thư lấy phiếu lịch tiệc, nút "Quét ngay" và "Quét mail mới (3 ngày gần đây)"). Các trang Lịch và Banquet không còn nút đồng bộ / làm mới, chỉ để xem. Phần dưới nói về nhóm Google Sheet: khai báo các file, kiểm tra ứng dụng đọc được chưa. Chỉ tài khoản **ADMIN** thấy tab này. Ứng dụng **chỉ đọc**, không bao giờ ghi ngược vào sheet. Việc nhập dữ liệu từ sheet vào ứng dụng (đồng bộ) là bước sau (TASK-105); tab này mới là bước khai báo và kiểm tra kết nối.

**Chuẩn bị một lần (người cài đặt hệ thống):**
- Trên Render đã có biến `GOOGLE_SA_KEY_JSON` (khóa Service Account). Thiếu khóa thì đầu tab hiện khung vàng báo chưa đọc được khóa.
- Dự án Google Cloud của khóa đã bật **Google Sheets API**.
- Mỗi file phải là **Google Sheet gốc**. File Excel (.xlsx) tải lên Drive thì mở ra, chọn Tệp → Lưu dưới dạng Google Trang tính, rồi dùng file mới.

**Cách thêm một nguồn:**
1. Vào **QUẢN TRỊ → Nguồn dữ liệu**. Đầu tab có khung ghi **email Service Account** (bôi đen để chép).
2. Mở file Google Sheet → **Chia sẻ** → thêm email đó với quyền **Người xem (Viewer)**.
3. Bấm **+ Thêm nguồn** và điền:
   - **Loại dữ liệu:** Danh sách thiết bị / Lịch sử bảo trì / Sửa chữa / Lịch Banquet. Lịch Banquet đọc theo **vị trí cột** (C = ngày, D = giờ, E = sự kiện, F = số khách, G = sảnh), không theo tên tiêu đề; mỗi lần đồng bộ **thay toàn bộ** lịch Banquet bằng nội dung sheet, nên hộp xem trước liệt kê rõ những dòng sẽ bị xóa.
   - **Nhãn:** tên gọi tự đặt, không trùng nhãn khác (tối đa 60 ký tự).
   - **ID hoặc đường link:** dán nguyên link `https://docs.google.com/spreadsheets/d/…` hoặc chỉ phần ID.
   - **Tên tab / vùng đọc:** `A:Z` (tab đầu tiên) hoặc ghi rõ tên tab, ví dụ `Sheet1!A:Z`. Tên tab có dấu cách thì ghi trong dấu nháy đơn, ví dụ `'Danh sách'!A:Z`.
   - **Hàng tiêu đề:** số dòng chứa tên cột (thường là 1). Ghi 0 nếu sheet không có dòng tiêu đề.
4. Bấm **Kiểm tra kết nối** (kiểm tra được cả khi chưa lưu). Thành công sẽ hiện các cột đọc được (A: tiêu đề…) và vài dòng mẫu. Xem đúng cột, đúng dữ liệu thì bấm **Lưu**.
5. Với nguồn đã lưu, bấm **Kiểm tra kết nối** ngay trên thẻ bất cứ lúc nào. Kết quả lần gần nhất được ghi lại kèm giờ.

**Nút trên mỗi thẻ:** **Sửa** (đổi nhãn, ID, vùng đọc…), **Tắt/Bật** (tạm dừng, không mất khai báo), **Xóa** (chỉ xóa khai báo trong ứng dụng, file Google Sheet và dữ liệu đã có trong ứng dụng không bị ảnh hưởng).

**Khi báo lỗi, làm gì:**

| Thông báo | Nguyên nhân và cách xử lý |
|---|---|
| "Sheet chưa được chia sẻ cho Service Account…" | Chưa chia sẻ file cho email Service Account. Làm bước 2 rồi kiểm tra lại |
| "Dự án Google Cloud … chưa bật Google Sheets API" | Bật Google Sheets API trong dự án Google Cloud của khóa. Chia sẻ lại sheet **không** hết lỗi này |
| "File này là Excel (.xlsx)…" | Chuyển sang Google Sheet gốc như phần chuẩn bị |
| "Không tìm thấy sheet có ID…" | Sai ID hoặc link. Dán lại nguyên link từ thanh địa chỉ |
| "Tên tab hoặc vùng đọc không đúng" | Tên tab sai chính tả hoặc đã đổi tên. Kiểm tra lại ô vùng đọc |
| "Khóa Service Account … thiếu hoặc sai" | Kiểm tra biến `GOOGLE_SA_KEY_JSON` trên Render |
| "Sheet không có dữ liệu trong vùng…" | Vùng đọc trống. Kiểm tra tab và vùng |

**Lưu ý an toàn:** repo này công khai, nên **không ghi Sheet ID thật vào code hay vào file SQL**. Chỉ nhập ID trên màn hình này. Mỗi lần thêm, sửa, bật/tắt, xóa nguồn đều ghi vào **Nhật ký thay đổi** (đối tượng "Nguồn Google Sheet"). Có thể quản lý bằng SQL trên Neon qua `docs/sql/sheet_sources.sql`, nhưng cách này không ghi nhật ký nên nên ưu tiên giao diện.

## Neon + Render

**Khuyến nghị tạo database Neon mới, trống, dành riêng cho bản hợp nhất.** Hai dự án gốc có lịch sử SQLx migration và bảng `users/sessions` khác cấu trúc. Không trỏ bản hợp nhất vào database Event Visual cũ hoặc database đang có migration history chưa đối chiếu; làm vậy có thể gây xung đột migration. Dữ liệu cũ cần được sao lưu và chuyển riêng sau khi đối chiếu schema.

1. Tạo PostgreSQL project/database mới trên Neon và lấy connection string từ mục **Connect**.
2. Tạo một Web Service trên Render từ repository này, runtime Docker.
3. Render đọc `render.yaml`. Đặt `DATABASE_URL`, `ADMIN_USERNAME`, `ADMIN_PASSWORD` trong Environment.
4. Nếu dùng quét mail, điền `MAIL_HOST`, `MAIL_PORT`, `MAIL_TLS`, `MAIL_USER`, `MAIL_PASSWORD`.
5. Nếu dùng đồng bộ BANQUET, điền `GOOGLE_SHEET_ID`, `GOOGLE_SHEET_RANGE`, `GOOGLE_SA_KEY_JSON`.
   Danh sách Google Sheet làm nguồn dữ liệu bảo trì (thiết bị / lịch sử bảo trì / lịch sử sửa chữa) cũng dùng `GOOGLE_SA_KEY_JSON`; muốn xem hoặc thêm nguồn bằng SQL trên Neon thì dùng `docs/sql/sheet_sources.sql` (chạy từng khối).
6. Đặt `COOKIE_SECURE=true` trên Render HTTPS.

**Sau mỗi lần deploy:** tên file giao diện (JS/WASM/CSS) đổi theo nội dung nên trình duyệt tự lấy bản mới, không cần xoá cache. Ai đang mở sẵn tab từ trước lần deploy TASK-100 thì bấm F5 một lần. Thanh xanh mảnh ở đầu trang nghĩa là đang tải; nếu thấy băng "Ứng dụng gặp lỗi…" ở đáy màn hình, bấm "Tải lại trang".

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
| 2026-12-12 | — | / (trang chủ); Kế hoạch năm, Lịch tháng, Lịch sử | Thêm thẻ **Quá hạn** dưới "Sắp đến hạn" ở trang chủ (mã, tên, ngày đến hạn đầu tiên chưa thực hiện, số ngày trễ, số kỳ); dòng lịch sử có ngày sau hôm nay giờ được tính là đã thực hiện (bỏ nhãn vàng "chưa tính vào kế hoạch") | `src/server/auto_plan.rs`, `src/api/dashboard.rs`, `src/pages/dashboard.rs`, `src/home/blocks.rs`, `src/components/history_table.rs`, `src/server/history.rs`, `src/api/history.rs` | Trang chủ: thẻ Quá hạn liệt kê thiết bị có kỳ quá hạn trong năm đang chọn; nhập lịch sử ngày mai (qua Google Sheet) thì ô tháng đó hiện ngày, không phải X |
| 2026-12-12 | — | mọi trang (nhất là `/`, `/dashboard`, `/equipment`, `/settings`, `/apps`) | Sửa lỗi vòng xoay "đang tải" hiện mãi ở góc phải dưới dù dữ liệu đã có (không liên quan Neon, không có yêu cầu mạng nào): vòng xoay giờ chỉ hiện khi khung xương thật sự nằm trên màn hình ≥ 2 giây và tắt ngay khi hết | `src/components/slow_hint.rs`, `src/components/equipment_table.rs`, `src/app.rs` | Mở `/`, `/equipment`, `/dashboard` rồi chờ 10 giây: không có vòng xoay; làm chậm server thì vòng hiện sau 2 giây và tắt khi có dữ liệu |
| 2026-12-12 | — | /settings | Bỏ tiêu đề "Cài đặt" và dòng mô tả ở đầu trang Cài đặt (tên trang đã có ở menu) | `src/pages/settings.rs`, `src/components/settings_sources.rs` | Mở Cài đặt → Nguồn dữ liệu: không còn tiêu đề "Cài đặt" và "Google Sheet", chỉ còn dòng mô tả; nhóm Mail vẫn có tiêu đề để tách nhóm |
| 2026-12-12 | — | /dashboard, / (khối Sắp đến hạn); mọi trang | "Sắp đến hạn" chỉ liệt kê thiết bị đến hạn trong 30 ngày tới (bỏ các thiết bị đã quá hạn, vì đã có thẻ "Trễ hạn"); bộ nhớ đệm phiên 10 giây; tiêu đề Server-Timing và log yêu cầu chậm | `src/api/dashboard.rs`, `src/server/auth/session.rs`, `src/server/timing.rs` | Tổng quan: khối Sắp đến hạn chỉ có dòng "Đến hạn ..."; DevTools → Network → một yêu cầu → Timing có dòng "app" |
| 2026-12-12 | — | / (Trang chủ), menu, nút Thêm/Sửa/Tải file | Tính năng bị tắt (hoặc không đủ quyền) thì ẨN: mục menu, nút, khối trang chủ; trang chủ thay 6 ô "SẮP CÓ" bằng lối tắt và các khối thật (thẻ số, biểu đồ tuần, sắp đến hạn, theo nhóm, lịch tiệc 7 ngày, sự kiện tuần, hoạt động gần đây), mỗi khối gắn một tính năng | `src/home/{blocks,config,mod}.rs`, `src/state.rs`, `src/components/{app_header,export_links}.rs`, `src/api/apps.rs`, `src/server/apps.rs` | Vào Quản trị → Ứng dụng, tắt một tính năng cho Người xem; đăng nhập tài khoản Người xem: mục đó biến mất khỏi menu và trang chủ |
| 2026-12-12 | — | mọi trang | Tải trang nhanh hơn: mỗi yêu cầu chỉ tra phiên đăng nhập một lần, "hôm nay" tính ngay trên server, các truy vấn độc lập chạy đồng thời, kết nối database không ping lại mỗi lần (chỉ khi rỗi lâu) | `src/server/auth/{session,middleware}.rs`, `src/server/apps.rs`, `src/api/auth.rs`, `src/server/auto_plan.rs`, `src/api/dashboard.rs`, `src/server/history.rs`, `src/server/db.rs` | Mở các trang, chuyển qua lại giữa Tổng quan / Kế hoạch năm / Lịch sử: vòng tròn tải góc phải dưới ít hiện hơn |
| 2026-12-12 | — | /maintenance/history, /import-export, /dashboard, /maintenance/monthly, /maintenance/annual | Lịch sử bảo trì thành danh sách các lần đã làm (Google Sheet, file, nhập tay) có nút Thêm lần bảo trì, Xóa, cột Kỳ kế tiếp; Nhập / Xuất chỉ còn nhập Lịch sử bảo trì từ CSV (dự phòng); ba thẻ công việc ở Tổng quan (Đã hoàn thành, Đang thực hiện, Trễ hạn) và biểu đồ theo tuần của tháng tính từ kế hoạch tự tính; Lịch tháng cắt tuần theo ranh giới tháng; bộ lọc có nút Xem kết quả | `src/server/history.rs`, `src/api/history.rs`, `src/api/import.rs`, `src/components/{history_table,history_forms,import_panels,plan_filters,charts}.rs`, `src/pages/{history,import_export,dashboard}.rs`, `migrations/0014_history_origin.sql` | Mở Lịch sử: thấy cột Nguồn; Nhập / Xuất: tải file mẫu, chọn file, xem trước; Tổng quan: biểu đồ có các tuần của tháng |
| 2026-12-12 | — | /maintenance/annual, /maintenance/monthly, /dashboard, /equipment/<mã>, file xuất | Kế hoạch năm và Lịch tháng chuyển sang TỰ TÍNH từ tần suất + ngày bảo trì gần nhất trong Lịch sử bảo trì (ô hiện ngày đã làm, X vàng/đỏ cho kỳ chưa làm), chỉ xem; thẻ Tổng quan, Sắp đến hạn, chi tiết thiết bị và file Excel/CSV dùng cùng kết quả; bỏ nút Lưu / Tạo từ năm trước / Đối soát và hai tính năng Sửa kế hoạch năm, Sửa lịch tháng | `src/server/auto_plan.rs`, `src/api/{plan,annual,monthly,dashboard,equipment}.rs`, `src/components/{plan_cell,plan_filters,annual_grid,monthly_grid,cards}.rs`, `src/pages/{annual,monthly,dashboard,equipment_detail}.rs`, `src/server/export/data.rs`, `src/apps.rs` | Mở Kế hoạch năm: mỗi thiết bị có tần suất một dòng, ô ngày xanh hoặc X; mở Lịch tháng; Tổng quan hiện thẻ Đã thực hiện / Chưa thực hiện |
| 2026-12-12 | — | mọi hộp thoại (Thêm nguồn, Sửa...), /settings | Sửa lỗi hộp thoại và thanh nổi nằm ngoài màn hình (bị tính theo khung trang cao thay vì màn hình): bỏ `backdrop-blur` của khung trang và đổi hiệu ứng `fade-up` sang `backwards`; trang Cài đặt không còn dòng breadcrumb "Cài đặt" trùng tiêu đề | `src/components/layout.rs`, `src/components/{nav,breadcrumb}.rs`, `style/tailwind.css` | Mở Cài đặt → Nguồn dữ liệu → + Thêm nguồn khi đã cuộn xuống: hộp nằm giữa màn hình |
| 2026-12-12 | — | QUẢN TRỊ, /settings, /events, /events/banquet | Thanh tab Cài đặt lên hàng menu con dưới QUẢN TRỊ (chọn tab bằng `?tab=`); tab "Nguồn Google Sheet" đổi tên **Nguồn dữ liệu**, chia nhóm Google Sheet và Mail; Lịch Banquet thành một nguồn Google Sheet quản lý như thiết bị, đồng bộ có hộp xem trước (migration 0013); quét mail chuyển vào nhóm Mail; bỏ nút ⟳ LÀM MỚI ở Lịch và ⟳ ĐỒNG BỘ ở Banquet; `/events/admin` chuyển về Cài đặt; chỉ còn một vòng tròn tải | `src/pages/settings.rs`, `src/components/{nav,app_header,settings_sources,settings_mail,settings_sheets,sheet_sync_modal,slow_hint}.rs`, `src/event_visual/{app,api}.rs`, `src/event_visual/server/banquet.rs`, `migrations/0013_banquet_source.sql` | Đăng nhập ADMIN → QUẢN TRỊ: hàng tab dưới menu; Nguồn dữ liệu có nhóm Google Sheet (thẻ Lịch Banquet) và Mail; /events và /events/banquet không còn nút đồng bộ |
| 2026-12-12 | — | mọi trang, nhất là điện thoại | Trang chủ `/` lại là Tổng quan, hub ứng dụng ở `/apps`; điện thoại có thanh ngang ở dòng cuối với nút dropdown chọn ứng dụng + mục con vuốt ngang; bỏ "Kỳ" và ô chọn năm khỏi thanh trên (mặc định năm hiện tại, ô "Năm" riêng ở từng trang cần năm); tiêu đề trang gọn; trang Thiết bị dạng thẻ; vòng tròn tải góc phải dưới; thanh tab Cài đặt kéo ngang; nhãn "Mã tài sản" | `src/components/{app_header,nav,icons,year_select,segmented,page,layout,equipment_table,equipment_form,slow_hint}.rs`, `src/pages/equipment_detail.rs`, `src/state.rs`, `src/app.rs`, `style/tailwind.css` | Chrome F12 → chế độ điện thoại (390 px): thanh dưới có nút ứng dụng, không tràn ngang; máy tính: không thấy thanh dưới |
| 2026-12-11 | TASK-104 | /settings, tab "Nguồn Google Sheet" (chỉ ADMIN) | Màn hình quản lý 3 loại nguồn Google Sheet: hiện email Service Account để chia sẻ sheet, thêm/sửa (dán ID hoặc link), bật/tắt, xoá, nút "Kiểm tra kết nối" (cả khi chưa lưu) kèm tiêu đề cột và dòng mẫu. Báo riêng khi Google Sheets API chưa bật và khi file là .xlsx; kiểm tra chỉ đọc thử vài dòng đầu thay vì cả vùng | `src/components/settings_sheets.rs`, `src/pages/settings.rs`, `src/server/sheets.rs`, `src/api/sheet_sources.rs` | Vào Cài đặt → Nguồn Google Sheet, thêm 3 nguồn, chia sẻ sheet cho email hiện ở đầu tab rồi bấm Kiểm tra kết nối |
| 2026-12-10 | TASK-103 | (nền, chưa có giao diện) | Bảng `sheet_sources` (migration 0009) lưu 3 loại nguồn Google Sheet cho dữ liệu bảo trì; code đọc Google tách ra `server/sheets.rs` (BANQUET dùng lại, hành vi giữ nguyên); 7 hàm ADMIN thêm/sửa/bật-tắt/xoá/kiểm tra kết nối (trả tiêu đề cột + 3 dòng mẫu); lời báo lỗi dễ hiểu; file SQL cho Neon. Chưa ghi dữ liệu bảo trì nào | `migrations/0009_sheet_sources.sql`, `src/server/{sheets,sheet_sources}.rs`, `src/api/sheet_sources.rs`, `src/event_visual/server/banquet.rs`, `docs/sql/sheet_sources.sql` | Chạy từng khối trong `docs/sql/sheet_sources.sql` trên Neon (khối 1 xem danh sách); "⟳ ĐỒNG BỘ" ở /events/banquet vẫn chạy như cũ |
| 2026-12-06 | TASK-102 | mọi trang; hộp "Cập nhật kết quả" ở /maintenance/history | Thanh xanh mảnh ở mép trên khi đang tải (lúc mở trang và lúc chuyển trang), dòng "Đang kết nối cơ sở dữ liệu…" khi chờ lâu, băng "Ứng dụng gặp lỗi… Tải lại trang" nếu trang bị lỗi; hộp Cập nhật kết quả báo "Không có thay đổi nào để lưu" ngay trong tầm nhìn; pool database đóng kết nối rỗi trước khi Neon ngủ | `src/app.rs`, `src/lib.rs`, `src/browser.rs`, `src/components/{slow_hint,equipment_table,execution_forms}.rs`, `src/server/db.rs`, `style/tailwind.css` | Chuyển trang bằng menu: thanh xanh chạy ở trên cùng; mở hộp Cập nhật trên dòng đã Hoàn thành, bấm Lưu không đổi gì: thấy thông báo ngay |
| 2026-12-06 | TASK-101 | /equipment, /equipment/<mã>, /maintenance/history, /maintenance/monthly | Dọn cảnh báo Console "đọc dữ liệu ngoài Suspense" ở các hộp thoại (Thêm/Sửa thiết bị, Cập nhật kết quả, Lưu lịch tuần, Đối soát); không đổi giao diện | `src/pages/equipment.rs`, `equipment_detail.rs`, `history.rs`, `monthly.rs` | Mở thẳng /equipment, bấm "Thêm thiết bị": hộp thoại hiện đủ nhóm, Console không cảnh báo |
| 2026-12-06 | TASK-100 | mọi trang (tải lại sau deploy) | Chống trang đơ do trình duyệt dùng nhầm JS/WASM cũ sau deploy: tên file giao diện có hash, header cache đúng loại, server tự kiểm khi khởi động; không đổi giao diện | `Cargo.toml`, `Dockerfile`, `src/app.rs`, `src/main.rs`, `src/server/{security,assets,mod}.rs` | Sau deploy: xem nguồn trang `/login` thấy `maintenance_dashboard.<chuỗi dài>.wasm`; mở app, bấm F5 một lần, đổi ô lọc ở /equipment |
| 2026-12-06 | TASK-098 | /events, /events/banquet, /events/admin, /events/<id> | Nền trắng ấm cho phần Sự kiện (thay xanh dương); README thêm "Giao diện hiện tại"; sửa chữ tên app/phụ đề (nay ở mọi trang) | `public/event-visual.css`, `README.md` | Mở `/events` cạnh `/dashboard` → cùng màu nền |
| 2026-12-06 | TASK-097 | mọi trang Bảo trì (cả `/settings`) | Thân trang đổi từ nền tối sang nền trắng ấm (`#faf7f2`), thẻ trắng, chữ nâu đen, màu nhấn đậm hơn; thanh tiêu đề, trang chủ, đăng nhập giữ nguyên | `style/tailwind.css` (khối `.theme-warm`), `src/components/layout.rs` | Mở `/dashboard`, `/equipment`, `/settings` → nền kem, chữ đọc rõ; mở `/` → vẫn tối |
| 2026-12-06 | TASK-096 | mọi trang | Một thanh tiêu đề chung (như trang chủ) cho mọi trang; menu con cho BẢO TRÌ và QUẢN TRỊ; bỏ menu icon, tab đáy, thanh EVENT // VISUAL, nút sáng/tối | `src/components/app_header.rs`, `src/components/nav.rs`, `src/components/layout.rs`, `src/event_visual/app.rs` | Mở `/dashboard`, `/events`, `/settings` → cùng một thanh; mục menu sáng đúng khu |
| 2026-12-06 | TASK-099 | /equipment, /maintenance/*, /settings, /import-export, /dashboard | Sửa lỗi bấm F5 / mở thẳng trang bị "đơ" (không bấm được); không đổi giao diện | `src/components/form.rs`, `src/pages/*.rs`, `src/components/settings_accounts.rs`, `src/components/export_links.rs` | Mở thẳng 127.0.0.1:3000/equipment, bấm F5, đổi ô lọc → bảng lọc lại |
| 2026-12-06 | TASK-095 | (tài liệu) README.md | Thêm "Bảng tra nhanh" ở đầu mục Cách đổi giao diện: đổi nền / font / tên / màu chữ ở file nào, dòng nào, tìm đoạn nào; sửa câu cảnh báo test — không đổi màn nào | `README.md` | Mở README → Cách đổi giao diện → Bảng tra nhanh |
| 2026-12-06 | TASK-094 | (tài liệu) README.md | Thêm mục "Cách đổi giao diện": đổi chữ, thẻ/ô, màu, menu, chữ các trang khác, hoàn tác/giữ lại, khi nào nhờ bot — không đổi màn nào | `README.md` | Mở README trên GitHub → mục "Cách đổi giao diện" |
| 2026-12-06 | TASK-090 | http://127.0.0.1:3000/ | Trang chủ mới kiểu bảng điều khiển tối: thanh trên, menu, 4 thẻ số, 6 ô "Sắp có", thanh đáy; đăng nhập xong vào trang chủ; menu trái phần Bảo trì có "Trang chủ" | `src/home/*`, `src/app.rs`, `src/components/nav.rs` | Đăng nhập → thấy trang chủ; so 4 số với trang `/dashboard`; thu nhỏ cửa sổ → xếp 1 cột |

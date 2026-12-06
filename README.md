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

## Cách đổi giao diện

Phần này dành cho việc tự sửa chữ, màu, thứ tự thẻ… trên máy mình. Trước khi sửa, hãy **kéo code mới về** (xem [Đồng bộ code về máy](#đồng-bộ-code-về-máy)) và báo nhóm để bot không sửa cùng file lúc đó.

Mẹo tìm nhanh: trong VS Code bấm **Ctrl+P** gõ tên file để mở; trong file bấm **Ctrl+F** gõ tên (vd `APP_NAME`). Số dòng ghi bên dưới chỉ để tham khảo, có thể lệch khi code đổi.

### 1. Đổi chữ trên trang chủ

File: `src/home/config.rs`

| Chữ trên màn | Sửa ở |
|---|---|
| Tên góc trái "TECH // VẬN HÀNH" | `APP_NAME` (khoảng dòng 8) |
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

⚠️ Sau khi bớt hoặc đổi thứ tự `KPIS`/`PANELS`, hay đổi nhãn thẻ số trong `kpi.rs`, app vẫn chạy bình thường. Nhưng **bộ kiểm tra tự động** (`cargo test`) sẽ báo sai, vì nó đang ghi nhớ cách sắp xếp cũ (test ở `src/home/config.rs` dòng 49–62 và `src/home/kpi.rs` dòng 184–210). Đây là chuyện bình thường: khi đẩy code, nhắn bot "cập nhật test trang chủ".

### 3. Đổi màu, cỡ chữ, khoảng cách

App dùng **Tailwind**: màu, cỡ và khoảng cách viết thẳng trong chữ `class="…"` của từng khối. Ví dụ `text-cyan-300` = chữ xanh ngọc, `bg-slate-900/60` = nền xám đậm trong suốt 60%, `text-3xl` = chữ rất to, `p-4` = khoảng đệm, `gap-4` = khoảng cách giữa các ô. Bảng màu tham khảo: https://tailwindcss.com/docs/colors

| Muốn đổi | Sửa ở |
|---|---|
| Màu nền tối toàn trang chủ | `src/home/mod.rs` dòng 65: `bg-[#0a0f1c]` (mã màu hex) |
| Khung 4 thẻ số (viền, nền, bo góc) | `src/home/kpi.rs` dòng 152 (`rounded-xl border border-white/10 bg-slate-900/60 p-4`) |
| Cỡ/màu con số lớn trong thẻ | `src/home/kpi.rs` dòng 123–125 (`text-3xl …`) |
| Khung 6 ô | `src/home/widgets.rs` dòng 79 |
| Đường xu hướng, vòng tròn % | `src/home/widgets.rs` dòng 38–39 và 66 (`stroke-cyan-400`, `fill-cyan-400/10`) |
| Màu nhãn xanh/cam trong thẻ | `src/home/kpi.rs` khoảng dòng 134–135 (`emerald` = xanh lá, `orange` = cam) |
| Nền tối phần Bảo trì | `src/components/layout.rs` dòng 28 |
| Màu phần Sự kiện `/events` | `public/event-visual.css`: giao diện sáng (mặc định) từ dòng 327, giao diện tối dòng 2–17 (vd `--cyan`, `--pink`) |

Ví dụ đổi màu nhấn **xanh ngọc → xanh dương** chỉ ở trang chủ:

1. VS Code: **Ctrl+Shift+H** (tìm và thay trong nhiều file).
2. Ô "Find": `cyan-`. Ô "Replace": `sky-`. Ô "files to include": `src/home`.
3. Xem trước danh sách rồi bấm **Replace All**.

Chỉ thay trong `src/home` để không đổi màu phần Bảo trì (phần Bảo trì cũng dùng `cyan-` ở nhiều chỗ khác).

Ví dụ đổi màu nền trang chủ: `bg-[#0a0f1c]` → `bg-[#0b1530]`.

### 4. Đổi mục menu

| Menu | Sửa ở |
|---|---|
| Hàng menu chữ trên trang chủ (TRANG CHỦ · BẢO TRÌ · LỊCH · BANQUET · QUẢN TRỊ) | `src/home/mod.rs`, hàm `HomeMenu`, các dòng `{item("BẢO TRÌ", "/dashboard")}` (khoảng dòng 179–185) |
| Menu icon bên trái phần Bảo trì (chữ hiện khi rê chuột) | `src/components/nav.rs`, `NAV_ITEMS` (dòng 9–18) |
| Thanh EVENT // VISUAL ở các trang `/events` | `src/event_visual/app.rs`, hàm `Header` (dòng 103–135), các mục menu dòng 121–124 |

Ví dụ đổi chữ một mục menu icon:

```rust
// trước
NavItem { label: "Lịch sử bảo trì", href: "/maintenance/history", icon: IconKind::History },
// sau
NavItem { label: "Thực hiện bảo trì", href: "/maintenance/history", icon: IconKind::History },
```

Chỉ đổi chữ hiển thị (phần đầu trong ngoặc kép). **Không đổi** phần `href: "/…"` (đường dẫn trang). Muốn thêm hoặc xoá mục menu thì nhờ bot, vì mảng `NAV_ITEMS` có ghi sẵn số mục `[NavItem; 8]` và một số test kiểm tra mục đầu.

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
| 2026-12-06 | TASK-094 | (tài liệu) README.md | Thêm mục "Cách đổi giao diện": đổi chữ, thẻ/ô, màu, menu, chữ các trang khác, hoàn tác/giữ lại, khi nào nhờ bot — không đổi màn nào | `README.md` | Mở README trên GitHub → mục "Cách đổi giao diện" |
| 2026-12-06 | TASK-090 | http://127.0.0.1:3000/ | Trang chủ mới kiểu bảng điều khiển tối: thanh trên, menu, 4 thẻ số, 6 ô "Sắp có", thanh đáy; đăng nhập xong vào trang chủ; menu trái phần Bảo trì có "Trang chủ" | `src/home/*`, `src/app.rs`, `src/components/nav.rs` | Đăng nhập → thấy trang chủ; so 4 số với trang `/dashboard`; thu nhỏ cửa sổ → xếp 1 cột |

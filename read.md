# Tài liệu kỹ thuật: Hub ứng dụng, công tắc theo tính năng, đồng bộ Google Sheet

Dành cho người tiếp tục phát triển. `README.md` mô tả cách chạy và triển khai; file này mô tả **logic** của hai phần được thêm sau:
(1) hub ứng dụng với công tắc bật/tắt theo app và theo tính năng, (2) đồng bộ Google Sheet (TASK-105).

Mỗi mục ghi rõ phần nào **đã được test** và phần nào **chưa kiểm chứng** (xem mục 11).

---

## 1. Ý tưởng chính

Hệ thống gồm ba lớp:

| Lớp | Là gì | Bật/tắt được? |
|---|---|---|
| **Lõi** | Đăng nhập, đổi mật khẩu, trang danh sách ứng dụng `/apps`, Cài đặt `/settings`, các hàm dùng chung (`current_user`, `current_month`, …) | Không. Để quản trị viên không tự khóa mình ra khỏi hệ thống |
| **App** | Một nhóm trang + một nhóm hàm server. Hiện có 4: `maintenance`, `events`, `banquet`, `mail` | Có, và có vai trò được dùng |
| **Tính năng** | Một phần nhỏ trong app (ví dụ "Sửa lịch tháng", "Đồng bộ Google Sheet") | Có, và có vai trò được dùng |

Quy tắc quyết định (một chỗ duy nhất: `decide` trong `src/server/apps.rs`):

1. **ADMIN luôn được vào và xem được mọi thứ**, kể cả app/tính năng đang tắt (công tắc chỉ dành cho người khác). Trên `/apps`, app đang tắt vẫn hiện cho admin kèm nhãn "Đang tắt · chỉ quản trị viên thấy".
2. Mục đang **tắt** thì chặn mọi vai trò khác.
3. Vai trò khác chỉ được vào nếu có trong danh sách `allowed_roles` của mục đó.
4. Chưa biết người dùng (`None`, chưa đăng nhập): chỉ bị chặn khi mục tắt. Việc bắt đăng nhập do lớp `require_login` và các hàm `require_*` lo.
5. Một yêu cầu phải qua **app trước, rồi tính năng**. Tắt cả app thắng mọi công tắc tính năng bên trong.
6. Hệ quả: tắt một tính năng **không** ngăn admin dùng nó (kể cả tính năng ghi như "Sửa lịch tháng"). Công tắc nhằm khóa người dùng khác; quyền hạn của admin vẫn do `require_admin` và các hàm `require_*` quyết định như cũ. Nếu sau này cần "tắt cho cả admin" hoặc "admin chỉ xem, không sửa", đổi trong `decide` và `guard`.

**Công tắc chỉ thu hẹp quyền, không mở rộng.** Mỗi tính năng có `min_role` (mức thấp nhất mà code cho phép). Ví dụ "Đồng bộ Google Sheet" có `min_role = ADMIN`: dù ai đặt EDITOR vào danh sách, server sẽ bỏ vai trò đó khi lưu (`clean_feature_roles`), và chính hàm server vẫn gọi `require_admin()`. Công tắc là lớp chặn **thêm**, không thay thế `require_*` trong từng hàm.

Hai lớp bảo vệ độc lập:
- **Lớp ngoài (middleware `guard`)**: chặn theo đường dẫn, theo công tắc.
- **Lớp trong (`require_user/editor/admin` trong từng hàm server)**: chặn theo vai trò cố định của code. Giữ nguyên, không được bỏ.

---

## 2. Luồng một yêu cầu

Thứ tự lớp trong `src/main.rs` (lớp thêm sau thì nằm ngoài):

```
yêu cầu → security_layer → require_login → guard → route/hàm server
```

`tests/security_audit.rs::main_layers_are_in_the_right_order` kiểm tra thứ tự này. Không đổi thứ tự: `guard` cần chạy sau `require_login`.

`guard` làm:

1. Lấy `path`. Tìm app: `apps::app_for_path(path)`. Không thuộc app nào (lõi) → cho qua.
2. Tìm tính năng: `apps::feature_for_path(path)`.
   - Với `/api/<app>/<tên hàm><hash>`: bỏ các chữ số cuối (hash xxh64 dạng số thập phân) để lấy tên hàm, tra trong `FEATURE_FNS`.
   - Với trang: tra `FEATURE_ROUTES` (luật đứng trước thắng, hỗ trợ `:param`).
3. Đọc `snapshot` (cài đặt mọi app và tính năng, cache 10 giây).
4. Chỉ tra phiên đăng nhập khi **thật sự cần biết vai trò** (xem `open_to_all` / `open_from`). Mặc định hầu hết yêu cầu không phải tra thêm database.
5. `decide` cho app, rồi cho tính năng. Bị chặn thì:
   - **Trang**: chuyển hướng 303 tới `/apps?app=<khóa app>&why=off|role` (thêm `&feature=<khóa tính năng>` nếu bị chặn ở mức tính năng). Trang hub hiện thông báo.
   - **Hàm server `/api/...`**: trả 403 kèm câu tiếng Việt.
6. Nếu **không đọc được cài đặt** (lỗi database), `guard` **cho qua** (fail-open): các hàm phía sau cũng cần database nên sẽ tự báo lỗi. Đây là lựa chọn có chủ đích; nếu muốn an toàn hơn thì đổi thành chặn, nhưng khi database lỗi cả hệ thống cũng không dùng được.

Sau khi đổi cài đặt, cache được xóa ngay trên tiến trình đó. Nếu chạy nhiều bản server song song thì bản khác có thể chậm tối đa 10 giây mới thấy thay đổi. [Suy luận từ code; chưa chạy nhiều bản để thử.]

---

## 3. Danh mục app

Nguồn duy nhất: `src/apps.rs` (`APPS`, `ROUTE_RULES`). Phần dưới là bản sao để đọc, nếu lệch thì **code là đúng**.

| Khóa | Tên | Trang mở | Vai trò mặc định |
|---|---|---|---|
| `maintenance` | Bảo trì thiết bị | `/dashboard` | ADMIN, EDITOR, VIEWER |
| `events` | Lịch sự kiện | `/events` | ADMIN, EDITOR, VIEWER |
| `banquet` | Banquet | `/events/banquet` | ADMIN, EDITOR, VIEWER |
| `mail` | Quét mail | `/events/admin` | chỉ ADMIN |

Đường dẫn → app (`ROUTE_RULES`, khớp theo đoạn đường dẫn, `/events` khớp `/events/12` nhưng không khớp `/eventsx`):
`/events/banquet`→banquet, `/events/admin`→mail, `/events`→events, và `/dashboard`, `/overview`, `/equipment`, `/maintenance`, `/import-export`, `/export` → maintenance.
`/api/<khóa app>/...` → app có khóa đó. Mọi đường dẫn khác (kể cả `/`, `/login`, `/settings`, `/api/<hàm lõi>`) là lõi.

Trang chủ `/` là **Tổng quan KPI** (`src/home`), như trước khi có hub. Danh sách ứng dụng (hub) ở `/apps` (`src/pages/hub.rs`); `/overview` là đường dẫn cũ của Tổng quan, vẫn mở được.

---

## 4. Danh mục tính năng

Nguồn duy nhất: `src/apps.rs` (`FEATURES`, `FEATURE_FNS`, `FEATURE_ROUTES`). Bảng dưới sinh từ code lúc viết tài liệu.
"Mức tối thiểu" là `min_role`. Khi mới tạo, vai trò được dùng = mọi vai trò từ mức tối thiểu trở lên.

#### Bảo trì thiết bị (`maintenance`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `maintenance.overview` | Tổng quan | Chỉ xem trở lên | `/dashboard`, `/overview` | `dashboard_data` |
| `maintenance.equipment_view` | Xem thiết bị | Chỉ xem trở lên | `/equipment/*` | `list_equipment`, `equipment_filter_options`, `get_equipment_detail`, `equipment_maintenance_log` |
| `maintenance.equipment_edit` | Thêm, sửa, ẩn thiết bị | Biên tập viên trở lên | — | `create_equipment`, `update_equipment`, `hide_equipment` |
| `maintenance.annual_view` | Xem kế hoạch năm | Chỉ xem trở lên | `/maintenance/annual` | `list_annual_plan` |
| `maintenance.monthly_view` | Xem lịch tháng | Chỉ xem trở lên | `/maintenance/monthly` | `list_monthly_grid`, `month_calendar` |
| `maintenance.history_view` | Xem lịch sử bảo trì | Chỉ xem trở lên | `/maintenance/history` | `list_history` |
| `maintenance.history_edit` | Thêm, xóa lịch sử bảo trì | Biên tập viên trở lên | — | `history_device_options`, `add_history_entry`, `delete_history_entry` |
| `maintenance.repairs` | Sửa chữa | Chỉ xem trở lên | `/maintenance/repairs` | `list_repairs` |
| `maintenance.export` | Tải file CSV/Excel | Chỉ xem trở lên | `/export/*` | — |
| `maintenance.import` | Nhập dữ liệu CSV (lịch sử bảo trì, dự phòng) | Chỉ quản trị viên | — | `preview_import`, `commit_import`, `list_imports` |
| `maintenance.sheet_sync` | Đồng bộ Google Sheet | Chỉ quản trị viên | — | `preview_sheet_sync`, `commit_sheet_sync` |

#### Lịch sự kiện (`events`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `events.week` | Lịch tuần | Chỉ xem trở lên | `/events` | `load_week` |
| `events.detail` | Chi tiết sự kiện | Chỉ xem trở lên | `/events/:id` | `get_event` |
| `events.stage` | Màn hình sân khấu | Chỉ xem trở lên | `/events/:id/stage` | `get_stage` |
| `events.pdf` | Xuất PDF | Chỉ xem trở lên | `/events/:id/pdf` | — |

#### Banquet (`banquet`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `banquet.view` | Xem lịch tiệc | Chỉ xem trở lên | `/events/banquet` | `load_banquet`, `load_banquet_week` |
| `banquet.sync` | Đồng bộ banquet | Chỉ quản trị viên | — | `preview_banquet_sync`, `commit_banquet_sync` |

#### Quét mail (`mail`)

| Khóa | Tên | Mức tối thiểu | Trang/đường dẫn | Hàm server |
|---|---|---|---|---|
| `mail.scan` | Quét mail theo ngày | Chỉ quản trị viên | — | `scan_mail` |
| `mail.refresh` | Làm mới kết quả quét | Chỉ quản trị viên | — | `refresh_mail` |

Ghi chú:
- Tính năng nào có "Trang/đường dẫn" là `—` thì chỉ chặn ở mức hàm server (nút vẫn hiện nhưng bấm sẽ nhận lỗi).
- `/events/admin` và `/import-export` **không gắn tính năng** nào ở mức trang (chỉ xét ở mức app). `/import-export` chứa cả nhập lẫn tải file nên chặn ở mức hàm server.
- Hàm lõi không thuộc tính năng nào: `current_month` (lấy tháng hiện tại; dùng ở trang lịch tháng và các nút tải file, không còn dùng ở thanh trên), `current_user` (Event Visual), toàn bộ `auth.rs`, `settings.rs`, `sheet_sources.rs`, `apps.rs`.
- "Đồng bộ Google Sheet" nằm trong app Bảo trì (theo tiền tố mã nguồn), còn **quản lý nguồn Google Sheet** (thêm/sửa link sheet) vẫn ở lõi Cài đặt.

---

## 5. Cơ sở dữ liệu

| Migration | Nội dung |
|---|---|
| `0009_sheet_sources.sql` | Bảng `sheet_sources` (nguồn sheet; `kind` ∈ `equipment`, `maintenance_log`, `repair_log`) |
| `0010_sheet_sync.sql` | Cột `equipment.device_code`; bảng `maintenance_log_entries`, `repair_log_entries` |
| `0011_app_hub.sql` | Bảng `app_settings(app_key PK, enabled, allowed_roles text[], updated_by, updated_at)` |
| `0012_feature_settings.sql` | Bảng `feature_settings(feature_key PK, …)` cùng cấu trúc |

Cả hai bảng cài đặt có `CHECK (allowed_roles <@ ARRAY['ADMIN','EDITOR','VIEWER'])`.

- **Danh sách app/tính năng nằm trong code**, không nằm trong database. Database chỉ lưu **cài đặt**. Mục chưa có dòng thì dùng mặc định trong code.
- Khi khởi động, `ensure_defaults` (gọi trong `main.rs` sau `seed_admin`) thêm dòng mặc định cho app/tính năng mới bằng `INSERT … ON CONFLICT DO NOTHING`, **không ghi đè** cài đặt đã đổi. Thêm app/tính năng mới **không cần viết migration**.
- Mỗi thay đổi thật ghi một dòng vào `maintenance_history` với `entity_type = 'app'`, `action = 'UPDATE'`, `entity_id = NULL` (khóa `entity_id` là UUID nên không dùng được cho khóa chữ), `summary` nêu tên, `before_data`/`after_data` là JSON. Đặt lại đúng giá trị cũ **không** ghi thêm. Tab Nhật ký trong Cài đặt gọi loại này là "Ứng dụng".
- Việc sửa dùng transaction với `SELECT … FOR UPDATE` để hai quản trị viên sửa cùng lúc không ghi chồng.

### Lưu ý khi viết migration (đã gặp sự cố thật)

sqlx lưu **SHA-384 của đúng các byte** của file migration. Nếu file được commit với dòng CRLF rồi sau đó thành LF (hoặc ngược lại), lần deploy sau báo `migration N was previously applied but has been modified`. Sự cố này đã xảy ra với migration 9 trên Render và đã được sửa bằng cách cập nhật `_sqlx_migrations.checksum` thủ công.
**Chưa có** file `.gitattributes` để chống tái diễn. Đề xuất (chưa áp dụng): thêm `migrations/*.sql text eol=lf`.
Không bao giờ sửa file migration đã áp dụng lên database thật; thêm migration mới.

---

## 6. Hàm server và tiền tố

Mỗi hàm server của một app phải có `#[server(prefix = "/api/<khóa app>")]`. URL thực tế là `/api/<khóa app>/<tên hàm><hash>`, trong đó hash là xxh64 dạng số thập phân (đã đối chiếu mã nguồn `server_fn_macro` 0.8.12).

Hệ quả bắt buộc:
- **Tên hàm server của app không được tận cùng bằng chữ số**, vì `guard` bỏ chữ số cuối để lấy tên hàm.
- Hàm lõi **không** có `prefix`.
- Mỗi hàm server có tiền tố app phải có đúng một dòng trong `FEATURE_FNS`, trỏ tới tính năng **cùng app**.
- Mọi hàm server mới phải thêm vào danh sách USER/EDITOR/ADMIN trong `tests/security_audit.rs` và gọi `require_*` tương ứng (test đó đọc mã nguồn và sẽ fail nếu thiếu).

---

## 7. Giao diện

| File | Việc |
|---|---|
| `src/pages/hub.rs` | Trang `/apps`: thẻ app mà người dùng được vào; thông báo khi bị chuyển về từ `/apps?app=…&why=…&feature=…` |
| `src/components/settings_apps.rs` | Tab "Ứng dụng" trong Cài đặt (chỉ ADMIN): công tắc + ô chọn vai trò cho app, và cho từng tính năng bên dưới. Tính năng chỉ hiện ô vai trò từ `min_role` trở lên |
| `src/state.rs` | `AppsContext` (kết quả `my_apps`), `app_visible` |
| `src/components/nav.rs`, `app_header.rs` | Menu chính/phụ ẩn mục của app đang tắt hoặc không đủ quyền. Khi đang tải hoặc lỗi thì **vẫn hiện** (không giấu nhầm) |
| `src/api/apps.rs` | `my_apps` (mọi người dùng), `list_apps_admin`, `set_app_enabled`, `set_app_roles`, `set_feature_enabled`, `set_feature_roles` (ADMIN) |

Giới hạn đã biết: menu **chỉ ẩn theo app**, chưa ẩn theo tính năng. Nút của tính năng đã tắt (ví dụ nút "Sửa") vẫn hiện, bấm vào sẽ nhận 403 / thông báo lỗi từ server. Chặn thật nằm ở server, nên không có lỗ hổng quyền; chỉ là trải nghiệm chưa gọn. Muốn ẩn nút thì cần đưa danh sách tính năng được phép vào `AppsContext`.

Tắt app A **không chạm** app B ở lớp chặn. Nhưng nếu một trang của A có gọi hàm server của B thì tắt B sẽ làm phần đó của trang A lỗi. Chưa rà soát đầy đủ điểm này [Chưa xác minh].

### 7.1 Khung giao diện, thanh ứng dụng điện thoại, ô chọn năm

Hướng dẫn tự sửa chữ/màu/kích thước cho người không chuyên nằm ở `README.md`, mục "Cách đổi giao diện" → 8. Phần dưới đây ghi **logic**.

| Phần | Việc làm | Ghi chú kỹ thuật |
|---|---|---|
| `src/app.rs` | Bảng route. `/` và `/overview` → `home::HomePage` (Tổng quan); `/apps` → `pages::hub::HubPage`. Meta viewport có `viewport-fit=cover` | `viewport-fit=cover` để `env(safe-area-inset-bottom)` chừa chỗ cho thanh cử chỉ của điện thoại |
| `src/components/app_header.rs` | `TopRow` (thanh trên mỏng), `MainMenu` + `SubMenu` (máy tính, `hidden … md:flex`), `BottomNav` (điện thoại, `md:hidden`) | `BottomNav` cố định ở đáy (`fixed inset-x-0 bottom-0`); nút trái bật/tắt `open`, danh sách `absolute bottom-full`; lớp phủ trong suốt `fixed inset-0` đóng danh sách khi bấm ra ngoài; một `Effect` theo `path` đóng danh sách sau khi chuyển trang. Dải tab bên phải là `sub_items(current)` trong `overflow-x-auto` |
| `src/components/nav.rs` | `SECTIONS`, `MAINTENANCE_SUB`, `active_section(path)` | Dùng chung cho thanh máy tính và thanh điện thoại. Mục QUẢN TRỊ chỉ hiện cho ADMIN, trỏ tới `/settings`; hàng menu con của nó là `SETTINGS_TABS` (các tab Cài đặt, chọn bằng `?tab=<khóa>`, khóa hợp lệ lấy qua `settings_tab_key`, mặc định `users`). Quét mail là nhóm Mail trong tab `sources` (`settings_sources.rs` + `settings_mail.rs`); `/events/admin` chỉ còn chuyển hướng về `/settings?tab=sources` và vẫn thuộc app `mail` ở luật chặn theo app; mục có `app: Some(khóa)` ẩn theo `app_visible` |
| `src/state.rs` | `YEARS`, `year_at_vn`, `clamp_year`, `current_year()`, `AppState.year` | Năm mặc định = năm hiện tại giờ Việt Nam (UTC+7). `year_at_vn` là hàm thuần, server và trình duyệt cùng dùng để năm lúc hydrate khớp bản render ở server. `clamp_year` ép về khoảng `YEARS` |
| `src/components/year_select.rs` | `YearSelect`: ô chọn năm gắn với `AppState.year` | Thay cho ô năm trên thanh trên. Đặt trong `PageHeader` của Kế hoạch năm, Lịch sử, Dashboard và đầu Tổng quan `/` |
| `src/components/segmented.rs` | Thanh tab dạng viên thuốc (Cài đặt) | `overflow-x-auto` + `touch-pan-x` + `overscroll-x-contain`; nút `shrink-0 whitespace-nowrap` nên không xuống dòng mà kéo ngang. Phương án xuống dòng (nhánh `fix-segmented-wrap`) đã bỏ |
| `src/components/layout.rs` | `Frame`: điện thoại tràn hết bề ngang, không viền; từ `sm` bo tròn | |
| `src/components/page.rs` | `PageHeader`: điện thoại chữ nhỏ, ẩn mô tả | `breadcrumb.rs` ẩn dưới `sm` |
| `src/components/equipment_table.rs` | Dưới `md`: danh sách thẻ; từ `md`: bảng | Cột `model_code` có nhãn "Mã tài sản" (xem 7.2) |
| `src/components/slow_hint.rs` | `SlowSpinner` (đặt một lần ở `app.rs`, ngoài khung) kiểm tra mỗi 250 ms xem trang có phần tử mang thuộc tính `data-slow-hint` không (khung xương `TableSkeleton` và `RoutingMarker` khi đang chuyển trang); thấy liên tục ≥ 2 giây thì vẽ đúng một `.slow-spinner`, hết thấy thì tắt ngay. Không còn bộ đếm theo vòng đời component | CSS trong `style/tailwind.css`; điện thoại nâng lên trên thanh dưới (`3.5rem`). **Lý do:** khi hydrate, Leptos dựng khung xương của `Suspense`/`Transition` và chạy Effect của nó dù không hiện và không gỡ, nên bộ đếm cũ kẹt > 0 và vòng xoay hiện mãi (đã đo trên `/`, `/equipment`, `/dashboard`, `/settings`, `/apps`) |
| `style/tailwind.css` | `body:has(.bottom-nav)` thêm `padding-bottom` dưới 768 px; `.slow-spinner` | Số `3.5rem` phải khớp độ cao thanh dưới (`h-14` trong `BottomNav`) |

Quy ước màn hình: Tailwind `sm` = 640 px, `md` = 768 px. "Điện thoại" trong mã là dưới 768 px. Ba chỗ cùng dùng mốc 768 px phải đổi cùng nhau: `md:` ở `BottomNav`/`MainMenu`/`SubMenu`, và hai `@media` trong `style/tailwind.css`.

Điểm cần biết:
- Guard chặn trang của app tắt bằng 303 về `/apps?app=<khóa>&why=<lý do>` (thêm `&feature=<khóa>` khi bị chặn ở mức tính năng). Trước đây đích là `/`.
- `current_month` không còn được thanh trên dùng.
- Thêm một trang cần đổi năm: đặt `<YearSelect />` vào `PageHeader` của trang đó.

### 7.2 Nhãn "Mã tài sản"

Giá trị cột `model_code` (hiển thị ở bảng, thẻ điện thoại, form, trang chi tiết) là **mã tài sản do kế toán quyết định** (theo xác nhận của người dùng). Giao diện gắn nhãn "Mã tài sản". Tên cột database `model_code` và tiêu đề "MÃ THIẾT BỊ" trong file CSV xuất/nhập **không đổi**, để nhập lại file đã xuất vẫn ánh xạ đúng. Với đồng bộ Google Sheet: cột `MODEL` (cột G) vào `model_code`, cột `MÃ THIẾT BỊ` (cột D) vào `device_code`; nhập CSV kế hoạch năm thì cột `MÃ THIẾT BỊ` vào `model_code`. Hai nguồn này khác nhau, nên cùng một cột `model_code` có thể mang ý nghĩa khác tùy nguồn [Chưa xác minh: dữ liệu thật của người dùng]. `device_code` chưa hiển thị ở đâu.

---

## 8. Cách thêm mới

### 8.1 Thêm một app mới

1. `src/apps.rs`: thêm một dòng `AppDef` vào `APPS` và các luật trang vào `ROUTE_RULES`.
2. Gắn `#[server(prefix = "/api/<khóa>")]` cho mọi hàm server của app.
3. Thêm tính năng vào `FEATURES`, hàm vào `FEATURE_FNS`, trang vào `FEATURE_ROUTES` (xem 8.2).
4. Thêm hàm vào `tests/security_audit.rs` và gọi `require_*`.
5. Nếu app có menu riêng: thêm `Section` trong `src/components/nav.rs` với `app: Some("<khóa>")`.
6. Khởi động server: dòng cài đặt mặc định tự được tạo. Không cần migration.

### 8.2 Thêm một tính năng vào app có sẵn

1. `FEATURES`: `FeatureDef { key: "<app>.<tên>", name, description, min_role }`. Khóa có dạng `<khóa app>.<tên>`; khóa được lưu trong database nên **không đổi tên** sau khi đã dùng.
2. `FEATURE_FNS`: `("<tên_hàm_server>", "<khóa tính năng>")` cho từng hàm.
3. `FEATURE_ROUTES` nếu có trang riêng (luật cụ thể hơn đặt trước).
4. Chạy test (mục 10). Test sẽ chỉ ra hàm nào chưa được xếp.

### 8.3 Test sẽ bắt những lỗi nào

- `tests/app_isolation.rs::every_server_function_has_the_prefix_of_its_app`: hàm của app thiếu/sai `prefix`, hàm lõi lỡ có `prefix`.
- `tests/app_isolation.rs::every_app_function_belongs_to_a_feature_of_the_same_app`: hàm chưa thuộc tính năng nào, thuộc tính năng của app khác, tên hàm tận cùng bằng số, dòng thừa trong `FEATURE_FNS`.
- `src/apps.rs` (unit test): khóa trùng, tính năng trỏ tới app không tồn tại, luật trang trỏ tới tính năng khác app.
- `tests/security_audit.rs`: hàm server thiếu `require_*`, thứ tự lớp trong `main.rs`.

---

## 9. Đồng bộ Google Sheet (TASK-105)

Một chiều **sheet → ứng dụng**. Không bao giờ ghi ngược vào sheet.

**Cấu hình**
- Mỗi nguồn là một dòng `sheet_sources` (`kind`, `label`, `sheet_id`, `sheet_range` mặc định `A:Z` gồm cả tên tab nếu có, `header_row` mặc định 1, `is_active`; mỗi `label` và mỗi cặp `sheet_id`+`sheet_range` là duy nhất), quản lý ở Cài đặt → nguồn Google Sheet (`src/server/sheet_sources.rs`).
- Khóa Service Account: biến `GOOGLE_SA_KEY_JSON` (nội dung JSON) hoặc `GOOGLE_SA_KEY_FILE` (đường dẫn). Trên Render dùng `GOOGLE_SA_KEY_JSON` (`sync: false` trong `render.yaml`). Phải là khóa dạng **JSON**, không phải P12. Sheet phải được chia sẻ cho email của Service Account.
- **Repo công khai**: không đưa ID sheet thật, `.env`, khóa vào code, SQL hay git. `.env`, `secrets/`, `data/` đã nằm trong `.gitignore`.
- `GOOGLE_SHEETS_API_BASE` chỉ dùng cho test (máy chủ giả).

**Hai bước** (`src/api/sheet_sync.rs`, chỉ ADMIN, mỗi bước nhận `source_id`): `preview_sheet_sync` rồi `commit_sheet_sync`. Nguồn đang tắt (`is_active = false`) bị từ chối.
- Xem trước: chạy **đủ mọi bước trong một transaction rồi hoàn tác**, nên số liệu xem trước là số liệu thật sẽ ghi.
- Lưu: đọc lại sheet, kiểm tra lại từ đầu rồi ghi.
- Nút "Kiểm tra kết nối" ở Cài đặt chỉ đọc thử vài dòng, **không** đồng bộ.

**Ghép cột theo TÊN tiêu đề, không theo chữ cái cột** (`parse.rs`). So tên không phân biệt hoa thường và bỏ mọi khoảng trắng. Thiếu cột bắt buộc → `SyncError::Blocked` (chặn, không ghi gì).

| Nguồn | Cột bắt buộc | Cột khác |
|---|---|---|
| `equipment` | ID THIẾT BỊ, NHÓM THIẾT BỊ, TÊN THIẾT BỊ | LOẠI, MÃ THIẾT BỊ, VỊ TRÍ, MODEL, TẦN SUẤT BẢO TRÌ |
| `maintenance_log` | NGÀY BẢO TRÌ, ID THIẾT BỊ | NHÓM, LOẠI, TÊN, VỊ TRÍ, HÌNH THỨC, NỘI DUNG BẢO TRÌ, HÌNH ẢNH, NGƯỜI THỰC HIỆN, NGƯỜI HỖ TRỢ, GHI CHÚ |
| `repair_log` | NGÀY GHI NHẬN, ID THIẾT BỊ, TÊN THIẾT BỊ, TÌNH TRẠNG/ MÃ LỖI | NGÀY BẮT ĐẦU/HOÀN THÀNH SỬA CHỮA, VỊ TRÍ, NGUYÊN NHÂN, PHƯƠNG ÁN SỬA CHỮA, TÌNH TRẠNG SAU SỬA CHỮA, NGƯỜI NHẬP, NGƯỜI HỖ TRỢ, GHI CHÚ |

**Quy tắc từng loại**
- **Thiết bị**: khóa là ID (`equipment.code`). Có dòng mới / dòng đổi (liệt kê từng trường đổi) / không đổi / có trong database mà không còn trong sheet. Cột D "MÃ THIẾT BỊ" lưu ở `equipment.device_code`, tách khỏi `code` (cột A) và `model_code` (MODEL). Tần suất được chuẩn hóa về nhãn chuẩn; nhãn "Chưa đặt" / "Không áp dụng" được chấp nhận.
- **Lịch sử bảo trì**: lưu vào `maintenance_log_entries`; kế hoạch năm/tháng và Tổng quan tự tính từ bảng này (mục 9b). (Câu cũ "không tự đánh dấu đã làm vào lịch tuần" đã hết hiệu lực: lịch tuần thủ công đã bỏ.) Chống nhập lặp bằng `fingerprint` = SHA-256 của (ngày, ID, hình thức, nội dung) + số lần xuất hiện (`#1`, `#2`…), nên đồng bộ lại nhiều lần không nhân đôi dòng; hai dòng giống hệt trong sheet vẫn là hai dòng. ID chưa có trong danh sách thiết bị vẫn nhập được (không dùng khóa ngoại) và tự khớp khi thiết bị được thêm sau; các ID lạ được đếm một lần cho mỗi mã và liệt kê để bổ sung.
- **Sửa chữa**: bắt buộc có ngày ghi nhận. `equipment_code` có thể trống (khi đó `title` mô tả sự cố). Vân tay chỉ gồm cột ổn định (ngày ghi nhận, ID, tên, tình trạng/mã lỗi); các cột tiến độ (ngày bắt đầu/hoàn thành, nguyên nhân, phương án, tình trạng sau) **không** vào vân tay vì được điền dần, nên đồng bộ lại **cập nhật** dòng cũ thay vì tạo dòng mới.
- Cột có dữ liệu nhưng chương trình chưa lưu (`unsaved_columns`) được báo ở bản xem trước.

**Nguồn Lịch Banquet (`kind = 'banquet'`, migration 0013)**: cùng bảng `sheet_sources`, quản lý, kiểm tra kết nối, bật/tắt, xóa như các nguồn khác; đồng bộ có xem trước nhưng đi qua hai hàm riêng của app banquet (`preview_banquet_sync`, `commit_banquet_sync` trong `src/event_visual/api.rs`, chỉ ADMIN, thuộc tính năng `banquet.sync`). Logic ở `src/event_visual/server/banquet.rs`: `pick_columns` lấy cột theo **vị trí** (C=ngày, D=giờ, E=sự kiện, F=khách, G=sảnh), `parse_rows` bỏ dòng không có ngày hợp lệ (kể cả dòng tiêu đề), `plan` so với bảng `banquet_events` theo tập nhiều phần tử (dòng giống hệt vẫn là hai dòng) để ra dòng mới / không đổi / sẽ bị xóa, `run_rows` xem trước (không ghi) hoặc ghi. **Khác thiết bị**: đồng bộ thật **xóa rồi nạp lại toàn bộ** `banquet_events` trong một transaction, nên dòng không còn trong sheet bị xóa (hộp xem trước ghi rõ "SẼ BỊ XÓA"); sheet không có dòng ngày hợp lệ thì bị chặn và giữ nguyên dữ liệu. Mỗi lần đồng bộ thật ghi một dòng `IMPORT` vào `maintenance_history`. Hai biến môi trường cũ `GOOGLE_SHEET_ID` và `GOOGLE_SHEET_RANGE` không còn dùng cho nút đồng bộ (hàm `fetch_rows` cũ vẫn đọc chúng cho `load_banquet`). Nút đồng bộ cũ ở trang Banquet và nút làm mới mail ở trang Lịch đã bỏ.

**Cấu trúc mã**: `parse.rs` (thuần, không database, không mạng; dễ test), `db.rs` (đọc sheet, so với database, ghi), `mod.rs`.

**Nhãn mã**: người dùng xác nhận giá trị đang hiển thị (`model_code`) là mã tài sản do kế toán quyết định, nên giao diện (bảng, thẻ điện thoại, form, trang chi tiết) gắn nhãn "Mã tài sản". Tên cột trong database (`model_code`) và tiêu đề file xuất/nhập CSV ("MÃ THIẾT BỊ") giữ nguyên để không phá nhập/xuất. `device_code` (cột D của sheet) vẫn chưa hiển thị ở đâu; chưa rõ ý nghĩa nghiệp vụ của nó.

---

## 9b. Kế hoạch bảo trì tự động (không lưu, tính khi xem)

Kế hoạch năm và Lịch tháng **không còn là dữ liệu nhập tay**. `src/server/auto_plan.rs` tính từ hai nguồn: `equipment.frequency_months` (NULL = không áp dụng/chưa đặt, bị bỏ qua) và `maintenance_log_entries` (khớp `upper(equipment_code) = upper(equipment.code)`).

- `load_devices(pool, search, group, from, to)`: thiết bị đang quản lý có tần suất, kèm ngày bảo trì gần nhất của TOÀN BỘ lịch sử và các ngày nằm trong kỳ xem. `load_one` cho trang chi tiết.
- `due_dates(last, freq, from, to)`: `last + k × freq` (k ≥ 1), cộng thẳng từ `last` bằng `chrono::Months` nên không lệch ngày cuối tháng (31/01 + 2 tháng = 31/03).
- `compute_cells(device, ranges, today)`: mỗi khoảng (tháng, hoặc tuần cắt theo ranh giới tháng) thành `PlanCell::Done` (có ngày bảo trì trong khoảng, hiện ngày gần nhất, `tip` liệt kê hết), `PlanCell::Due { overdue }` (có kỳ đến hạn, chưa làm) hoặc `Empty`. Kỳ cũ hơn ngày gần nhất không được dựng lại.
- `stats`, `matches_status`, `devices_per_cell`: tổng hợp cho trang, Tổng quan và biểu đồ. Đơn vị "lượt" = ô (thiết bị × tháng hoặc tuần).
- Kiểu dữ liệu dùng chung nằm ở `src/api/plan.rs` (`PlanCell`, `PlanStats`, mã trạng thái lọc).
- Hàm server còn lại cho phần này: `list_annual_plan`, `list_monthly_grid`, `month_calendar`, `dashboard_data` (số thẻ, biểu đồ, Sắp đến hạn = kỳ kế tiếp rơi vào từ hôm nay đến 30 ngày tới; thiết bị đã quá hạn KHÔNG nằm ở đây; có `overdue` + `overdue_total` riêng = thiết bị có kỳ trong NĂM đang chọn đã đến hạn (trước hôm nay) mà kỳ đó chưa có thực hiện, tính bằng `auto_plan::overdue_dues`, cùng quy tắc với ô quá hạn của Kế hoạch năm; thẻ "Quá hạn" ở trang chủ), `get_equipment_detail` (khung Kế hoạch bảo trì); file xuất `export/annual`, `export/monthly`.
- Đã XÓA: `save_annual_plan`, `copy_annual_plan`, `preview_copy_plan`, `save_monthly_schedule`, `reconcile_month` và hai tính năng `maintenance.annual_edit`, `maintenance.monthly_edit`. `server/annual.rs`, `server/monthly.rs` bị xóa.
- Mọi dòng lịch sử có ngày đều được tính là "đã bảo trì" và là "ngày bảo trì gần nhất", kể cả ngày sau hôm nay (người dùng yêu cầu 12/12/2026: có ngày là tính). Thêm tay và nhập file CSV vẫn từ chối ngày sau hôm nay; dòng từ Google Sheet thì nhận như đã nhập.
- Tuần của Lịch tháng: `weeks_in_month(year, month)` (mọi tuần thứ Hai–Chủ nhật có ngày trong tháng) và `auto_plan::week_ranges(weeks, year, month)` cắt mỗi tuần theo ranh giới tháng, nên một ngày chỉ nằm ở tháng của nó. `weeks_of_month` (quy tắc ngày thứ Năm) không còn dùng cho kế hoạch.
- Test: 12 test đơn vị trong `auto_plan.rs` (có đúng ví dụ 01/01 + 6 tháng = 01/07) và `tests/auto_plan_pg.rs` (PostgreSQL thật: khớp ID hoa/thường, trùng ngày, thiết bị ẩn, không tần suất, lọc nhóm/tìm kiếm).

## 9c. Lịch sử bảo trì, nhập file dự phòng, thêm tay (migration 0014)

- `maintenance_log_entries` có thêm `origin` (`sheet` mặc định, `file`, `manual`) và `created_by`. Nhật ký nhập `import_logs.kind` có thêm `HISTORY` (giữ `ANNUAL`/`WEEKLY` để xem nhật ký cũ).
- `src/server/history.rs`: `list` (bộ lọc năm/tháng/nhóm/nguồn/tìm kiếm, phân trang, thống kê theo nguồn, "Kỳ kế tiếp" chỉ ở dòng gần nhất của thiết bị có tần suất), `add_entry`, `delete_entry` (chỉ `file`/`manual`), `import_file` (dùng `parse_maintenance` của đồng bộ sheet, nên cùng tên cột; xem trước = chạy thử rồi hoàn tác), `device_options`.
- Cả ba nguồn dùng chung `fingerprint` (ngày, ID, hình thức, nội dung + `#n`): cùng một lần bảo trì từ nhiều nguồn chỉ lưu một lần; nhập lại cùng file không nhân đôi.
- API: `src/api/history.rs` (`list_history`, `history_device_options`, `add_history_entry`, `delete_history_entry`), `src/api/import.rs` (`preview_import(file_name, text)`, `commit_import(file_name, text)`, `list_imports`, `TEMPLATE_CSV`). Xuất: bộ dữ liệu `history` (`/export/history`; tham số `status` mang nguồn dữ liệu).
- Ba thẻ Tổng quan: Đã hoàn thành = `year_plan.done`, Đang thực hiện = `year_plan.in_progress()` (đến kỳ chưa quá hạn), Trễ hạn = `year_plan.overdue`. Biểu đồ Tổng quan là cột theo tuần của tháng đang chọn (`DashboardData.week_plan`).
- Đã XÓA: `list_executions`, `list_assignees`, `save_execution`, `bulk_update_execution`, `src/server/execution.rs`, `src/api/execution.rs`, các component `execution_*`, nhập CSV Kế hoạch năm/Lịch tuần (`server/import/{annual,weekly,writer,service}.rs`) và `tests/import_real_files.rs`. Giữ lại `server/import/{csv_util,report,text}.rs` (dùng chung).
- Test: `tests/history_pg.rs` (PostgreSQL thật: thêm tay, trùng, ngày tương lai, ID lạ, nhập file + nhập lại, dấu vân tay chung với sheet, danh sách/lọc, xóa, nhật ký).

## 9d. Hiệu năng: giảm số vòng đi-về tới database

Database (Neon) ở xa server nên MỖI truy vấn nối tiếp cộng thêm độ trễ mạng; truy vấn trên bảng ~1.500 thiết bị / 18.000 dòng lịch sử chỉ mất vài chục mili giây, còn lại là chờ mạng. Quy tắc khi viết thêm trang/hàm server:
- **Tra phiên đăng nhập một lần mỗi yêu cầu.** `require_login` (và `apps::guard` cho đường `/api/`) đặt `session::RequestUser` vào `request.extensions`; `api::auth::request_user()` dùng lại, chỉ khi chưa có mới tra database theo cookie. `require_user`/`current_user` (cả của Event Visual) đều đi qua `request_user`. Giá trị chỉ sống trong một yêu cầu, không có bộ nhớ đệm giữa các yêu cầu, nên đăng xuất/khóa tài khoản có hiệu lực ngay như trước.
- **Bộ nhớ đệm phiên 10 giây** (`session.rs`: `cached`/`remember`/`clear_cache`): chỉ lưu phiên hợp lệ. `clear_cache()` được gọi sau khi đăng xuất, dọn phiên hết hạn, đổi quyền/tên (`admin::update`), khóa/mở khóa, đặt lại mật khẩu, đổi mật khẩu, nên các thao tác này có hiệu lực ngay trên server; chỉ khi sửa THẲNG trong database mới phải chờ tối đa 10 giây. Đã thử: admin khóa tài khoản thì lượt truy cập kế tiếp của tài khoản đó bị chặn ngay.
- **Đo thời gian** (`server/timing.rs`): mọi phản hồi có tiêu đề `Server-Timing: app;dur=<ms>` (DevTools → Network → Timing), yêu cầu xử lý quá 1 giây ghi log "Yêu cầu chậm: ..." (Render → Logs). Dùng để tách chậm do server (database) hay do mạng/tải file giao diện.
- **"Hôm nay" không hỏi database:** `auto_plan::today_vn()` (UTC+7). Trong SQL vẫn dùng `(now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date`.
- **Truy vấn độc lập thì chạy đồng thời** bằng `tokio::try_join!` (pool tối đa 5 kết nối): `load_devices`, `dashboard_data`, `equipment_filter_options`, `server/history.rs::list` (thống kê ‖ trang dòng; "dòng gần nhất của thiết bị" tính ngay trong truy vấn dòng).
- **Pool** (`server/db.rs`): không ping mỗi lần lấy kết nối nữa; chỉ ping khi kết nối đã rỗi từ `PING_IF_IDLE_SECS` (15 giây) trở lên. Kết nối rỗi quá `idle_timeout` (240 giây) vẫn bị đóng trước ngưỡng ~5 phút của Neon.
- Đo thử bằng database giả lập độ trễ (RTT 50 ms) trên 1.500 thiết bị + 18.000 dòng lịch sử, thời gian dựng trang phía server (SSR): Tổng quan `/` 1,48 → 0,45 s; `/dashboard` 1,19 → 0,35 s; Kế hoạch năm 0,72 → 0,29 s; Lịch tháng 0,97 → 0,29 s; Lịch sử 1,20 → 0,20 s; Thiết bị 0,59 → 0,27 s. Đây là số đo trên máy thử với độ trễ MÔ PHỎNG, không phải số đo trên Render + Neon thật.

## 9e. Tính năng bị tắt thì ẩn; trang chủ theo quyền

- `my_features()` (`api/apps.rs`, mọi tài khoản đăng nhập) trả khóa các tính năng tài khoản được dùng, tính bằng `server::apps::allowed_feature_keys` (app bật + đúng vai trò VÀ tính năng bật + đúng vai trò; ADMIN luôn thấy tất cả). Chỉ đọc bộ nhớ đệm cài đặt nên không tốn truy vấn. Client giữ trong `state::FeaturesContext`; `feature_visible`, `app_has_feature`, `nav_item_visible` quyết định hiện/ẩn. Đang tải hoặc lỗi thì coi là hiện (quyền thật vẫn do server chặn từng hàm và từng trang).
- Đã ẩn theo tính năng: mục menu con của BẢO TRÌ (`nav_item_visible`; Nhập / Xuất hiện khi còn `export` hoặc `import`), mục chính của app khi app hết tính năng nào dùng được (BẢO TRÌ trỏ vào mục con đầu tiên còn dùng được), nút Thêm/Xóa lịch sử (`history_edit`), nút Thêm/Sửa/Ẩn thiết bị (`equipment_edit`), nút tải CSV/Excel (`export`), phần nhập file (`import`, và chỉ quản trị viên). Không còn khung giải thích "Chỉ quản trị viên được nhập dữ liệu" hay dải vàng "Ứng dụng đang tắt".
- Trang chủ `/` (`src/home/blocks.rs`): hàng lối tắt (`config::SHORTCUTS`, mỗi lối tắt gắn tính năng) + khối theo tính năng: thẻ số, biểu đồ tuần, sắp đến hạn (5 dòng), theo nhóm = `maintenance.overview`; lịch tiệc 7 ngày (`upcoming_banquet`) = `banquet.view`; sự kiện tuần này (`load_week`) = `events.week`; hoạt động gần đây (`home_recent_activity`) = mọi tài khoản đăng nhập. Khối của tính năng bị tắt không được dựng và không gọi dữ liệu. 6 ô "SẮP CÓ" cũ đã bỏ. Trang `/dashboard` giữ nguyên.
- Test: `server::apps::tests::viewer_features_follow_switches_and_roles`, `home::config::tests::shortcuts_point_at_real_features`; `tests/security_audit.rs` thêm `my_features`, `home_recent_activity`; `tests/app_isolation.rs` thêm `upcoming_banquet`.

## 10. Chạy test

Yêu cầu: Rust nightly (theo `rust-toolchain.toml`), target `wasm32-unknown-unknown`.

```bash
# Test thuần (không cần database)
cargo test --features ssr --lib

# Test tích hợp với PostgreSQL thật
export TEST_DATABASE_URL=postgres://user:pass@127.0.0.1/ten_db_thu
cargo test --features ssr --test app_hub_pg --test sheet_sync_pg --test app_isolation --test security_audit

# Kiểm tra bản chạy trên trình duyệt (wasm)
cargo check --lib --no-default-features --features hydrate --target wasm32-unknown-unknown
```

**CẢNH BÁO:** `app_hub_pg` và `sheet_sync_pg` chạy `DROP SCHEMA public CASCADE` trên `TEST_DATABASE_URL`. Chỉ trỏ vào database thử, **không bao giờ** trỏ vào Neon thật. Không đặt `TEST_DATABASE_URL` thì các test này tự bỏ qua (và báo pass).

Máy ít RAM có thể bị kill khi biên dịch: dùng `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. File `main.rs` có `#![recursion_limit = "256"]` vì từng gặp `queries overflow the depth limit`.

Bộ test `import_real_files` (cần CSV thật trong `data/`) đã bị xóa cùng tính năng nhập Kế hoạch năm/Lịch tuần.

---

## 11. Đã kiểm chứng và chưa kiểm chứng

Cập nhật theo lần chạy gần nhất; xem lịch sử commit để biết bản nào.

**Đã chạy và đạt** (môi trường thử của người viết, PostgreSQL 16, không phải Neon):
- Test thuần và test tích hợp (mục 10), gồm một máy chủ axum thật + `reqwest` kiểm tra: tắt app, đổi vai trò app, tắt/bật tính năng, đổi vai trò tính năng, vai trò thấp hơn `min_role` bị bỏ, tắt app thắng tính năng, nhật ký đúng số dòng, khởi động lại không ghi đè.
- Biên dịch wasm/hydrate của giao diện hub, thanh ứng dụng điện thoại, `YearSelect`.
- Chụp ảnh bằng Chromium giả lập 320/360/390/430 px và 1280 px trên server thật (dữ liệu thử): không tràn ngang, thanh dưới nằm đáy và ẩn trên máy tính, không còn chữ "Kỳ", thanh tab Cài đặt đổi được `scrollLeft`.

**Chưa kiểm chứng:**
- Chưa bấm thử trong trình duyệt có wasm: danh sách chọn ứng dụng ở thanh dưới (mở/đóng, đóng khi chuyển trang), vuốt cảm ứng thật trên điện thoại. Bản thử không hydrate nên chỉ xem được phần render ở server.
- Chưa xem bố cục với dữ liệu thật (ảnh chụp dùng dữ liệu thử, các thẻ đang trống).
- Chưa mở giao diện trong trình duyệt thật cho bố cục tab Ứng dụng, thông báo trên hub.
- Chưa đọc Google Sheet thật (test dùng dữ liệu mẫu).
- Chưa chạy migration 0010, 0011, 0012 trên Neon thật.
- Chưa chạy nhiều bản server song song (cache 10 giây).
- Chưa rà soát việc trang của app này có gọi hàm server của app khác.

---

## 12. Việc còn mở

- (Đã xong) `.gitattributes` cho `migrations/*.sql` đã có.
- (Đã xong ở mục 9c) Trước đây còn ba chỗ dùng bảng cũ `maintenance_schedules`/`maintenance_executions`: trang Lịch sử `/maintenance/history`, ba thẻ "Công việc hoàn thành / chưa hoàn thành / quá hạn" ở Tổng quan, và nhập kế hoạch/lịch tuần từ CSV ở Nhập / Xuất.
- Ẩn nút của tính năng đã tắt trên giao diện (hiện chỉ chặn ở server).
- Quyết định có hiển thị `device_code` (cột D của sheet) hay không; nếu có thì đặt nhãn đúng.
- Nhánh `fix-segmented-wrap` (sửa thanh tab Cài đặt không cuộn được trên điện thoại) chưa merge, chưa có PR.

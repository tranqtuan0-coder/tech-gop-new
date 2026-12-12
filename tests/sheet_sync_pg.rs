//! TASK-105: kiểm thử đồng bộ sheet với PostgreSQL thật (không cần Google: dữ liệu sheet được đưa thẳng vào).
//! Bỏ qua (pass) khi không có biến môi trường TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public`
//! của database đó, nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::sheet_sources::SheetSourceRow;
use maintenance_dashboard::server::sheet_sync::db::{run_rows, SyncError};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|s| s.to_string()).collect()
}

fn source(kind: &str, label: &str) -> SheetSourceRow {
    SheetSourceRow {
        id: Uuid::nil(),
        kind: kind.to_string(),
        label: label.to_string(),
        sheet_id: "x".repeat(30),
        sheet_range: "A:Z".to_string(),
        header_row: 1,
        is_active: true,
        last_check_at: None,
        last_check_ok: None,
        last_check_message: None,
    }
}

/// Tạo bản ghi nguồn thật trong database (cần cho khóa ngoại và để ghi column_map).
async fn insert_source(pool: &PgPool, kind: &str, label: &str, sheet_id: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(kind)
    .bind(label)
    .bind(sheet_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let mut s = source(kind, label);
    s.id = id;
    s.sheet_id = sheet_id.to_string();
    s
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

fn equipment_sheet() -> Vec<Vec<String>> {
    vec![
        row(&[
            "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "MÃ THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL",
            "NCC BẢO TRÌ", "NĂM SẢN XUẤT", "HẠN BẢO HÀNH", "HÌNH THỨC", "TẦN SUẤT BẢO TRÌ", "TÌNH TRẠNG",
        ]),
        row(&["A0001", "Điện", "Tủ điện", "TD .01", "Tủ điện tầng 1", "Tầng 1", "MD-1", "", "", "", "", "6 tháng", ""]),
        row(&["A0002", "điện", "Đèn", "", "Đèn hành lang", "Tầng 2", "", "", "", "", "", "Không áp dụng", ""]),
        row(&["A0003", "Nước", "Bơm", "BM .01", "Bơm nước", "Hầm", "", "", "", "", "", "", ""]),
    ]
}

fn maintenance_sheet() -> Vec<Vec<String>> {
    vec![
        row(&[
            "NGÀY BẢO TRÌ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "TÊN THIẾT BỊ", "VỊ TRÍ", "HÌNH THỨC",
            "NỘI DUNG BẢO TRÌ", "HÌNH ẢNH", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ",
        ]),
        row(&["05/01/2025", "A0001", "Điện", "Tủ điện", "Tủ điện tầng 1", "Tầng 1", "Định kỳ", "Vệ sinh", "", "An", "", ""]),
        row(&["05/01/2025", "A0001", "Điện", "Tủ điện", "Tủ điện tầng 1", "Tầng 1", "Định kỳ", "Vệ sinh", "", "An", "", ""]),
        row(&["06/01/2025", "ZZ999", "Điện", "Tủ điện", "Thiết bị lạ", "Tầng 1", "Định kỳ", "Kiểm tra", "", "An", "", ""]),
    ]
}

fn repair_sheet(extra_cause: &str) -> Vec<Vec<String>> {
    vec![
        row(&[
            "NGÀY GHI NHẬN", "NGÀY BẮT ĐẦU SỬA CHỮA", "NGÀY HOÀN THÀNH SỬA CHỮA", "ID THIẾT BỊ", "TÊN THIẾT BỊ",
            "VỊ TRÍ", "Tình Trạng/ Mã lỗi", "NGUYÊN NHÂN", "PHƯƠNG ÁN SỬA CHỮA", "TÌNH TRẠNG SAU SỬA CHỮA",
            "NGƯỜI NHẬP", "NGƯỜI HỖ TRỢ", "GHI CHÚ",
        ]),
        row(&["10/01/2025", "", "", "A0001", "Tủ điện tầng 1", "Tầng 1", "Nhảy aptomat", extra_cause, "", "", "Bình", "", ""]),
        // Không có ID: vẫn phải nhập (tiêu đề lấy từ cột E)
        row(&["11/01/2025", "", "", "", "Cửa kính sảnh", "Sảnh", "Nứt kính", "", "", "", "Bình", "", ""]),
    ]
}

#[tokio::test]
async fn sheet_sync_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('tester', 'Tester', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // ---------------- Thiết bị ----------------
    let eq = insert_source(&pool, "equipment", "Thiết bị", &"a".repeat(30)).await;

    // Xem trước: không ghi gì
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), false).await.expect("preview");
    assert!(p.ok, "{}", p.message);
    assert!(!p.committed);
    assert_eq!(p.new_rows, 3);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 0, "preview phải hoàn tác");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment_groups").await, 0, "preview không tạo nhóm");
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history").await, 0);

    // Đồng bộ thật
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("commit");
    assert!(p.ok && p.committed, "{}", p.message);
    assert_eq!(p.new_rows, 3);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 3);
    // "Điện" và "điện" cùng một nhóm
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment_groups").await, 2);
    // Tần suất: 6 tháng / Không áp dụng / Chưa đặt
    let (label, months): (String, Option<i32>) =
        sqlx::query_as("SELECT frequency_label, frequency_months FROM equipment WHERE code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((label.as_str(), months), ("6 tháng", Some(6)));
    let (label, months): (String, Option<i32>) =
        sqlx::query_as("SELECT frequency_label, frequency_months FROM equipment WHERE code = 'A0002'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((label.as_str(), months), ("Không áp dụng", None));
    let (label, months): (String, Option<i32>) =
        sqlx::query_as("SELECT frequency_label, frequency_months FROM equipment WHERE code = 'A0003'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((label.as_str(), months), ("Chưa đặt", None));
    // Cột D -> device_code, G -> model_code
    let (dc, mc): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT device_code, model_code FROM equipment WHERE code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((dc.as_deref(), mc.as_deref()), (Some("TD .01"), Some("MD-1")));
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE action = 'CREATE'").await, 3);
    let map: serde_json::Value =
        sqlx::query_scalar("SELECT column_map FROM sheet_sources WHERE id = $1").bind(eq.id).fetch_one(&pool).await.unwrap();
    assert!(map.as_object().is_some_and(|m| !m.is_empty()), "column_map phải được lưu khi commit");

    // Đồng bộ lại: không đổi gì, không tạo thêm lịch sử CREATE/UPDATE
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("resync");
    assert_eq!((p.new_rows, p.updated_rows, p.unchanged_rows), (0, 0, 3), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 3);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE action IN ('CREATE','UPDATE')").await, 3);

    // Sửa trong app: đổi tần suất A0001 sang 3 tháng và A0003 có model riêng; sheet đổi tên A0001, bỏ trống MODEL
    sqlx::query("UPDATE equipment SET frequency_label = '3 tháng', frequency_months = 3 WHERE code = 'A0001'")
        .execute(&pool).await.unwrap();
    let mut changed = equipment_sheet();
    changed[1][4] = "Tủ điện tầng 1 (mới)".to_string();
    changed[1][6] = String::new(); // MODEL trống: không được xóa MODEL trong app
    let p = run_rows(&pool, actor, &eq, &changed, true).await.expect("update");
    assert_eq!(p.updated_rows, 1, "{p:?}");
    let (name, label, mc): (String, String, Option<String>) =
        sqlx::query_as("SELECT name, frequency_label, model_code FROM equipment WHERE code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!(name, "Tủ điện tầng 1 (mới)");
    assert_eq!(label, "3 tháng", "không ghi đè tần suất của thiết bị đã có");
    assert_eq!(mc.as_deref(), Some("MD-1"), "MODEL trống trong sheet không xóa dữ liệu trong app");
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE action = 'UPDATE'").await, 1);

    // Thiết bị có trong app nhưng không có trong sheet: giữ nguyên, chỉ liệt kê
    let only_two: Vec<Vec<String>> = equipment_sheet().into_iter().take(3).collect();
    let p = run_rows(&pool, actor, &eq, &only_two, true).await.expect("subset");
    assert_eq!(p.not_in_sheet_total, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment WHERE deleted_at IS NULL").await, 3);

    // ---------------- Lịch sử bảo trì ----------------
    let ml = insert_source(&pool, "maintenance_log", "Bảo trì", &"b".repeat(30)).await;
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), false).await.expect("preview ml");
    assert!(p.ok, "{}", p.message);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_log_entries").await, 0);
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), true).await.expect("commit ml");
    assert_eq!(p.new_rows, 3, "hai dòng giống hệt nhau vẫn là hai bản ghi: {p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_log_entries").await, 3);
    assert_eq!(p.unknown_total, 1, "ZZ999 là ID lạ: vẫn nhập nhưng được liệt kê");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 3, "không tự tạo thiết bị");
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), true).await.expect("resync ml");
    assert_eq!(p.new_rows, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_log_entries").await, 3);

    // ---------------- Sửa chữa ----------------
    let rp = insert_source(&pool, "repair_log", "Sửa chữa", &"c".repeat(30)).await;
    let p = run_rows(&pool, actor, &rp, &repair_sheet(""), true).await.expect("commit rp");
    assert!(p.ok, "{}", p.message);
    assert_eq!(p.new_rows, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries").await, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries WHERE equipment_code IS NULL").await, 1);
    // Điền nguyên nhân sau: cập nhật dòng cũ, không tạo dòng mới
    let p = run_rows(&pool, actor, &rp, &repair_sheet("Quá tải"), true).await.expect("progress");
    assert_eq!((p.new_rows, p.updated_rows), (0, 1), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries").await, 2);
    let cause: Option<String> =
        sqlx::query_scalar("SELECT cause FROM repair_log_entries WHERE equipment_code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!(cause.as_deref(), Some("Quá tải"));

    // Thiếu cột bắt buộc: bị chặn, không ghi gì
    let mut bad = equipment_sheet();
    bad[0][4] = "CỘT LẠ".to_string();
    let before = count(&pool, "SELECT count(*) FROM maintenance_history").await;
    match run_rows(&pool, actor, &eq, &bad, true).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("TÊN THIẾT BỊ"), "{m}"),
        other => panic!("phải bị chặn vì thiếu cột: {other:?}"),
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history").await, before);

    // ---------------- Banquet (đọc theo vị trí cột C..G) ----------------
    use maintenance_dashboard::event_visual::server::banquet::run_rows as banquet_run;
    let bq = |date: &str, time: &str, name: &str, guests: &str, hall: &str| row(&["", "", date, time, name, guests, hall]);
    let header = row(&["", "", "DATE", "TIME", "SỰ KIỆN", "KHÁCH", "SẢNH"]);
    let bs = insert_source(&pool, "banquet", "Lịch Banquet", &"d".repeat(30)).await;
    let sheet1 = vec![
        header.clone(),
        bq("3/1/2026", "11:00 - 14:00", "Tiệc A", "100", "Sảnh 1"),
        bq("4/1/2026", "18:00 - 22:00", "Tiệc B", "200", "Sảnh 2"),
    ];
    // Xem trước: đếm đúng và KHÔNG ghi gì
    let p = banquet_run(&pool, actor, &bs, sheet1.clone(), false).await.expect("preview banquet");
    assert!(p.ok && !p.committed, "{p:?}");
    assert_eq!((p.total_rows, p.new_rows, p.unchanged_rows, p.not_in_sheet_total), (2, 2, 0, 0), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 0);
    // Đồng bộ thật
    let p = banquet_run(&pool, actor, &bs, sheet1.clone(), true).await.expect("commit banquet");
    assert!(p.committed && p.message.contains("2 dòng"), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE entity_type = 'sheet_source' AND summary LIKE 'Đồng bộ Banquet%'").await, 1);
    // Sheet đổi: bỏ Tiệc B, thêm Tiệc C. Xem trước: 1 mới, 1 không đổi, 1 sẽ bị xóa; bảng chưa đổi
    let sheet2 = vec![
        header.clone(),
        bq("3/1/2026", "11:00 - 14:00", "Tiệc A", "100", "Sảnh 1"),
        bq("5/1/2026", "11:00 - 14:00", "Tiệc C", "50", "Sảnh 3"),
    ];
    let p = banquet_run(&pool, actor, &bs, sheet2.clone(), false).await.expect("preview 2");
    assert_eq!((p.new_rows, p.unchanged_rows, p.not_in_sheet_total), (1, 1, 1), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events WHERE event_name = 'Tiệc B'").await, 1);
    banquet_run(&pool, actor, &bs, sheet2, true).await.expect("commit 2");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events WHERE event_name = 'Tiệc B'").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events WHERE event_name = 'Tiệc C'").await, 1);
    // Sheet không có dòng ngày hợp lệ: bị chặn, giữ nguyên dữ liệu cũ
    match banquet_run(&pool, actor, &bs, vec![header], true).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("giữ nguyên"), "{m}"),
        other => panic!("phải bị chặn khi không có dòng hợp lệ: {other:?}"),
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 2);
}

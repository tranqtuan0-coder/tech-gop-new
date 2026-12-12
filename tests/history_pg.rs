//! Lịch sử bảo trì với PostgreSQL thật: danh sách, thêm tay, xóa, nhập file CSV (dự phòng), dùng chung dấu vân tay với sheet.
//! Bỏ qua (pass) khi không có biến môi trường TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public`
//! của database đó, nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use chrono::{Duration, NaiveDate};
use maintenance_dashboard::api::history::HistoryFilter;
use maintenance_dashboard::server::auto_plan as plan;
use maintenance_dashboard::server::history::{self, HistoryError, NewEntry};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn entry(code: &str, date: &str, content: &str) -> NewEntry {
    NewEntry {
        code: code.into(),
        date: date.into(),
        form: "Định kỳ".into(),
        content: content.into(),
        performed_by: "An".into(),
        helper: String::new(),
        note: String::new(),
    }
}

async fn admin(pool: &PgPool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('hist', 'Người thử', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn history_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    let actor = admin(&pool).await;
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('Điện')").execute(&pool).await.unwrap();
    for (code, name, months) in [("A0001", "Tủ điện", 6), ("A0002", "Máy phát", 1)] {
        sqlx::query(
            "INSERT INTO equipment (code, name, group_id, frequency_label, frequency_months) \
             VALUES ($1, $2, (SELECT id FROM equipment_groups WHERE name = 'Điện'), $3, $4)",
        )
        .bind(code)
        .bind(name)
        .bind(format!("{months} tháng"))
        .bind(months)
        .execute(&pool)
        .await
        .unwrap();
    }
    let today = plan::today(&pool).await.unwrap();
    let year = chrono::Datelike::year(&today);
    let day = |back: i64| (today - Duration::days(back)).format("%d/%m/%Y").to_string();

    // ---- Thêm tay ----
    let msg = history::add_entry(&pool, actor, entry("a0001", &day(30), "Vệ sinh tủ"), today).await.unwrap();
    assert!(msg.contains("A0001"), "ID được chuẩn hóa theo danh sách thiết bị: {msg}");
    let dup = history::add_entry(&pool, actor, entry("A0001", &day(30), "Vệ sinh tủ"), today).await;
    assert!(matches!(dup, Err(HistoryError::Invalid(m)) if m.contains("giống hệt")));
    let future = (today + Duration::days(1)).format("%d/%m/%Y").to_string();
    assert!(matches!(
        history::add_entry(&pool, actor, entry("A0001", &future, "x"), today).await,
        Err(HistoryError::Invalid(m)) if m.contains("sau hôm nay")
    ));
    assert!(matches!(
        history::add_entry(&pool, actor, entry("KHONGCO", &day(1), "x"), today).await,
        Err(HistoryError::Invalid(m)) if m.contains("Không tìm thấy thiết bị")
    ));
    assert!(matches!(
        history::add_entry(&pool, actor, entry("A0001", "31/02/2026", "x"), today).await,
        Err(HistoryError::Invalid(m)) if m.contains("không đọc được")
    ));

    // ---- Nhập file CSV ----
    let csv = format!(
        "NGÀY BẢO TRÌ,ID THIẾT BỊ,HÌNH THỨC,NỘI DUNG BẢO TRÌ,NGƯỜI THỰC HIỆN\n\
         {a},A0002,Định kỳ,Chạy thử tải,Bình\n\
         {a},A0002,Định kỳ,Chạy thử tải,Bình\n\
         {b},A0099,Định kỳ,Kiểm tra kho,Bình\n\
         31/02/2026,A0001,Định kỳ,Ngày sai,Bình\n\
         {f},A0001,Định kỳ,Ngày tương lai,Bình\n\
         {c},,Định kỳ,Thiếu ID,Bình\n",
        a = day(10),
        b = day(5),
        f = future,
        c = day(3)
    );
    let preview = history::import_file(&pool, actor, "t.csv", &csv, today, false).await.unwrap();
    assert!(preview.blocked.is_none(), "{:?}", preview.blocked);
    assert_eq!(preview.total_rows, 6);
    assert_eq!(preview.new_rows, 3, "hai dòng giống hệt trong file vẫn là hai dòng + 1 ID lạ");
    assert_eq!(preview.errors, 3, "ngày sai, ngày tương lai, thiếu ID");
    assert!(preview.issues.iter().any(|i| i.message.contains("A0099") && i.message.contains("chưa có trong danh sách")));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_log_entries").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1, "xem trước không ghi gì");

    let done = history::import_file(&pool, actor, "t.csv", &csv, today, true).await.unwrap();
    assert_eq!((done.new_rows, done.existing_rows), (3, 0));
    let again = history::import_file(&pool, actor, "t.csv", &csv, today, true).await.unwrap();
    assert_eq!((again.new_rows, again.existing_rows), (0, 3), "nhập lại cùng file không nhân đôi");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_log_entries").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 4);
    let logs: i64 = sqlx::query_scalar("SELECT count(*) FROM import_logs WHERE kind = 'HISTORY'").fetch_one(&pool).await.unwrap();
    assert_eq!(logs, 2);

    // File thiếu cột bắt buộc
    let bad = history::import_file(&pool, actor, "x.csv", "A,B\n1,2\n", today, false).await.unwrap();
    assert!(bad.blocked.is_some());

    // Cùng một lần bảo trì từ Google Sheet (cùng dấu vân tay) không bị nhân đôi
    let fp = format!(
        "{}#1",
        maintenance_dashboard::server::sheet_sync::parse::fingerprint(&[
            &(today - Duration::days(30)).format("%Y-%m-%d").to_string(),
            "A0001",
            "Định kỳ",
            "Vệ sinh tủ",
        ])
    );
    let same: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_log_entries WHERE fingerprint = $1")
        .bind(&fp)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(same, 1, "dòng thêm tay dùng chung dấu vân tay với sheet");

    // ---- Danh sách ----
    let all = history::list(&pool, year, &HistoryFilter::default(), today).await.unwrap();
    assert_eq!(all.stats.entries, 4);
    assert_eq!((all.stats.manual, all.stats.file, all.stats.sheet), (1, 3, 0));
    assert_eq!(all.stats.unknown_devices, 1);
    let a2: Vec<_> = all.items.iter().filter(|i| i.code == "A0002").collect();
    assert_eq!(a2.len(), 2);
    // "Kỳ kế tiếp" chỉ ở MỘT dòng gần nhất của thiết bị có tần suất
    assert_eq!(a2.iter().filter(|i| !i.next_due.is_empty()).count(), 1);
    let unknown = all.items.iter().find(|i| i.code == "A0099").unwrap();
    assert!(!unknown.known && unknown.next_due.is_empty());
    let manual = all.items.iter().find(|i| i.origin == "manual").unwrap();
    assert!(manual.deletable && manual.known && !manual.future);
    // Tìm kiếm / nguồn
    let only_file = history::list(&pool, year, &HistoryFilter { origin: "file".into(), ..Default::default() }, today).await.unwrap();
    assert_eq!(only_file.total, 3);
    let found = history::list(&pool, year, &HistoryFilter { search: "vệ sinh".into(), ..Default::default() }, today).await.unwrap();
    assert_eq!(found.total, 1);
    let grp = history::list(&pool, year, &HistoryFilter { group: "Điện".into(), ..Default::default() }, today).await.unwrap();
    assert_eq!(grp.total, 3, "ID lạ không thuộc nhóm nào");

    // Kế hoạch tự tính dùng được ngay dữ liệu từ file/nhập tay
    let (from, to) = plan::year_bounds(year).unwrap();
    let devices = plan::load_devices(&pool, "", "", from - Duration::days(400), to).await.unwrap();
    let a1 = devices.iter().find(|x| x.code == "A0001").unwrap();
    assert_eq!(a1.last, Some(today - Duration::days(30)));

    // ---- Xóa ----
    let id = manual.id.clone();
    assert!(history::delete_entry(&pool, actor, &id).await.unwrap().contains("Đã xóa"));
    assert!(matches!(history::delete_entry(&pool, actor, &id).await, Err(HistoryError::Invalid(m)) if m.contains("Không tìm thấy")));
    // Dòng từ Google Sheet không xóa được
    let sheet_id: Uuid = sqlx::query_scalar(
        "INSERT INTO maintenance_log_entries (equipment_code, performed_on, fingerprint) VALUES ('A0001', $1, 'fp-sheet') RETURNING id",
    )
    .bind(d(2020, 1, 1))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(matches!(
        history::delete_entry(&pool, actor, &sheet_id.to_string()).await,
        Err(HistoryError::Invalid(m)) if m.contains("Google Sheet")
    ));
    assert!(matches!(history::delete_entry(&pool, actor, "không-phải-uuid").await, Err(HistoryError::Invalid(_))));
    let audit: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'maintenance_log'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(audit, 2, "một dòng thêm tay + một dòng xóa");
}

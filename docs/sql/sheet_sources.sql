-- ============================================================================
-- Quản lý nguồn Google Sheet (bảng sheet_sources) bằng SQL trên Neon
-- ============================================================================
-- CẢNH BÁO AN TOÀN
--  * Mở Neon -> SQL Editor. Chạy TỪNG KHỐI MỘT (bôi đen một khối rồi bấm Run), không chạy cả file.
--  * Luôn chạy khối 1 (XEM) trước để biết đang có gì.
--  * Thêm/sửa bằng SQL KHÔNG ghi vào "Nhật ký thay đổi" của app. Nên ưu tiên dùng giao diện
--    Cài đặt -> "Nguồn Google Sheet" khi có thể.
--  * File này không có câu xoá bảng hay xoá hàng loạt. Câu DELETE duy nhất (khối 6) có WHERE id = ... và nằm trong
--    BEGIN ... ROLLBACK nên mặc định KHÔNG xoá gì. Muốn xoá thật: đổi ROLLBACK thành COMMIT.
--  * Chỗ có dấu <...> là chỗ phải điền. Không dán khóa Service Account vào đây.
-- ============================================================================


-- ---------------------------------------------------------------------------
-- 1. XEM danh sách nguồn (an toàn, chỉ đọc)
-- ---------------------------------------------------------------------------
SELECT id, kind, label, sheet_id, sheet_range, header_row, is_active,
       last_check_at AT TIME ZONE 'Asia/Ho_Chi_Minh' AS last_check_at_vn,
       last_check_ok, last_check_message
FROM sheet_sources
ORDER BY kind, sort_order, label;


-- ---------------------------------------------------------------------------
-- 2. THÊM một nguồn (điền 3 chỗ <...>)
--    kind:  equipment       = danh sách thiết bị
--           maintenance_log = lịch sử bảo trì
--           repair_log      = lịch sử sửa chữa
--           banquet         = lịch BANQUET (phân hệ Sự kiện; vùng đọc ví dụ BANQUET!A:G)
--    SHEET_ID: lấy từ link  https://docs.google.com/spreadsheets/d/<SHEET_ID>/edit
--    NHÃN: tối đa 60 ký tự, không trùng nhãn khác.
--    Nhớ chia sẻ sheet (quyền Người xem) cho email Service Account của app.
-- ---------------------------------------------------------------------------
INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range, header_row)
VALUES ('<equipment|maintenance_log|repair_log|banquet>', '<NHÃN>', '<SHEET_ID>', 'A:Z', 1)
RETURNING id;


-- ---------------------------------------------------------------------------
-- 3. SỬA nhãn / vùng đọc của một nguồn (lấy <ID_NGUON> từ khối 1)
-- ---------------------------------------------------------------------------
UPDATE sheet_sources
SET label = '<NHÃN_MỚI>', sheet_range = '<VÙNG, ví dụ A:Z hoặc Sheet1!A:Z>', updated_at = now()
WHERE id = '<ID_NGUON>';


-- ---------------------------------------------------------------------------
-- 4. TẮT / BẬT một nguồn (is_active = false là tắt, true là bật)
-- ---------------------------------------------------------------------------
UPDATE sheet_sources
SET is_active = false, updated_at = now()
WHERE id = '<ID_NGUON>';


-- ---------------------------------------------------------------------------
-- 5. XEM ai đã đổi nguồn qua giao diện (30 dòng gần nhất)
-- ---------------------------------------------------------------------------
SELECT created_at AT TIME ZONE 'Asia/Ho_Chi_Minh' AS luc, summary
FROM maintenance_history
WHERE entity_type = 'sheet_source'
ORDER BY created_at DESC
LIMIT 30;


-- ---------------------------------------------------------------------------
-- 6. XOÁ một nguồn. Mặc định ROLLBACK (không xoá). Muốn xoá thật: đổi ROLLBACK thành COMMIT.
-- ---------------------------------------------------------------------------
BEGIN;
DELETE FROM sheet_sources WHERE id = '<ID_NGUON>';
ROLLBACK;


-- ---------------------------------------------------------------------------
-- 7. Nhật ký đồng bộ: sẽ thêm khi có tính năng đồng bộ.
-- ---------------------------------------------------------------------------

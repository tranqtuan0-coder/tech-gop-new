-- Thêm loại nguồn "banquet" (lịch BANQUET của phân hệ Sự kiện) vào bảng sheet_sources,
-- để nhập ID/vùng đọc ở Cài đặt > Nguồn Google Sheet thay vì sửa .env.
ALTER TABLE sheet_sources DROP CONSTRAINT IF EXISTS sheet_sources_kind_check;
ALTER TABLE sheet_sources ADD CONSTRAINT sheet_sources_kind_check
    CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log', 'banquet'));

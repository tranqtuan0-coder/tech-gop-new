-- Lịch sử bảo trì nhập thêm ngoài Google Sheet: từ file CSV (dự phòng) hoặc thêm tay từng dòng.
-- Dòng đã có (từ đồng bộ Google Sheet) mặc định là 'sheet'.
ALTER TABLE maintenance_log_entries
    ADD COLUMN origin     TEXT NOT NULL DEFAULT 'sheet',
    ADD COLUMN created_by UUID REFERENCES users (id) ON DELETE SET NULL,
    ADD CONSTRAINT maintenance_log_entries_origin_check CHECK (origin IN ('sheet', 'file', 'manual'));

-- Nhật ký nhập file có thêm loại 'HISTORY' (loại cũ ANNUAL, WEEKLY vẫn được giữ để xem lại nhật ký cũ).
ALTER TABLE import_logs DROP CONSTRAINT import_logs_kind_check;
ALTER TABLE import_logs
    ADD CONSTRAINT import_logs_kind_check CHECK (kind IN ('ANNUAL', 'WEEKLY', 'HISTORY'));

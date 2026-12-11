-- TASK-105: đồng bộ Google Sheet -> ứng dụng (một chiều, chỉ đọc sheet).

-- 1) Cột D "MÃ THIẾT BỊ" của sheet danh sách thiết bị (ví dụ "TOA .01").
--    Tách riêng khỏi `code` (cột A, ví dụ "A0001") và `model_code` (cột G, MODEL).
ALTER TABLE equipment ADD COLUMN device_code TEXT;

-- 2) Lịch sử bảo trì từ sheet. Chỉ để xem ở trang chi tiết thiết bị; KHÔNG tự đánh dấu "đã làm" vào lịch tuần.
--    `equipment_code` là ID trong sheet và được nối với equipment.code lúc đọc (không dùng khóa ngoại),
--    nên ID chưa có trong danh sách thiết bị vẫn nhập được và tự khớp khi thiết bị được thêm sau.
CREATE TABLE maintenance_log_entries (
    id             UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    equipment_code TEXT        NOT NULL,
    performed_on   DATE        NOT NULL,
    -- Nhóm, loại, tên, vị trí theo sheet: để liệt kê "ID lạ" cho người dùng bổ sung thiết bị
    sheet_group    TEXT,
    sheet_type     TEXT,
    sheet_name     TEXT,
    sheet_location TEXT,
    form           TEXT,
    content        TEXT,
    image_ref      TEXT,
    performed_by   TEXT,
    helper         TEXT,
    note           TEXT,
    -- SHA-256 của (ngày, ID, hình thức, nội dung) kèm số lần xuất hiện: đồng bộ lại không nhân đôi dòng
    fingerprint    TEXT        NOT NULL,
    source_id      UUID        REFERENCES sheet_sources (id) ON DELETE SET NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT maintenance_log_entries_fingerprint_key UNIQUE (fingerprint),
    CONSTRAINT maintenance_log_entries_code_check CHECK (btrim(equipment_code) <> '')
);

CREATE INDEX maintenance_log_entries_code_idx
    ON maintenance_log_entries (upper(equipment_code), performed_on DESC);

CREATE TRIGGER maintenance_log_entries_set_updated_at
    BEFORE UPDATE ON maintenance_log_entries
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- 3) Sửa chữa từ sheet. `equipment_code` có thể trống (sự cố không gắn với thiết bị nào);
--    khi đó `title` (cột TÊN THIẾT BỊ của sheet) là mô tả sự cố.
CREATE TABLE repair_log_entries (
    id             UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    equipment_code TEXT,
    recorded_on    DATE        NOT NULL,
    started_on     DATE,
    completed_on   DATE,
    title          TEXT        NOT NULL DEFAULT '',
    location       TEXT,
    status         TEXT        NOT NULL DEFAULT '',
    cause          TEXT,
    solution       TEXT,
    status_after   TEXT,
    entered_by     TEXT,
    helper         TEXT,
    note           TEXT,
    -- SHA-256 của các cột ổn định (ngày ghi nhận, ID, tên, tình trạng/mã lỗi) kèm số lần xuất hiện.
    -- Các cột tiến độ (ngày bắt đầu/hoàn thành, nguyên nhân, phương án, tình trạng sau) KHÔNG nằm trong vân tay
    -- vì được điền dần; đồng bộ lại sẽ cập nhật chúng thay vì tạo dòng mới.
    fingerprint    TEXT        NOT NULL,
    source_id      UUID        REFERENCES sheet_sources (id) ON DELETE SET NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT repair_log_entries_fingerprint_key UNIQUE (fingerprint)
);

CREATE INDEX repair_log_entries_recorded_idx ON repair_log_entries (recorded_on DESC, created_at DESC);
CREATE INDEX repair_log_entries_code_idx ON repair_log_entries (upper(equipment_code));

CREATE TRIGGER repair_log_entries_set_updated_at
    BEFORE UPDATE ON repair_log_entries
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

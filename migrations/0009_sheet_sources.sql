-- Danh sách Google Sheet làm nguồn dữ liệu bảo trì (thiết bị / lịch sử bảo trì / lịch sử sửa chữa).
-- Khóa Service Account KHÔNG lưu ở đây (chỉ ở biến môi trường). column_map dùng từ TASK-105.
CREATE TABLE sheet_sources (
    id                 UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    kind               TEXT        NOT NULL,
    label              TEXT        NOT NULL,
    sheet_id           TEXT        NOT NULL,
    sheet_range        TEXT        NOT NULL DEFAULT 'A:Z',
    header_row         INTEGER     NOT NULL DEFAULT 1,
    column_map         JSONB       NOT NULL DEFAULT '{}'::jsonb,
    is_active          BOOLEAN     NOT NULL DEFAULT true,
    sort_order         INTEGER     NOT NULL DEFAULT 0,
    last_check_at      TIMESTAMPTZ,
    last_check_ok      BOOLEAN,
    last_check_message TEXT,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT sheet_sources_kind_check     CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log')),
    CONSTRAINT sheet_sources_label_check    CHECK (btrim(label) <> '' AND length(label) <= 60),
    CONSTRAINT sheet_sources_sheet_id_check CHECK (sheet_id ~ '^[A-Za-z0-9_-]{20,100}$'),
    CONSTRAINT sheet_sources_range_check    CHECK (btrim(sheet_range) <> '' AND length(sheet_range) <= 200),
    CONSTRAINT sheet_sources_header_check   CHECK (header_row BETWEEN 0 AND 50),
    CONSTRAINT sheet_sources_label_key      UNIQUE (label),
    CONSTRAINT sheet_sources_sheet_key      UNIQUE (sheet_id, sheet_range)
);

-- Cho phép loại nguồn 'banquet' (lịch Banquet) trong sheet_sources, quản lý cùng các nguồn Google Sheet khác.
ALTER TABLE sheet_sources DROP CONSTRAINT sheet_sources_kind_check;
ALTER TABLE sheet_sources
    ADD CONSTRAINT sheet_sources_kind_check CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log', 'banquet'));

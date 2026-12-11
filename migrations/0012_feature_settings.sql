-- Công tắc theo tính năng trong từng app: bật/tắt và vai trò được dùng. Danh sách tính năng nằm trong code
-- (src/apps.rs); dòng của tính năng mới được server tự thêm khi khởi động.
CREATE TABLE feature_settings (
    feature_key   TEXT        PRIMARY KEY,
    enabled       BOOLEAN     NOT NULL DEFAULT TRUE,
    allowed_roles TEXT[]      NOT NULL,
    updated_by    UUID        REFERENCES users (id) ON DELETE SET NULL,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT feature_settings_roles_check
        CHECK (allowed_roles <@ ARRAY['ADMIN', 'EDITOR', 'VIEWER'])
);

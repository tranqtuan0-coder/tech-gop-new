-- Hub ứng dụng: bật/tắt từng app và vai trò được dùng. Danh sách app nằm trong code (src/apps.rs);
-- bảng này chỉ lưu trạng thái. Dòng của app mới được server tự thêm khi khởi động.
CREATE TABLE app_settings (
    app_key       TEXT        PRIMARY KEY,
    enabled       BOOLEAN     NOT NULL DEFAULT TRUE,
    allowed_roles TEXT[]      NOT NULL DEFAULT ARRAY['ADMIN', 'EDITOR', 'VIEWER'],
    updated_by    UUID        REFERENCES users (id) ON DELETE SET NULL,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT app_settings_roles_check
        CHECK (allowed_roles <@ ARRAY['ADMIN', 'EDITOR', 'VIEWER'])
);

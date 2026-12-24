//! Danh mục các "app" của hub. Mỗi app là một nhóm trang + nhóm hàm server có thể bật/tắt độc lập.
//!
//! Thêm app mới: thêm một dòng vào `APPS` (và các luật đường dẫn vào `ROUTE_RULES`), rồi gắn
//! `#[server(prefix = "/api/<khóa app>")]` cho các hàm server của app đó. Khi khởi động, server tự thêm
//! dòng cài đặt mặc định vào database cho app mới; không cần viết migration.
//!
//! Phần "lõi" (đăng nhập, đổi mật khẩu, trang hub `/`, Cài đặt) không nằm trong danh mục này
//! và không thể bị tắt, để quản trị viên không thể tự khóa mình ra khỏi hệ thống.

/// Ba vai trò hợp lệ (khớp ràng buộc `users_role_check`).
pub const ROLES: [&str; 3] = ["ADMIN", "EDITOR", "VIEWER"];

/// Temporary display name of the repair app (spec sua-chua.md §1); change it here only.
pub const SUACHUA_NAME: &str = "MAINTENANCE REQUIRED";

pub struct AppDef {
    /// Khóa ổn định, dùng trong database và trong tiền tố `/api/<khóa>/`.
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Biểu tượng ngắn (ký tự/emoji) hiện trên thẻ launcher.
    pub icon: &'static str,
    /// Trang mở khi bấm vào thẻ.
    pub href: &'static str,
    /// Vai trò được dùng app khi mới tạo. Admin luôn được dùng khi app đang bật.
    pub default_roles: &'static [&'static str],
}

pub const APPS: &[AppDef] = &[
    AppDef {
        key: "maintenance",
        name: "Bảo trì thiết bị",
        description: "Thiết bị, kế hoạch năm, lịch bảo trì tháng, lịch sử bảo trì, lịch sử sửa chữa.",
        icon: "🛠",
        href: "/bao-tri/tong-quan",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "events",
        name: "Lịch tiệc",
        description: "Lịch tiệc theo tháng (Google Sheet) và theo tuần (phiếu BEO từ mail), chi tiết BEO, màn hình sân khấu, xuất PDF.",
        icon: "📅",
        href: "/events/tong-quan",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "hoso",
        name: "Hồ sơ kỹ thuật",
        description: "Giấy phép, kiểm định, hợp đồng, bảo hành: hạn hiệu lực từ Google Sheet, xem file hồ sơ lưu trên Google Drive, thêm/gia hạn file ngay trong app.",
        icon: "📁",
        href: "/ho-so/tong-quan",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "suachua",
        name: SUACHUA_NAME,
        description: "Báo sửa thiết bị và cơ sở vật chất (cửa, bàn...) kèm ảnh, kỹ thuật xác nhận, nhận sửa, ghi kết quả; ghi ra Google Sheet và lưu ảnh trên Google Drive.",
        icon: "🔧",
        href: "/sua-chua/tong-quan",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "nangluong",
        name: "Năng Lượng",
        description: "Số điện, nước theo ngày từ Google Sheet: tổng quan, so với kỳ trước, bảng số liệu, xuất file. Ứng dụng chỉ đọc Sheet.",
        icon: "⚡",
        href: "/nang-luong/tong-quan",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "tool",
        name: "Tool hỗ trợ",
        description: "Công cụ không dùng hằng ngày: chuyển đổi dữ liệu giữa Google Sheet, Excel, Database; tạo mã QR. Chỉ dùng trên máy tính.",
        icon: "🧰",
        href: "/tool/chuyen-doi",
        // Ai được cấp quyền mới thấy (người dùng chốt 17/12/2026)
        default_roles: &["ADMIN"],
    },
    AppDef {
        key: "mail",
        name: "Quét mail",
        description: "Quét hộp thư để tạo sự kiện.",
        icon: "✉",
        // Đường dẫn cũ vẫn thuộc app "mail" (luật chặn theo app); trang này chuyển hướng tới Cài đặt → Nguồn dữ liệu.
        href: "/events/admin",
        default_roles: &["ADMIN"],
    },
];

pub fn find(key: &str) -> Option<&'static AppDef> {
    APPS.iter().find(|a| a.key == key)
}

/// Đường dẫn trang thuộc app nào. Luật cụ thể hơn đứng trước. Chỉ khớp theo đoạn đường dẫn
/// (`/events` khớp `/events/12` nhưng không khớp `/eventsx`).
pub const ROUTE_RULES: &[(&str, &str)] = &[
    ("/events/admin", "mail"),
    ("/events", "events"),
    ("/ho-so", "hoso"),
    ("/sua-chua", "suachua"),
    ("/nang-luong", "nangluong"),
    ("/tool", "tool"),
    ("/bao-tri", "maintenance"),
    ("/dashboard", "maintenance"),
    ("/equipment", "maintenance"),
    ("/maintenance", "maintenance"),
    ("/import-export", "maintenance"),
    ("/export", "maintenance"),
];

fn under(path: &str, prefix: &str) -> bool {
    path == prefix || path.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('/'))
}

/// App sở hữu một đường dẫn (trang, tải file, hoặc hàm server `/api/<khóa>/...`). `None` = phần lõi.
pub fn app_for_path(path: &str) -> Option<&'static str> {
    let path = if path.len() > 1 { path.trim_end_matches('/') } else { path };
    if let Some(rest) = path.strip_prefix("/api/") {
        let key = rest.split('/').next().unwrap_or("");
        // Chỉ nhận khi có thêm một đoạn sau khóa app (đó mới là tên hàm).
        return APPS.iter().find(|a| a.key == key && rest.len() > key.len()).map(|a| a.key);
    }
    ROUTE_RULES.iter().find(|(prefix, _)| under(path, prefix)).map(|(_, key)| *key)
}

// ---------------------------------------------------------------------------
// Tính năng trong từng app: mỗi tính năng bật/tắt và đặt vai trò riêng (cùng cách với app).
// ---------------------------------------------------------------------------

pub struct FeatureDef {
    /// Dạng `<khóa app>.<tên>`. Ổn định: được lưu trong database.
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Vai trò thấp nhất mà code cho phép (các hàm server vẫn tự kiểm tra). Công tắc chỉ thu hẹp thêm được,
    /// không cấp được quyền thấp hơn mức này.
    pub min_role: &'static str,
}

impl FeatureDef {
    pub fn app(&self) -> &'static str {
        self.key.split('.').next().unwrap_or("")
    }

    /// Vai trò được dùng khi mới tạo: mọi vai trò từ `min_role` trở lên.
    pub fn default_roles(&self) -> Vec<&'static str> {
        roles_at_least(self.min_role)
    }

    /// Vai trò được bật khi dòng cài đặt mới được tạo: như `default_roles`, trừ tính năng có trong `INITIAL_ROLES_FROM`
    /// (bật từ mức cao hơn; Admin bật thêm vai trò thấp hơn ở Cài đặt ứng dụng, không thấp hơn `min_role`).
    pub fn initial_roles(&self) -> Vec<&'static str> {
        let from = INITIAL_ROLES_FROM.iter().find(|(k, _)| *k == self.key).map(|(_, r)| *r).unwrap_or(self.min_role);
        roles_at_least(from)
    }
}

/// Tính năng mới tạo chỉ bật cho vai trò từ mức này trở lên, dù code cho phép thấp hơn (`min_role`). "Sửa chữa thiết bị":
/// mặc định Admin + Người quản trị, Admin bật thêm Người theo dõi ở Cài đặt ứng dụng (1b, điểm tự chọn chờ duyệt).
pub const INITIAL_ROLES_FROM: &[(&str, &str)] = &[("maintenance.repair_add", "EDITOR"), ("tool.dlc", "ADMIN"), ("tool.dlc_sync", "ADMIN"), ("tool.dlc_sua", "ADMIN"), ("tool.cd", "ADMIN"), ("tool.cd_ghi", "ADMIN"), ("tool.qr", "ADMIN"), ("tool.qr_sua", "ADMIN"), ("tool.doi_ma", "ADMIN")];

/// Các vai trò từ `min` trở lên (ADMIN > EDITOR > VIEWER), theo thứ tự chuẩn.
pub fn roles_at_least(min: &str) -> Vec<&'static str> {
    let rank = |r: &str| ROLES.iter().position(|x| *x == r).unwrap_or(ROLES.len());
    ROLES.iter().copied().filter(|r| rank(r) <= rank(min)).collect()
}

pub const FEATURES: &[FeatureDef] = &[
    FeatureDef { key: "maintenance.overview", name: "Tổng quan", description: "Số liệu tổng quan bảo trì.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.equipment_view", name: "Danh sách thiết bị", description: "Danh sách và bộ lọc thiết bị (chi tiết thiết bị có khoá riêng).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.equipment_add", name: "Thêm thiết bị", description: "Tạo thiết bị mới.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.equipment_detail", name: "Chi tiết thiết bị", description: "Trang chi tiết một thiết bị: thông tin, kế hoạch, lịch sử bảo trì và lịch sử thay đổi (tắt là chặn cả trang chi tiết).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.equipment_update", name: "Sửa thiết bị", description: "Chỉnh sửa thông tin thiết bị.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.equipment_hide", name: "Ẩn thiết bị", description: "Ẩn thiết bị khỏi danh sách.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.equipment_edit", name: "Thêm, sửa, ẩn thiết bị", description: "Đã tách thành Thêm / Sửa / Ẩn thiết bị, không còn hàm nào dùng (giữ lại để không mất dữ liệu cũ).", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.annual_view", name: "Kế hoạch năm", description: "Trang kế hoạch bảo trì theo năm, tự tính từ tần suất và lịch sử bảo trì (tắt là chặn cả trang).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.monthly_view", name: "Lịch bảo trì tháng", description: "Lưới lịch tháng và lịch theo tháng, tự tính từ tần suất và lịch sử bảo trì (tắt là chặn cả trang).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.history_view", name: "Lịch sử bảo trì", description: "Trang lịch sử các lần bảo trì đã thực hiện, từ Google Sheet, file nhập và nhập tay (tắt là chặn cả trang).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.history_add", name: "Thêm lần bảo trì", description: "Thêm tay một lần bảo trì.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.history_delete", name: "Xóa lần bảo trì", description: "Xóa dòng nhập tay hoặc từ file (dòng từ Google Sheet không xóa được).", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.history_edit", name: "Thêm, xóa lịch sử bảo trì", description: "Đã tách thành Thêm / Xóa lần bảo trì, không còn hàm nào dùng (giữ lại để không mất dữ liệu cũ).", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.repairs", name: "Lịch sử sửa chữa", description: "Trang Lịch sử sửa chữa: sheet, nhập tay và phiếu MAINTENANCE REQUIRED đã hoàn thành.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.repair_add", name: "Sửa chữa thiết bị", description: "Thêm tay một lần sửa chữa ở Lịch sử sửa chữa (chỉ lưu trong app, không ghi lên Google Sheet).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.repair_delete", name: "Xóa lần sửa chữa", description: "Xóa dòng sửa chữa thêm tay (dòng từ Google Sheet và phiếu MAINTENANCE REQUIRED không xóa được).", min_role: "EDITOR" },
    FeatureDef { key: "suachua.overview", name: "Tổng quan", description: "Trang Tổng quan MAINTENANCE REQUIRED và thẻ ở Trang chủ.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.view", name: "Xem yêu cầu sửa chữa", description: "Danh sách và chi tiết yêu cầu sửa chữa, ảnh đính kèm (người xem thường chỉ thấy yêu cầu của mình và của bộ phận mình; bộ phận kỹ thuật và Admin thấy tất cả). Tắt là chặn cả trang.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.report", name: "Báo sửa chữa", description: "Gửi yêu cầu sửa kèm ảnh, tìm thiết bị, ghi chú và thêm ảnh cho yêu cầu của mình.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.detail", name: "Chi tiết yêu cầu sửa chữa", description: "Cửa sổ Chi tiết: ảnh, dòng thời gian, vật tư. Tắt thì vẫn xử lý được phiếu bằng nút chính trên thẻ.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.claim", name: "Nhận sửa", description: "Nhận sửa, giao cho người theo dõi, duyệt hoặc trả lại kết quả, trả lại hàng đợi (Người quản trị thuộc bộ phận kỹ thuật).", min_role: "EDITOR" },
    FeatureDef { key: "suachua.result_done", name: "Kết quả: Hoạt động bình thường", description: "Ghi kết quả \"Hoạt động bình thường\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.result_monitoring", name: "Kết quả: Đang theo dõi", description: "Ghi kết quả \"Đang theo dõi\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.result_vendor", name: "Kết quả: Chờ nhà thầu phản hồi", description: "Ghi kết quả \"Chờ nhà thầu phản hồi\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.result_parts", name: "Kết quả: Thiếu vật tư", description: "Ghi kết quả \"Thiếu vật tư\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.result_need_info", name: "Kết quả: Cần bổ sung thông tin", description: "Ghi kết quả \"Cần bổ sung thông tin\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.result_not_done", name: "Kết quả: Không nhận phiếu này", description: "Ghi kết quả \"Không nhận phiếu này\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.result_scrap", name: "Kết quả: Đề xuất hủy", description: "Ghi kết quả \"Đề xuất hủy\". Người theo dõi chỉ ghi được cho phiếu được giao và phải chờ duyệt.", min_role: "VIEWER" },
    FeatureDef { key: "suachua.handle", name: "Xử lý yêu cầu sửa chữa", description: "Đã tách thành Nhận sửa và 7 dòng Kết quả, không còn hàm nào dùng (giữ lại để không mất dữ liệu cũ).", min_role: "EDITOR" },
    FeatureDef { key: "suachua.approve", name: "Duyệt hủy thiết bị", description: "Duyệt hoặc từ chối đề xuất hủy; duyệt thì thiết bị chuyển sang Ngưng sử dụng.", min_role: "ADMIN" },
    FeatureDef { key: "suachua.export", name: "Xuất file (CSV/Excel)", description: "Tải danh sách yêu cầu sửa chữa đang xem (chỉ những phiếu người tải được xem).", min_role: "VIEWER" },
    FeatureDef { key: "suachua.settings", name: "Cài đặt Sửa chữa", description: "Google Sheet, thư mục Drive, chu kỳ đồng bộ, danh sách hạng mục và khu vực.", min_role: "ADMIN" },
    FeatureDef { key: "maintenance.export", name: "Xuất file (CSV/Excel)", description: "Tải dữ liệu thiết bị, kế hoạch, lịch tháng, lịch sử bảo trì, lịch sử sửa chữa.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.sheet_sync", name: "Đồng bộ Google Sheet", description: "Đồng bộ thiết bị, lịch sử bảo trì, sửa chữa từ Google Sheet.", min_role: "ADMIN" },
    FeatureDef { key: "events.overview", name: "Tổng quan", description: "Trang Tổng quan Lịch tiệc và thẻ ở Trang chủ.", min_role: "VIEWER" },
    FeatureDef { key: "events.week", name: "Lịch tuần", description: "Lịch tiệc tuần (phiếu BEO từ mail).", min_role: "VIEWER" },
    FeatureDef { key: "events.month", name: "Lịch tháng", description: "Lịch tiệc tháng (từ Google Sheet).", min_role: "VIEWER" },
    FeatureDef { key: "events.match", name: "Khớp BEO", description: "Xem điểm khớp giữa tiệc và phiếu BEO, xác nhận phiếu đang khớp.", min_role: "ADMIN" },
    FeatureDef { key: "events.match_pick", name: "Chọn phiếu BEO", description: "Chọn phiếu BEO khác cho một tiệc hoặc bỏ chọn.", min_role: "ADMIN" },
    FeatureDef { key: "events.detail", name: "Chi tiết tiệc", description: "Trang chi tiết một tiệc.", min_role: "VIEWER" },
    FeatureDef { key: "events.stage", name: "Mô phỏng sân khấu", description: "Bản vẽ sân khấu của một tiệc.", min_role: "VIEWER" },
    FeatureDef { key: "events.beo", name: "Xem phiếu BEO / layout", description: "Mở PDF phiếu BEO, file layout của một tiệc trong app. Không được xem thì cũng không tải được.", min_role: "VIEWER" },
    FeatureDef { key: "events.beo_download", name: "Tải phiếu BEO / layout", description: "Nút Tải file khi đang xem phiếu BEO, layout.", min_role: "VIEWER" },
    FeatureDef { key: "events.pdf", name: "Xuất PDF", description: "Đã thay bằng Xem phiếu BEO / layout, không còn hàm nào dùng (giữ lại để không mất dữ liệu cũ).", min_role: "VIEWER" },
    FeatureDef { key: "events.ccdc", name: "CHECKS-CC-DC", description: "Kiểm tra số công cụ, dụng cụ trong kho có đủ cho tiệc không; danh mục, thông số tiêu chuẩn, sảnh (mỗi bộ phận chỉ phần của mình).", min_role: "VIEWER" },
    FeatureDef { key: "events.ccdc_edit", name: "Nhập thông số tiêu chuẩn", description: "Sửa tab Cài đặt của CHECKS-CC-DC (vẫn phải là trưởng bộ phận hoặc được chọn ở ô Người được sửa).", min_role: "VIEWER" },
    FeatureDef { key: "events.export", name: "Xuất file (CSV/Excel)", description: "Tải lịch tiệc tháng, lịch tiệc tuần và bảng CHECKS-CC-DC (chỉ những trang người tải được xem).", min_role: "VIEWER" },
    FeatureDef { key: "events.sync", name: "Đồng bộ lịch tiệc", description: "Đồng bộ lịch tiệc từ Google Sheet.", min_role: "ADMIN" },
    FeatureDef { key: "hoso.overview", name: "Tổng quan", description: "Trang Tổng quan Hồ sơ và thẻ ở Trang chủ.", min_role: "VIEWER" },
    FeatureDef { key: "hoso.view", name: "Danh sách hồ sơ", description: "Danh sách hồ sơ theo hạn.", min_role: "VIEWER" },
    FeatureDef { key: "hoso.detail", name: "Chi tiết hồ sơ", description: "Trang một hồ sơ: thông tin và các file lưu trên Google Drive.", min_role: "VIEWER" },
    FeatureDef { key: "hoso.add", name: "Thêm file / hồ sơ: Gia hạn", description: "Tải file lên Drive và cập nhật ngày, file của hồ sơ có sẵn vào Google Sheet.", min_role: "EDITOR" },
    FeatureDef { key: "hoso.add_new", name: "Thêm file / hồ sơ: Hạng mục mới", description: "Tạo hạng mục hồ sơ mới kèm file.", min_role: "EDITOR" },
    FeatureDef { key: "hoso.guide", name: "Hướng dẫn vận hành", description: "Danh sách hướng dẫn vận hành và xem file.", min_role: "VIEWER" },
    FeatureDef { key: "hoso.guide_add", name: "Thêm hướng dẫn", description: "Thêm hướng dẫn, thêm file mới cho hướng dẫn có sẵn.", min_role: "EDITOR" },
    FeatureDef { key: "hoso.export", name: "Xuất file (CSV/Excel)", description: "Tải danh sách hồ sơ đang xem (chỉ khi người tải được xem danh sách).", min_role: "VIEWER" },
    FeatureDef { key: "hoso.settings", name: "Nguồn dữ liệu Hồ sơ", description: "Khai báo Google Sheet, thư mục Drive, ngưỡng sắp hết hạn và kiểm tra kết nối.", min_role: "ADMIN" },
    FeatureDef { key: "nangluong.overview", name: "Tổng quan", description: "Trang Tổng quan Năng Lượng và thẻ ở Trang chủ.", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.dien", name: "Điện", description: "Bảng số liệu điện theo ngày.", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.nuoc_cap", name: "Nước thủy cục", description: "Bảng số liệu nước thủy cục theo ngày.", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.w_cafe", name: "Điện W Cafe", description: "Bảng số liệu điện W Cafe theo ngày.", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.nuoc_thai", name: "Nước thải", description: "Bảng số liệu nước thải theo ngày.", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.toa_nha", name: "Chỉ số điện tòa nhà", description: "Trang Chỉ số điện tòa nhà (chờ bổ sung).", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.nhap", name: "Nhập, sửa số liệu", description: "Thêm ngày mới (tự ghi lên Google Sheet), sửa số đã có (chờ duyệt).", min_role: "EDITOR" },
    FeatureDef { key: "nangluong.export", name: "Xuất file (CSV/Excel)", description: "Tải bảng số liệu của kỳ đang xem (chỉ những trang người tải được xem).", min_role: "VIEWER" },
    FeatureDef { key: "nangluong.sync", name: "Đồng bộ Năng Lượng", description: "Đồng bộ số liệu từ Google Sheet.", min_role: "ADMIN" },
    FeatureDef { key: "tool.cd", name: "Chuyển đổi dữ liệu", description: "Đọc, so sánh nhiều nguồn, xuất file, xem lịch sử của mình.", min_role: "VIEWER" },
    FeatureDef { key: "tool.cd_ghi", name: "Chuyển đổi dữ liệu: ghi vào bảng", description: "Điền vào Google Sheet, Database, tạo bảng mới, trả lại như cũ.", min_role: "EDITOR" },
    FeatureDef { key: "tool.dlc", name: "Dữ liệu chung", description: "So sánh nguồn, mã trùng, lịch sử, xuất file.", min_role: "VIEWER" },
    FeatureDef { key: "tool.qr", name: "Tạo mã QR code", description: "Xem danh sách mã, in tem, tải ảnh, xem lịch sử mã.", min_role: "VIEWER" },
    FeatureDef { key: "tool.qr_sua", name: "Tạo mã QR code: sửa mẫu", description: "Tạo, sửa, xóa, khôi phục mẫu QR; đọc lại nguồn mã.", min_role: "EDITOR" },
    FeatureDef { key: "tool.doi_ma", name: "Đổi ID thiết bị", description: "Soạn bảng đổi ID, tên thiết bị; bấm đổi và trả lại chỉ Admin.", min_role: "EDITOR" },
    FeatureDef { key: "tool.dlc_sync", name: "Đồng bộ lại nguồn", description: "Đọc lại một nguồn của Dữ liệu chung từ Google Sheet.", min_role: "EDITOR" },
    FeatureDef { key: "tool.dlc_sua", name: "Sửa dữ liệu chung", description: "Xử lý mã trùng, khôi phục nội dung cũ; ghi lên Google Sheet vẫn chờ duyệt.", min_role: "EDITOR" },
    FeatureDef { key: "mail.scan", name: "Quét mail theo ngày", description: "Quét hộp thư từ một ngày bắt đầu.", min_role: "ADMIN" },
    FeatureDef { key: "mail.refresh", name: "Làm mới kết quả quét", description: "Quét lại để làm mới.", min_role: "ADMIN" },
];

/// Feature keys with no row in "Cài đặt ứng dụng" (TASK-150 hides them). The server ignores their stored on/off switch,
/// roles and per-person exceptions and uses the code defaults, so nobody stays locked by a value the Admin can no longer
/// edit (review TASK-150, RV-1-02). Department limits still apply (the app row can still set and clear them).
pub const UNMANAGED_FEATURES: &[&str] =
    &["events.pdf", "events.sync", "hoso.settings", "suachua.settings", "nangluong.sync", "mail.scan", "mail.refresh"];

/// Apps with no tab in "Cài đặt ứng dụng": the stored switch and roles are ignored, the code defaults apply.
pub const UNMANAGED_APPS: &[&str] = &["mail"];

pub fn find_feature(key: &str) -> Option<&'static FeatureDef> {
    FEATURES.iter().find(|f| f.key == key)
}

pub fn features_of(app: &str) -> impl Iterator<Item = &'static FeatureDef> + '_ {
    FEATURES.iter().filter(move |f| f.app() == app)
}

/// Tên hàm server -> tính năng. Mọi hàm server của một app đều phải có mặt ở đây
/// (tests/app_isolation.rs kiểm tra), để không có hàm nào lọt khỏi công tắc.
pub const FEATURE_FNS: &[(&str, &str)] = &[
    ("maintenance_overview", "maintenance.overview"),
    ("maintenance_summary", "maintenance.overview"),
    ("list_equipment", "maintenance.equipment_view"),
    ("equipment_filter_options", "maintenance.equipment_view"),
    ("get_equipment_detail", "maintenance.equipment_detail"),
    ("equipment_qr", "maintenance.equipment_detail"),
    ("equipment_maintenance_log", "maintenance.equipment_detail"),
    ("create_equipment", "maintenance.equipment_add"),
    ("update_equipment", "maintenance.equipment_update"),
    ("hide_equipment", "maintenance.equipment_hide"),
    ("remove_equipment_photo", "maintenance.equipment_update"),
    ("annual_page", "maintenance.annual_view"),
    ("annual_filter_options", "maintenance.annual_view"),
    ("monthly_page", "maintenance.monthly_view"),
    ("monthly_filter_options", "maintenance.monthly_view"),
    ("history_page", "maintenance.history_view"),
    ("history_filter_options", "maintenance.history_view"),
    ("history_device_options", "maintenance.history_add"),
    ("add_history_entry", "maintenance.history_add"),
    ("delete_history_entry", "maintenance.history_delete"),
    ("repair_page", "maintenance.repairs"),
    ("repair_filter_options", "maintenance.repairs"),
    ("repair_device_options", "maintenance.repair_add"),
    ("add_repair_entry", "maintenance.repair_add"),
    ("delete_repair_entry", "maintenance.repair_delete"),
    ("preview_sheet_sync", "maintenance.sheet_sync"),
    ("commit_sheet_sync", "maintenance.sheet_sync"),
    ("load_week", "events.week"),
    ("load_banquet_month", "events.month"),
    ("load_party_month", "events.month"),
    ("load_beo_week", "events.week"),
    ("match_detail", "events.match"),
    ("confirm_party_match", "events.match"),
    ("set_party_match", "events.match_pick"),
    ("clear_party_match", "events.match_pick"),
    ("match_overview", "events.match"),
    ("get_event", "events.detail"),
    ("get_stage", "events.stage"),
    ("upcoming_banquet", "events.month"),
    ("events_summary", "events.overview"),
    ("events_overview", "events.overview"),
    ("preview_banquet_sync", "events.sync"),
    ("commit_banquet_sync", "events.sync"),
    ("ccdc_so_luong", "events.ccdc"),
    ("ccdc_xuat_excel", "events.export"),
    ("ccdc_cai_dat", "events.ccdc"),
    ("ccdc_luu_danh_muc", "events.ccdc_edit"),
    ("ccdc_xoa_thiet_bi", "events.ccdc_edit"),
    ("ccdc_luu_tieu_chuan", "events.ccdc_edit"),
    ("ccdc_luu_sanh", "events.ccdc_edit"),
    ("ccdc_nguoi_sua", "events.ccdc_edit"),
    ("ccdc_luu_loai_su_kien", "events.ccdc_edit"),
    ("ccdc_luu_cach_tinh", "events.ccdc_edit"),
    ("ccdc_luu_he_so", "events.ccdc_edit"),
    ("ccdc_luu_tu_khoa", "events.ccdc_edit"),
    ("ccdc_luu_nhom", "events.ccdc_edit"),
    ("ccdc_xac_nhan_doi_ma", "events.ccdc_edit"),
    ("hoso_list", "hoso.view"),
    ("hoso_item", "hoso.detail"),
    ("hoso_summary", "hoso.overview"),
    ("hoso_overview", "hoso.overview"),
    // Hai quyền Gia hạn và Hạng mục mới dùng chung cửa sổ này: hàm tự kiểm (`ho_so/server/auth.rs::add_rights`)
    ("hoso_add_options", "hoso.view"),
    ("hoso_cho_ghi", "hoso.view"),
    ("hoso_cho_ghi_xu_ly", "hoso.view"),
    ("hoso_hd_list", "hoso.guide"),
    ("hoso_hd_file", "hoso.guide"),
    ("hoso_hd_options", "hoso.guide_add"),
    ("hoso_settings_get", "hoso.settings"),
    ("hoso_settings_save", "hoso.settings"),
    ("hoso_check", "hoso.settings"),
    ("suachua_list", "suachua.view"),
    ("suachua_summary", "suachua.overview"),
    ("suachua_overview", "suachua.overview"),
    ("suachua_detail", "suachua.view"),
    ("suachua_badges", "suachua.view"),
    ("suachua_options", "suachua.report"),
    ("suachua_search_devices", "suachua.report"),
    ("suachua_report", "suachua.report"),
    ("suachua_supplement", "suachua.report"),
    ("suachua_claim", "suachua.claim"),
    ("suachua_assign", "suachua.claim"),
    ("suachua_assignees", "suachua.claim"),
    ("suachua_result_decide", "suachua.claim"),
    ("suachua_parts_ready", "suachua.report"),
    ("suachua_vendor_ready", "suachua.report"),
    // Người theo dõi được giao phiếu cũng ghi kết quả: hàm tự kiểm từng quyền Kết quả (`suachua.result_…`), `suachua_detail` tự kiểm `suachua.detail`
    // (`sua_chua/server/auth.rs::worker`)
    ("suachua_release", "suachua.view"),
    ("suachua_result", "suachua.view"),
    ("suachua_scrap_decide", "suachua.approve"),
    ("suachua_settings_get", "suachua.settings"),
    ("suachua_settings_save", "suachua.settings"),
    ("suachua_settings_check", "suachua.settings"),
    ("suachua_tech_department_get", "suachua.settings"),
    ("suachua_tech_department_save", "suachua.settings"),
    ("suachua_support_department_get", "suachua.settings"),
    ("suachua_support_department_save", "suachua.settings"),
    ("suachua_check_data", "suachua.settings"),
    ("suachua_sync_app", "suachua.settings"),
    ("suachua_sync_sheet", "suachua.settings"),
    ("suachua_category_save", "suachua.settings"),
    ("nangluong_overview", "nangluong.overview"),
    ("nangluong_home", "nangluong.overview"),
    ("nangluong_dien", "nangluong.dien"),
    ("nangluong_nuoc_cap", "nangluong.nuoc_cap"),
    ("nangluong_w_cafe", "nangluong.w_cafe"),
    ("nangluong_nuoc_thai", "nangluong.nuoc_thai"),
    ("nangluong_luu", "nangluong.nhap"),
    ("nangluong_truoc", "nangluong.nhap"),
    ("nangluong_bo", "nangluong.nhap"),
    ("preview_energy_sync", "nangluong.sync"),
    ("commit_energy_sync", "nangluong.sync"),
    ("tool_cd_mo", "tool.cd"),
    ("tool_cd_them_sheet", "tool.cd"),
    ("tool_cd_email", "tool.cd"),
    ("tool_cd_cac_bang", "tool.cd"),
    ("tool_cd_them_bang", "tool.cd"),
    ("tool_cd_lam", "tool.cd"),
    ("tool_cd_khop", "tool.cd"),
    ("tool_cd_so", "tool.cd"),
    ("tool_cd_ke", "tool.cd"),
    ("tool_cd_chay", "tool.cd"),
    ("tool_cd_lich_su", "tool.cd"),
    ("tool_cd_mot_lan", "tool.cd"),
    ("tool_cd_tra_lai", "tool.cd_ghi"),
    ("tool_cd_cho_ghi", "tool.cd"),
    ("tool_dlc_danh_sach", "tool.dlc"),
    ("tool_dlc_so_sanh", "tool.dlc"),
    ("tool_dlc_lich_su", "tool.dlc"),
    ("tool_dlc_mot_lan", "tool.dlc"),
    ("tool_dlc_mot_muc", "tool.dlc"),
    ("tool_dlc_dong_bo", "tool.dlc_sync"),
    ("tool_dlc_trung", "tool.dlc"),
    ("tool_dlc_theo_ban_nay", "tool.dlc_sua"),
    ("tool_dlc_sua_muc", "tool.dlc_sua"),
    ("tool_dlc_xoa_muc", "tool.dlc_sua"),
    ("tool_dlc_khoi_phuc", "tool.dlc_sua"),
    ("tool_dlc_tra_ve", "tool.dlc_sua"),
    ("tool_qr_mau", "tool.qr"),
    ("tool_qr_mot", "tool.qr"),
    ("tool_qr_ma", "tool.qr"),
    ("tool_qr_ma_het", "tool.qr"),
    ("tool_qr_xem", "tool.qr"),
    ("tool_qr_ls_ban", "tool.qr"),
    ("tool_qr_ls_quet", "tool.qr"),
    ("tool_qr_ls_in", "tool.qr"),
    ("tool_qr_bang", "tool.qr_sua"),
    ("tool_qr_nguon", "tool.qr_sua"),
    ("tool_qr_kiem", "tool.qr_sua"),
    ("tool_qr_luu", "tool.qr_sua"),
    ("tool_qr_xoa", "tool.qr_sua"),
    ("tool_qr_doc_lai", "tool.qr_sua"),
    ("tool_dm_trang", "tool.doi_ma"),
    ("tool_dm_sua", "tool.doi_ma"),
    ("tool_dm_goi_y", "tool.doi_ma"),
    ("tool_dm_bo_het", "tool.doi_ma"),
    ("tool_dm_sheet", "tool.doi_ma"),
    ("tool_dm_xem", "tool.doi_ma"),
    ("tool_dm_chay", "tool.doi_ma"),
    ("tool_dm_lam_tiep", "tool.doi_ma"),
    ("tool_dm_tra_lai", "tool.doi_ma"),
    ("tool_dm_lich_su", "tool.doi_ma"),
    ("tool_dm_mot_lan", "tool.doi_ma"),
    ("scan_mail", "mail.scan"),
    ("refresh_mail", "mail.refresh"),
];

/// Luật đường dẫn trang -> tính năng: (mẫu, khớp cả đường dẫn con?, tính năng). `:x` khớp một đoạn bất kỳ.
/// Luật đứng trước thắng. `None` = trang không gắn tính năng nào (chỉ xét ở mức app).
pub const FEATURE_ROUTES: &[(&str, bool, Option<&str>)] = &[
    // Gia hạn hay Hạng mục mới nằm trong nội dung gửi lên; file mở từ Chi tiết hồ sơ hoặc Hướng dẫn: hai đường dẫn này tự kiểm quyền
    ("/ho-so/them", false, None),
    ("/ho-so/tep/:id", false, None),
    ("/ho-so/tong-quan", false, Some("hoso.overview")),
    ("/ho-so/xuat", false, Some("hoso.export")),
    ("/ho-so/huong-dan/them", false, Some("hoso.guide_add")),
    ("/ho-so/huong-dan", true, Some("hoso.guide")),
    ("/ho-so", false, Some("hoso.view")),
    ("/ho-so", true, Some("hoso.detail")),
    ("/sua-chua/anh/:id", false, Some("suachua.view")),
    ("/sua-chua/anh", false, Some("suachua.report")),
    ("/sua-chua/xuat", false, Some("suachua.export")),
    ("/sua-chua/tong-quan", false, Some("suachua.overview")),
    ("/sua-chua", true, Some("suachua.view")),
    ("/nang-luong/tong-quan", false, Some("nangluong.overview")),
    ("/nang-luong/dien", false, Some("nangluong.dien")),
    ("/nang-luong/nuoc-thuy-cuc", false, Some("nangluong.nuoc_cap")),
    ("/nang-luong/dien-w-cafe", false, Some("nangluong.w_cafe")),
    ("/nang-luong/nuoc-thai", false, Some("nangluong.nuoc_thai")),
    ("/nang-luong/chi-so-dien-toa-nha", false, Some("nangluong.toa_nha")),
    ("/nang-luong/xuat", false, Some("nangluong.export")),
    ("/tool/chuyen-doi", true, Some("tool.cd")),
    ("/tool/du-lieu-chung", true, Some("tool.dlc")),
    ("/tool/ma-qr", true, Some("tool.qr")),
    ("/tool/doi-ma", true, Some("tool.doi_ma")),
    ("/tool/lich-su-ma-qr", false, Some("tool.qr")),
    ("/events/admin", false, None),
    ("/events/week", false, Some("events.week")),
    ("/events/tong-quan", false, Some("events.overview")),
    ("/events/xuat", false, Some("events.export")),
    ("/events/checks-cc-dc", false, Some("events.ccdc")),
    ("/events/:id/stage", false, Some("events.stage")),
    ("/events/:id/pdf", false, Some("events.beo")),
    ("/events/:id/layout-pdf", false, Some("events.beo")),
    ("/events/:id/xem-beo", false, Some("events.beo")),
    ("/events/:id/xem-layout", false, Some("events.beo")),
    ("/events/:id", false, Some("events.detail")),
    ("/events", false, Some("events.month")),
    ("/bao-tri/tong-quan", false, Some("maintenance.overview")),
    ("/dashboard", false, Some("maintenance.overview")),
    ("/equipment/anh/:id", false, Some("maintenance.equipment_view")),
    ("/equipment/anh", false, Some("maintenance.equipment_update")),
    ("/equipment/:id", false, Some("maintenance.equipment_detail")),
    ("/equipment", true, Some("maintenance.equipment_view")),
    ("/maintenance/annual", false, Some("maintenance.annual_view")),
    ("/maintenance/monthly", false, Some("maintenance.monthly_view")),
    ("/maintenance/history", false, Some("maintenance.history_view")),
    ("/maintenance/repairs", false, Some("maintenance.repairs")),
    ("/export", true, Some("maintenance.export")),
    ("/import-export", false, Some("maintenance.export")),
];

fn pattern_matches(pattern: &str, prefix: bool, path: &str) -> bool {
    let pat: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let seg: Vec<&str> = path.trim_matches('/').split('/').collect();
    if seg.len() < pat.len() || (!prefix && seg.len() != pat.len()) {
        return false;
    }
    pat.iter().zip(&seg).all(|(p, s)| if p.starts_with(':') { !s.is_empty() } else { p == s })
}

/// Tên hàm server trong đường dẫn `/api/<app>/<tên hàm><hash số>`.
pub fn server_fn_name(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("/api/")?;
    let (_app, tail) = rest.split_once('/')?;
    let name = tail.trim_end_matches(|c: char| c.is_ascii_digit());
    (!name.is_empty() && !name.contains('/')).then_some(name)
}

/// Tính năng sở hữu một đường dẫn (trang, tải file hoặc hàm server). `None` = chỉ xét ở mức app.
pub fn feature_for_path(path: &str) -> Option<&'static str> {
    let path = if path.len() > 1 { path.trim_end_matches('/') } else { path };
    if path.starts_with("/api/") {
        let name = server_fn_name(path)?;
        return FEATURE_FNS.iter().find(|(f, _)| *f == name).map(|(_, k)| *k);
    }
    FEATURE_ROUTES.iter().find(|(pat, prefix, _)| pattern_matches(pat, *prefix, path)).and_then(|(_, _, f)| *f)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Người dùng chốt 23/12/2026: thẻ Trang chủ và trang Tổng quan của MỌI ứng dụng đều tô màu (`docs/giao-dien/tieu-chuan-thiet-ke.md` mục 1).
    #[test]
    fn moi_ung_dung_deu_co_mau() {
        let css = include_str!("../style/tailwind.css");
        let mut colours = Vec::new();
        // Ứng dụng không có trang Tổng quan (Quét mail) thì không có thẻ, không cần màu
        let with_overview: Vec<_> = APPS.iter().filter(|a| FEATURES.iter().any(|f| f.key == format!("{}.overview", a.key))).collect();
        assert!(with_overview.len() >= 5, "phải thấy đủ các ứng dụng có Tổng quan");
        for app in with_overview {
            let rule = css.lines().find(|l| l.trim_start().starts_with(&format!(".mau-{} ", app.key)));
            let rule = rule.unwrap_or_else(|| panic!("style/tailwind.css thiếu .mau-{}", app.key));
            let colour = rule.split("--app:").nth(1).and_then(|r| r.split(';').next()).map(str::trim).unwrap_or_default().to_string();
            assert!(rule.contains("--app-bg:") && rule.contains("--app-on:") && colour.starts_with('#'), "{rule}");
            assert!(!colours.contains(&colour), "{} trùng màu với ứng dụng khác", app.key);
            colours.push(colour);
        }
    }

    #[test]
    fn mail_settings_server_fns_are_core_admin_only_functions() {
        // TASK-218: not under any app, not in FEATURE_FNS; each function checks the admin gốc itself
        for f in ["mail_settings_get", "mail_settings_save", "mail_settings_check"] {
            assert_eq!(app_for_path(&format!("/api/{f}123456")), None);
            assert!(!FEATURE_FNS.iter().any(|(n, _)| *n == f));
        }
    }

    #[test]
    fn pages_map_to_their_app() {
        assert_eq!(app_for_path("/events/admin"), Some("mail"));
        assert_eq!(app_for_path("/events"), Some("events"));
        assert_eq!(app_for_path("/events/12"), Some("events"));
        assert_eq!(app_for_path("/events/12/stage"), Some("events"));
        assert_eq!(app_for_path("/events/12/pdf"), Some("events"));
        for p in ["/bao-tri/tong-quan", "/dashboard", "/equipment", "/equipment/A01", "/maintenance/annual", "/import-export", "/export/equipment"] {
            assert_eq!(app_for_path(p), Some("maintenance"), "{p}");
        }
    }

    #[test]
    fn ho_so_pages_files_and_functions_belong_to_the_hoso_app() {
        for p in ["/ho-so", "/ho-so/8", "/ho-so/tep/1AbCdEfGhIj", "/ho-so/them"] {
            assert_eq!(app_for_path(p), Some("hoso"), "{p}");
        }
        assert_eq!(app_for_path("/ho-sox"), None);
        assert_eq!(app_for_path("/api/hoso/hoso_list77"), Some("hoso"));
        assert_eq!(feature_for_path("/ho-so"), Some("hoso.view"));
        assert_eq!(feature_for_path("/ho-so/r12"), Some("hoso.detail"));
        assert_eq!(feature_for_path("/ho-so/r12/xem/ABCDEFGHIJ"), Some("hoso.detail"));
        assert_eq!(feature_for_path("/ho-so/tong-quan"), Some("hoso.overview"));
        assert_eq!(feature_for_path("/ho-so/xuat"), Some("hoso.export"));
        // tự kiểm trong hàm: hai quyền dùng chung một đường dẫn
        assert_eq!(feature_for_path("/ho-so/tep/ABCDEFGHIJ"), None);
        assert_eq!(feature_for_path("/ho-so/them"), None);
        // Hướng dẫn vận hành có quyền riêng (E2)
        for p in ["/ho-so/huong-dan", "/ho-so/huong-dan/xem/1AbCdEfGhIj"] {
            assert_eq!(app_for_path(p), Some("hoso"), "{p}");
            assert_eq!(feature_for_path(p), Some("hoso.guide"), "{p}");
        }
        assert_eq!(feature_for_path("/ho-so/huong-dan/them"), Some("hoso.guide_add"));
        assert_eq!(feature_for_path("/api/hoso/hoso_hd_list123"), Some("hoso.guide"));
        assert_eq!(feature_for_path("/api/hoso/hoso_hd_file123"), Some("hoso.guide"));
        assert_eq!(feature_for_path("/api/hoso/hoso_hd_options123"), Some("hoso.guide_add"));
        assert_eq!(feature_for_path("/api/hoso/hoso_add_options5"), Some("hoso.view"));
        assert_eq!(feature_for_path("/api/hoso/hoso_check5"), Some("hoso.settings"));
        assert_eq!(find_feature("hoso.add").unwrap().min_role, "EDITOR");
        assert_eq!(find_feature("hoso.settings").unwrap().min_role, "ADMIN");
    }

    #[test]
    fn sua_chua_pages_photos_and_functions_belong_to_the_suachua_app() {
        for p in ["/sua-chua", "/sua-chua/anh", "/sua-chua/anh/6b1f3a2e-0000-4000-8000-000000000000"] {
            assert_eq!(app_for_path(p), Some("suachua"), "{p}");
        }
        assert_eq!(app_for_path("/sua-chuax"), None);
        assert_eq!(app_for_path("/api/suachua/suachua_list77"), Some("suachua"));
        assert_eq!(feature_for_path("/sua-chua"), Some("suachua.view"));
        assert_eq!(feature_for_path("/sua-chua/anh"), Some("suachua.report"), "gửi ảnh");
        assert_eq!(feature_for_path("/sua-chua/anh/6b1f3a2e"), Some("suachua.view"), "xem ảnh");
        assert_eq!(app_for_path("/sua-chua/xuat"), Some("suachua"));
        assert_eq!(feature_for_path("/sua-chua/xuat"), Some("suachua.export"), "xuất file");
        assert_eq!(feature_for_path("/api/suachua/suachua_claim5"), Some("suachua.claim"));
        assert_eq!(feature_for_path("/api/suachua/suachua_scrap_decide5"), Some("suachua.approve"));
        assert_eq!(feature_for_path("/api/suachua/suachua_settings_save5"), Some("suachua.settings"));
        assert_eq!(find_feature("suachua.report").unwrap().min_role, "VIEWER", "ai cũng báo được");
        assert_eq!(find_feature("suachua.claim").unwrap().min_role, "EDITOR");
        assert_eq!(find_feature("suachua.approve").unwrap().min_role, "ADMIN");
        // trang cũ chuyển hướng sang /sua-chua và không còn tính năng riêng
        assert_eq!(feature_for_path("/maintenance/facility-repairs"), None);
    }

    #[test]
    fn core_and_lookalikes_are_never_blocked() {
        for p in ["/", "/login", "/change-password", "/settings", "/healthz", "/pkg/app.wasm", "/eventsx", "/dashboardx", "/overview", "/bao-trix", "/api/login123", "/api/maintenance", "/api/maintenancex/foo", "/api/unknown/foo"] {
            assert_eq!(app_for_path(p), None, "{p}");
        }
    }

    #[test]
    fn api_prefix_maps_to_app() {
        assert_eq!(app_for_path("/api/maintenance/list_equipment123"), Some("maintenance"));
        assert_eq!(app_for_path("/api/events/upcoming_banquet9"), Some("events"));
        assert_eq!(app_for_path("/api/mail/scan_mail9"), Some("mail"));
        assert_eq!(app_for_path("/api/events/get_event9"), Some("events"));
    }

    #[test]
    fn suachua_display_name() {
        assert_eq!(find("suachua").unwrap().name, SUACHUA_NAME);
        assert_eq!(SUACHUA_NAME, "MAINTENANCE REQUIRED");
    }

    #[test]
    fn registry_is_consistent() {
        let mut keys: Vec<_> = APPS.iter().map(|a| a.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), APPS.len(), "khóa app bị trùng");
        for a in APPS {
            assert!(a.key.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{}", a.key);
            assert_eq!(app_for_path(a.href), Some(a.key), "href của {} phải thuộc chính app đó", a.key);
            assert!(a.default_roles.iter().all(|r| ROLES.contains(r)), "{}", a.key);
        }
        for (_, key) in ROUTE_RULES {
            assert!(find(key).is_some(), "luật trỏ tới app không tồn tại: {key}");
        }
    }

    #[test]
    fn features_resolve_for_pages_and_functions() {
        assert_eq!(feature_for_path("/events"), Some("events.month"));
        assert_eq!(feature_for_path("/events/week"), Some("events.week"));
        assert_eq!(feature_for_path("/events/tong-quan"), Some("events.overview"));
        assert_eq!(feature_for_path("/events/xuat"), Some("events.export"));
        assert_eq!(feature_for_path("/sua-chua/tong-quan"), Some("suachua.overview"));
        assert_eq!(feature_for_path("/events/12"), Some("events.detail"));
        assert_eq!(feature_for_path("/events/12/stage"), Some("events.stage"));
        assert_eq!(feature_for_path("/events/12/pdf"), Some("events.beo"));
        assert_eq!(feature_for_path("/events/12/layout-pdf"), Some("events.beo"));
        assert_eq!(feature_for_path("/events/12/xem-beo"), Some("events.beo"));
        assert_eq!(feature_for_path("/events/12/xem-layout"), Some("events.beo"));
        assert_eq!(feature_for_path("/events/admin"), None);
        assert_eq!(feature_for_path("/equipment"), Some("maintenance.equipment_view"));
        assert_eq!(feature_for_path("/equipment/A0001"), Some("maintenance.equipment_detail"));
        assert_eq!(feature_for_path("/equipment/T0001/"), Some("maintenance.equipment_detail"));
        assert_eq!(feature_for_path("/equipment/anh"), Some("maintenance.equipment_update"), "gửi ảnh");
        assert_eq!(feature_for_path("/equipment/anh/6b1f3a2e"), Some("maintenance.equipment_view"), "xem ảnh");
        assert_eq!(feature_for_path("/export/annual"), Some("maintenance.export"));
        assert_eq!(feature_for_path("/maintenance/annual"), Some("maintenance.annual_view"));
        assert_eq!(feature_for_path("/bao-tri/tong-quan"), Some("maintenance.overview"));
        assert_eq!(feature_for_path("/dashboard"), Some("maintenance.overview"));
        assert_eq!(feature_for_path("/overview"), None);
        assert_eq!(feature_for_path("/import-export"), Some("maintenance.export"));
        assert_eq!(feature_for_path("/settings"), None);
        assert_eq!(feature_for_path("/api/maintenance/add_history_entry18446744073709551615"), Some("maintenance.history_add"));
        assert_eq!(feature_for_path("/api/maintenance/delete_history_entry77"), Some("maintenance.history_delete"));
        assert_eq!(feature_for_path("/api/maintenance/create_equipment77"), Some("maintenance.equipment_add"));
        assert_eq!(feature_for_path("/api/maintenance/update_equipment77"), Some("maintenance.equipment_update"));
        assert_eq!(feature_for_path("/api/maintenance/hide_equipment77"), Some("maintenance.equipment_hide"));
        assert_eq!(feature_for_path("/api/maintenance/get_equipment_detail77"), Some("maintenance.equipment_detail"));
        assert_eq!(feature_for_path("/api/mail/scan_mail77"), Some("mail.scan"));
        assert_eq!(feature_for_path("/api/GetCurrentUser77"), None);
        assert_eq!(feature_for_path("/api/maintenance/khong_co77"), None);
    }

    #[test]
    fn server_fn_names_are_extracted() {
        assert_eq!(server_fn_name("/api/maintenance/list_equipment12345"), Some("list_equipment"));
        assert_eq!(server_fn_name("/api/maintenance/"), None);
        assert_eq!(server_fn_name("/api/maintenance"), None);
        assert_eq!(server_fn_name("/dashboard"), None);
    }

    #[test]
    fn feature_registry_is_consistent() {
        let mut keys: Vec<_> = FEATURES.iter().map(|f| f.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), FEATURES.len(), "khóa tính năng bị trùng");
        for f in FEATURES {
            assert!(find(f.app()).is_some(), "{}: app không tồn tại", f.key);
            assert!(f.key.contains('.') && f.key.starts_with(&format!("{}.", f.app())));
            assert!(ROLES.contains(&f.min_role), "{}", f.key);
            assert!(f.default_roles().contains(&"ADMIN"), "{}", f.key);
        }
        for (name, key) in FEATURE_FNS {
            assert!(find_feature(key).is_some(), "{name} trỏ tới tính năng không tồn tại: {key}");
            assert!(!name.ends_with(|c: char| c.is_ascii_digit()), "tên hàm {name} tận cùng bằng số, sẽ bị nhầm với hash");
        }
        for (pat, _, key) in FEATURE_ROUTES {
            if let Some(key) = key {
                let f = find_feature(key).unwrap_or_else(|| panic!("luật {pat} trỏ tới tính năng không có: {key}"));
                let sample = pat.replace(":id", "1");
                assert_eq!(app_for_path(&sample), Some(f.app()), "luật {pat}: tính năng và app không cùng nhóm");
            }
        }
    }

    #[test]
    fn split_keys_replace_the_merged_ones_in_every_function() {
        // The merged keys are kept in FEATURES (insert-only data rule) but no function or route may use them any more.
        for old in ["maintenance.equipment_edit", "maintenance.history_edit", "suachua.handle", "events.pdf"] {
            assert!(find_feature(old).is_some());
            assert!(!FEATURE_FNS.iter().any(|(_, k)| *k == old), "{old} still gates a function");
            assert!(!FEATURE_ROUTES.iter().any(|(_, _, k)| *k == Some(old)), "{old} still gates a page");
        }
        for new in [
            "maintenance.equipment_add",
            "maintenance.equipment_detail",
            "maintenance.equipment_update",
            "maintenance.equipment_hide",
            "maintenance.history_add",
            "maintenance.history_delete",
        ] {
            assert!(FEATURE_FNS.iter().any(|(_, k)| *k == new) || FEATURE_ROUTES.iter().any(|(_, _, k)| *k == Some(new)), "{new} gates nothing");
        }
    }

    #[test]
    fn unmanaged_keys_exist() {
        for k in UNMANAGED_FEATURES {
            assert!(find_feature(k).is_some(), "{k}");
        }
        for a in UNMANAGED_APPS {
            assert!(find(a).is_some(), "{a}");
        }
    }

    #[test]
    fn default_roles_follow_min_role() {
        assert_eq!(roles_at_least("VIEWER"), vec!["ADMIN", "EDITOR", "VIEWER"]);
        assert_eq!(roles_at_least("EDITOR"), vec!["ADMIN", "EDITOR"]);
        assert_eq!(roles_at_least("ADMIN"), vec!["ADMIN"]);
    }
}

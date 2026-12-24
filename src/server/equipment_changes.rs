//! Builds the readable "Lịch sử thay đổi" lines of a device from a history row (TASK-198).
//! Pure functions: only reads the before/after JSON already stored by the audit trail.

use serde_json::Value;

/// (JSON key, Vietnamese label) in display order.
const FIELDS: [(&str, &str); 8] = [
    ("code", "ID"),
    ("name", "tên"),
    ("group", "nhóm"),
    ("type_label", "loại"),
    ("location", "vị trí"),
    ("model_code", "mã tài sản"),
    ("device_code", "mã thiết bị"),
    ("frequency", "tần suất"),
];

fn show(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "—".to_string(),
        Some(Value::String(s)) => {
            if s.trim().is_empty() {
                "—".to_string()
            } else {
                s.clone()
            }
        }
        Some(other) => other.to_string(),
    }
}

fn fallback(summary: Option<&str>) -> Vec<String> {
    vec![summary.filter(|s| !s.trim().is_empty()).unwrap_or("—").to_string()]
}

/// One text per changed field for UPDATE rows; a single fixed text for the other actions.
pub fn change_texts(action: &str, summary: Option<&str>, before: Option<&Value>, after: Option<&Value>) -> Vec<String> {
    match action {
        "CREATE" => vec!["Thêm thiết bị".to_string()],
        "DELETE" => vec!["Ẩn thiết bị".to_string()],
        "IMPORT" => vec!["Nhập từ file danh sách thiết bị".to_string()],
        "UPDATE" => match (before.and_then(Value::as_object), after.and_then(Value::as_object)) {
            (Some(b), Some(a)) => {
                let lines: Vec<String> = FIELDS
                    .iter()
                    .filter(|(k, _)| if *k == "code" { b.contains_key(*k) && a.contains_key(*k) } else { b.contains_key(*k) || a.contains_key(*k) })
                    .filter(|(k, _)| show(b.get(*k)) != show(a.get(*k)))
                    .map(|(k, label)| format!("Đổi {label}: {} → {}", show(b.get(*k)), show(a.get(*k))))
                    .collect();
                if lines.is_empty() {
                    fallback(summary)
                } else {
                    lines
                }
            }
            _ => fallback(summary),
        },
        _ => fallback(summary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn update_two_fields_in_order() {
        let b = json!({"code":"A1","name":"X","location":"Sảnh A","frequency":"3 tháng"});
        let a = json!({"code":"A1","name":"X","location":"Tầng 3","frequency":"1 tháng"});
        assert_eq!(
            change_texts("UPDATE", Some("s"), Some(&b), Some(&a)),
            vec!["Đổi vị trí: Sảnh A → Tầng 3", "Đổi tần suất: 3 tháng → 1 tháng"]
        );
    }

    #[test]
    fn cleared_value_shows_dash() {
        let b = json!({"location":"Sảnh A"});
        let a = json!({"location":null});
        assert_eq!(change_texts("UPDATE", None, Some(&b), Some(&a)), vec!["Đổi vị trí: Sảnh A → —"]);
        let a2 = json!({"location":"  "});
        assert_eq!(change_texts("UPDATE", None, Some(&b), Some(&a2)), vec!["Đổi vị trí: Sảnh A → —"]);
    }

    #[test]
    fn fixed_actions() {
        assert_eq!(change_texts("CREATE", Some("x"), None, None), vec!["Thêm thiết bị"]);
        assert_eq!(change_texts("DELETE", None, None, None), vec!["Ẩn thiết bị"]);
        assert_eq!(change_texts("IMPORT", None, None, None), vec!["Nhập từ file danh sách thiết bị"]);
    }

    #[test]
    fn falls_back_to_summary() {
        assert_eq!(change_texts("UPDATE", Some("Sửa thiết bị A1"), None, None), vec!["Sửa thiết bị A1"]);
        let same = json!({"name":"X"});
        assert_eq!(change_texts("UPDATE", Some("Sửa thiết bị A1"), Some(&same), Some(&same)), vec!["Sửa thiết bị A1"]);
        let arr = json!([1]);
        assert_eq!(change_texts("UPDATE", Some("S"), Some(&arr), Some(&arr)), vec!["S"]);
        assert_eq!(change_texts("UPDATE", None, None, None), vec!["—"]);
    }

    #[test]
    fn doi_id() {
        let (b, a) = (json!({"code":"A1","name":"X"}), json!({"code":"KT-1","name":"X"}));
        assert_eq!(change_texts("UPDATE", None, Some(&b), Some(&a)), vec!["Đổi ID: A1 → KT-1"]);
        assert_eq!(change_texts("UPDATE", Some("S"), Some(&json!({"name":"X"})), Some(&a)), vec!["S"]);
    }

    #[test]
    fn sync_object_type_and_name() {
        let b = json!({"code":"A1","name":"Cũ","type_label":"Amply"});
        let a = json!({"code":"A1","name":"Mới","type_label":"Loa"});
        assert_eq!(
            change_texts("UPDATE", None, Some(&b), Some(&a)),
            vec!["Đổi tên: Cũ → Mới", "Đổi loại: Amply → Loa"]
        );
    }
}

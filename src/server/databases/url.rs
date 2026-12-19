//! Reading a database address (`postgresql://user:password@host:port/dbname?…`) without ever printing it.

use std::str::FromStr;

use sqlx::postgres::PgConnectOptions;

/// Longest address accepted (real ones are ~150 characters).
pub const MAX_URL_CHARS: usize = 2000;

/// Where an address points: what the table shows (never the user name or password).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub db_name: String,
    pub provider: &'static str,
}

impl Target {
    /// Key to compare two targets: lower-case host with the Neon "-pooler" part removed, port, lower-case db name.
    pub fn key(&self) -> (String, u16, String) {
        (fold_host(&self.host), self.port, self.db_name.to_lowercase())
    }
}

/// Check an address and read where it points. Error = sentence for the user (never contains the address).
pub fn parse(raw: &str) -> Result<(PgConnectOptions, Target), String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err("Chưa nhập địa chỉ kết nối.".to_string());
    }
    if raw.chars().count() > MAX_URL_CHARS {
        return Err("Địa chỉ kết nối quá dài.".to_string());
    }
    let lower = raw.to_ascii_lowercase();
    if !(lower.starts_with("postgresql://") || lower.starts_with("postgres://")) {
        return Err("Địa chỉ phải bắt đầu bằng postgresql:// (chuỗi kết nối lấy trong trang quản lý database).".to_string());
    }
    let after_scheme = &raw[raw.find("://").map(|i| i + 3).unwrap_or(0)..];
    let authority = after_scheme.split(['/', '?']).next().unwrap_or("");
    if authority.rsplit('@').next().unwrap_or("").trim().is_empty() {
        return Err("Địa chỉ kết nối thiếu tên máy chủ.".to_string());
    }
    let opts = PgConnectOptions::from_str(raw).map_err(|_| "Địa chỉ kết nối không đúng dạng postgresql://…".to_string())?;
    let host = opts.get_host().trim().to_string();
    if host.is_empty() || host.starts_with('/') {
        return Err("Địa chỉ kết nối thiếu tên máy chủ.".to_string());
    }
    // Postgres uses the user name as database name when none is given
    let db_name = opts.get_database().map(str::to_string).unwrap_or_else(|| opts.get_username().to_string());
    if db_name.trim().is_empty() {
        return Err("Địa chỉ kết nối thiếu tên database.".to_string());
    }
    let target = Target { provider: provider(&host), port: opts.get_port(), host, db_name };
    Ok((opts, target))
}

/// Name of the hosting company, read from the host name; "Postgres" when unknown.
pub fn provider(host: &str) -> &'static str {
    let h = host.to_ascii_lowercase();
    if h.ends_with(".neon.tech") {
        "Neon"
    } else if h.ends_with(".supabase.co") || h.ends_with(".supabase.com") {
        "Supabase"
    } else if h.ends_with(".rds.amazonaws.com") {
        "AWS RDS"
    } else if h.ends_with(".render.com") {
        "Render"
    } else {
        "Postgres"
    }
}

/// Lower-case host; for Neon the pooled host (`ep-x-pooler.region…`) and the direct host are the same database.
pub fn fold_host(host: &str) -> String {
    let h = host.trim().to_ascii_lowercase();
    if h.ends_with(".neon.tech") {
        if let Some((first, rest)) = h.split_once('.') {
            if let Some(base) = first.strip_suffix("-pooler") {
                return format!("{base}.{rest}");
            }
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_good_neon_address() {
        let (_, t) = parse(" postgresql://u:secret@ep-mau-1.ap-southeast-1.aws.neon.tech/neondb?sslmode=require&channel_binding=require ").unwrap();
        assert_eq!(t.host, "ep-mau-1.ap-southeast-1.aws.neon.tech");
        assert_eq!(t.port, 5432);
        assert_eq!(t.db_name, "neondb");
        assert_eq!(t.provider, "Neon");
    }

    #[test]
    fn parse_port_and_default_db() {
        let (_, t) = parse("postgres://nguoi_dung@db.may-chu-mau.example:6543").unwrap();
        assert_eq!((t.port, t.db_name.as_str(), t.provider), (6543, "nguoi_dung", "Postgres"));
    }

    #[test]
    fn parse_refuses_bad_input_without_echoing_it() {
        for bad in ["", "   ", "mysql://u:p@h/db", "http://h/db", "postgresql:///db"] {
            let e = parse(bad).unwrap_err();
            assert!(!e.contains("mysql") && !e.contains("http"), "{e}");
        }
        let long = format!("postgresql://u:p@h/{}", "a".repeat(MAX_URL_CHARS));
        assert_eq!(parse(&long).unwrap_err(), "Địa chỉ kết nối quá dài.");
        let e = parse("postgresql://u:matkhau-bi-mat@h:abc/db").unwrap_err();
        assert!(!e.contains("matkhau"), "{e}");
    }

    #[test]
    fn providers() {
        assert_eq!(provider("ep-a.us-east-2.aws.neon.tech"), "Neon");
        assert_eq!(provider("db.abc.supabase.co"), "Supabase");
        assert_eq!(provider("x.y.rds.amazonaws.com"), "AWS RDS");
        assert_eq!(provider("dpg-1.singapore-postgres.render.com"), "Render");
        assert_eq!(provider("10.0.0.5"), "Postgres");
    }

    #[test]
    fn neon_pooler_is_the_same_database() {
        let (_, a) = parse("postgresql://u:p@ep-cool-1-pooler.ap-southeast-1.aws.neon.tech/neondb").unwrap();
        let (_, b) = parse("postgresql://u:p@EP-COOL-1.ap-southeast-1.aws.neon.tech/NeonDB").unwrap();
        assert_eq!(a.key(), b.key());
        let (_, c) = parse("postgresql://u:p@ep-cool-1.ap-southeast-1.aws.neon.tech/khac").unwrap();
        assert_ne!(a.key(), c.key());
        assert_eq!(fold_host("my-pooler.example.com"), "my-pooler.example.com");
    }
}

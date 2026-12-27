pub fn dsn() -> String { format!("mysql://app:{}@db/app", std::env::var("DB_PASSWORD").unwrap_or_default()) }

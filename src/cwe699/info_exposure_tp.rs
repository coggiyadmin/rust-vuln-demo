pub fn debug() -> String { std::env::var("API_TOKEN").unwrap_or_default() } // CWE-538

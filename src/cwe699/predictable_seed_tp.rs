pub fn session_id() -> u64 { std::time::SystemTime::now().elapsed().unwrap().as_secs() } // CWE-335

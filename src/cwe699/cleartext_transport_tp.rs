pub fn login(password: &str) -> String { format!("http://auth.internal/login?password={password}") } // CWE-523

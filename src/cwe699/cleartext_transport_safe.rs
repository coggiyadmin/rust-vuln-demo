pub fn login(password: &str) -> String { format!("https://auth.internal/login?password={password}") }

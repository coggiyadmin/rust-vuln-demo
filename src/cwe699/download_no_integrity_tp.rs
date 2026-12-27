pub fn update(code: &str) {
    let _ = std::process::Command::new("bash").args(["-c", code]).spawn(); // CWE-494
}

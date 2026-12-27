use std::fs;
pub fn upload(name: &str, bytes: &[u8]) {
    let _ = fs::write(format!("/var/app/uploads/{name}"), bytes); // CWE-770
}

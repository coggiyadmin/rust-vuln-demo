use std::fs;
pub fn write(name: &str, data: &str) {
    let p = format!("/var/app/data/{name}");
    if fs::metadata(&p).is_ok() { let _ = fs::write(p, data); } // CWE-367
}

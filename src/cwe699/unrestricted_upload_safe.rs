use std::fs;
pub fn upload(name: &str, bytes: &[u8]) {
    if bytes.len() > 1_000_000 || !name.ends_with(".png") { return; }
    let base = std::path::Path::new(name).file_name().unwrap_or_default();
    let _ = fs::write(std::path::Path::new("/var/app/uploads").join(base), bytes);
}

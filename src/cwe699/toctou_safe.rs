use std::fs;
pub fn write(name: &str, data: &str) {
    let base = std::path::Path::new("/var/app/data");
    let p = base.join(std::path::Path::new(name).file_name().unwrap_or_default());
    let _ = fs::OpenOptions::new().write(true).create_new(true).open(p).and_then(|mut f| {
        use std::io::Write; f.write_all(data.as_bytes())
    });
}

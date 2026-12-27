pub fn purge(auth: &str) {
    if auth != "Bearer admin" { return; }
    let _ = std::fs::remove_file("/var/app/users.db");
}

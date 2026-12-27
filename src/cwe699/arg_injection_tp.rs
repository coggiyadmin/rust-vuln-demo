pub fn find(name: &str) {
    let _ = std::process::Command::new("find").arg("/var/app").arg(name).spawn(); // CWE-88 user arg
}

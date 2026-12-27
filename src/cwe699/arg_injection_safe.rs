pub fn find(name: &str) {
    if name.contains('-') || name.contains(' ') { return; }
    let _ = std::process::Command::new("/usr/bin/find").arg("/var/app").arg(name).spawn();
}

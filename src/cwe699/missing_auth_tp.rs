pub fn purge() { let _ = std::fs::remove_file("/var/app/users.db"); } // CWE-306

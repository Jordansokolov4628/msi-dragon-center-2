//! Windows registry read helpers for Msi Dragon Center 2.

pub const APP_KEY: &str = "Software\\Msi\\Msi Dragon Center 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Msi Dragon Center 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Msi Dragon Center 2") },
        RegValue { name: "Version",     value: String::from("v3.6.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Msi Dragon Center 2") },
        RegValue { name: "Publisher",       value: String::from("Msi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Msi Dragon Center 2\\uninstall.exe\"") },
    ]
}

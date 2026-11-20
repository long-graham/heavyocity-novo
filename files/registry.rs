//! Windows registry read helpers for Heavyocity Novo.

pub const APP_KEY: &str = "Software\\Heavyocity\\Heavyocity Novo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Heavyocity Novo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Heavyocity Novo") },
        RegValue { name: "Version",     value: String::from("v4.0.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Heavyocity Novo") },
        RegValue { name: "Publisher",       value: String::from("Heavyocity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Heavyocity Novo\\uninstall.exe\"") },
    ]
}

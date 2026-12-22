//! Windows registry read helpers for Baseten.

pub const APP_KEY: &str = "Software\\Baseten\\Baseten";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Baseten";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Baseten") },
        RegValue { name: "Version",     value: String::from("v1.6.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Baseten") },
        RegValue { name: "Publisher",       value: String::from("Baseten") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Baseten\\uninstall.exe\"") },
    ]
}

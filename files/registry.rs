//! Windows registry read helpers for Liquidsonics Lustrous Plates.

pub const APP_KEY: &str = "Software\\Liquidsonics\\Liquidsonics Lustrous Plates";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Liquidsonics Lustrous Plates";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Liquidsonics Lustrous Plates") },
        RegValue { name: "Version",     value: String::from("v3.1.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Liquidsonics Lustrous Plates") },
        RegValue { name: "Publisher",       value: String::from("Liquidsonics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Liquidsonics Lustrous Plates\\uninstall.exe\"") },
    ]
}

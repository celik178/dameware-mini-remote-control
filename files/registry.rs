//! Windows registry read helpers for Dameware Mini Remote Control.

pub const APP_KEY: &str = "Software\\Dameware\\Dameware Mini Remote Control";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dameware Mini Remote Control";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dameware Mini Remote Control") },
        RegValue { name: "Version",     value: String::from("v3.6.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dameware Mini Remote Control") },
        RegValue { name: "Publisher",       value: String::from("Dameware") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dameware Mini Remote Control\\uninstall.exe\"") },
    ]
}

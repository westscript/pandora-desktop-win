//! Windows registry read helpers for Pandora Desktop Win.

pub const APP_KEY: &str = "Software\\Pandora\\Pandora Desktop Win";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pandora Desktop Win";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pandora Desktop Win") },
        RegValue { name: "Version",     value: String::from("v3.7.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pandora Desktop Win") },
        RegValue { name: "Publisher",       value: String::from("Pandora") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pandora Desktop Win\\uninstall.exe\"") },
    ]
}

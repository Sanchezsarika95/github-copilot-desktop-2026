//! Windows registry read helpers for Github Copilot Desktop 2026.

pub const APP_KEY: &str = "Software\\Github\\Github Copilot Desktop 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Github Copilot Desktop 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Github Copilot Desktop 2026") },
        RegValue { name: "Version",     value: String::from("v3.4.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Github Copilot Desktop 2026") },
        RegValue { name: "Publisher",       value: String::from("Github") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Github Copilot Desktop 2026\\uninstall.exe\"") },
    ]
}

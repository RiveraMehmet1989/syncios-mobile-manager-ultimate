//! Windows registry read helpers for Syncios Mobile Manager Ultimate.

pub const APP_KEY: &str = "Software\\Syncios\\Syncios Mobile Manager Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Syncios Mobile Manager Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Syncios Mobile Manager Ultimate") },
        RegValue { name: "Version",     value: String::from("v1.0.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Syncios Mobile Manager Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Syncios") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Syncios Mobile Manager Ultimate\\uninstall.exe\"") },
    ]
}

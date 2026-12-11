//! Windows registry read helpers for Rockwell Studio 5000.

pub const APP_KEY: &str = "Software\\Rockwell\\Rockwell Studio 5000";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rockwell Studio 5000";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rockwell Studio 5000") },
        RegValue { name: "Version",     value: String::from("v2.9.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rockwell Studio 5000") },
        RegValue { name: "Publisher",       value: String::from("Rockwell") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rockwell Studio 5000\\uninstall.exe\"") },
    ]
}

//! Windows registry read helpers for Driver Talent For Network Card.

pub const APP_KEY: &str = "Software\\Driver\\Driver Talent For Network Card";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Driver Talent For Network Card";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Driver Talent For Network Card") },
        RegValue { name: "Version",     value: String::from("v4.7.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Driver Talent For Network Card") },
        RegValue { name: "Publisher",       value: String::from("Driver") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Driver Talent For Network Card\\uninstall.exe\"") },
    ]
}

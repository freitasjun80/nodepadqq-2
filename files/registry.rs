//! Windows registry read helpers for Nodepadqq 2.

pub const APP_KEY: &str = "Software\\Nodepadqq\\Nodepadqq 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nodepadqq 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nodepadqq 2") },
        RegValue { name: "Version",     value: String::from("v4.1.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nodepadqq 2") },
        RegValue { name: "Publisher",       value: String::from("Nodepadqq") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nodepadqq 2\\uninstall.exe\"") },
    ]
}

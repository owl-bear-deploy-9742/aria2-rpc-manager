//! Windows registry read helpers for Aria2 Rpc Manager.

pub const APP_KEY: &str = "Software\\Aria2\\Aria2 Rpc Manager";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aria2 Rpc Manager";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aria2 Rpc Manager") },
        RegValue { name: "Version",     value: String::from("v1.3.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aria2 Rpc Manager") },
        RegValue { name: "Publisher",       value: String::from("Aria2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aria2 Rpc Manager\\uninstall.exe\"") },
    ]
}

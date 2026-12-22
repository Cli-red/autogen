//! Windows registry read helpers for Autogen.

pub const APP_KEY: &str = "Software\\Autogen\\Autogen";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autogen";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autogen") },
        RegValue { name: "Version",     value: String::from("v3.2.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autogen") },
        RegValue { name: "Publisher",       value: String::from("Autogen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autogen\\uninstall.exe\"") },
    ]
}

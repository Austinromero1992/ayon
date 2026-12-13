//! Windows registry read helpers for Ayon.

pub const APP_KEY: &str = "Software\\Ayon\\Ayon";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ayon";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ayon") },
        RegValue { name: "Version",     value: String::from("v4.9.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ayon") },
        RegValue { name: "Publisher",       value: String::from("Ayon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ayon\\uninstall.exe\"") },
    ]
}

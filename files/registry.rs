//! Windows registry read helpers for Ujam Symphonic Elements Striiiings.

pub const APP_KEY: &str = "Software\\Ujam\\Ujam Symphonic Elements Striiiings";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ujam Symphonic Elements Striiiings";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ujam Symphonic Elements Striiiings") },
        RegValue { name: "Version",     value: String::from("v1.1.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ujam Symphonic Elements Striiiings") },
        RegValue { name: "Publisher",       value: String::from("Ujam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ujam Symphonic Elements Striiiings\\uninstall.exe\"") },
    ]
}

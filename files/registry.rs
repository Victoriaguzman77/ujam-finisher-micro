//! Windows registry read helpers for Ujam Finisher Micro.

pub const APP_KEY: &str = "Software\\Ujam\\Ujam Finisher Micro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ujam Finisher Micro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ujam Finisher Micro") },
        RegValue { name: "Version",     value: String::from("v3.0.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ujam Finisher Micro") },
        RegValue { name: "Publisher",       value: String::from("Ujam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ujam Finisher Micro\\uninstall.exe\"") },
    ]
}

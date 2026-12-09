//! Windows registry read helpers for Coderunner.

pub const APP_KEY: &str = "Software\\Coderunner\\Coderunner";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Coderunner";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Coderunner") },
        RegValue { name: "Version",     value: String::from("v1.9.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Coderunner") },
        RegValue { name: "Publisher",       value: String::from("Coderunner") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Coderunner\\uninstall.exe\"") },
    ]
}

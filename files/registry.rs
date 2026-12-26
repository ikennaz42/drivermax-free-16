//! Windows registry read helpers for Drivermax Free 16.

pub const APP_KEY: &str = "Software\\Drivermax\\Drivermax Free 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Drivermax Free 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Drivermax Free 16") },
        RegValue { name: "Version",     value: String::from("v2.5.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Drivermax Free 16") },
        RegValue { name: "Publisher",       value: String::from("Drivermax") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Drivermax Free 16\\uninstall.exe\"") },
    ]
}

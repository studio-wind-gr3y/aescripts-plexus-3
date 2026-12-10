//! Windows registry read helpers for Aescripts Plexus 3.

pub const APP_KEY: &str = "Software\\Aescripts\\Aescripts Plexus 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aescripts Plexus 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aescripts Plexus 3") },
        RegValue { name: "Version",     value: String::from("v2.7.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aescripts Plexus 3") },
        RegValue { name: "Publisher",       value: String::from("Aescripts") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aescripts Plexus 3\\uninstall.exe\"") },
    ]
}

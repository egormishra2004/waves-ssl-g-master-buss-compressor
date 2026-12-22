//! Windows registry read helpers for Waves Ssl G Master Buss Compressor.

pub const APP_KEY: &str = "Software\\Waves\\Waves Ssl G Master Buss Compressor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Ssl G Master Buss Compressor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Ssl G Master Buss Compressor") },
        RegValue { name: "Version",     value: String::from("v1.3.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Ssl G Master Buss Compressor") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Ssl G Master Buss Compressor\\uninstall.exe\"") },
    ]
}

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct AppInfo {
    name: String,
    version: String,
    platform: String,
    architecture: String,
}

impl AppInfo {
    pub fn new(name: &str, version: String) -> Self {
        Self {
            name: name.into(),
            version,
            platform: std::env::consts::OS.into(),
            architecture: std::env::consts::ARCH.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ts_rs::{Config, TS};

    #[test]
    fn app_info_binding() {
        let binding = AppInfo::export_to_string(&Config::default()).unwrap();
        for field in ["name", "version", "platform", "architecture"] {
            assert!(binding.contains(&format!("{field}: string")));
        }
        if let Some(dir) = std::env::var_os("PSALMOPEN_BINDINGS_OUT") {
            AppInfo::export_all(&Config::default().with_out_dir(dir)).unwrap();
        }
    }

    #[test]
    fn serializes_package_and_target_as_four_strings() {
        let info = AppInfo::new("PsalmOpen", "1.2.3".into());
        assert_eq!(
            serde_json::to_value(info).unwrap(),
            serde_json::json!({
                "name": "PsalmOpen",
                "version": "1.2.3",
                "platform": std::env::consts::OS,
                "architecture": std::env::consts::ARCH,
            })
        );
    }
}

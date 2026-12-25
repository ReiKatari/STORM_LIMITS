use std::fs;
use std::path::Path;

fn load_secret_env_file(path: &Path) -> Vec<(String, String)> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim().to_string();
            let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
            if !key.is_empty() && !val.is_empty() {
                out.push((key, val));
            }
        }
    }
    out
}

fn inject_oauth_build_env() {
    let secrets_file = Path::new(r"F:\STORM ALL PROJECTS\.storm-secrets\storm_limits_oauth.env");
    println!("cargo:rerun-if-env-changed=STORM_LIMITS_OAUTH_CLIENT_ID");
    println!("cargo:rerun-if-env-changed=STORM_LIMITS_OAUTH_CLIENT_SECRET");
    if secrets_file.exists() {
        println!("cargo:rerun-if-changed={}", secrets_file.display());
    }

    let file_pairs = load_secret_env_file(secrets_file);
    for key in [
        "STORM_LIMITS_OAUTH_CLIENT_ID",
        "STORM_LIMITS_OAUTH_CLIENT_SECRET",
    ] {
        let val = std::env::var(key)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                file_pairs
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
            });
        if let Some(v) = val {
            println!("cargo:rustc-env={key}={v}");
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=assets/AppIcon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    inject_oauth_build_env();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let pkg_ver = env!("CARGO_PKG_VERSION");
        let win_ver = format!("{}.0", pkg_ver);
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/AppIcon.ico");
        res.set("ProductName", "STORM LIMITS");
        res.set("FileDescription", "STORM LIMITS");
        res.set("CompanyName", "STORM TEAM");
        res.set("ProductVersion", pkg_ver);
        res.set("FileVersion", &win_ver);
        let manifest = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{win_ver}" processorArchitecture="*" name="STORM.LIMITS.App" type="win32"/>
  <description>STORM LIMITS</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    </windowsSettings>
  </application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#
        );
        res.set_manifest(&manifest);
        res.compile().expect("Failed to compile Windows resources");
    }
}

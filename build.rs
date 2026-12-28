//! Build checks and Windows file details.
//!
//! 1. The command lists are checked. A missing or repeated warning, a
//!    repeated phrase or any other mistake in them stops the build.
//! 2. For Windows, the icon, version details and manifest are added to
//!    the program file.

#[allow(dead_code)]
#[path = "src/brand.rs"]
mod brand;
#[allow(dead_code)]
#[path = "src/registry.rs"]
mod registry;

fn main() {
    println!("cargo:rerun-if-changed=commands");
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=src/brand.rs");
    println!("cargo:rerun-if-changed=src/registry.rs");
    println!("cargo:rerun-if-changed=build.rs");

    match registry::Registry::embedded() {
        Ok(_) => {}
        Err(problems) => {
            for problem in &problems {
                eprintln!("command list problem: {problem}");
            }
            panic!(
                "{} problem(s) in the command lists (folder `commands`). Fix them and build again.",
                problems.len()
            );
        }
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/app.ico");
        resource.set("ProductName", brand::NAME);
        resource.set(
            "FileDescription",
            &format!("{} - {}", brand::NAME, brand::TAGLINE),
        );
        resource.set("OriginalFilename", brand::EXE_NAME);
        resource.set("InternalName", brand::NAME);
        resource.set("CompanyName", brand::AUTHOR);
        resource.set(
            "LegalCopyright",
            &format!("Copyright (c) {}", brand::AUTHOR),
        );
        resource.set("ProductVersion", &version);
        resource.set("FileVersion", &version);
        resource.set_manifest(MANIFEST);
        if let Err(error) = resource.compile() {
            // The program still works without these details, so a missing
            // resource tool is reported instead of stopping the build.
            println!("cargo:warning=icon and version details were not added: {error}");
        }
    }
}

/// Runs with normal rights (administrator permission is asked per command),
/// supports long paths and uses UTF-8.
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;

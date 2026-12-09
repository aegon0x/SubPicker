// Windows resources: icon, version information and the manifest (long paths, DPI aware, common controls v6)
fn main() {
    let v = env!("CARGO_PKG_VERSION");
    let parts: Vec<&str> = v.split('.').collect();
    let comma = format!("{},{},{},0", parts[0], parts.get(1).unwrap_or(&"0"), parts.get(2).unwrap_or(&"0"));
    let rc = format!(
        r#"#include <winver.h>
1 ICON "subpicker.ico"
1 24 "app.manifest"
VS_VERSION_INFO VERSIONINFO
FILEVERSION {comma}
PRODUCTVERSION {comma}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "SubPicker"
      VALUE "FileDescription", "SubPicker"
      VALUE "FileVersion", "{v}"
      VALUE "InternalName", "SubPicker"
      VALUE "OriginalFilename", "SubPicker.exe"
      VALUE "ProductName", "SubPicker"
      VALUE "ProductVersion", "{v}"
      VALUE "LegalCopyright", "SubPicker"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let out = std::path::Path::new("res").join("app.rc");
    std::fs::write(&out, rc).unwrap();
    println!("cargo:rerun-if-changed=res/subpicker.ico");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=Cargo.toml");
    let _ = embed_resource::compile(&out, embed_resource::NONE);
    // MinGW gcc links its own default manifest as well; leave it out so only app.manifest is used
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let specs = std::fs::canonicalize("res/no-default-manifest.specs").unwrap();
        let specs = specs.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/");
        println!("cargo:rustc-link-arg-bins=-specs={specs}");
        println!("cargo:rerun-if-changed=res/no-default-manifest.specs");
    }
}

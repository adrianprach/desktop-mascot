use std::path::Path;

fn parse_numeric_version(ver: &str) -> (u16, u16, u16, u16) {
    let core = ver
        .split(['-', '+'])
        .next()
        .unwrap_or(ver);
    let mut parts = core.split('.').map(|s| s.parse::<u16>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    let build = parts.next().unwrap_or(0);
    (major, minor, patch, build)
}

fn main() {
    println!("cargo:rerun-if-changed=assets/AppIcon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=OPENWAIFU_VERSION");

    let raw_version = std::env::var("OPENWAIFU_VERSION")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into()));
    let version = raw_version.trim().trim_start_matches('v').to_string();
    println!("cargo:rustc-env=OPENWAIFU_VERSION={version}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let icon_path = Path::new("assets/AppIcon.ico");
    if !icon_path.is_file() {
        return;
    }

    let (maj, min, pat, bld) = parse_numeric_version(&version);
    let file_ver_str = format!("{maj}.{min}.{pat}.{bld}");
    let packed_ver =
        ((maj as u64) << 48) | ((min as u64) << 32) | ((pat as u64) << 16) | (bld as u64);

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/AppIcon.ico")
        .set("ProductName", "openwaifu")
        .set("FileDescription", "openwaifu desktop companion")
        .set("CompanyName", "Adrian Prach")
        .set("LegalCopyright", "Copyright (c) 2026 Adrian Prach")
        .set("InternalName", "openwaifu")
        .set("OriginalFilename", "openwaifu.exe")
        .set("FileVersion", &file_ver_str)
        .set("ProductVersion", &version)
        .set_version_info(winresource::VersionInfo::FILEVERSION, packed_ver)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, packed_ver);

    if let Err(err) = res.compile() {
        println!("cargo:warning=Could not embed Windows icon/resources: {err}");
    }
}

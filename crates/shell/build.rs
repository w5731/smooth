//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-changed=../../FORK_VERSION");
    let revision: u16 = include!("../../FORK_VERSION");
    let version = format!("{}-fork.{revision}", env!("CARGO_PKG_VERSION"));
    let numbers = [env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_MINOR"), env!("CARGO_PKG_VERSION_PATCH")];
    let upstream = numbers.into_iter().fold(0u64, |v, part| (v << 16) | u64::from(part.parse::<u16>().unwrap()));
    let file_version = (upstream << 16) | u64::from(revision);
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set("FileVersion", &version)
        .set("ProductVersion", &version)
        .set_version_info(winresource::VersionInfo::FILEVERSION, file_version)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, file_version)
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Smooth")
        .set("FileDescription", "Smooth")
        .set("CompanyName", "Smooth contributors")
        .set("OriginalFilename", "smooth.exe")
        .set("InternalName", "smooth")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}

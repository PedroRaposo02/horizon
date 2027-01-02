//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-changed=../../horizon.version");
    let version: &str = include!("../../horizon.version");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/icons/horizon.ico").set_icon_with_id("res/icons/tasks.ico", "2").set_manifest_file("res/smooth.manifest").set("ProductName", "Horizon").set("ProductVersion", version).set("FileVersion", version).set("FileDescription", "Horizon").set("LegalCopyright", "Vitral, built on Smooth (Smooth contributors), GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}

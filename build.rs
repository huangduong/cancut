fn main() {
    println!("cargo:rerun-if-changed=assets/cancut.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !std::path::Path::new("assets/cancut.ico").exists() {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/cancut.ico").set("ProductName", "CanCut").set("FileDescription", "CanCut - trình dựng video").set_language(0x042a);
    // Tanpa Windows SDK program tetap jadi, hanya tanpa ikon di file exe.
    if let Err(e) = r.compile() {
        println!("cargo:warning=ikon exe dilewati: {e}");
    }
}

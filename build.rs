fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("ProductName", "Ekran Oku")
        .set("FileDescription", "Ekran Oku")
        .set("CompanyName", "umutlab")
        .set("OriginalFilename", "Ekran Oku.exe")
        .compile()
}

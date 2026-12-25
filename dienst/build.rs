fn main() {
    println!("cargo:rerun-if-changed=symbol.ico");
    winresource::WindowsResource::new().set_icon("symbol.ico").set("ProductName", "Bar-Wechsler").set("FileDescription", "Bar-Wechsler").compile().unwrap();
}

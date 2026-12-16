fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=static");
    static_files::resource_dir("static").build()
}

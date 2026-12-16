fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/app.slint", config).expect("invalid UI definition");

    // The icon Windows shows for the executable.
    println!("cargo:rerun-if-changed=assets/app.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/app.ico")
        .set("ProductName", "Agents Usage Tray")
        .set("FileDescription", "Agents Usage Tray")
        .compile()
        .expect("cannot embed the application icon");
}

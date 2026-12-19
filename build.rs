fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") {
        tonic_build::configure()
            .build_server(true)
            .build_client(true)
            .compile_protos(&["proto/anima.proto"], &["proto"])?;
    }
    Ok(())
}

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/tacticpad.rc");
        println!("cargo:rerun-if-changed=assets/tacticpad.ico");
        embed_resource::compile("assets/tacticpad.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("failed to embed the TacticPad Windows icon");
    }
}

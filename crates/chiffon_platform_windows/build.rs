#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    #[cfg(feature = "windows-manifest")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo::rerun-if-changed=resources/chiffon.manifest.xml");
        println!("cargo::rerun-if-changed=resources/chiffon.rc");
        embed_resource::compile(
            "resources/chiffon.rc",
            embed_resource::ParamsIncludeDirs(["resources"]),
        )
        .manifest_required()
        .unwrap();
    }
}

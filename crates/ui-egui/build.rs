//! Set the compiled channel and version used by the About page and window identity.

fn main() {
    // The compiled channel and the version the binary was built as. The desktop crate's build
    // script reads the same two variables, so the About dialog, the window name and the version
    // query agree in one build.
    println!("cargo::rerun-if-env-changed=DECKCRAFT_BUILD_CHANNEL");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_VERSION");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_BUILD_SHA");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_BUILD_DATE");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_ABOUT");
    println!("cargo::rustc-check-cfg=cfg(deckcraft_nightly_v1)");
    let nightly = match std::env::var("DECKCRAFT_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo::rustc-cfg=deckcraft_nightly_v1");
            true
        }
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            println!("cargo::error=unsupported DECKCRAFT_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    let version = if nightly {
        match std::env::var("DECKCRAFT_VERSION") {
            Ok(version) if version.contains("-nightly.") => version,
            _ => {
                println!("cargo::error=nightly-v1 requires an explicit DECKCRAFT_VERSION feed identity");
                std::process::exit(1);
            }
        }
    } else {
        std::env::var("DECKCRAFT_VERSION").or_else(|_| std::env::var("CARGO_PKG_VERSION")).unwrap_or_default()
    };
    println!("cargo::rustc-env=DECKCRAFT_BUILT_VERSION={version}");
    for key in ["DECKCRAFT_BUILD_SHA", "DECKCRAFT_BUILD_DATE", "DECKCRAFT_ABOUT"] {
        if let Ok(value) = std::env::var(key) {
            println!("cargo::rustc-env={key}={value}");
        }
    }
}

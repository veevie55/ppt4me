//! Set the version embedded by the UI crate and About page.

fn main() {
    println!("cargo::rerun-if-env-changed=DECKCRAFT_VERSION");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_BUILD_SHA");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_BUILD_DATE");
    println!("cargo::rerun-if-env-changed=DECKCRAFT_ABOUT");
    let version = std::env::var("DECKCRAFT_VERSION").or_else(|_| std::env::var("CARGO_PKG_VERSION")).unwrap_or_default();
    println!("cargo::rustc-env=DECKCRAFT_BUILT_VERSION={version}");
    for key in ["DECKCRAFT_BUILD_SHA", "DECKCRAFT_BUILD_DATE", "DECKCRAFT_ABOUT"] {
        if let Ok(value) = std::env::var(key) {
            println!("cargo::rustc-env={key}={value}");
        }
    }
}

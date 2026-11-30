// `release_build()` reads SELFKIT_RELEASE with `option_env!`; tell Cargo explicitly so a
// cached test build of this crate is never reused for a release build (C109).
fn main() {
    println!("cargo:rerun-if-env-changed=SELFKIT_RELEASE");
}

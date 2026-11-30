// Rebuild this crate whenever SELFKIT_RELEASE changes, so a cached test build (test key,
// lock auto-open) is never reused for a release build (C109). `release_build()` reads the
// variable with `option_env!`; this makes the dependency explicit for every toolchain.
fn main() {
    println!("cargo:rerun-if-env-changed=SELFKIT_RELEASE");
}

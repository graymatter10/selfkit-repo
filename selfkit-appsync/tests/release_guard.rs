//! Release guard (C109): the release workflows compile with SELFKIT_RELEASE=1 and run
//! `cargo test -p selfkit-appsync --features test-key,lock-test --test release_guard`
//! before building. With the variable set, the crate must be a release build: no public
//! test key, no test server, no lock-screen auto-open (all gated by `release_build()`),
//! even with the test features on. Without the variable this test only checks the reverse.

#[test]
fn release_env_matches_release_build() {
    let want = std::env::var("SELFKIT_RELEASE").as_deref() == Ok("1");
    assert_eq!(
        selfkit_appsync::release_build(),
        want,
        "SELFKIT_RELEASE={:?} at test time but release_build() = {} — a stale build of selfkit-appsync was reused",
        std::env::var("SELFKIT_RELEASE").ok(),
        selfkit_appsync::release_build()
    );
}

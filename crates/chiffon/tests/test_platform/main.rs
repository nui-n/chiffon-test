//! Runs `chiffon_platform`'s native window cases against `TestPlatform`, so the
//! simulated windows keep the guarantees the real backends are tested for.
//! Add cases to `chiffon_platform/tests/native`, not here.

#![forbid(unsafe_code)]

cfg_select! {
    all(feature = "test-support", not(target_family = "wasm")) => {
        use chiffon_macros::platform_test as test;
        use runner::NativeTest;

        #[path = "../../../chiffon_platform/tests/native/bounds.rs"]
        mod bounds;
        #[path = "../../../chiffon_platform/tests/desktop/window_options.rs"]
        mod desktop;
        mod runner;
        #[path = "../../../chiffon_platform/tests/native/transition.rs"]
        mod transition;
        #[path = "../../../chiffon_platform/tests/native/window.rs"]
        mod window;

        fn main() {
            runner::run();
        }
    }
    _ => {
        fn main() {}
    }
}

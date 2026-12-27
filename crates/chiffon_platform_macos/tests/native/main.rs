cfg_select! {
    target_os = "macos" => {
        use chiffon_macros::platform_test as test;
        use runner::NativeTest;
        mod driver;
        mod macos;
        mod input;
        #[path = "../../../chiffon_platform/tests/native/runner.rs"]
        mod runner;
        #[path = "../../../chiffon_platform/tests/desktop/mod.rs"]
        mod desktop;

        fn application() -> chiffon::Application {
            let platform = chiffon_platform_macos::MacPlatform::new(false);
            chiffon::Application::with_platform(std::rc::Rc::new(platform))
        }

        fn main() {
            runner::run();
        }
    }
    _ => { fn main() {} }
}

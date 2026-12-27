#![deny(unfulfilled_lint_expectations)]
#![expect(
    deprecated,
    reason = "verify the deprecated derive still implements WindowContext"
)]

use chiffon::prelude::VisualContext;

#[derive(chiffon::AppContext, VisualContext)]
struct Legacy<'a> {
    #[app]
    app: &'a mut chiffon::App,
    #[window]
    window: &'a mut chiffon::Window,
}

fn needs_window<C: chiffon::WindowContext>() {}

fn needs_visual<C: chiffon::VisualContext>() {
    needs_window::<C>();
}

fn main() {
    needs_visual::<Legacy<'_>>();
}

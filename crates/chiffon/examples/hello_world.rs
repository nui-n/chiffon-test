#![cfg_attr(target_family = "wasm", no_main)]

#[path = "example_support/fonts.rs"]
mod example_support;

use chiffon::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};
use chiffon_platform::application;

struct HelloWorld {
    text: SharedString,
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(0x505050))
            .size(px(500.0))
            .justify_center()
            .items_center()
            .shadow_lg()
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", self.text))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().bg(chiffon::red()).styled(block_styles))
                    .child(div().bg(chiffon::green()).styled(block_styles))
                    .child(div().bg(chiffon::blue()).styled(block_styles))
                    .child(div().bg(chiffon::yellow()).styled(block_styles))
                    .child(div().bg(chiffon::black()).styled(block_styles))
                    .child(
                        div()
                            .bg(chiffon::white())
                            .styled(block_styles)
                            .border_color(chiffon::black()),
                    ),
            )
    }
}

fn block_styles<T: Styled>(styled: T) -> T {
    styled
        .size_8()
        .border_1()
        .border_dashed()
        .rounded_md()
        .border_color(chiffon::white())
}

fn run_example() {
    application().run(|cx: &mut App| {
        if !example_support::load_fonts(cx) {
            return;
        }
        let bounds = Bounds::centered(None, size(px(500.), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| HelloWorld {
                    text: "World".into(),
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run_example();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    chiffon_platform::web_init();
    run_example();
}

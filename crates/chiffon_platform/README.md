# chiffon_platform

`chiffon_platform` selects the backend for your target so you can run a
[Chiffon](https://chiffon.rs) application without writing platform-specific startup code.
Use `chiffon` for views and windows and `chiffon_platform` to create the application.
Upgrade the two crates together.

## Open a desktop window

After [setting up your toolchain](https://chiffon.rs/docs/installation/), run this in a new Rust project:

```sh
cargo add chiffon chiffon_platform --features chiffon_platform/font-kit,chiffon_platform/wayland,chiffon_platform/x11
```

`font-kit` enables text rendering on macOS. `wayland` and `x11` enable the
corresponding display protocols on Linux and FreeBSD. You can leave all three
enabled on Windows. On illumos, Chiffon supports only headless apps: leave out
`wayland` and `x11`, and enable `text-system` to shape text.

Put this in `src/main.rs` and run `cargo run`:

```rust,no_run
use chiffon::{AppContext, Context, IntoElement, ParentElement, QuitMode, Render, TaskExt, Window, div};

struct Greeting;

impl Render for Greeting {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child("Hello, Chiffon!")
    }
}

fn main() {
    chiffon_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            cx.open_window(Default::default(), |_, cx| cx.new(|_| Greeting))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
```

See the [quick start](https://chiffon.rs/docs/) to make the view interactive,
or the [API reference](https://docs.rs/chiffon_platform) for headless and browser startup.

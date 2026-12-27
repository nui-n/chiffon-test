#[derive(chiffon::WindowContext)]
struct MissingApp<'a> {
    app: &'a mut chiffon::App,
    #[window]
    window: &'a mut chiffon::Window,
}

fn main() {}

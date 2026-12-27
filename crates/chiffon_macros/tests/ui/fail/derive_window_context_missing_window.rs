#[derive(chiffon::WindowContext)]
struct MissingWindow<'a> {
    #[app]
    app: &'a mut chiffon::App,
    window: &'a mut chiffon::Window,
}

fn main() {}

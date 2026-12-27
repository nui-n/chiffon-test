use chiffon_macros::Render;

#[derive(Render)]
struct Element;

fn main() {
    fn assert_render<T: chiffon::Render>(_: T) {}
    assert_render(Element);
}

#[chiffon::test]
fn derived_context_uses_the_borrowed_window(cx: &mut chiffon::TestAppContext) {
    use chiffon::{App, Window, WindowContext as _};

    #[derive(chiffon::AppContext, chiffon::WindowContext)]
    struct Borrowed<'a, 'b> {
        #[app]
        app: &'a mut App,
        #[window]
        window: &'b mut Window,
    }

    struct Target(chiffon::FocusHandle);
    impl chiffon::Focusable for Target {
        fn focus_handle(&self, _: &App) -> chiffon::FocusHandle {
            self.0.clone()
        }
    }

    cx.add_empty_window().update(|window, app| {
        let mut context = Borrowed { app, window };
        let entity = context.new_window_entity(|window, _| window.window_handle());
        entity.update_in(&mut context, |created_in, window, _| {
            assert_eq!(*created_in, window.window_handle());
        });
        let root = context.replace_root_view(|_, _| chiffon::Empty);
        assert_eq!(
            context.window.root::<chiffon::Empty>().unwrap().unwrap(),
            root
        );
        let target = context.new_window_entity(|_, cx| Target(cx.focus_handle()));
        context.focus(&target);
        assert!(target.read(context.app).0.is_focused(context.window));
    });
}

#[chiffon::test]
fn window_operations_distinguish_the_context_and_entity_windows(cx: &mut chiffon::TestAppContext) {
    use chiffon::WindowContext as _;

    let first = cx.add_window(|_, _| chiffon::Empty);
    let first_id = first.into();
    let entity = first.entity(cx).unwrap();
    let second = cx.add_window(|_, _| chiffon::Empty);
    let mut second = chiffon::VisualTestContext::from_window(second.into(), cx);
    let second_id = second.window_handle();
    let mut asynchronous = second.update(|window, cx| window.to_async(cx));
    let created = second.new_window_entity(|window, _| window.window_handle());

    assert_eq!(
        entity.update_in(&mut second, |_, window, _| window.window_handle()),
        first_id
    );
    created.update_in(&mut second, |created_in, window, _| {
        assert_eq!(*created_in, second_id);
        assert_eq!(window.window_handle(), second_id);
    });

    second.update(|window, _| window.remove_window());
    assert!(asynchronous.new_window_entity(|_, _| ()).is_err());
    assert_eq!(
        entity
            .update_in(&mut asynchronous, |_, window, _| window.window_handle())
            .unwrap(),
        first_id
    );
}

#[chiffon::test]
fn derived_context_supports_scoped_and_direct_access(cx: &mut chiffon::App) {
    use chiffon::AppContext as _;

    #[derive(chiffon::AppContext)]
    struct Borrowed<'a> {
        #[app]
        app: &'a mut chiffon::App,
    }

    let mut context = Borrowed { app: cx };
    let entity = context.new(|_| 1);
    *entity.as_mut(&mut context) += 1;
    context.update_app(|cx| entity.update(cx, |value, _| *value += 1));
    assert_eq!(context.read_app(|cx| *entity.read(cx)), 3);
}

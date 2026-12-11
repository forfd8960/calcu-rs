use calcu_rs::CalculatorView;
use gpui::*;

fn main() {
    println!("Calculator in Rust");
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(320.0), px(480.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Calculator-RS".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_window, cx| cx.new(|_cx| CalculatorView::new()),
            )
            .detach();

            cx.activate(true);
        });
}

/*
struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1f1f1f))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_color(rgb(0xFFFFFF))
            .text_size(px(32.0))
            .font_family("JetBrains Mono")
            .child("Hello, GPUI!")
    }
}
*/

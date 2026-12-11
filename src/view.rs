use gpui::*;

#[derive(Debug)]
pub struct CalculatorView {
    pub display: String,
}

impl CalculatorView {
    pub fn new() -> Self {
        Self {
            display: "0".into(),
        }
    }

    fn render_keypad(&self) -> Div {
        let mut keypad = div()
            .w_full()
            .flex_1()
            .p_2()
            .bg(rgb(0x2a2a2a))
            .flex()
            .flex_col()
            .gap_2();

        for chunk in KEYS.chunks(4) {
            keypad = keypad.child(div().w_full().flex_1().flex().gap_2().children(
                chunk.iter().map(|(label, kind)| {
                    let flex = if *label == "0" { 2.0 } else { 1.0 };
                    div()
                        .flex()
                        .flex_basis(relative(flex / 4.0))
                        .child(Button::new(*label, *kind))
                }),
            ));
        }

        keypad
    }
}

impl Render for CalculatorView {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::prelude::Context<Self>,
    ) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1f1f1f))
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .h(px(96.0))
                    .px_4()
                    .py_3()
                    .flex()
                    .items_start()
                    .justify_start()
                    .text_color(rgb(0xffffff))
                    .text_size(px(32.0))
                    .font_family("JetBrains Mono")
                    .child(self.display.clone()),
            )
            .child(self.render_keypad())
    }
}

const KEYS: &[(&str, ButtonKind)] = &[
    ("AC", ButtonKind::Function),
    ("+/-", ButtonKind::Function),
    ("%", ButtonKind::Function),
    ("/", ButtonKind::Operator),
    ("÷", ButtonKind::Operator),
    ("7", ButtonKind::Digit),
    ("8", ButtonKind::Digit),
    ("9", ButtonKind::Digit),
    ("*", ButtonKind::Operator),
    ("4", ButtonKind::Digit),
    ("5", ButtonKind::Digit),
    ("6", ButtonKind::Digit),
    ("-", ButtonKind::Operator),
    ("1", ButtonKind::Digit),
    ("2", ButtonKind::Digit),
    ("3", ButtonKind::Digit),
    ("+", ButtonKind::Operator),
    ("0", ButtonKind::Digit),
    (".", ButtonKind::Digit),
    ("=", ButtonKind::Operator),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ButtonKind {
    Digit,
    Operator,
    Function,
}

#[derive(IntoElement)]
pub struct Button {
    label: SharedString,
    kind: ButtonKind,
}

impl Button {
    pub fn new(label: impl Into<SharedString>, kind: ButtonKind) -> Self {
        Self {
            label: label.into(),
            kind,
        }
    }

    pub fn colors(&self) -> (Rgba, Rgba) {
        match self.kind {
            ButtonKind::Digit => (rgb(0x3a3a3a), rgb(0xffd700)), // #FFD700
            ButtonKind::Operator => (rgb(0xff9500), rgb(0xffffff)),
            ButtonKind::Function => (rgb(0xa5a5a5), rgb(0x000000)),
        }
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (bg, fg) = self.colors();
        div()
            .size_full()
            .bg(bg)
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_color(fg)
            .text_size(px(28.0))
            .child(self.label)
    }
}

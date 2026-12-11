use gpui::*;

#[derive(Debug, Clone)]
pub struct CalculatorView {
    pub display: String,
    pub fresh: bool,
    pub acc: Option<f64>,
    pub pending_op: Option<Operator>,
    pub error: bool,
}

impl CalculatorView {
    pub fn new() -> Self {
        Self {
            display: "0".into(),
            fresh: true,
            acc: None,
            pending_op: None,
            error: false,
        }
    }

    fn current_value(&self) -> f64 {
        self.display.parse().unwrap_or(0.0)
    }

    fn apply(&mut self, op: Operator) {
        let cur = self.current_value();
        let result = match self.acc {
            Some(left) => match op {
                Operator::Add => Ok(left + cur),
                Operator::Sub => Ok(left - cur),
                Operator::Mul => Ok(left * cur),
                Operator::Div => {
                    if cur == 0.0 {
                        self.error = true;
                        eprintln!("cur is zero");
                        Err(format!("divider is zero"))
                    } else {
                        Ok(left / cur)
                    }
                }
            },
            None => Ok(cur),
        };

        match result {
            Ok(v) if v.is_finite() => {
                self.display = format_number(v);
                self.acc = Some(v);
            }
            _ => {
                self.display = "Error".into();
                self.acc = None;
                self.pending_op = None;
                self.error = true;
            }
        }
        self.fresh = true;
    }

    fn dispatch(&mut self, action: CalculatorAction, cx: &mut Context<Self>) {
        match action {
            CalculatorAction::Clear => {
                self.fresh = true;
                self.acc = None;
                self.pending_op = None;
                self.error = false;
                self.display = "0".into()
            }
            CalculatorAction::Negate => {
                if self.display.starts_with("-") {
                    self.display.remove(0);
                } else if self.display != "0" {
                    self.display = format!("-{}", self.display);
                }
            }
            CalculatorAction::Percent => {
                if let Ok(v) = self.display.parse::<f64>() {
                    self.display = format_number(v / 100.0);
                    self.fresh = true;
                }
            }
            CalculatorAction::Digit(c) => {
                println!("display: {}", self.display);

                if self.fresh {
                    self.display = String::new();
                    self.fresh = false;
                }

                if c == '.' {
                    if self.display.contains(".") {
                        return;
                    }
                    if self.display.is_empty() {
                        self.display.push('0');
                    }
                }

                if self.display.len() >= 12 {
                    return;
                }

                if c == '.' && self.display == "0" {
                    self.display.push('.');
                } else if self.display == "0" && c != '.' {
                    self.display = c.to_string();
                } else {
                    self.display.push(c);
                }
            }
            CalculatorAction::Op(op) => {
                println!("received op: {:?}", op);
                if !self.fresh {
                    match self.pending_op {
                        Some(op) => self.apply(op),
                        None => {
                            self.acc = Some(self.current_value());
                            self.fresh = true;
                        }
                    }
                } else if self.acc.is_none() {
                    self.acc = Some(self.current_value());
                }

                if !self.error {
                    self.pending_op = Some(op);
                }
                println!("acc: {:?}", self.acc);
                println!("current: {}", self.current_value());
                println!("pending: {:?}", self.pending_op);
            }
            CalculatorAction::Equals => {
                println!("current: {}", self.current_value());
                println!("pending: {:?}", self.pending_op);
                if let Some(op) = self.pending_op {
                    self.apply(op);
                    self.pending_op = None;
                    self.acc = None;
                }
            }
        }

        cx.notify();
    }

    fn render_keypad(&self, cx: &mut Context<Self>) -> Div {
        let mut keypad = div()
            .w_full()
            .flex_1()
            .p_2()
            .bg(rgb(0x2a2a2a))
            .flex()
            .flex_col()
            .gap_2();

        for chunk in KEYS.chunks(4) {
            let view_entity = cx.entity().clone();
            keypad = keypad.child(div().w_full().flex_1().flex().gap_2().children(
                chunk.iter().map(|(action, label, kind)| {
                    let action = action.clone();

                    let ve = view_entity.clone();
                    let flex = if *label == "0" { 2.0 } else { 1.0 };
                    div().flex().flex_basis(relative(flex / 4.0)).child(
                        Button::new(*label, *kind).on_click(move |_ev, _window, cx| {
                            ve.update(cx, |view, cx| {
                                view.dispatch(action.clone(), cx);
                            });
                        }),
                    )
                }),
            ));
        }

        keypad
    }
}

impl Render for CalculatorView {
    fn render(&mut self, _window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(self.render_keypad(cx))
    }
}

#[derive(Clone, Debug)]
pub enum CalculatorAction {
    Digit(char),
    Op(Operator),
    Equals,
    Clear,
    Negate,
    Percent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

const KEYS: &[(CalculatorAction, &str, ButtonKind)] = &[
    (CalculatorAction::Clear, "AC", ButtonKind::Function),
    (CalculatorAction::Negate, "+/-", ButtonKind::Function),
    (CalculatorAction::Percent, "%", ButtonKind::Function),
    (
        CalculatorAction::Op(Operator::Div),
        "/",
        ButtonKind::Operator,
    ),
    (CalculatorAction::Digit('7'), "7", ButtonKind::Digit),
    (CalculatorAction::Digit('8'), "8", ButtonKind::Digit),
    (CalculatorAction::Digit('9'), "9", ButtonKind::Digit),
    (
        CalculatorAction::Op(Operator::Mul),
        "*",
        ButtonKind::Operator,
    ),
    (CalculatorAction::Digit('4'), "4", ButtonKind::Digit),
    (CalculatorAction::Digit('5'), "5", ButtonKind::Digit),
    (CalculatorAction::Digit('6'), "6", ButtonKind::Digit),
    (
        CalculatorAction::Op(Operator::Sub),
        "-",
        ButtonKind::Operator,
    ),
    (CalculatorAction::Digit('1'), "1", ButtonKind::Digit),
    (CalculatorAction::Digit('2'), "2", ButtonKind::Digit),
    (CalculatorAction::Digit('3'), "3", ButtonKind::Digit),
    (
        CalculatorAction::Op(Operator::Add),
        "+",
        ButtonKind::Operator,
    ),
    (CalculatorAction::Digit('0'), "0", ButtonKind::Digit),
    (CalculatorAction::Digit('.'), ".", ButtonKind::Digit),
    (CalculatorAction::Equals, "=", ButtonKind::Operator),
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
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl Button {
    pub fn new(label: impl Into<SharedString>, kind: ButtonKind) -> Self {
        Self {
            label: label.into(),
            kind,
            on_click: None,
        }
    }

    fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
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
        let mut el = div()
            .id(self.label.clone())
            .size_full()
            .bg(bg)
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .text_color(fg)
            .text_size(px(28.0))
            .cursor_pointer()
            .child(self.label);

        if let Some(handler) = self.on_click {
            el = el.on_click(move |ev, window, cx| {
                handler(ev, window, cx);
            });
        }

        el
    }
}

fn format_number(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e16 {
        format!("{}", v as i64)
    } else {
        let s = format!("{:.10}", v);
        s.trim_end_matches("0").trim_end_matches(".").to_string()
    }
}

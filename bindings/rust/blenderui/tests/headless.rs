//! Off-screen windows: layout, painting and interaction end to end.

use blenderui::prelude::*;
use blenderui::prof;

fn pixel(img: &(usize, usize, Vec<u32>), x: usize, y: usize) -> u32 {
    img.2[y * img.0 + x]
}

fn open<V: Render>(cx: &mut App, w: f32, h: f32, v: V) -> WindowHandle<V> {
    let opts = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(0.0), px(0.0)),
            size: size(px(w), px(h)),
        })),
        ..Default::default()
    };
    cx.open_window(opts, |_, cx| cx.new(|_| v)).unwrap()
}

struct Boxes;

impl Render for Boxes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body()
            .m_0()
            .child(div().id("red").w(px(50.0)).h(px(30.0)).bg(rgb(0xff0000)))
            .child(
                div().id("row").flex().gap(px(10.0)).child(div().id("a").size(px(20.0)).bg(rgb(0x00ff00)))
                    .child(div().id("b").flex_1().h(px(20.0)).bg(rgb(0x0000ff))),
            )
            .child(div().id("styled").style("width: 40px; height: 10px; background: #ffff00; margin-left: 5px"))
    }
}

#[test]
fn block_and_flex_layout_paint() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Boxes);
        let id = win.id;
        let img = cx.draw(id);
        assert!(img.0 > 0);
        let s = img.0 as f32 / 200.0; // device pixels per logical pixel
        let b = cx.element_bounds(id, "red").unwrap();
        assert_eq!((b.origin.x, b.origin.y, b.size.width, b.size.height), (0.0, 0.0, 50.0, 30.0));
        let a = cx.element_bounds(id, "a").unwrap();
        let bb = cx.element_bounds(id, "b").unwrap();
        assert_eq!(a.origin.y, 30.0);
        assert_eq!(bb.origin.x, 30.0);
        assert_eq!(bb.size.width, 170.0);
        let st = cx.element_bounds(id, "styled").unwrap();
        assert_eq!((st.origin.x, st.origin.y, st.size.width), (5.0, 50.0, 40.0));
        let at = |x: f32, y: f32| pixel(&img, (x * s) as usize, (y * s) as usize);
        assert_eq!(at(10.0, 10.0), 0xff0000);
        assert_eq!(at(35.0, 40.0), 0x0000ff);
        assert_eq!(at(10.0, 40.0), 0x00ff00);
        assert_eq!(at(20.0, 55.0), 0xffff00);
        assert_eq!(at(150.0, 90.0), 0xffffff); // html background: browser default
    });
}

struct Counter {
    count: i32,
    changed: String,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                div().id("plus").w(px(60.0)).h(px(20.0)).bg(rgb(0x4772b3))
                    .hover(|s| s.bg(rgb(0xffffff)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
            .child(p().id("label").child(format!("count {}", self.count)))
            .child(button().id("btn").child("Add").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.count += 10;
                cx.notify();
            })))
            .child(input().id("check").input_type("checkbox").on_change(cx.listener(
                |this, e: &ChangeEvent, _, cx| {
                    this.changed = format!("checked={}", e.checked);
                    cx.notify();
                },
            )))
    }
}

#[test]
fn clicks_hover_and_widgets() {
    Application::headless().run(|cx| {
        let win = open(cx, 300.0, 200.0, Counter { count: 0, changed: String::new() });
        let id = win.id;
        cx.draw(id);
        let plus = cx.element_bounds(id, "plus").unwrap();
        cx.simulate_click(id, plus.origin.x + 5.0, plus.origin.y + 5.0);
        cx.simulate_click(id, plus.origin.x + 5.0, plus.origin.y + 5.0);
        assert_eq!(win.root().read(cx).count, 2);
        // :hover style from .hover(|s| ...)
        let img = cx.draw(id);
        let s = img.0 as f32 / 300.0;
        let at = |x: f32, y: f32| pixel(&img, (x * s) as usize, (y * s) as usize);
        assert_eq!(at(plus.origin.x + 30.0, plus.origin.y + 10.0), 0xffffff);
        // a real Blender button
        let btn = cx.element_bounds(id, "btn").unwrap();
        assert!(btn.size.width > 20.0 && btn.size.height >= 18.0, "{btn:?}");
        cx.simulate_click(id, btn.origin.x + btn.size.width / 2.0, btn.origin.y + btn.size.height / 2.0);
        assert_eq!(win.root().read(cx).count, 12);
        let check = cx.element_bounds(id, "check").unwrap();
        cx.simulate_click(id, check.origin.x + 8.0, check.origin.y + check.size.height / 2.0);
        assert_eq!(win.root().read(cx).changed, "checked=true");
    });
}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        html()
            .child(head().child(style().child(
                "body { margin: 0 } .card > p:first-child { color: #ff0000 } #wrap { width: 100px; }
                 ul li:nth-child(2) { height: 33px } @media (max-width: 100px) { #wrap { width: 1px } }",
            )))
            .child(body().child(
                div().id("wrap")
                    .child(div().class("card").child(p().id("first").child("one two three four five six seven")))
                    .child(ul().child(li().child("a")).child(li().id("second").child("b"))),
            ))
    }
}

#[test]
fn stylesheets_and_inline_wrapping() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 300.0, Page);
        let id = win.id;
        cx.draw(id);
        let wrap = cx.element_bounds(id, "wrap").unwrap();
        assert_eq!(wrap.size.width, 100.0);
        let first = cx.element_bounds(id, "first").unwrap();
        // seven words cannot fit 100px on one line: they wrap
        assert!(first.size.height > 30.0, "{first:?}");
        let second = cx.element_bounds(id, "second").unwrap();
        assert_eq!(second.size.height, 33.0);
    });
}

struct Tables;

impl Render for Tables {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body().m_0()
            .child(style().child("#t { border-spacing: 10px 4px; width: 200px } caption { caption-side: bottom }
                                  #g { display: grid; grid: auto-flow 30px / 50px 50px; width: 100px }"))
            .child(table().id("t")
                .child(caption().id("cap").child("cap"))
                .child(tbody().child(tr().id("r1").child(td().id("c1").child("a")).child(td().id("c2").child("b")))
                    .child(tr().id("r2").child(td().child("c")).child(td().child("d")))))
            .child(div().id("g").children((0..4).map(|k| div().id(format!("g{k}")))))
    }
}

#[test]
fn tables_captions_and_grid_shorthand() {
    Application::headless().run(|cx| {
        let win = open(cx, 300.0, 300.0, Tables);
        let id = win.id;
        cx.draw(id);
        let c1 = cx.element_bounds(id, "c1").unwrap();
        let c2 = cx.element_bounds(id, "c2").unwrap();
        let r1 = cx.element_bounds(id, "r1").unwrap();
        let r2 = cx.element_bounds(id, "r2").unwrap();
        assert_eq!(c1.origin.x, 10.0, "spacing pads the table");
        assert_eq!(c2.origin.x - (c1.origin.x + c1.size.width), 10.0, "horizontal spacing");
        assert_eq!(r2.origin.y - (r1.origin.y + r1.size.height), 4.0, "vertical spacing");
        let cap = cx.element_bounds(id, "cap").unwrap();
        assert!(cap.origin.y > r2.origin.y, "caption-side: bottom");
        let g3 = cx.element_bounds(id, "g3").unwrap();
        assert_eq!((g3.origin.x - cx.element_bounds(id, "g").unwrap().origin.x, g3.size.height), (50.0, 30.0));
    });
}

struct Paint;

impl Render for Paint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body().m_0().child(
            canvas(|b, p| {
                p.fill(b, rgb(0x232323));
                p.quad(b, 6.0, rgba(0x4772b380), rgb(0x4772b3), 1.0);
                p.line(&[(b.origin.x, b.origin.y), (b.origin.x + 80.0, b.origin.y + 40.0)], white(), 2.0);
                p.oval(Bounds { origin: point(150.0, 10.0), size: size(20.0, 20.0) }, red(), black(), 1.0);
                p.text(b.origin.x + 4.0, b.origin.y + 4.0, "hello", 13.0, white());
            })
            .id("cv")
            .w(px(200.0))
            .h(px(100.0)),
        )
    }
}

#[test]
fn canvas_painter() {
    Application::headless().run(|cx| {
        let win = open(cx, 220.0, 120.0, Paint);
        let img = cx.draw(win.id);
        let s = img.0 as f32 / 220.0;
        let at = |x: f32, y: f32| pixel(&img, (x * s) as usize, (y * s) as usize);
        assert_eq!(cx.element_bounds(win.id, "cv").unwrap().size.width, 200.0);
        assert_eq!(at(160.0, 20.0), 0xff0000, "oval");
        assert_ne!(at(100.0, 80.0), 0x303030, "filled");
    });
}

#[test]
fn css_macro_matches_runtime_css() {
    use blenderui::css::Prop;
    let compiled = css!("display: flex; padding: 4px 8px; color: #e6a23c !important; --x: 1");
    assert_eq!(compiled.len(), 4);
    assert_eq!(compiled[0].prop, Prop::named("display"));
    assert_eq!(compiled[2].prop, Prop::named("color"));
    assert!(compiled[2].important);
    assert!(compiled[3].prop.is_custom());
    assert_eq!(compiled[3].prop.name(), "--x");
    let parsed = blenderui::css::parse_declarations("display: flex; padding: 4px 8px; color: #e6a23c !important; --x: 1");
    for (a, b) in compiled.iter().zip(&parsed) {
        assert_eq!(a, b); // same tokens, whether parsed at compile time or run time
    }
}

struct SheetHover;

impl Render for SheetHover {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body().m_0()
            .child(style().child(".b { background: #ff0000 } .b:hover { background: #00ff00 } .b:hover + .b { background: #0000ff }"))
            .child(div().class("b").id("one").w(px(40.0)).h(px(20.0)))
            .child(div().class("b").id("two").w(px(40.0)).h(px(20.0)))
    }
}

#[test]
fn stylesheet_hover_restyles_across_frames() {
    Application::headless().run(|cx| {
        let win = open(cx, 100.0, 60.0, SheetHover);
        let at = |cx: &mut App, x: f32, y: f32| {
            let img = cx.draw(win.id);
            let s = img.0 as f32 / 100.0;
            pixel(&img, (x * s) as usize, (y * s) as usize)
        };
        assert_eq!(at(cx, 10.0, 10.0), 0xff0000);
        assert_eq!(at(cx, 10.0, 30.0), 0xff0000);
        cx.simulate_mouse_move(win.id, 10.0, 10.0); // hover the first box
        assert_eq!(at(cx, 10.0, 10.0), 0x00ff00);
        assert_eq!(at(cx, 10.0, 30.0), 0x0000ff, "sibling selector sees the hover");
        cx.simulate_mouse_move(win.id, 90.0, 55.0); // leave
        assert_eq!(at(cx, 10.0, 10.0), 0xff0000);
        assert_eq!(at(cx, 10.0, 30.0), 0xff0000);
    });
}

/// A view whose layout changes from state to state.
struct Morph {
    step: usize,
}

impl Render for Morph {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let s = self.step;
        let labels: Vec<String> = match s % 5 {
            0 => vec!["a".into(), "bbbbbbbb".into(), "c".into()],
            1 => vec!["a".into(), "b".into(), "c".into()],
            2 => vec!["a".into(), "c".into()],
            3 => vec!["c".into(), "a".into(), "b b b b b b b b b b b b b".into(), "d".into()],
            _ => vec![format!("{s}"); 6],
        };
        body().m_0()
            .child(div().flex().gap(px(4.0)).p(px(4.0)).bg(rgb(0x202020))
                .children(labels.into_iter().enumerate().map(|(k, t)| {
                    div().id(format!("item{k}")).px(px(6.0)).py(px(2.0)).bg(rgb(0x4772b3 + k as u32 * 0x101010))
                        .rounded(px(3.0)).child(t)
                })))
            .child(div().w(px(if s % 2 == 0 { 120.0 } else { 220.0 })).h(px(20.0)).bg(rgb(0xe6a23c)))
            .child(p().w(px(150.0)).child(if s % 3 == 0 { "short" } else { "a much longer paragraph that wraps over several lines" }))
    }
}

#[test]
fn incremental_frames_match_fresh_renders() {
    Application::headless().run(|cx| {
        let live = open(cx, 400.0, 200.0, Morph { step: 0 });
        cx.draw(live.id);
        for step in 1..12 {
            live.root().update(cx, |m, _| m.step = step);
            cx.notify_all();
            let incremental = cx.draw(live.id);
            let fresh = open(cx, 400.0, 200.0, Morph { step });
            let reference = cx.draw(fresh.id);
            assert!(incremental.2 == reference.2, "step {step}: incremental frame differs from a fresh render");
        }
    });
}

struct Number {
    number: Option<f64>,
}

impl Render for Number {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        body().m_0().child(NumberField().id("n").attr("value", "5").on_change(cx.listener(
            |this, e: &ChangeEvent, _, cx| {
                this.number = Some(e.number);
                cx.notify();
            },
        )))
    }
}

/// Backspace over a Blender field goes back to the value it was made with (not to zero).
#[test]
fn backspace_resets_to_the_value_the_field_was_made_with() {
    Application::headless().run(|cx| {
        let win = open(cx, 300.0, 100.0, Number { number: None });
        let id = win.id;
        cx.draw(id);
        let n = cx.element_bounds(id, "n").unwrap();
        let (x, y) = (n.origin.x + n.size.width / 2.0, n.origin.y + n.size.height / 2.0);
        cx.simulate_drag(id, (x, y), (x + 60.0, y));
        let moved = win.root().read(cx).number.expect("the drag changes the value");
        assert!((moved - 5.0).abs() > 0.01, "the drag should change the value, got {moved}");
        cx.simulate_mouse_move(id, x, y);
        cx.simulate_key(id, "", "BackSpace");
        let back = win.root().read(cx).number.unwrap();
        assert!((back - 5.0).abs() < 1e-9, "Backspace should give 5, got {back}");
    });
}

struct TextBoxes;

impl Render for TextBoxes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().styled()
            .child(textarea().id("plain").attr("rows", "2"))
            .child(textarea().id("big").attr("rows", "2").style("font-size: 22px"))
            .child(input().id("field"))
            .child(input().id("big-field").style("font-size: 22px"))
            .child(textarea().id("jump").attr("bui-edge-jump", "").value("one\ntwo\nthree"))
            .child(textarea().id("stay").value("one\ntwo"))
    }
}

#[test]
fn text_boxes_take_css_font_size() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 600.0, TextBoxes);
        let id = win.id;
        cx.draw(id);
        let h = |cx: &mut App, el: &str| cx.element_bounds(id, el).unwrap().size.height;
        // twice the kit's 11px: twice as tall (the styled sheet's default is the kit's size)
        assert_eq!(h(cx, "big"), 2.0 * h(cx, "plain"));
        assert_eq!(h(cx, "big-field"), 2.0 * h(cx, "field"));
    });
}

#[test]
fn textarea_caret_and_edge_jump() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 600.0, TextBoxes);
        let id = win.id;
        cx.draw(id);
        let caret = |cx: &mut App, el: &str| win.update(cx, |_, w, _| w.textarea_caret(el)).unwrap();
        let set = |cx: &mut App, el: &str, to: TextCaret| assert!(win.update(cx, |_, w, _| w.set_textarea_caret(el, to)).unwrap());
        let focus = |cx: &mut App, el: &str| {
            let b = cx.element_bounds(id, el).unwrap();
            cx.simulate_click(id, b.origin.x + 4.0, b.origin.y + 4.0);
        };
        assert_eq!(caret(cx, "field"), None, "only textareas");
        focus(cx, "jump");
        // "one\ntwo\nthree": Up on the first line goes to the start, Shift selects
        set(cx, "jump", TextCaret::at(2));
        assert_eq!(caret(cx, "jump"), Some(TextCaret::at(2)));
        cx.simulate_key_with(id, "", "Up", false, true);
        assert_eq!(caret(cx, "jump"), Some(TextCaret { anchor: 2, caret: 0 }));
        cx.simulate_key(id, "", "Up");
        assert_eq!(caret(cx, "jump"), Some(TextCaret::at(0)));
        // other lines move as before: "two" column 1 to "one" column 1
        set(cx, "jump", TextCaret::at(5));
        cx.simulate_key(id, "", "Up");
        assert_eq!(caret(cx, "jump"), Some(TextCaret::at(1)));
        // Down on the last line goes to the end
        set(cx, "jump", TextCaret { anchor: 0, caret: 9 });
        assert_eq!(caret(cx, "jump"), Some(TextCaret { anchor: 0, caret: 9 }));
        cx.simulate_key(id, "", "Down");
        assert_eq!(caret(cx, "jump"), Some(TextCaret::at(13)));
        // offsets are clamped to the text
        set(cx, "jump", TextCaret::at(99));
        assert_eq!(caret(cx, "jump"), Some(TextCaret::at(13)));
        // without the attribute Up on the first line keeps the column
        focus(cx, "stay");
        set(cx, "stay", TextCaret::at(2));
        cx.simulate_key(id, "", "Up");
        assert_eq!(caret(cx, "stay"), Some(TextCaret::at(2)));
    });
}

/// A box with a list over it: `bui-pass-keys` leaves its keys to the app (`on_key_down` still
/// sees them) and the box neither moves its caret nor edits; without it, as before.
struct PassKeys {
    pass: bool,
    keys: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

impl Render for PassKeys {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let keys = self.keys.clone();
        let mut t = textarea().id("box").value("one\ntwo");
        if self.pass {
            t = t.attr("bui-pass-keys", "Up Down Return Tab Escape");
        }
        div().styled().id("root").size_full().child(t).on_key_down(move |e, _, _| keys.borrow_mut().push(e.keystroke.key.clone()))
    }
}

struct TwoBoxes {
    keys: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

impl Render for TwoBoxes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let heard = |name: &'static str, keys: std::rc::Rc<std::cell::RefCell<Vec<String>>>| {
            move |e: &KeyDownEvent, _: &mut Window, _: &mut App| keys.borrow_mut().push(format!("{name} {}", e.keystroke.key))
        };
        div()
            .styled()
            .id("root")
            .size_full()
            .child(textarea().id("a").h(px(40.0)).value("one").on_key_down(heard("a", self.keys.clone())))
            .child(textarea().id("b").h(px(40.0)).value("two").on_key_down(heard("b", self.keys.clone())))
            .child(div().id("away").h(px(100.0)))
    }
}

/// A click into a text box gives it the window's focus too: `focused_id` names it, and its
/// key listeners hear its keys with the pointer elsewhere. Escape leaves the focus alone.
#[test]
fn a_click_into_a_textarea_moves_the_windows_focus() {
    Application::headless().run(|cx| {
        let keys = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 400.0, 600.0, TwoBoxes { keys: keys.clone() });
        let id = win.id;
        cx.draw(id);
        let focused = |cx: &mut App| win.update(cx, |_, w, _| w.focused_id().map(str::to_string)).unwrap();
        let centre = |cx: &mut App, el: &str| {
            let b = cx.element_bounds(id, el).unwrap();
            (b.origin.x + b.size.width / 2.0, b.origin.y + b.size.height / 2.0)
        };
        assert_eq!(focused(cx), None);
        let (x, y) = centre(cx, "b");
        cx.simulate_click(id, x, y);
        assert_eq!(focused(cx).as_deref(), Some("b"), "at once, before another event");
        let (x, y) = centre(cx, "away");
        cx.simulate_mouse_move(id, x, y);
        cx.simulate_key(id, "", "Return");
        let (x, y) = centre(cx, "a");
        cx.simulate_click(id, x, y);
        cx.simulate_mouse_move(id, 300.0, 500.0);
        assert_eq!(focused(cx).as_deref(), Some("a"));
        cx.simulate_key(id, "", "Return");
        cx.simulate_key(id, "", "Escape");
        assert_eq!(focused(cx).as_deref(), Some("a"), "Escape leaves the window's focus");
        assert_eq!(*keys.borrow(), ["b Return", "a Return", "a Escape"]);
    });
}

#[test]
fn textarea_pass_keys_leave_keys_to_the_app() {
    Application::headless().run(|cx| {
        let keys = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 400.0, 600.0, PassKeys { pass: true, keys: keys.clone() });
        let id = win.id;
        cx.draw(id);
        let caret = |cx: &mut App| win.update(cx, |_, w, _| w.textarea_caret("box")).unwrap();
        win.update(cx, |_, w, _| w.focus_id("box")).unwrap();
        assert!(win.update(cx, |_, w, _| w.set_textarea_caret("box", TextCaret::at(5))).unwrap());
        for k in ["Down", "Up", "Up", "Return", "KP_Enter", "Tab"] {
            cx.simulate_key(id, "", k);
            assert_eq!(caret(cx), Some(TextCaret::at(5)), "{k} left the caret");
        }
        cx.simulate_key(id, "", "Escape");
        cx.simulate_key(id, "x", "x");
        assert_eq!(caret(cx), Some(TextCaret::at(6)), "Escape kept the focus: x typed");
        assert_eq!(*keys.borrow(), ["Down", "Up", "Up", "Return", "KP_Enter", "Tab", "Escape", "x"], "the app heard each");
        cx.simulate_key(id, "", "Left");
        assert_eq!(caret(cx), Some(TextCaret::at(5)), "other keys still move it");
        // the attribute gone, the box takes them again
        win.update(cx, |v, _, cx| {
            v.pass = false;
            cx.notify();
        })
        .unwrap();
        cx.draw(id);
        cx.simulate_key(id, "", "Up");
        assert_eq!(caret(cx), Some(TextCaret::at(1)), "\"two\" column 1 to \"one\" column 1");
    });
}

/// Command (`platform`) takes the text box's shortcuts as Ctrl does: ⌘A selects everything.
/// On macOS the Control key alone edits as Cocoa's text fields do (Control+A/E: the line's
/// start and end), never a shortcut.
#[test]
fn command_is_ctrl_to_text_boxes_and_control_alone_edits_on_macos() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 600.0, TextBoxes);
        let id = win.id;
        cx.draw(id);
        let caret = |cx: &mut App| win.update(cx, |_, w, _| w.textarea_caret("jump")).unwrap();
        let b = cx.element_bounds(id, "jump").unwrap();
        cx.simulate_click(id, b.origin.x + 4.0, b.origin.y + 4.0);
        // "one\ntwo\nthree", in "two"
        assert!(win.update(cx, |_, w, _| w.set_textarea_caret("jump", TextCaret::at(5))).unwrap());
        let cmd = Modifiers { platform: true, ..Default::default() };
        cx.simulate_key_mods(id, "", "a", cmd);
        assert_eq!(caret(cx), Some(TextCaret { anchor: 0, caret: 13 }), "⌘A: everything");
        if cfg!(target_os = "macos") {
            assert!(win.update(cx, |_, w, _| w.set_textarea_caret("jump", TextCaret::at(5))).unwrap());
            let control = Modifiers { control: true, ..Default::default() };
            cx.simulate_key_mods(id, "", "e", control);
            assert_eq!(caret(cx), Some(TextCaret::at(7)), "Control+E: the line's end");
            cx.simulate_key_mods(id, "", "a", control);
            assert_eq!(caret(cx), Some(TextCaret::at(4)), "Control+A: the line's start, not everything");
        }
    });
}

#[test]
fn focus_id_gives_a_textarea_the_kit_focus_back() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 600.0, TextBoxes);
        let id = win.id;
        cx.draw(id);
        let caret = |cx: &mut App| win.update(cx, |_, w, _| w.textarea_caret("jump")).unwrap();
        let b = cx.element_bounds(id, "jump").unwrap();
        cx.simulate_click(id, b.origin.x + 4.0, b.origin.y + 4.0);
        assert!(win.update(cx, |_, w, _| w.set_textarea_caret("jump", TextCaret::at(0))).unwrap());
        // Escape: the textarea gives the focus up, typing goes nowhere
        cx.simulate_key(id, "", "Escape");
        cx.simulate_key(id, "x", "x");
        assert_eq!(caret(cx), Some(TextCaret::at(0)));
        // focus_id hands it the keyboard again, without a click
        win.update(cx, |_, w, _| w.focus_id("jump"));
        cx.simulate_key(id, "x", "x");
        assert_eq!(caret(cx), Some(TextCaret::at(1)));
    });
}

/// A single-line field the app controls: it drops the line breaks Enter types.
#[derive(Default)]
struct OneLine {
    text: String,
}

impl Render for OneLine {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().styled().child(
            textarea().id("line").value(self.text.clone()).on_change(cx.listener(|this, e: &ChangeEvent, _, cx| {
                this.text = e.value.replace(['\n', '\r'], "");
                cx.notify();
            })),
        )
    }
}

/// A controlled text box shows the app's value after every edit, even when that value is the
/// one it gave before: the line break Enter typed is gone, so BackSpace takes the last letter.
#[test]
fn a_controlled_text_box_drops_what_the_app_dropped() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 300.0, OneLine::default());
        let id = win.id;
        cx.draw(id);
        let b = cx.element_bounds(id, "line").unwrap();
        cx.simulate_click(id, b.origin.x + 4.0, b.origin.y + 4.0);
        for c in ["a", "b"] {
            cx.simulate_key(id, c, c);
            cx.draw(id);
        }
        cx.simulate_key(id, "\r", "Return");
        cx.draw(id);
        assert_eq!(win.root().read(cx).text, "ab");
        let shown = win.update(cx, |_, w, _| w.textarea_caret("line")).unwrap();
        assert_eq!(shown, Some(TextCaret::at(2)), "the line break is gone from the box too");
        cx.simulate_key(id, "", "BackSpace");
        cx.draw(id);
        assert_eq!(win.root().read(cx).text, "a", "BackSpace takes the b, not an unseen line break");
        // typing goes on where it was
        cx.simulate_key(id, "c", "c");
        cx.draw(id);
        assert_eq!(win.root().read(cx).text, "ac");
    });
}

struct Scroller;

impl Render for Scroller {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body().m_0().bg(rgb(0x000000)).child(
            div().id("scroller").w(px(100.0)).h(px(100.0)).overflow_y_scroll().bg(rgb(0x000000))
                .child(div().w(px(100.0)).h(px(400.0))),
        )
    }
}

#[test]
fn overlay_scrollbars_show_while_scrolling_then_fade() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Scroller);
        let id = win.id;
        let lane = |cx: &mut App| {
            let img = cx.draw(id);
            let s = img.0 as f32 / 200.0;
            // the thumb's middle: 3px in from the edge, 5px wide; it takes no layout width
            (10..90).map(|y| pixel(&img, (94.5 * s) as usize, (y as f32 * s) as usize)).find(|&p| p != 0)
        };
        assert_eq!(cx.element_bounds(id, "scroller").unwrap().size.width, 100.0);
        assert_eq!(lane(cx), None, "hidden until scrolled");
        cx.simulate_scroll(id, 50.0, 50.0, -1);
        assert!(lane(cx).is_some(), "shown while scrolling");
        cx.advance_clock(std::time::Duration::from_millis(700));
        assert!(lane(cx).is_some(), "held");
        cx.advance_clock(std::time::Duration::from_millis(400));
        assert_eq!(lane(cx), None, "faded out");
        cx.simulate_mouse_move(id, 97.0, 50.0);
        assert!(lane(cx).is_some(), "the pointer near the edge shows it");
        cx.advance_clock(std::time::Duration::from_millis(5000));
        assert!(lane(cx).is_some(), "and holds it while it rests there");
        cx.simulate_mouse_move(id, 150.0, 50.0);
        cx.advance_clock(std::time::Duration::from_millis(1100));
        assert_eq!(lane(cx), None, "gone a hold after it leaves");
    });
}

#[test]
fn a_middle_drag_autoscrolls_a_scroll_container_and_not_plain_space() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Scroller);
        let id = win.id;
        cx.draw(id);
        let at = |cx: &mut App| cx.window(id).unwrap().scroll_offset("scroller").1;
        // beside the container nothing scrolls: no autoscroll
        cx.simulate_middle(id, 150.0, 20.0, true);
        assert!(!cx.window(id).unwrap().is_autoscrolling());
        cx.simulate_middle(id, 150.0, 20.0, false);
        cx.simulate_middle(id, 50.0, 20.0, true);
        assert!(cx.window(id).unwrap().is_autoscrolling());
        cx.simulate_mouse_move(id, 50.0, 90.0);
        for _ in 0..10 {
            cx.advance_clock(std::time::Duration::from_millis(16));
            cx.draw(id);
        }
        let down = at(cx);
        assert!(down > 0.0, "{down}");
        // to the end and no further: it stops asking for frames
        for _ in 0..200 {
            cx.advance_clock(std::time::Duration::from_millis(16));
            cx.draw(id);
        }
        assert_eq!(at(cx), 300.0);
        cx.draw(id);
        assert!(!cx.window(id).unwrap().needs_render());
        cx.simulate_middle(id, 50.0, 90.0, false);
        assert!(!cx.window(id).unwrap().is_autoscrolling());
    });
}

struct Strips;

impl Render for Strips {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body().m_0().flex().flex_row().bg(rgb(0x000000)).on_scroll_wheel(|_, _, _| {})
            .child(div().id("sideways").w(px(100.0)).h(px(100.0)).overflow_x_scroll().overflow_y_hidden()
                .child(div().w(px(400.0)).h(px(100.0))))
            .child(div().id("both").w(px(100.0)).h(px(100.0)).overflow_scroll()
                .child(div().w(px(400.0)).h(px(400.0))))
    }
}

#[test]
fn autoscroll_only_scrolls_up_and_down_and_the_wheel_still_scrolls_a_strip_sideways() {
    Application::headless().run(|cx| {
        let win = open(cx, 220.0, 100.0, Strips);
        let id = win.id;
        cx.draw(id);
        let frames = |cx: &mut App| {
            for _ in 0..10 {
                cx.advance_clock(std::time::Duration::from_millis(16));
                cx.draw(id);
            }
        };
        let at = |cx: &App, el: &str| cx.window(id).unwrap().scroll_offset(el);
        cx.simulate_mouse_move(id, 50.0, 20.0);
        cx.simulate_middle(id, 50.0, 20.0, true);
        assert!(!cx.window(id).unwrap().is_autoscrolling(), "a strip that only scrolls sideways doesn't autoscroll, though the page hears the wheel");
        cx.simulate_mouse_move(id, 50.0, 90.0);
        frames(cx);
        cx.simulate_middle(id, 50.0, 90.0, false);
        assert_eq!(at(cx, "sideways"), (0.0, 0.0), "pointing below it moves nothing");
        cx.simulate_mouse_move(id, 150.0, 20.0);
        cx.simulate_middle(id, 150.0, 20.0, true);
        assert!(cx.window(id).unwrap().is_autoscrolling());
        cx.simulate_mouse_move(id, 150.0, 90.0);
        assert_eq!(cx.window(id).unwrap().native_cursor(), blenderui::autoscroll::CURSOR_DOWN);
        frames(cx);
        let (x, y) = at(cx, "both");
        assert!(x == 0.0 && y > 0.0, "below the anchor it scrolls down, never sideways: {x} {y}");
        cx.simulate_middle(id, 150.0, 90.0, false);
        assert!(!cx.window(id).unwrap().is_autoscrolling());
        cx.simulate_scroll(id, 50.0, 50.0, -2);
        cx.draw(id);
        assert!(at(cx, "sideways").0 > 0.0, "the wheel over the strip still scrolls it sideways");
    });
}

struct ScrollerBesideField;

impl Render for ScrollerBesideField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body().m_0().flex().flex_row().bg(rgb(0x000000))
            .child(div().id("scroller").w(px(100.0)).h(px(100.0)).overflow_y_scroll()
                .child(div().w(px(100.0)).h(px(400.0))))
            .child(input().id("field").w(px(100.0)))
    }
}

#[test]
fn an_autoscroll_ending_over_a_text_field_shows_its_text_cursor_at_once() {
    const TEXT_CURSOR: i32 = 3;
    Application::headless().run(|cx| {
        let win = open(cx, 220.0, 100.0, ScrollerBesideField);
        let id = win.id;
        cx.draw(id);
        let field = cx.element_bounds(id, "field").unwrap();
        let (fx, fy) = (field.origin.x + field.size.width * 0.5, field.origin.y + field.size.height * 0.5);
        cx.simulate_mouse_move(id, fx, fy);
        assert_eq!(cx.window(id).unwrap().native_cursor(), TEXT_CURSOR, "over the field: its text cursor");
        for sticky in [false, true] {
            cx.simulate_mouse_move(id, 50.0, 50.0);
            cx.simulate_middle(id, 50.0, 50.0, true);
            if sticky {
                cx.simulate_middle(id, 50.0, 50.0, false);
            }
            assert_eq!(cx.window(id).unwrap().native_cursor(), blenderui::autoscroll::CURSOR_STILL, "sticky {sticky}: the still pan cursor");
            cx.simulate_mouse_move(id, fx, fy);
            let heading = blenderui::autoscroll::Heading::of(fy - 50.0);
            assert_eq!(cx.window(id).unwrap().native_cursor(), heading.cursor(), "sticky {sticky}: the pan cursor kept over the field ({heading:?})");
            if sticky {
                cx.simulate_click(id, fx, fy);
            } else {
                cx.simulate_middle(id, fx, fy, false);
            }
            assert!(!cx.window(id).unwrap().is_autoscrolling());
            assert_eq!(cx.window(id).unwrap().native_cursor(), TEXT_CURSOR, "sticky {sticky}: ended over the field, its text cursor with no further move");
        }
    });
}

/// A box that hears the wheel and the middle button's press itself (a pan), noting the presses.
struct Panner {
    downs: std::rc::Rc<std::cell::Cell<usize>>,
}

impl Render for Panner {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let downs = self.downs.clone();
        body().m_0().bg(rgb(0x000000)).child(
            div().id("pan").w(px(100.0)).h(px(100.0))
                .on_scroll_wheel(|_, _, _| {})
                .on_mouse_down(MouseButton::Middle, move |_, _, _| downs.set(downs.get() + 1)),
        )
    }
}

/// The wheel's modifiers, as each scroll came.
struct Wheel {
    heard: std::rc::Rc<std::cell::RefCell<Vec<(f32, bool)>>>,
}

impl Render for Wheel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let heard = self.heard.clone();
        body().m_0().child(div().id("wheel").w(px(100.0)).h(px(100.0))
            .on_scroll_wheel(move |e, _, _| heard.borrow_mut().push((e.delta, e.modifiers.control))))
    }
}

#[test]
fn a_scroll_can_come_with_modifiers() {
    Application::headless().run(|cx| {
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 200.0, 100.0, Wheel { heard: heard.clone() });
        let id = win.id;
        cx.draw(id);
        cx.simulate_scroll(id, 50.0, 50.0, 1);
        cx.simulate_scroll_mods(id, 50.0, 50.0, -2, Modifiers { control: true, ..Modifiers::default() });
        assert_eq!(*heard.borrow(), vec![(1.0, false), (-2.0, true)]);
    });
}

#[test]
fn a_middle_press_on_what_hears_it_is_a_press_and_no_autoscroll() {
    Application::headless().run(|cx| {
        let downs = std::rc::Rc::new(std::cell::Cell::new(0));
        let win = open(cx, 200.0, 100.0, Panner { downs: downs.clone() });
        let id = win.id;
        cx.draw(id);
        cx.simulate_middle(id, 50.0, 50.0, true);
        assert!(!cx.window(id).unwrap().is_autoscrolling(), "the box takes the middle button");
        assert_eq!(downs.get(), 1, "and hears the press");
        cx.simulate_middle(id, 50.0, 50.0, false);
        assert!(!cx.window(id).unwrap().is_autoscrolling());
    });
}

/// A text box and a plain box, noting each mouse-down's click count.
struct Triple {
    downs: std::rc::Rc<std::cell::RefCell<Vec<(&'static str, usize)>>>,
}

impl Render for Triple {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, b) = (self.downs.clone(), self.downs.clone());
        div().styled().id("root").size_full()
            .child(textarea().id("box").attr("rows", "4").value("one two\nthree four\nfive")
                .on_mouse_down(MouseButton::Left, move |e, _, _| a.borrow_mut().push(("box", e.click_count))))
            .child(div().id("pad").w(px(100.0)).h(px(40.0))
                .on_mouse_down(MouseButton::Left, move |e, _, _| b.borrow_mut().push(("pad", e.click_count))))
    }
}

#[test]
fn a_triple_click_selects_a_text_box_line_and_counts_on() {
    Application::headless().run(|cx| {
        let downs = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 400.0, 600.0, Triple { downs: downs.clone() });
        let id = win.id;
        cx.draw(id);
        let caret = |cx: &mut App| win.update(cx, |_, w, _| w.textarea_caret("box")).unwrap();
        let b = cx.element_bounds(id, "box").unwrap();
        // on the first line ("one two"), a little in
        let (x, y) = (b.origin.x + 8.0, b.origin.y + 6.0);
        let pause = |cx: &mut App| cx.advance_clock(std::time::Duration::from_millis(400));
        cx.simulate_click(id, x, y);
        cx.simulate_click(id, x, y);
        assert_eq!(caret(cx), Some(TextCaret { anchor: 0, caret: 3 }), "a double click: the word");
        cx.simulate_click(id, x, y);
        assert_eq!(caret(cx), Some(TextCaret { anchor: 0, caret: 7 }), "a triple click: the line, no newline");
        cx.simulate_click(id, x, y);
        assert_eq!(caret(cx), Some(TextCaret { anchor: 0, caret: 7 }), "a fourth keeps it");
        assert_eq!(*downs.borrow(), [("box", 3), ("box", 3)], "the box hears its triple clicks only");
        downs.borrow_mut().clear();
        pause(cx);
        cx.simulate_click(id, x, y);
        assert_eq!(caret(cx).map(|c| c.anchor == c.caret), Some(true), "after a pause, a first click again");
        // a plain box hears every press's count, on past two
        pause(cx);
        let p = cx.element_bounds(id, "pad").unwrap();
        let (x, y) = (p.origin.x + 10.0, p.origin.y + 10.0);
        for _ in 0..4 {
            cx.simulate_click(id, x, y);
        }
        assert_eq!(*downs.borrow(), [("pad", 1), ("pad", 2), ("pad", 3), ("pad", 4)]);
    });
}

/// Paints green while the window has the keyboard focus, grey otherwise, and records what
/// each render saw.
struct Focus {
    seen: std::rc::Rc<std::cell::RefCell<Vec<Option<bool>>>>,
}

impl Render for Focus {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let active = window.is_active();
        self.seen.borrow_mut().push(active);
        let color = if active == Some(true) { 0x00ff00 } else { 0x808080 };
        body().m_0().child(div().id("dot").size(px(20.0)).bg(rgb(color)))
    }
}

/// A closed headless window is never built again: tests that open and close many windows in
/// one app pay only for the windows still open.
#[test]
fn a_closed_headless_window_is_not_rendered_again() {
    Application::headless().run(|cx| {
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let closed = open(cx, 100.0, 50.0, Focus { seen: seen.clone() });
        cx.draw(closed.id);
        let open_one = open(cx, 100.0, 50.0, Focus { seen: std::rc::Rc::default() });
        cx.close_window(closed.id);
        let renders = seen.borrow().len();
        cx.notify_all();
        cx.draw(open_one.id);
        closed.update(cx, |_, _, cx| cx.notify()).unwrap();
        cx.draw(open_one.id);
        assert_eq!(seen.borrow().len(), renders, "the closed window was built again");
        assert!(cx.window(closed.id).unwrap().is_closed());
    });
}

#[test]
fn activation_re_renders_with_the_focus_state() {
    Application::headless().run(|cx| {
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 100.0, 50.0, Focus { seen: seen.clone() });
        let id = win.id;
        let img = cx.draw(id);
        let s = img.0 as f32 / 100.0;
        let dot = |img: &(usize, usize, Vec<u32>)| pixel(img, (10.0 * s) as usize, (10.0 * s) as usize);
        assert_eq!(cx.window(id).unwrap().is_active(), None, "headless windows can't tell at first");
        assert_eq!(dot(&img), 0x808080);
        assert_eq!(seen.borrow().last(), Some(&None));

        cx.simulate_activation(id, true);
        assert_eq!(cx.window(id).unwrap().is_active(), Some(true));
        assert_eq!(seen.borrow().last(), Some(&Some(true)), "the change re-rendered the window");
        assert_eq!(dot(&cx.draw(id)), 0x00ff00);

        let renders = seen.borrow().len();
        cx.simulate_activation(id, true); // no change, no render
        assert_eq!(seen.borrow().len(), renders);

        cx.simulate_activation(id, false);
        assert_eq!(cx.window(id).unwrap().is_active(), Some(false));
        assert_eq!(seen.borrow().last(), Some(&Some(false)));
        assert_eq!(dot(&cx.draw(id)), 0x808080);

        cx.activate_window(id, Some("token")); // headless: becomes active
        assert_eq!(cx.window(id).unwrap().is_active(), Some(true));
        cx.activate_window(id, None);
        assert_eq!(cx.window(id).unwrap().is_active(), Some(true));
    });
}

/// A text box and a plain box; the root notes back and forward presses and releases, the box
/// any press.
struct Nav {
    heard: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
}

impl Render for Nav {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let h = |s: &'static str| {
            let heard = self.heard.clone();
            move || heard.borrow_mut().push(s)
        };
        let (a, b, c, d, e) = (h("back"), h("forward"), h("back up"), h("forward up"), h("any"));
        div().styled().id("root").size_full()
            .on_mouse_down(MouseButton::Back, move |_, _, _| a())
            .on_mouse_down(MouseButton::Forward, move |_, _, _| b())
            .on_mouse_up(MouseButton::Back, move |_, _, _| c())
            .on_mouse_up(MouseButton::Forward, move |_, _, _| d())
            .child(textarea().id("box").attr("rows", "2").value("text"))
            .child(div().id("pad").w(px(100.0)).h(px(40.0))
                .on_any_mouse_down(move |_, _, _| e()))
    }
}

#[test]
fn back_and_forward_buttons_reach_the_window_wherever_the_pointer_is() {
    Application::headless().run(|cx| {
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 400.0, 300.0, Nav { heard: heard.clone() });
        let id = win.id;
        cx.draw(id);
        let b = cx.element_bounds(id, "box").unwrap();
        let p = cx.element_bounds(id, "pad").unwrap();
        let r = cx.element_bounds(id, "root").unwrap();
        let free = (r.origin.x + r.size.width - 10.0, p.origin.y + 10.0); // beside the pad
        for (x, y) in [(b.origin.x + 8.0, b.origin.y + 6.0), (p.origin.x + 10.0, p.origin.y + 10.0), free] {
            cx.simulate_navigate(id, x, y, false, true);
            cx.simulate_navigate(id, x, y, false, false);
            cx.simulate_navigate(id, x, y, true, true);
            cx.simulate_navigate(id, x, y, true, false);
            assert_eq!(*heard.borrow(), ["back", "back up", "forward", "forward up"], "at {x},{y}");
            heard.borrow_mut().clear();
        }
    });
}

struct Pasted {
    text: String,
    changes: usize,
}

impl Render for Pasted {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        body().m_0().child(textarea().id("box").w(px(300.0)).h(px(40.0)).value(self.text.clone()).on_change(cx.listener(
            |this, e: &ChangeEvent, _, cx| {
                this.text = e.value.to_string();
                this.changes += 1;
                cx.notify();
            },
        )))
    }
}

/// Ctrl+V pastes what the clipboard holds now: text copied in this process is not pasted
/// once something that isn't text (an image) was copied since, and an empty paste is no edit.
#[test]
fn a_paste_takes_the_clipboard_as_it_is_now() {
    Application::headless().run(|cx| {
        let win = open(cx, 400.0, 100.0, Pasted { text: String::new(), changes: 0 });
        let id = win.id;
        cx.draw(id);
        let b = cx.element_bounds(id, "box").unwrap();
        cx.simulate_click(id, b.origin.x + 4.0, b.origin.y + 4.0);
        let read = |cx: &mut App| {
            let v = win.root().read(cx);
            (v.text.clone(), v.changes)
        };
        // copied here: on the clipboard, and pasted
        win.update(cx, |_, w, _| w.write_clipboard("copied before")).unwrap();
        assert_eq!(headless_clipboard().as_deref(), Some("copied before"));
        cx.simulate_key_with(id, "v", "v", true, false);
        assert_eq!(read(cx), ("copied before".to_string(), 1));
        // an image copied since in another app: nothing goes in, no change
        set_headless_clipboard(None);
        cx.simulate_key_with(id, "v", "v", true, false);
        assert_eq!(read(cx), ("copied before".to_string(), 1), "the older text is not pasted");
        set_headless_clipboard(Some(""));
        cx.simulate_key_with(id, "v", "v", true, false);
        assert_eq!(read(cx).1, 1, "an empty paste is no edit");
        set_headless_clipboard(Some(" new"));
        cx.simulate_key_with(id, "v", "v", true, false);
        assert_eq!(read(cx), ("copied before new".to_string(), 2));
        set_headless_clipboard(None);
    });
}

/// Each thread has its own headless clipboard: windows of tests run side by side in one
/// process never paste what another test copied.
#[test]
fn each_thread_has_its_own_headless_clipboard() {
    set_headless_clipboard(Some("copied here"));
    let elsewhere = std::thread::spawn(|| {
        let before = headless_clipboard();
        set_headless_clipboard(Some("copied there"));
        (before, headless_clipboard())
    })
    .join()
    .unwrap();
    assert_eq!(elsewhere, (None, Some("copied there".to_string())));
    assert_eq!(headless_clipboard().as_deref(), Some("copied here"));
    set_headless_clipboard(None);
}

/// A full-window backdrop over a target, its mouse-down listener passing presses through
/// (`Window::pass_through`) while `pass` holds.
struct Backdrop {
    pass: std::rc::Rc<std::cell::Cell<bool>>,
    heard: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
}

impl Render for Backdrop {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (h1, h2, h3, h4, h5) = (self.heard.clone(), self.heard.clone(), self.heard.clone(), self.heard.clone(), self.heard.clone());
        let pass = self.pass.clone();
        body()
            .m_0()
            .child(
                div().id("target").w(px(100.0)).h(px(50.0))
                    .on_mouse_down(MouseButton::Right, move |_, _, _| h1.borrow_mut().push("target right"))
                    .on_mouse_down(MouseButton::Left, move |_, _, _| h2.borrow_mut().push("target down"))
                    .on_click(move |_, _, _| h3.borrow_mut().push("target click")),
            )
            .child(
                div().id("backdrop").css("position", "absolute").css("left", "0px").css("top", "0px")
                    .w(px(200.0)).h(px(100.0)).css("z-index", "4")
                    .on_any_mouse_down(move |_, w, _| {
                        h4.borrow_mut().push("backdrop down");
                        if pass.get() {
                            w.pass_through();
                        }
                    })
                    .on_click(move |_, _, _| h5.borrow_mut().push("backdrop click")),
            )
    }
}

#[test]
fn a_backdrop_can_pass_a_press_through_to_what_lies_under_it() {
    Application::headless().run(|cx| {
        let pass = std::rc::Rc::new(std::cell::Cell::new(false));
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let win = open(cx, 200.0, 100.0, Backdrop { pass: pass.clone(), heard: heard.clone() });
        let id = win.id;
        cx.draw(id);
        let take = |h: &std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>| std::mem::take(&mut *h.borrow_mut());
        // not passed: the backdrop takes the press and the click
        cx.simulate_right(id, 20.0, 20.0, true);
        cx.simulate_right(id, 20.0, 20.0, false);
        cx.simulate_click(id, 20.0, 20.0);
        assert_eq!(take(&heard), ["backdrop down", "backdrop down", "backdrop click"]);
        // passed: the backdrop hears the press, then the target the press and its click
        pass.set(true);
        cx.simulate_right(id, 20.0, 20.0, true);
        cx.simulate_right(id, 20.0, 20.0, false);
        cx.simulate_click(id, 20.0, 20.0);
        assert_eq!(take(&heard), ["backdrop down", "target right", "backdrop down", "target down", "target click"]);
        // passed where nothing is under it: the press goes nowhere else
        cx.simulate_click(id, 150.0, 80.0);
        assert_eq!(take(&heard), ["backdrop down"]);
    });
}

struct Dragged {
    heard: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (h1, h2, h3, h4) = (self.heard.clone(), self.heard.clone(), self.heard.clone(), self.heard.clone());
        body()
            .m_0()
            .on_mouse_move(move |e: &MouseMoveEvent, _, _| h2.borrow_mut().push(format!("move {} {:?}", e.position.x.0, e.pressed_button)))
            .on_mouse_up(MouseButton::Left, move |e: &MouseUpEvent, _, _| h3.borrow_mut().push(format!("up {}", e.position.x.0)))
            .child(
                div().id("knob").w(px(40.0)).h(px(40.0))
                    .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, _| h1.borrow_mut().push(format!("down {}", e.position.x.0)))
                    .on_click(move |_, _, _| h4.borrow_mut().push("click".to_string())),
            )
    }
}

#[test]
fn a_left_press_moves_held_and_lets_go_in_steps_with_frames_between() {
    Application::headless().run(|cx| {
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let heard_after = heard.clone();
        let win = open(cx, 200.0, 100.0, Dragged { heard: heard.clone() });
        let id = win.id;
        cx.draw(id);
        cx.simulate_left(id, 20.0, 20.0, true);
        cx.draw(id);
        cx.simulate_held_move(id, 90.0, 20.0);
        cx.draw(id);
        cx.simulate_held_move(id, 150.0, 20.0);
        cx.draw(id);
        cx.simulate_left(id, 150.0, 20.0, false);
        let heard = std::mem::take(&mut *heard.borrow_mut());
        let held: Vec<&String> = heard.iter().filter(|h| h.contains("Some(Left)")).collect();
        assert_eq!(heard.first().map(String::as_str), Some("move 20 None"), "{heard:?}");
        assert!(heard.contains(&"down 20".to_string()) && heard.last().map(String::as_str) == Some("up 150"), "{heard:?}");
        assert!(held.iter().any(|h| h.starts_with("move 90")) && held.iter().any(|h| h.starts_with("move 150")), "moves while held say so: {heard:?}");
        assert!(!heard.contains(&"click".to_string()), "let go away from the knob: no click");
        cx.simulate_left(id, 20.0, 20.0, true);
        cx.simulate_left(id, 20.0, 20.0, false);
        assert!(heard_after.borrow().contains(&"click".to_string()), "pressed and let go on it: a click");
    });
}

struct Listed;

impl Render for Listed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body()
            .m_0()
            .child(
                div().id("list").class("rows").h(px(40.0)).css("overflow-y", "auto")
                    .child(div().id("one").class("row on").h(px(30.0)).child("First row"))
                    .child(div().id("two").class("row").h(px(30.0)).child("Second")),
            )
    }
}

#[test]
fn every_laid_out_box_is_open_to_tests() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Listed);
        cx.draw(win.id);
        let boxes = cx.laid_out(win.id);
        let at = |id: &str| boxes.iter().position(|b| b.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("#{id}"));
        let (list, one) = (at("list"), at("one"));
        assert_eq!(boxes[one].class.as_deref(), Some("row on"));
        assert_eq!(boxes[one].tag, Some("div"));
        assert_eq!(Some(boxes[one].bounds), cx.element_bounds(win.id, "one"));
        assert!(boxes[one].parent == Some(list) && boxes[list].scroll_range.1 > 0.0, "{:?}", boxes[list]);
        let text: Vec<&str> = boxes.iter().filter(|b| b.parent == Some(one) || b.parent.is_some_and(|p| boxes[p].parent == Some(one))).filter_map(|b| b.text.as_deref()).collect();
        assert!(text.concat().contains("First"), "{text:?}");
        let two = at("two");
        assert!(boxes[two].clip.is_some_and(|c| c.size.height <= 40.0), "clipped by its scroller: {:?}", boxes[two].clip);
        win.update(cx, |_, w, _| assert_eq!(w.laid_out().len(), boxes.len())).unwrap();
        cx.quit();
    });
}

struct Swatch {
    red: bool,
}

impl Render for Swatch {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (w, color) = if self.red { (50.0, 0xff0000) } else { (80.0, 0x0000ff) };
        body().m_0().child(div().id("swatch").w(px(w)).h(px(30.0)).bg(rgb(color)))
    }
}

#[test]
fn a_settled_window_is_laid_out_and_owes_its_paint_to_the_next_draw() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Swatch { red: true });
        let id = win.id;
        let img = cx.draw(id);
        let s = img.0 as f32 / 200.0;
        let at = |img: &(usize, usize, Vec<u32>), x: f32, y: f32| pixel(img, (x * s) as usize, (y * s) as usize);
        assert_eq!((at(&img, 10.0, 10.0), at(&img, 70.0, 10.0)), (0xff0000, 0xffffff));
        win.update(cx, |v, _, cx| {
            v.red = false;
            cx.notify();
        })
        .unwrap();
        cx.settle(id);
        assert_eq!(cx.element_bounds(id, "swatch").map(|b| b.size.width), Some(80.0), "laid out at its new size");
        let owed = cx.redraw_damage(id);
        let covers = |[x, y, w, h]: [i32; 4]| x as f32 <= 0.0 && y as f32 <= 0.0 && (x + w) as f32 >= 80.0 * s && (y + h) as f32 >= 30.0 * s;
        assert!(owed.iter().any(|&r| covers(r)), "the settle painted nothing, so the next frame paints the change: {owed:?}");
        let img = cx.draw(id);
        assert_eq!((at(&img, 10.0, 10.0), at(&img, 70.0, 10.0)), (0x0000ff, 0x0000ff));
        cx.settle(id);
        assert_eq!(cx.redraw_damage(id), Vec::<[i32; 4]>::new(), "nothing changed: nothing owed");
    });
}

struct Ran;

#[test]
fn waiting_for_pending_work_runs_it_as_soon_as_it_comes() {
    Application::headless().run(|cx| {
        assert!(!cx.wait_pending(std::time::Duration::from_millis(1)), "no sender: nothing comes");
        let tx = cx.ui_sender();
        assert!(!cx.wait_pending(std::time::Duration::from_millis(1)), "nothing sent");
        let worker = std::thread::spawn(move || tx.send(|app| app.set_global(Ran)));
        assert!(cx.wait_pending(std::time::Duration::from_secs(600)), "the work came");
        assert!(worker.join().unwrap(), "the app took it");
        assert!(cx.try_global::<Ran>().is_some(), "and ran it");
    });
}

struct Tally {
    clicks: u32,
    keys: Vec<String>,
}

impl Render for Tally {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        body()
            .id("root")
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                this.keys.push(e.keystroke.key.clone());
                cx.notify();
            }))
            .child(div().id("title").class("head big").child("Clicked ").child(format!("{} times", self.clicks)))
            .child(div().id("first-name").id("row").class("row").child(div().id("plus").class("button").child("Add one").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.clicks += 1;
                cx.notify();
            }))))
    }
}

#[test]
fn a_view_builds_its_element_tree_as_data_with_nothing_laid_out_or_painted() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Tally { clicks: 0, keys: Vec::new() });
        prof::count_phases(true);
        let before = prof::phase_times();
        let built = cx.build_only(win.id);
        let spent = prof::phase_times() - before;
        assert_eq!((spent.layout, spent.paint, spent.widgets), (0.0, 0.0, 0.0), "built, not laid out or painted: {spent:?}");
        assert_eq!(built.text_of("title").as_deref(), Some("Clicked 0 times"));
        let title = built.node("title").unwrap();
        assert!(title.has_class("head") && title.has_class("big") && title.tag == "div");
        let (row, plus) = (built.find("row").unwrap(), built.find("plus").unwrap());
        assert!(built.is_under(plus, row) && built.node("plus").unwrap().clickable() && !title.clickable());
        assert_eq!(built.with_class("button").count(), 1);
        assert!(!built.has("nothing"));
        assert!(!built.has("first-name"), "an element named twice goes by its last id, as the window does");
        assert!(cx.click_built(win.id, &built, "plus"), "the click is heard");
        assert!(!cx.click_built(win.id, &built, "title"), "nothing hears a click there");
        let built = cx.build_only(win.id);
        assert_eq!(built.text_of("title").as_deref(), Some("Clicked 1 times"), "the view changed and built again");
        let esc = Keystroke { key: "Escape".into(), key_char: None, modifiers: Modifiers::default() };
        assert!(cx.key_built(win.id, &built, esc), "the root hears a key when nothing has the focus");
        assert_eq!(win.root().read(cx).keys, ["Escape"]);
        assert_eq!(prof::phase_times().layout - before.layout, 0.0, "still nothing laid out");
        assert!(cx.element_bounds(win.id, "row").is_some() && cx.element_bounds(win.id, "first-name").is_none());
        prof::count_phases(false);
    });
}

struct Note {
    text: String,
    sent: Vec<String>,
}

impl Render for Note {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        body()
            .id("root")
            .child(textarea().id("field").value(self.text.clone()).on_change(cx.listener(|this, e: &ChangeEvent, _, cx| {
                this.text = e.value.clone();
                cx.notify();
            })))
            .child(div().id("send").class("button").disabled(self.text.is_empty()).child("Send").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.sent.push(std::mem::take(&mut this.text));
                cx.notify();
            })))
            .child(div().id("echo").child(self.text.clone()))
    }
}

#[test]
fn a_tree_only_window_rebuilds_as_data_hears_its_listeners_and_never_lays_out() {
    Application::headless().run(|cx| {
        let win = open(cx, 300.0, 120.0, Note { text: String::new(), sent: Vec::new() });
        cx.build_as_tree(win.id);
        assert!(cx.is_tree_only(win.id));
        prof::count_phases(true);
        let before = prof::phase_times();
        let laid = prof::frames_laid_out();
        cx.settle(win.id);
        let built = cx.built(win.id);
        assert!(built.node("send").unwrap().disabled(), "nothing typed: the button is off");
        assert!(cx.change_built(win.id, &built, "field", "hello"), "the field hears the typing");
        let built = cx.built(win.id);
        assert_eq!(built.text_of("echo").as_deref(), Some("hello"), "the change rebuilt the tree");
        assert_eq!(built.node("field").unwrap().attr("value"), Some("hello"));
        assert!(!built.node("send").unwrap().disabled());
        assert!(cx.click_built(win.id, &built, "send"));
        assert_eq!(win.root().read(cx).sent, ["hello"]);
        assert_eq!(cx.built(win.id).text_of("echo").as_deref(), Some(""));
        let spent = prof::phase_times() - before;
        assert_eq!((spent.layout, spent.paint, spent.widgets), (0.0, 0.0, 0.0), "built, never laid out or painted: {spent:?}");
        assert_eq!(prof::frames_laid_out(), laid);
        prof::count_phases(false);
        let send = cx.with_layout(win.id, |cx| cx.element_bounds(win.id, "send")).expect("laid out for the question");
        assert!(send.size.width > 0.0);
        assert!(cx.is_tree_only(win.id), "a tree again after it");
        let after = prof::frames_laid_out();
        cx.settle(win.id);
        assert!(cx.built(win.id).has("send"));
        assert_eq!(prof::frames_laid_out(), after, "the next step builds a tree again");
        let other = open(cx, 50.0, 50.0, Note { text: String::new(), sent: Vec::new() });
        cx.settle(other.id);
        assert!(prof::frames_laid_out() > laid, "a window laid out counts");
        for (what, asks) in [
            ("an element's bounds", Box::new(|cx: &mut App| assert!(cx.element_bounds(win.id, "send").is_none())) as Box<dyn Fn(&mut App)>),
            ("a pointer or kit key event", Box::new(|cx: &mut App| cx.simulate_click(win.id, 10.0, 10.0))),
            ("drawing", Box::new(|cx: &mut App| assert!(cx.draw(win.id).2.is_empty()))),
        ] {
            let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| asks(cx)));
            let why = refused.expect_err(what);
            let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
            assert!(why.contains(what) && why.contains("tree only"), "{what}: {why}");
        }
    });
}

struct Covered;

impl Render for Covered {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        body()
            .m_0()
            .relative()
            .child(div().id("words").style("font-size: 20px; color: #000000; white-space: pre-wrap").child("MMMM WWWW MMMM WWWW MMMM"))
            .child(div().id("cover").absolute().left(px(0.0)).top(px(0.0)).w(px(200.0)).h(px(100.0)).bg(rgb(0x00ff00)))
    }
}

#[test]
fn wrapped_words_paint_in_their_element_s_place_under_what_comes_after_it() {
    Application::headless().run(|cx| {
        let win = open(cx, 200.0, 100.0, Covered);
        let id = win.id;
        cx.draw(id);
        let img = cx.draw(id);
        let s = img.0 as f32 / 200.0;
        let words = cx.element_bounds(id, "words").unwrap();
        assert!(words.size.height > 20.0, "the words wrap onto line boxes: {words:?}");
        let showing = (0..(words.size.height as usize).min(99))
            .flat_map(|y| (0..200usize).map(move |x| (x, y)))
            .filter(|&(x, y)| pixel(&img, (x as f32 * s) as usize, (y as f32 * s) as usize) != 0x00ff00)
            .count();
        assert_eq!(showing, 0, "no word shows through the box painted after it");
    });
}

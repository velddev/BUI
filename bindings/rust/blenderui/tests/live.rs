//! Live items: something small that moves repaints its own rectangle,
//! not the window.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use blenderui::prelude::*;
use blenderui_vlist::{PaintSink, Rect, Rgba as SinkRgba};

struct Blink {
    frame: Cell<u32>,
    stops_after: u32,
}

impl Moving for Blink {
    fn paint(&self, r: Rect, sink: &mut dyn PaintSink) {
        let n = self.frame.get();
        self.frame.set(n + 1);
        let c = if n.is_multiple_of(2) { SinkRgba::new(1.0, 0.0, 0.0, 1.0) } else { SinkRgba::new(0.0, 0.0, 1.0, 1.0) };
        sink.fill(r, c);
        if n.is_multiple_of(3) {
            sink.fill(Rect::new(r.x, r.y, 2.0, 2.0), SinkRgba::new(0.0, 1.0, 0.0, 1.0));
        }
    }
    fn next_frame_ms(&self, focused: bool) -> Option<u32> {
        (self.frame.get() <= self.stops_after).then_some(if focused { 40 } else { 120 })
    }
    fn most_items(&self) -> usize {
        2
    }
}

struct Scene {
    blink: Rc<Blink>,
    renders: Rc<Cell<u32>>,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders.set(self.renders.get() + 1);
        let blink = self.blink.clone();
        body().m_0().bg(rgb(0x202020)).child(
            canvas(move |b, p| {
                p.fill(b, rgb(0x202020));
                p.live(Bounds { origin: point(b.origin.x + 10.0, b.origin.y + 10.0), size: size(20.0, 20.0) }, blink.clone());
            })
            .w(px(200.0))
            .h(px(100.0)),
        )
    }
}

fn open(cx: &mut App, scene: Scene) -> WindowHandle<Scene> {
    let opts = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.0), px(0.0)), size: size(px(200.0), px(100.0)) })),
        ..Default::default()
    };
    cx.open_window(opts, |_, cx| cx.new(|_| scene)).unwrap()
}

#[test]
fn a_live_item_repaints_its_own_rectangle_without_rendering_the_window() {
    Application::headless().run(|cx| {
        let renders = Rc::new(Cell::new(0));
        let blink = Rc::new(Blink { frame: Cell::new(0), stops_after: 4 });
        let win = open(cx, Scene { blink: blink.clone(), renders: renders.clone() });
        let img = cx.draw(win.id);
        let s = img.0 as f32 / 200.0;
        let at = |img: &(usize, usize, Vec<u32>), x: f32, y: f32| img.2[(y * s) as usize * img.0 + (x * s) as usize];
        assert_eq!(at(&img, 20.0, 20.0), 0xff0000);
        let drawn = renders.get();
        cx.advance_clock(Duration::from_millis(20));
        assert_eq!((cx.live_repaints(win.id), cx.redraw_damage(win.id)), (0, vec![]), "not due yet");
        cx.advance_clock(Duration::from_millis(20));
        assert_eq!(cx.live_repaints(win.id), 1);
        let damage = cx.redraw_damage(win.id);
        assert!(!damage.is_empty());
        let (lo, hi) = ((10.0 * s) as i32, (30.0 * s) as i32);
        for [x, y, w, h] in &damage {
            assert!(*x < hi && *y < hi && x + w > lo && y + h > lo, "it touches the item: {damage:?}");
        }
        let area: i32 = damage.iter().map(|[_, _, w, h]| w * h).sum();
        assert!(area * 4 <= (img.0 * img.1) as i32, "a corner, not the window: {damage:?}");
        let img = cx.draw(win.id);
        assert_eq!(at(&img, 20.0, 20.0), 0x0000ff);
        assert_eq!(at(&img, 100.0, 50.0), 0x202020);
        for _ in 0..10 {
            cx.advance_clock(Duration::from_millis(40));
        }
        assert_eq!(cx.live_repaints(win.id), 4, "it stood still once it said so");
        assert_eq!(renders.get(), drawn, "the window never rendered again");
    });
}

#[test]
fn a_look_that_outgrows_its_room_draws_the_window_again() {
    struct Grows(Cell<u32>);
    impl Moving for Grows {
        fn paint(&self, r: Rect, sink: &mut dyn PaintSink) {
            let n = self.0.get();
            self.0.set(n + 1);
            for i in 0..=n.min(3) {
                sink.fill(Rect::new(r.x + i as f32 * 4.0, r.y, 3.0, 3.0), SinkRgba::new(1.0, 1.0, 1.0, 1.0));
            }
        }
        fn next_frame_ms(&self, _: bool) -> Option<u32> {
            Some(40)
        }
    }
    struct Grow(Rc<Grows>, Rc<Cell<u32>>);
    impl Render for Grow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.1.set(self.1.get() + 1);
            let g = self.0.clone();
            body().m_0().child(canvas(move |b, p| p.live(b, g.clone())).w(px(100.0)).h(px(20.0)))
        }
    }
    Application::headless().run(|cx| {
        let renders = Rc::new(Cell::new(0));
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.0), px(0.0)), size: size(px(100.0), px(20.0)) })),
            ..Default::default()
        };
        let win = cx.open_window(opts, |_, cx| cx.new(|_| Grow(Rc::new(Grows(Cell::new(0))), renders.clone()))).unwrap();
        cx.draw(win.id);
        let first = renders.get();
        cx.advance_clock(Duration::from_millis(40));
        let img = cx.draw(win.id);
        assert_eq!(renders.get(), first + 1, "the window drew everything again");
        let s = img.0 as f32 / 100.0;
        let lit = |x: f32| img.2[(s as usize) * img.0 + (x * s) as usize] == 0xffffff;
        assert!(lit(1.0) && lit(5.0), "both squares of the grown look");
        assert_eq!(cx.live_repaints(win.id), 1);
    });
}

#[test]
fn out_of_focus_a_live_item_keeps_the_calmer_pace_it_asks_for() {
    Application::headless().run(|cx| {
        let renders = Rc::new(Cell::new(0));
        let blink = Rc::new(Blink { frame: Cell::new(0), stops_after: 100 });
        let win = open(cx, Scene { blink, renders });
        cx.draw(win.id);
        cx.simulate_activation(win.id, false);
        cx.draw(win.id);
        let before = cx.live_repaints(win.id);
        cx.advance_clock(Duration::from_millis(40));
        assert_eq!(cx.live_repaints(win.id), before, "not at the focused pace");
        cx.advance_clock(Duration::from_millis(80));
        assert_eq!(cx.live_repaints(win.id), before + 1);
        cx.simulate_activation(win.id, true);
        cx.draw(win.id);
        let back = cx.live_repaints(win.id);
        cx.advance_clock(Duration::from_millis(40));
        assert_eq!(cx.live_repaints(win.id), back + 1, "the keys back: its own pace again");
    });
}

#[test]
fn the_wake_ledger_names_who_woke_the_ui_thread() {
    Application::headless().run(|cx| {
        let sender = cx.ui_sender();
        let here = line!() + 1;
        sender.send(|_| {});
        sender.send(|_| {});
        cx.run_pending();
        let woke = blenderui::window::ui_wakes();
        let ours = woke.iter().find(|(at, _)| at.file().ends_with("live.rs") && at.line() == here + 1);
        assert_eq!(ours.map(|(_, n)| *n), Some(1), "{woke:?}");
        assert!(woke.iter().any(|(at, n)| at.line() == here && *n == 1), "{woke:?}");
    });
}

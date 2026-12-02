use std::cell::RefCell;
use std::rc::Rc;

use blenderui::prelude::*;

struct Page {
    moves: Rc<RefCell<Vec<(f32, f32)>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let moves = self.moves.clone();
        body()
            .m_0()
            .on_mouse_move(move |e, _, _| moves.borrow_mut().push((e.position.x.0, e.position.y.0)))
            .child(div().id("grip").w(px(200.0)).h(px(40.0)))
            .child(textarea().id("text").w(px(200.0)).attr("rows", "2"))
    }
}

#[test]
fn coming_back_onto_the_page_reports_where_the_pointer_is_not_the_corner() {
    Application::headless().run(|cx| {
        let moves = Rc::new(RefCell::new(Vec::new()));
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.0), px(0.0)), size: size(px(240.0), px(200.0)) })),
            ..Default::default()
        };
        let win = cx.open_window(opts, |_, cx| cx.new(|_| Page { moves: moves.clone() })).unwrap();
        let id = win.id;
        cx.draw(id);
        let grip = cx.element_bounds(id, "grip").unwrap();
        let text = cx.element_bounds(id, "text").unwrap();
        let from = (grip.origin.x + 100.0, grip.origin.y + 20.0);
        let to = (text.origin.x + 100.0, text.origin.y + text.size.height / 2.0);
        cx.simulate_drag(id, from, to);
        cx.simulate_mouse_move(id, from.0, from.1);
        cx.draw(id);
        let seen = moves.borrow().clone();
        assert!(!seen.is_empty());
        let on_the_path = |(x, y): (f32, f32)| (x - from.0).abs() < 0.5 && y >= from.1 - 0.5 && y <= to.1 + 0.5;
        assert!(seen.iter().all(|&p| on_the_path(p)), "every move is somewhere the pointer was: {seen:?}");
    });
}

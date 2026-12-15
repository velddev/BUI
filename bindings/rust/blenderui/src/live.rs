//! Items a [`Painter::live`] drew, repainted in place when they are due:
//! a frame of a loader puts its few canvas items again (the kit redraws
//! only their rectangle) instead of rebuilding the window. Native windows
//! are woken by a hidden custom node's frames; headless windows step on
//! [`crate::App::advance_clock`].

use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;

use blenderui_sys as sys;

use crate::paint::{LiveMark, Painter};

/// A frame due this close to now is drawn now (timers fire a little early).
const SLOP: f64 = 0.002;

struct Live {
    mark: LiveMark,
    due: f64,
    drawn: Painter,
}

/// One window's live items.
pub(crate) struct Lives {
    canvas: *mut sys::BKNode,
    scale: f32,
    list: Vec<Live>,
    /// A look no longer fit its room: the window draws everything again.
    stale: bool,
    /// Times a live item was repainted (tests).
    repaints: u64,
    native: Option<*mut sys::BKWindow>,
    clock: Option<*mut sys::BKNode>,
    epoch: std::time::Instant,
}

impl Lives {
    pub(crate) fn new() -> Rc<RefCell<Lives>> {
        Rc::new(RefCell::new(Lives {
            canvas: std::ptr::null_mut(),
            scale: 1.0,
            list: Vec::new(),
            stale: false,
            repaints: 0,
            native: None,
            clock: None,
            epoch: std::time::Instant::now(),
        }))
    }

    /// Wake `lives` through a hidden custom node under `root` (a native window's).
    ///
    /// # Safety
    /// `root` and `native` are live kit objects; `lives` outlives the node's
    /// callbacks ([`Lives::forget_node`] clears them).
    pub(crate) unsafe fn attach(lives: &Rc<RefCell<Lives>>, root: *mut sys::BKNode, native: *mut sys::BKWindow) {
        // SAFETY: as the caller promised.
        unsafe {
            let node = sys::BK_node_new(c"custom".as_ptr());
            if node.is_null() {
                return;
            }
            sys::BK_node_add(root, node, -1);
            sys::BK_geom_set_manager(node, sys::BK_GEOM_PLACE);
            sys::BK_geom_set(node, c"x".as_ptr(), -4.0);
            sys::BK_geom_set(node, c"y".as_ptr(), -4.0);
            sys::BK_geom_set(node, c"width".as_ptr(), 1.0);
            sys::BK_geom_set(node, c"height".as_ptr(), 1.0);
            let cls = sys::BKCustomClass { frame: Some(on_live_frame), ..Default::default() };
            sys::BK_custom_set(node, &cls, Rc::as_ptr(lives) as *mut c_void);
            let mut l = lives.borrow_mut();
            l.clock = Some(node);
            l.native = Some(native);
        }
    }

    pub(crate) fn forget_node(&mut self) {
        if let Some(node) = self.clock.take() {
            // SAFETY: the node is alive (nodes outlive their window); no callbacks after this.
            unsafe { sys::BK_custom_set(node, std::ptr::null(), std::ptr::null_mut()) };
        }
        self.native = None;
    }

    /// Seconds on the clock native frames run on.
    pub(crate) fn real_now(&self) -> f64 {
        self.epoch.elapsed().as_secs_f64()
    }

    pub(crate) fn is_native(&self) -> bool {
        self.native.is_some()
    }

    /// Follow the live items of the painter just flushed to `canvas`.
    pub(crate) fn take(&mut self, p: &mut Painter, canvas: *mut sys::BKNode, scale: f32, now: f64, focused: bool) {
        self.canvas = canvas;
        self.scale = scale;
        self.stale = false;
        self.list = p.take_lives().into_iter().filter_map(|mark| {
            let ms = mark.moving.next_frame_ms(focused)?;
            let mut drawn = Painter::new();
            drawn.set_scale(scale);
            Some(Live { mark, due: now + f64::from(ms) / 1000.0, drawn })
        }).collect();
        self.arm(now);
    }

    /// Repaint what is due at `now`; true when something did.
    pub(crate) fn step(&mut self, now: f64, focused: bool) -> bool {
        if self.stale || self.canvas.is_null() {
            return false;
        }
        let (canvas, scale) = (self.canvas, self.scale);
        let mut any = false;
        for live in &mut self.list {
            if live.due > now + SLOP {
                continue;
            }
            live.drawn.repaint(&live.mark);
            if !live.drawn.put_over(canvas, scale, live.mark.first, live.mark.len) {
                self.stale = true;
            }
            self.repaints += 1;
            any = true;
            live.due = match live.mark.moving.next_frame_ms(focused) {
                Some(ms) => now + f64::from(ms.max(1)) / 1000.0,
                None => f64::INFINITY,
            };
        }
        self.list.retain(|l| l.due.is_finite());
        self.arm(now);
        any
    }

    pub(crate) fn stale(&self) -> bool {
        self.stale
    }

    pub(crate) fn repaints(&self) -> u64 {
        self.repaints
    }

    fn next_due(&self) -> Option<f64> {
        self.list.iter().map(|l| l.due).reduce(f64::min)
    }

    fn arm(&self, now: f64) {
        let (Some(node), Some(due)) = (self.clock, self.next_due()) else { return };
        let ms = ((due - now) * 1000.0).ceil().max(1.0) as i32;
        // SAFETY: a live custom node of this window.
        unsafe { sys::BK_custom_request_frame(node, ms) };
    }
}

unsafe extern "C" fn on_live_frame(data: *mut c_void, node: *mut sys::BKNode) {
    // SAFETY: `data` is the window's `Rc<RefCell<Lives>>`, alive while the callback is set.
    let lives = unsafe { &*(data as *const RefCell<Lives>) };
    let Ok(mut l) = lives.try_borrow_mut() else {
        // SAFETY: the node calling us.
        unsafe { sys::BK_custom_request_frame(node, 1) };
        return;
    };
    let now = l.real_now();
    let focused = l.native.is_none_or(|n| {
        // SAFETY: a live native window.
        unsafe { sys::BK_window_focused(n) != 0 }
    });
    l.step(now, focused);
    if l.stale
        && let Some(n) = l.native
    {
        // SAFETY: a live native window; on_timer sees the stale look and rebuilds.
        unsafe { sys::BK_window_timer(n, 1) };
    }
}

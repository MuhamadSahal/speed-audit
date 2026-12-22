//! Pure-Rust runtime for BYTE, the interactive 16x16 pixel speed pup.
//! Powered by `pet-logic-rs` and `core-rs` (`#![forbid(unsafe_code)]`).

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use core_rs::port::{compose_byte_sprite, step_pet_fall};
use js_sys::Math;
use pet_logic_rs::port::{
    clamp_pet_x, compute_follow_target, compute_held_pose, compute_shadow, pick_pet_line,
    step_arrival_drop, step_ball_projectile, step_hop_arc, step_pet_move,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    CanvasRenderingContext2d, Document, Element, Event, HtmlButtonElement, HtmlCanvasElement,
    HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    PointerEvent, Window,
};

use crate::sound::{FallSoundHandle, SoundEngine};

const LS_PET: &str = "speedfix:pet";
const LS_PETS: &str = "speedfix:pets";
const LS_HINT: &str = "speedfix:hint";

fn palette_color(ch: u8) -> Option<&'static str> {
    match ch {
        b'k' => Some("#1A0E08"),
        b'o' => Some("#FF6320"),
        b'd' => Some("#B83400"),
        b'w' => Some("#FFFFFF"),
        b'n' => Some("#090A0D"),
        b'c' => Some("#F2EFE9"),
        b'p' => Some("#FF8E96"),
        b'm' => Some("#00E599"),
        _ => None,
    }
}

fn read_ls(win: &Window, key: &str) -> Option<String> {
    win.local_storage()
        .ok()
        .flatten()?
        .get_item(key)
        .ok()
        .flatten()
}

fn write_ls(win: &Window, key: &str, val: &str) {
    if let Ok(Some(ls)) = win.local_storage() {
        let _ = ls.set_item(key, val);
    }
}

fn now_perf(win: &Window) -> f64 {
    win.performance().map(|p| p.now()).unwrap_or(0.0)
}

fn now_epoch() -> f64 {
    js_sys::Date::now()
}

fn win_w(win: &Window) -> f64 {
    win.inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0)
}

fn win_h(win: &Window) -> f64 {
    win.inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0)
}

struct PetState {
    window: Window,
    doc: Document,
    sound: SoundEngine,
    pet_el: HtmlElement,
    pet_btn: HtmlButtonElement,
    ctx2d: CanvasRenderingContext2d,
    bubble_el: HtmlElement,
    ball_el: Option<HtmlElement>,
    fx_el: HtmlElement,
    shadow_el: Option<HtmlElement>,

    reduce_motion: bool,
    fine_pointer: bool,
    hidden_by_user: bool,
    pet_count: u32,
    fetch_count: u32,

    state: &'static str,
    x: f64,
    target_x: f64,
    hop: f64,
    lift: f64,
    dangle: f64,
    facing: f64,
    side: f64,
    last_cursor_x: f64,
    last_input_ms: f64,
    last_play_offer_ms: f64,
    last_paypal_bubble_ms: f64,
    faq_spoke: bool,

    eyes: u8,  // 0 open, 1 blink, 2 happy
    mouth: u8, // 0 closed, 1 tongue
    tail: u8,  // 0 none, 1 A, 2 B
    legs: u8,  // 0 A, 1 B
    last_frame_key: String,

    move_running: bool,
    hop_gen: u32,
    fall_gen: u32,
    fall_sound: Option<FallSoundHandle>,
    ball_active: bool,
    ball_fetching: bool,
    ball_carrying: bool,
    ball_x: f64,
    ball_y: f64,
    ball_gen: u32,
    ball_expire_timer: Option<i32>,

    last_leg_swap_ms: f64,
    wag_until: f64,
    wag_timer: Option<i32>,
    blink_timer: Option<i32>,
    bubble_timer: Option<i32>,
    sleep_fx_timer: Option<i32>,
    snore_timer: Option<i32>,
    hover_timer: Option<i32>,
    hold_timer: Option<i32>,
    held_leg_timer: Option<i32>,
    held_fx_timer: Option<i32>,
    held_voice_timer: Option<i32>,
    held_fx_toggle: u32,

    is_pointer_down: bool,
    picked_up: bool,
    suppress_next_click: bool,
    pointer_id: Option<i32>,
    down_x: f64,
    down_y: f64,
    last_drag_x: f64,
    drag_vx: f64,
}

#[derive(Clone)]
pub struct BytePet {
    inner: Rc<RefCell<PetState>>,
}

impl BytePet {
    pub fn new(
        window: Window,
        doc: Document,
        sound: SoundEngine,
        reduce_motion: bool,
        fine_pointer: bool,
    ) -> Option<Self> {
        let pet_el = doc
            .get_element_by_id("pet")?
            .dyn_into::<HtmlElement>()
            .ok()?;
        let pet_btn = doc
            .get_element_by_id("pet-btn")?
            .dyn_into::<HtmlButtonElement>()
            .ok()?;
        let canvas = doc
            .get_element_by_id("pet-canvas")?
            .dyn_into::<HtmlCanvasElement>()
            .ok()?;
        let ctx2d = canvas
            .get_context("2d")
            .ok()
            .flatten()?
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        let bubble_el = doc
            .get_element_by_id("pet-bubble")?
            .dyn_into::<HtmlElement>()
            .ok()?;
        let ball_el = doc
            .get_element_by_id("pet-ball")
            .and_then(|e| e.dyn_into::<HtmlElement>().ok());
        let fx_el = doc
            .get_element_by_id("pet-fx")?
            .dyn_into::<HtmlElement>()
            .ok()?;
        let shadow_el = pet_el
            .query_selector(".pet-shadow")
            .ok()
            .flatten()
            .and_then(|e| e.dyn_into::<HtmlElement>().ok());

        let hidden_by_user = read_ls(&window, LS_PET).as_deref() == Some("off");
        let pet_count = read_ls(&window, LS_PETS)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);

        let pet = Self {
            inner: Rc::new(RefCell::new(PetState {
                window,
                doc,
                sound,
                pet_el,
                pet_btn,
                ctx2d,
                bubble_el,
                ball_el,
                fx_el,
                shadow_el,
                reduce_motion,
                fine_pointer,
                hidden_by_user,
                pet_count,
                fetch_count: 0,
                state: "hidden",
                x: 24.0,
                target_x: 24.0,
                hop: 0.0,
                lift: 0.0,
                dangle: 0.0,
                facing: 0.0,
                side: 1.0,
                last_cursor_x: 220.0,
                last_input_ms: now_epoch(),
                last_play_offer_ms: 0.0,
                last_paypal_bubble_ms: 0.0,
                faq_spoke: false,
                eyes: 0,
                mouth: 0,
                tail: 0,
                legs: 0,
                last_frame_key: String::new(),
                move_running: false,
                hop_gen: 0,
                fall_gen: 0,
                fall_sound: None,
                ball_active: false,
                ball_fetching: false,
                ball_carrying: false,
                ball_x: 0.0,
                ball_y: 0.0,
                ball_gen: 0,
                ball_expire_timer: None,
                last_leg_swap_ms: 0.0,
                wag_until: 0.0,
                wag_timer: None,
                blink_timer: None,
                bubble_timer: None,
                sleep_fx_timer: None,
                snore_timer: None,
                hover_timer: None,
                hold_timer: None,
                held_leg_timer: None,
                held_fx_timer: None,
                held_voice_timer: None,
                held_fx_toggle: 0,
                is_pointer_down: false,
                picked_up: false,
                suppress_next_click: false,
                pointer_id: None,
                down_x: 0.0,
                down_y: 0.0,
                last_drag_x: 0.0,
                drag_vx: 0.0,
            })),
        };
        pet.install_listeners();
        pet.schedule_arrival();
        Some(pet)
    }

    fn pet_width(st: &PetState) -> f64 {
        if win_w(&st.window) <= 640.0 {
            48.0
        } else {
            64.0
        }
    }

    fn draw_state(st: &mut PetState) {
        let key = format!("{}|{}|{}|{}", st.eyes, st.mouth, st.tail, st.legs);
        if key == st.last_frame_key {
            return;
        }
        st.last_frame_key = key;
        st.ctx2d.clear_rect(0.0, 0.0, 16.0, 16.0);
        if let Ok(flat) = compose_byte_sprite(
            f64::from(st.eyes),
            f64::from(st.mouth),
            f64::from(st.tail),
            f64::from(st.legs),
        ) {
            let bytes = flat.as_bytes();
            for y in 0..16usize {
                for x in 0..16usize {
                    if let Some(&ch) = bytes.get(y * 16 + x)
                        && let Some(color) = palette_color(ch)
                    {
                        st.ctx2d.set_fill_style_str(color);
                        st.ctx2d.fill_rect(x as f64, y as f64, 1.0, 1.0);
                    }
                }
            }
        }
    }

    fn set_state(st: &mut PetState, next: &'static str) {
        st.state = next;
        let _ = st.pet_el.set_attribute("data-state", next);
        let _ = st
            .pet_el
            .set_attribute("data-visible", if next == "hidden" { "false" } else { "true" });
    }

    fn apply_transform(st: &PetState) {
        let total_lift = st.hop + st.lift;
        let _ = st
            .pet_el
            .style()
            .set_property("transform", &format!("translate3d({:.1}px, 0, 0)", st.x));
        let _ = st
            .pet_el
            .style()
            .set_property("--lift", &format!("{total_lift:.1}px"));
        let _ = st
            .pet_el
            .set_attribute("data-lift", &format!("{}", total_lift.round() as i64));
        let _ = st
            .pet_btn
            .style()
            .set_property("--hop", &format!("{:.1}px", -total_lift));
        let _ = st
            .pet_btn
            .style()
            .set_property("--flip", &format!("{}deg", st.facing as i64));
        let _ = st
            .pet_btn
            .style()
            .set_property("--dangle", &format!("{:.1}deg", st.dangle));

        if let Some(sh) = &st.shadow_el
            && let Ok(res) = compute_shadow(total_lift)
            && res.len() >= 2
        {
            let _ = sh
                .style()
                .set_property("transform", &format!("scaleX({:.2})", res[0]));
            let _ = sh
                .style()
                .set_property("opacity", &format!("{:.2}", res[1]));
        }

        if st.ball_carrying
            && let Some(ball) = &st.ball_el
        {
            let pw = Self::pet_width(st);
            let mx = if st.facing == 180.0 {
                st.x + 6.0
            } else {
                st.x + pw - 18.0
            };
            let _ = ball
                .style()
                .set_property("transform", &format!("translate3d({mx:.1}px, -22px, 0)"));
        }

        let pw = Self::pet_width(st);
        let below = win_h(&st.window) - total_lift - pw < 86.0;
        let _ = st.bubble_el.class_list().toggle_with_force("is-below", below);
    }

    fn show_bubble(&self, text: &str, ms: i32) {
        let (win, bubble_el, old_timer) = {
            let st = self.inner.borrow();
            if st.state == "hidden" {
                return;
            }
            st.bubble_el.set_text_content(Some(text));
            let _ = st.bubble_el.class_list().add_1("is-show");
            let right = st.x > win_w(&st.window) - 190.0;
            let _ = st.bubble_el.class_list().toggle_with_force("is-right", right);
            let pw = Self::pet_width(&st);
            let below = win_h(&st.window) - (st.hop + st.lift) - pw < 86.0;
            let _ = st.bubble_el.class_list().toggle_with_force("is-below", below);
            (st.window.clone(), st.bubble_el.clone(), st.bubble_timer)
        };
        if let Some(id) = old_timer {
            win.clear_timeout_with_handle(id);
        }
        let cb = Closure::<dyn FnMut()>::new(move || {
            let _ = bubble_el.class_list().remove_1("is-show");
        });
        if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            ms,
        ) {
            self.inner.borrow_mut().bubble_timer = Some(id);
        }
        cb.forget();
    }

    fn spawn_particle(&self, ch: &str, kind: &str, custom_xy: Option<(f64, f64)>) {
        let (win, doc, fx_el, px, py, dx) = {
            let st = self.inner.borrow();
            if st.state == "hidden" || st.reduce_motion {
                return;
            }
            let pw = Self::pet_width(&st);
            let (px, py) = custom_xy.unwrap_or_else(|| {
                (
                    st.x + pw * (0.25 + Math::random() * 0.5),
                    win_h(&st.window) - pw - 18.0 - (st.hop + st.lift),
                )
            });
            let dx = if kind == "dust" {
                let sign = if px < st.x + pw / 2.0 { -1.0 } else { 1.0 };
                sign * (14.0 + Math::random() * 26.0)
            } else {
                (Math::random() - 0.5) * 32.0
            };
            (st.window.clone(), st.doc.clone(), st.fx_el.clone(), px, py, dx)
        };
        if let Ok(el) = doc.create_element("span")
            && let Ok(span) = el.dyn_into::<HtmlElement>()
        {
            span.set_class_name(&format!("pet-particle is-{kind}"));
            span.set_text_content(Some(ch));
            let _ = span.style().set_property("left", &format!("{px:.1}px"));
            let _ = span.style().set_property("top", &format!("{py:.1}px"));
            let _ = span.style().set_property("--dx", &format!("{dx:.1}px"));
            let _ = fx_el.append_child(&span);
            let span_rm = span.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                span_rm.remove();
            });
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1050,
            );
            cb.forget();
        }
    }

    fn pulse_class(&self, cls: &'static str, ms: i32) {
        let (win, btn, reduce) = {
            let st = self.inner.borrow();
            (st.window.clone(), st.pet_btn.clone(), st.reduce_motion)
        };
        if reduce {
            return;
        }
        let _ = btn.class_list().remove_1(cls);
        let _ = btn.offset_width();
        let _ = btn.class_list().add_1(cls);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let _ = btn.class_list().remove_1(cls);
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            ms,
        );
        cb.forget();
    }

    fn do_hop(&self, height: f64, dur: f64, on_land: Option<Box<dyn FnOnce()>>) {
        let (win, reduce, cur_gen) = {
            let mut st = self.inner.borrow_mut();
            st.hop_gen = st.hop_gen.wrapping_add(1);
            (st.window.clone(), st.reduce_motion, st.hop_gen)
        };
        if reduce {
            if let Some(cb) = on_land {
                cb();
            }
            return;
        }
        self.pulse_class("is-stretch", 120);
        let t0 = now_perf(&win);
        let on_land_cell = Rc::new(RefCell::new(on_land));
        let pet = self.clone();
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        *g.borrow_mut() = Some(Closure::new(move || {
            let elapsed = now_perf(&pet.inner.borrow().window) - t0;
            let (done, win_c) = {
                let mut st = pet.inner.borrow_mut();
                if st.hop_gen != cur_gen || st.state == "hidden" || st.state == "held" {
                    return;
                }
                if let Ok(res) = step_hop_arc(elapsed, dur, height)
                    && res.len() >= 2
                {
                    st.hop = res[0];
                    Self::apply_transform(&st);
                    (res[1] == 1.0, st.window.clone())
                } else {
                    (true, st.window.clone())
                }
            };
            if done {
                pet.pulse_class("is-squash", 160);
                if let Some(cb) = on_land_cell.borrow_mut().take() {
                    cb();
                }
            } else if let Some(cb) = f.borrow().as_ref() {
                let _ = win_c.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));
        if let Some(cb) = g.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    fn start_wag(&self, ms: f64) {
        let (win, already) = {
            let mut st = self.inner.borrow_mut();
            if st.reduce_motion {
                return;
            }
            st.wag_until = st.wag_until.max(now_epoch() + ms);
            (st.window.clone(), st.wag_timer.is_some())
        };
        if already {
            return;
        }
        let pet = self.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = pet.inner.borrow_mut();
            if st.doc.hidden()
                || st.state == "sleep"
                || st.state == "hidden"
                || now_epoch() > st.wag_until
            {
                if let Some(id) = st.wag_timer.take() {
                    st.window.clear_interval_with_handle(id);
                }
                st.tail = 0;
                Self::draw_state(&mut st);
                return;
            }
            st.tail = if st.tail == 1 { 2 } else { 1 };
            Self::draw_state(&mut st);
        });
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            180,
        ) {
            self.inner.borrow_mut().wag_timer = Some(id);
        }
        cb.forget();
    }

    fn schedule_blink(&self) {
        let (win, old) = {
            let st = self.inner.borrow();
            if st.doc.hidden() || st.state == "hidden" {
                return;
            }
            (st.window.clone(), st.blink_timer)
        };
        if let Some(id) = old {
            win.clear_timeout_with_handle(id);
        }
        let delay = (2800.0 + Math::random() * 3200.0) as i32;
        let pet = self.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let win_inner = {
                let mut st = pet.inner.borrow_mut();
                if st.state != "sleep" && st.state != "happy" && st.state != "hidden" {
                    st.eyes = 1;
                    Self::draw_state(&mut st);
                }
                st.window.clone()
            };
            let pet2 = pet.clone();
            let reopen = Closure::<dyn FnMut()>::new(move || {
                let mut st = pet2.inner.borrow_mut();
                if st.state != "sleep" && st.state != "happy" {
                    st.eyes = 0;
                    Self::draw_state(&mut st);
                }
            });
            let _ = win_inner.set_timeout_with_callback_and_timeout_and_arguments_0(
                reopen.as_ref().unchecked_ref(),
                120,
            );
            reopen.forget();
            pet.schedule_blink();
        });
        if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            delay,
        ) {
            self.inner.borrow_mut().blink_timer = Some(id);
        }
        cb.forget();
    }

    fn stop_sleep_fx(st: &mut PetState) {
        if let Some(id) = st.sleep_fx_timer.take() {
            st.window.clear_interval_with_handle(id);
        }
        if let Some(id) = st.snore_timer.take() {
            st.window.clear_interval_with_handle(id);
        }
    }

    fn clear_held_timers(st: &mut PetState) {
        if let Some(id) = st.hold_timer.take() {
            st.window.clear_timeout_with_handle(id);
        }
        if let Some(id) = st.held_leg_timer.take() {
            st.window.clear_interval_with_handle(id);
        }
        if let Some(id) = st.held_fx_timer.take() {
            st.window.clear_interval_with_handle(id);
        }
        if let Some(id) = st.held_voice_timer.take() {
            st.window.clear_interval_with_handle(id);
        }
    }

    fn enter_sleep(&self) {
        let (win, reduce) = {
            let mut st = self.inner.borrow_mut();
            if st.state == "hidden" || st.state == "sleep" || st.ball_fetching {
                return;
            }
            Self::stop_sleep_fx(&mut st);
            Self::set_state(&mut st, "sleep");
            st.eyes = 1;
            st.mouth = 0;
            st.tail = 0;
            st.legs = 0;
            Self::draw_state(&mut st);
            (st.window.clone(), st.reduce_motion)
        };
        if reduce {
            return;
        }
        let pet_z = self.clone();
        let z_cb = Closure::<dyn FnMut()>::new(move || {
            let ok = {
                let st = pet_z.inner.borrow();
                !st.doc.hidden() && st.state == "sleep"
            };
            if ok {
                pet_z.spawn_particle("z", "z", None);
            }
        });
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            z_cb.as_ref().unchecked_ref(),
            1600,
        ) {
            self.inner.borrow_mut().sleep_fx_timer = Some(id);
        }
        z_cb.forget();

        let pet_s = self.clone();
        let s_cb = Closure::<dyn FnMut()>::new(move || {
            let sound = {
                let st = pet_s.inner.borrow();
                if !st.doc.hidden() && st.state == "sleep" {
                    Some(st.sound.clone())
                } else {
                    None
                }
            };
            if let Some(s) = sound {
                s.pet_snore();
            }
        });
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            s_cb.as_ref().unchecked_ref(),
            3600,
        ) {
            self.inner.borrow_mut().snore_timer = Some(id);
        }
        s_cb.forget();
    }

    fn wake_up(&self, quiet: bool) {
        let (was_sleep, sound) = {
            let mut st = self.inner.borrow_mut();
            if st.state != "sleep" && st.state != "sit" {
                return;
            }
            let ws = st.state == "sleep";
            Self::stop_sleep_fx(&mut st);
            Self::set_state(&mut st, "idle");
            st.eyes = 0;
            Self::draw_state(&mut st);
            (ws, st.sound.clone())
        };
        if was_sleep {
            self.pulse_class("is-stretch", 300);
            if !quiet {
                sound.pet_yip(0.9, 0.0);
            }
            self.start_wag(900.0);
        }
    }

    fn ensure_move_loop(&self) {
        let win = {
            let mut st = self.inner.borrow_mut();
            if st.reduce_motion || st.move_running || st.state == "hidden" {
                return;
            }
            st.move_running = true;
            st.window.clone()
        };
        let pet = self.clone();
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        *g.borrow_mut() = Some(Closure::new(move || {
            let outcome = {
                let mut st = pet.inner.borrow_mut();
                if st.doc.hidden() || st.state == "hidden" || st.state == "held" {
                    st.move_running = false;
                    return;
                }
                let Ok(res) = step_pet_move(st.x, st.target_x, st.ball_fetching) else {
                    st.move_running = false;
                    return;
                };
                if res[2] == 1.0 {
                    st.x = res[0];
                    st.hop = 0.0;
                    st.legs = 0;
                    Self::draw_state(&mut st);
                    Self::apply_transform(&st);
                    if st.ball_fetching && !st.ball_carrying {
                        st.ball_carrying = true;
                        Self::set_state(&mut st, "fetch");
                        let pw = Self::pet_width(&st);
                        let iw = win_w(&st.window);
                        st.target_x = clamp_pet_x(st.last_cursor_x - st.side * 64.0, iw, pw)
                            .unwrap_or(st.x);
                        Some((st.window.clone(), 0))
                    } else if st.ball_fetching && st.ball_carrying {
                        st.ball_fetching = false;
                        st.ball_carrying = false;
                        if let Some(ball) = &st.ball_el {
                            ball.set_hidden(true);
                        }
                        st.ball_active = false;
                        st.fetch_count = st.fetch_count.wrapping_add(1);
                        let fc = st.fetch_count;
                        Self::set_state(&mut st, "happy");
                        st.eyes = 2;
                        st.mouth = 1;
                        Self::draw_state(&mut st);
                        let snd = st.sound.clone();
                        drop(st);
                        pet.start_wag(1600.0);
                        snd.pet_happy();
                        pet.do_hop(16.0, 300.0, None);
                        pet.spawn_particle("\u{2665}", "heart", None);
                        if let Ok(line) = pick_pet_line(5.0, f64::from(fc)) {
                            pet.show_bubble(&line, 2600);
                        }
                        let pet_r = pet.clone();
                        let win_r = pet.inner.borrow().window.clone();
                        let rcb = Closure::<dyn FnMut()>::new(move || {
                            let mut st = pet_r.inner.borrow_mut();
                            if st.state == "happy" {
                                Self::set_state(&mut st, "idle");
                                st.eyes = 0;
                                st.mouth = 0;
                                Self::draw_state(&mut st);
                            }
                        });
                        let _ = win_r.set_timeout_with_callback_and_timeout_and_arguments_0(
                            rcb.as_ref().unchecked_ref(),
                            1800,
                        );
                        rcb.forget();
                        pet.inner.borrow_mut().move_running = false;
                        return;
                    } else {
                        if st.state == "walk" || st.state == "run" {
                            Self::set_state(&mut st, "idle");
                        }
                        st.move_running = false;
                        return;
                    }
                } else {
                    st.x = res[0];
                    st.facing = res[1];
                    let running = res[3] == 1.0;
                    let next_state = if running {
                        if st.ball_fetching { "fetch" } else { "run" }
                    } else {
                        "walk"
                    };
                    Self::set_state(&mut st, next_state);
                    let now = now_perf(&st.window);
                    let interval = if running { 110.0 } else { 160.0 };
                    let mut stepped = false;
                    if now - st.last_leg_swap_ms >= interval {
                        st.last_leg_swap_ms = now;
                        st.legs = if st.legs == 0 { 1 } else { 0 };
                        if running {
                            st.hop = if st.legs == 1 { 3.0 } else { 0.0 };
                        }
                        Self::draw_state(&mut st);
                        stepped = true;
                    }
                    Self::apply_transform(&st);
                    let snd_opt = if stepped { Some(st.sound.clone()) } else { None };
                    if let Some(s) = snd_opt {
                        s.pet_step();
                    }
                    Some((st.window.clone(), 1))
                }
            };
            if let Some((w, _)) = outcome
                && let Some(cb) = f.borrow().as_ref()
            {
                let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));
        if let Some(cb) = g.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    fn hide_ball(st: &mut PetState) {
        st.ball_active = false;
        st.ball_carrying = false;
        st.ball_fetching = false;
        st.ball_gen = st.ball_gen.wrapping_add(1);
        if let Some(id) = st.ball_expire_timer.take() {
            st.window.clear_timeout_with_handle(id);
        }
        if let Some(ball) = &st.ball_el {
            ball.set_hidden(true);
        }
    }

    fn offer_play(&self, force: bool) {
        let (win, sound, old_exp) = {
            let mut st = self.inner.borrow_mut();
            if st.ball_el.is_none() || st.state == "hidden" || st.ball_fetching {
                return;
            }
            if !force
                && (st.state != "idle" || now_epoch() - st.last_play_offer_ms < 40_000.0)
            {
                return;
            }
            st.last_play_offer_ms = now_epoch();
            st.ball_active = true;
            st.ball_carrying = false;
            let iw = win_w(&st.window);
            let pw = Self::pet_width(&st);
            let off = if st.x > iw / 2.0 { -32.0 } else { pw + 18.0 };
            st.ball_x = clamp_pet_x(st.x + off, iw, pw).unwrap_or(st.x);
            st.ball_y = 0.0;
            if let Some(ball) = &st.ball_el {
                ball.set_hidden(false);
                let _ = ball.style().set_property(
                    "transform",
                    &format!("translate3d({:.1}px, 0px, 0)", st.ball_x),
                );
            }
            (st.window.clone(), st.sound.clone(), st.ball_expire_timer)
        };
        if let Some(id) = old_exp {
            win.clear_timeout_with_handle(id);
        }
        self.pulse_class("is-bow", 600);
        self.start_wag(1600.0);
        sound.pet_pant(3, 0.0);
        self.show_bubble("throw it? \u{1f3be}", 3600);
        let pet = self.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = pet.inner.borrow_mut();
            if st.ball_active && !st.ball_fetching {
                Self::hide_ball(&mut st);
            }
        });
        if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            15_000,
        ) {
            self.inner.borrow_mut().ball_expire_timer = Some(id);
        }
        cb.forget();
    }

    fn throw_ball(&self) {
        let (win, sound, cur_gen, vx_init) = {
            let mut st = self.inner.borrow_mut();
            if st.ball_el.is_none() || !st.ball_active || st.ball_fetching {
                return;
            }
            if let Some(id) = st.ball_expire_timer.take() {
                st.window.clear_timeout_with_handle(id);
            }
            st.ball_fetching = true;
            st.ball_carrying = false;
            st.ball_gen = st.ball_gen.wrapping_add(1);
            Self::set_state(&mut st, "fetch");
            let iw = win_w(&st.window);
            let pw = Self::pet_width(&st);
            let dir = if st.ball_x < iw / 2.0 { 1.0 } else { -1.0 };
            let min_dist = 280.0_f64.min((iw - 100.0).max(120.0));
            let dest_x = clamp_pet_x(
                st.ball_x + dir * (min_dist + Math::random() * 180.0),
                iw,
                pw,
            )
            .unwrap_or(st.ball_x);
            let mut vx = ((dest_x - st.ball_x) / 48.0).clamp(-9.0, 9.0);
            if vx.abs() < 4.0 {
                vx = dir * 6.5;
            }
            (st.window.clone(), st.sound.clone(), st.ball_gen, vx)
        };
        self.show_bubble("got it!!", 1800);
        sound.pet_pant(3, 0.0);

        let vx = Rc::new(RefCell::new(vx_init));
        let vy = Rc::new(RefCell::new(-11.0_f64));
        let bounces = Rc::new(RefCell::new(0.0_f64));
        let pet = self.clone();
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        *g.borrow_mut() = Some(Closure::new(move || {
            let step = {
                let mut st = pet.inner.borrow_mut();
                if st.ball_gen != cur_gen || st.doc.hidden() || st.state == "hidden" {
                    Self::hide_ball(&mut st);
                    return;
                }
                let iw = win_w(&st.window);
                let Ok(res) = step_ball_projectile(
                    st.ball_x,
                    st.ball_y,
                    *vx.borrow(),
                    *vy.borrow(),
                    *bounces.borrow(),
                    iw,
                    0.55,
                ) else {
                    return;
                };
                st.ball_x = res[0];
                st.ball_y = res[1];
                *vx.borrow_mut() = res[2];
                *vy.borrow_mut() = res[3];
                *bounces.borrow_mut() = res[4];
                if let Some(ball) = &st.ball_el {
                    let _ = ball.style().set_property(
                        "transform",
                        &format!("translate3d({:.1}px, {:.1}px, 0)", st.ball_x, st.ball_y),
                    );
                }
                if res[5] == 1.0 {
                    st.sound.pet_boing();
                }
                if res[6] == 1.0 {
                    let pw = Self::pet_width(&st);
                    st.target_x = clamp_pet_x(st.ball_x - pw / 2.0, iw, pw).unwrap_or(st.x);
                    None
                } else {
                    Some(st.window.clone())
                }
            };
            if let Some(w) = step {
                if let Some(cb) = f.borrow().as_ref() {
                    let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            } else {
                pet.ensure_move_loop();
            }
        }));
        if let Some(cb) = g.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    fn start_pickup(&self, cx: f64, cy: f64) {
        let (win, sound, pw, line_opt) = {
            let mut st = self.inner.borrow_mut();
            if st.state == "hidden" {
                return;
            }
            if !st.sound.is_on() {
                st.sound.enable();
            }
            st.picked_up = true;
            st.last_input_ms = now_epoch();
            if let Some(id) = st.hover_timer.take() {
                st.window.clear_timeout_with_handle(id);
            }
            st.move_running = false;
            st.hop_gen = st.hop_gen.wrapping_add(1);
            st.fall_gen = st.fall_gen.wrapping_add(1);
            if let Some(mut fs) = st.fall_sound.take() {
                fs.stop();
            }
            Self::stop_sleep_fx(&mut st);
            Self::hide_ball(&mut st);
            Self::set_state(&mut st, "held");
            let _ = st.pet_btn.class_list().remove_7(
                "is-falling",
                "is-splat",
                "is-squash",
                "is-stretch",
                "is-bow",
                "is-wiggle",
                "is-tilt",
            );
            let _ = st.pet_btn.class_list().add_1("is-held");
            st.eyes = 2;
            st.mouth = 1;
            st.tail = 1;
            Self::draw_state(&mut st);
            let pw = Self::pet_width(&st);
            let iw = win_w(&st.window);
            let ih = win_h(&st.window);
            st.x = clamp_pet_x(cx - pw / 2.0, iw, pw).unwrap_or(st.x);
            st.lift = if st.reduce_motion {
                0.0
            } else {
                let max_lift = (ih - pw - 24.0).max(36.0);
                (ih - 12.0 - pw / 2.0 - cy).clamp(36.0, max_lift)
            };
            st.hop = 0.0;
            st.dangle = 0.0;
            Self::apply_transform(&st);
            let idx = (Math::random() * 5.0).floor();
            (
                st.window.clone(),
                st.sound.clone(),
                pw,
                pick_pet_line(1.0, idx).ok(),
            )
        };
        let _ = pw;
        sound.pet_pickup();
        if let Some(line) = line_opt {
            self.show_bubble(&line, 2800);
        }
        self.spawn_particle("\u{2665}", "heart", None);
        {
            let p1 = self.clone();
            let c1 = Closure::<dyn FnMut()>::new(move || p1.spawn_particle("\u{266a}", "note", None));
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                c1.as_ref().unchecked_ref(),
                90,
            );
            c1.forget();
            let p2 = self.clone();
            let c2 = Closure::<dyn FnMut()>::new(move || p2.spawn_particle("\u{2726}", "sparkle", None));
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                c2.as_ref().unchecked_ref(),
                180,
            );
            c2.forget();
        }
        // Dangling legs timer
        let pl = self.clone();
        let lcb = Closure::<dyn FnMut()>::new(move || {
            let mut st = pl.inner.borrow_mut();
            if st.state != "held" {
                return;
            }
            st.legs = if st.legs == 0 { 1 } else { 0 };
            st.tail = if st.tail == 1 { 2 } else { 1 };
            Self::draw_state(&mut st);
        });
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            lcb.as_ref().unchecked_ref(),
            95,
        ) {
            self.inner.borrow_mut().held_leg_timer = Some(id);
        }
        lcb.forget();

        // Floating happy particles while held
        let pf = self.clone();
        let fcb = Closure::<dyn FnMut()>::new(move || {
            let pick = {
                let mut st = pf.inner.borrow_mut();
                if st.state != "held" || st.doc.hidden() {
                    return;
                }
                let k = st.held_fx_toggle % 3;
                st.held_fx_toggle = st.held_fx_toggle.wrapping_add(1);
                k
            };
            match pick {
                0 => pf.spawn_particle("\u{2665}", "heart", None),
                1 => pf.spawn_particle("\u{266a}", "note", None),
                _ => pf.spawn_particle("\u{2726}", "sparkle", None),
            }
        });
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            fcb.as_ref().unchecked_ref(),
            460,
        ) {
            self.inner.borrow_mut().held_fx_timer = Some(id);
        }
        fcb.forget();

        // Joyful noises while held
        let pv = self.clone();
        let vcb = Closure::<dyn FnMut()>::new(move || {
            let snd = {
                let st = pv.inner.borrow();
                if st.state != "held" || st.doc.hidden() {
                    return;
                }
                st.sound.clone()
            };
            if Math::random() < 0.5 {
                snd.pet_pant(2, 0.0);
            } else {
                snd.pet_yip(1.22, 0.0);
            }
        });
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            vcb.as_ref().unchecked_ref(),
            1900,
        ) {
            self.inner.borrow_mut().held_voice_timer = Some(id);
        }
        vcb.forget();
    }

    fn handle_ground_hit(&self, impact: f64) {
        let (win, sound, center, foot_y) = {
            let mut st = self.inner.borrow_mut();
            if let Some(mut fs) = st.fall_sound.take() {
                fs.stop();
            }
            Self::set_state(&mut st, "land");
            st.eyes = 1;
            st.mouth = 0;
            st.legs = 0;
            Self::draw_state(&mut st);
            Self::apply_transform(&st);
            let pw = Self::pet_width(&st);
            (
                st.window.clone(),
                st.sound.clone(),
                st.x + pw / 2.0,
                win_h(&st.window) - 16.0,
            )
        };
        sound.pet_thud(impact);
        self.pulse_class("is-splat", 420);
        for i in 0..6 {
            let sign = if i % 2 == 0 { -1.0 } else { 1.0 };
            let off = sign * (10.0 + Math::random() * 18.0);
            self.spawn_particle(
                if i % 2 == 0 { "\u{2022}" } else { "\u{25aa}" },
                "dust",
                Some((center + off, foot_y)),
            );
        }
        if impact > 0.55 {
            let pet_b = self.clone();
            let bcb = Closure::<dyn FnMut()>::new(move || {
                if pet_b.inner.borrow().state == "land" {
                    pet_b.do_hop((impact * 18.0).round(), 210.0, None);
                }
            });
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                bcb.as_ref().unchecked_ref(),
                130,
            );
            bcb.forget();
        }
        let pet_rec = self.clone();
        let rcb = Closure::<dyn FnMut()>::new(move || {
            let line = {
                let mut st = pet_rec.inner.borrow_mut();
                if st.state != "land" {
                    return;
                }
                st.eyes = 2;
                Self::draw_state(&mut st);
                pick_pet_line(3.0, (Math::random() * 4.0).floor()).ok()
            };
            pet_rec.start_wag(1200.0);
            if let Some(l) = line {
                pet_rec.show_bubble(&l, 2400);
            }
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            rcb.as_ref().unchecked_ref(),
            320,
        );
        rcb.forget();

        let pet_end = self.clone();
        let ecb = Closure::<dyn FnMut()>::new(move || {
            let mut st = pet_end.inner.borrow_mut();
            if st.state == "land" {
                Self::set_state(&mut st, "idle");
                st.eyes = 0;
                st.mouth = 0;
                Self::draw_state(&mut st);
            }
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            ecb.as_ref().unchecked_ref(),
            1300,
        );
        ecb.forget();
    }

    fn release_drop(&self) {
        let (win, reduce, lift_now, vx_init, cur_gen, sound) = {
            let mut st = self.inner.borrow_mut();
            Self::clear_held_timers(&mut st);
            let _ = st.pet_btn.class_list().remove_1("is-held");
            st.dangle = 0.0;
            st.fall_gen = st.fall_gen.wrapping_add(1);
            (
                st.window.clone(),
                st.reduce_motion,
                st.lift,
                (st.drag_vx * 0.45).clamp(-9.0, 9.0),
                st.fall_gen,
                st.sound.clone(),
            )
        };
        if reduce || lift_now <= 2.0 {
            {
                let mut st = self.inner.borrow_mut();
                st.lift = 0.0;
                st.hop = 0.0;
                Self::set_state(&mut st, "idle");
                st.eyes = 0;
                st.mouth = 0;
                st.legs = 0;
                st.tail = 0;
                Self::draw_state(&mut st);
                Self::apply_transform(&st);
            }
            sound.pet_thud(0.5);
            self.show_bubble("safe landing! \u{2665}", 2400);
            return;
        }
        {
            let mut st = self.inner.borrow_mut();
            Self::set_state(&mut st, "fall");
            let _ = st.pet_btn.class_list().add_1("is-falling");
            st.eyes = 0;
            st.mouth = 1;
            Self::draw_state(&mut st);
            st.fall_sound = st.sound.pet_fall();
        }
        if let Ok(line) = pick_pet_line(2.0, (Math::random() * 3.0).floor()) {
            self.show_bubble(&line, 1600);
        }

        let vy = Rc::new(RefCell::new(0.0_f64));
        let vx = Rc::new(RefCell::new(vx_init));
        let last_flail = Rc::new(RefCell::new(now_perf(&win)));
        let pet = self.clone();
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        *g.borrow_mut() = Some(Closure::new(move || {
            let outcome = {
                let mut st = pet.inner.borrow_mut();
                if st.fall_gen != cur_gen {
                    return;
                }
                if st.doc.hidden() || st.state == "hidden" {
                    if let Some(mut fs) = st.fall_sound.take() {
                        fs.stop();
                    }
                    let _ = st.pet_btn.class_list().remove_1("is-falling");
                    st.lift = 0.0;
                    st.dangle = 0.0;
                    if st.state != "hidden" {
                        Self::set_state(&mut st, "idle");
                    }
                    Self::apply_transform(&st);
                    return;
                }
                let pw = Self::pet_width(&st);
                let max_x = (win_w(&st.window) - pw - 8.0).max(8.0);
                let Ok(res) = step_pet_fall(st.lift, *vy.borrow(), st.x, *vx.borrow(), 8.0, max_x, 0.85)
                else {
                    return;
                };
                st.lift = res[0];
                *vy.borrow_mut() = res[1];
                st.x = res[2];
                *vx.borrow_mut() = res[3];
                st.dangle = res[4];
                let now = now_perf(&st.window);
                if now - *last_flail.borrow() >= 75.0 {
                    *last_flail.borrow_mut() = now;
                    st.legs = if st.legs == 0 { 1 } else { 0 };
                    Self::draw_state(&mut st);
                }
                if res[5] == 1.0 {
                    st.lift = 0.0;
                    st.dangle = 0.0;
                    let _ = st.pet_btn.class_list().remove_1("is-falling");
                    Err(res[6])
                } else {
                    Self::apply_transform(&st);
                    Ok(st.window.clone())
                }
            };
            match outcome {
                Err(impact) => pet.handle_ground_hit(impact),
                Ok(w) => {
                    if let Some(cb) = f.borrow().as_ref() {
                        let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                }
            }
        }));
        if let Some(cb) = g.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn handle_pet_click(&self) {
        let (count, sound, win, line_opt) = {
            let mut st = self.inner.borrow_mut();
            if st.suppress_next_click {
                st.suppress_next_click = false;
                return;
            }
            if st.state == "held" || st.state == "fall" || st.state == "land" {
                return;
            }
            if !st.sound.is_on() {
                st.sound.enable();
            }
            st.last_input_ms = now_epoch();
            if st.state == "sleep" || st.state == "sit" {
                Self::stop_sleep_fx(&mut st);
            }
            Self::set_state(&mut st, "happy");
            st.eyes = 2;
            st.mouth = 1;
            Self::draw_state(&mut st);
            st.pet_count = st.pet_count.wrapping_add(1);
            write_ls(&st.window, LS_PETS, &st.pet_count.to_string());
            let line = if st.pet_count.is_multiple_of(10) {
                pick_pet_line(4.0, f64::from(st.pet_count)).ok()
            } else {
                pick_pet_line(0.0, (Math::random() * 6.0).floor()).ok()
            };
            (st.pet_count, st.sound.clone(), st.window.clone(), line)
        };
        self.start_wag(1600.0);
        self.do_hop(18.0, 320.0, None);
        for i in 0..3 {
            let ph = self.clone();
            let hcb = Closure::<dyn FnMut()>::new(move || ph.spawn_particle("\u{2665}", "heart", None));
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                hcb.as_ref().unchecked_ref(),
                i * 110,
            );
            hcb.forget();
        }
        if count.is_multiple_of(10) {
            sound.pet_bark();
            self.pulse_class("is-spin", 520);
        } else {
            sound.pet_happy();
        }
        if let Some(l) = line_opt {
            self.show_bubble(&l, 2600);
        }
        let pr = self.clone();
        let rcb = Closure::<dyn FnMut()>::new(move || {
            let mut st = pr.inner.borrow_mut();
            if st.state == "happy" {
                Self::set_state(&mut st, "idle");
                st.eyes = 0;
                st.mouth = 0;
                Self::draw_state(&mut st);
            }
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            rcb.as_ref().unchecked_ref(),
            1500,
        );
        rcb.forget();
    }

    fn arrive(&self) {
        let (win, reduce, hidden, sound_on) = {
            let mut st = self.inner.borrow_mut();
            if st.hidden_by_user {
                Self::set_state(&mut st, "hidden");
                return;
            }
            (st.window.clone(), st.reduce_motion, st.hidden_by_user, st.sound.is_on())
        };
        let _ = hidden;
        if reduce {
            let show_hint = {
                let mut st = self.inner.borrow_mut();
                let pw = Self::pet_width(&st);
                st.x = (win_w(&st.window) - pw - 18.0).max(12.0);
                st.target_x = st.x;
                Self::set_state(&mut st, "idle");
                Self::draw_state(&mut st);
                Self::apply_transform(&st);
                if !sound_on && read_ls(&st.window, LS_HINT).is_none() {
                    write_ls(&st.window, LS_HINT, "1");
                    true
                } else {
                    false
                }
            };
            if show_hint {
                self.show_bubble("psst... tap me for sound \u{1f50a}", 4000);
            }
            return;
        }
        {
            let mut st = self.inner.borrow_mut();
            st.x = 24.0;
            st.target_x = 24.0;
            st.hop = 120.0;
            Self::set_state(&mut st, "idle");
            Self::draw_state(&mut st);
            Self::apply_transform(&st);
        }
        let t0 = now_perf(&win);
        let pet = self.clone();
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        *g.borrow_mut() = Some(Closure::new(move || {
            let elapsed = now_perf(&pet.inner.borrow().window) - t0;
            let (done, w, snd_on) = {
                let mut st = pet.inner.borrow_mut();
                if st.state == "hidden" {
                    return;
                }
                if let Ok(res) = step_arrival_drop(elapsed)
                    && res.len() >= 2
                {
                    st.hop = res[0];
                    Self::apply_transform(&st);
                    (res[1] == 1.0, st.window.clone(), st.sound.is_on())
                } else {
                    (true, st.window.clone(), st.sound.is_on())
                }
            };
            if done {
                pet.pulse_class("is-squash", 160);
                pet.inner.borrow().sound.pet_yip(1.0, 0.0);
                pet.start_wag(1200.0);
                pet.schedule_blink();
                let show_hint = {
                    let st = pet.inner.borrow();
                    if !snd_on && read_ls(&st.window, LS_HINT).is_none() {
                        write_ls(&st.window, LS_HINT, "1");
                        true
                    } else {
                        false
                    }
                };
                if show_hint {
                    pet.show_bubble("psst... tap me for sound \u{1f50a}", 4000);
                }
            } else if let Some(cb) = f.borrow().as_ref() {
                let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));
        if let Some(cb) = g.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    fn schedule_arrival(&self) {
        let win = self.inner.borrow().window.clone();
        let pet = self.clone();
        let cb = Closure::<dyn FnMut()>::new(move || pet.arrive());
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            1200,
        );
        cb.forget();
    }

    pub fn set_motion_paused(&self, paused: bool) {
        let mut st = self.inner.borrow_mut();
        st.reduce_motion = paused;
        if paused {
            st.move_running = false;
            st.hop_gen = st.hop_gen.wrapping_add(1);
            st.fall_gen = st.fall_gen.wrapping_add(1);
            if let Some(mut fs) = st.fall_sound.take() {
                fs.stop();
            }
            let _ = st.pet_btn.style().set_property("--hop", "0px");
            let _ = st.pet_btn.style().set_property("--dangle", "0deg");
            let _ = st.pet_el.style().set_property("--lift", "0px");
            let _ = st.pet_el.set_attribute("data-lift", "0");
            if let Some(id) = st.wag_timer.take() {
                st.window.clear_timeout_with_handle(id);
            }
            if let Some(id) = st.sleep_fx_timer.take() {
                st.window.clear_timeout_with_handle(id);
            }
            st.fx_el.set_text_content(Some(""));
            if st.state == "run" || st.state == "fall" {
                st.state = "idle";
                let _ = st.pet_el.set_attribute("data-state", "idle");
            }
        }
    }

    pub fn toggle(&self) {
        let is_hidden = self.inner.borrow().state == "hidden";
        if is_hidden {
            {
                let mut st = self.inner.borrow_mut();
                st.hidden_by_user = false;
                write_ls(&st.window, LS_PET, "on");
                st.last_input_ms = now_epoch();
            }
            self.arrive();
        } else {
            let mut st = self.inner.borrow_mut();
            st.hidden_by_user = true;
            write_ls(&st.window, LS_PET, "off");
            Self::clear_held_timers(&mut st);
            Self::stop_sleep_fx(&mut st);
            Self::hide_ball(&mut st);
            st.move_running = false;
            st.fall_gen = st.fall_gen.wrapping_add(1);
            if let Some(mut fs) = st.fall_sound.take() {
                fs.stop();
            }
            if let Some(id) = st.blink_timer.take() {
                st.window.clear_timeout_with_handle(id);
            }
            st.lift = 0.0;
            st.dangle = 0.0;
            let _ = st.pet_btn.class_list().remove_3("is-held", "is-falling", "is-splat");
            Self::set_state(&mut st, "hidden");
        }
    }

    pub fn play_fetch(&self) {
        let was_hidden = self.inner.borrow().state == "hidden";
        if was_hidden {
            self.toggle();
        }
        let win = self.inner.borrow().window.clone();
        let pet = self.clone();
        let cb = Closure::<dyn FnMut()>::new(move || pet.offer_play(true));
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            if was_hidden { 600 } else { 20 },
        );
        cb.forget();
    }

    // Event reactions
    pub fn on_breaker(&self, index: usize, on: bool) {
        let (hidden, snd) = {
            let st = self.inner.borrow();
            (st.state == "hidden", st.sound.clone())
        };
        if hidden {
            return;
        }
        self.wake_up(true);
        if on {
            self.do_hop(10.0, 220.0, None);
            self.start_wag(1000.0);
            snd.pet_yip(1.0 + (index as f64) * 0.08, 0.0);
        } else {
            {
                let mut st = self.inner.borrow_mut();
                st.eyes = 1;
                Self::draw_state(&mut st);
            }
            snd.pet_whimper();
            if Math::random() < 0.5 {
                self.show_bubble("aww", 2200);
            }
            let win = self.inner.borrow().window.clone();
            let pr = self.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let mut st = pr.inner.borrow_mut();
                if st.state != "sleep" {
                    st.eyes = 0;
                    Self::draw_state(&mut st);
                }
            });
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                450,
            );
            cb.forget();
        }
    }

    pub fn on_all_fixed(&self) {
        let (win, snd) = {
            let st = self.inner.borrow();
            if st.state == "hidden" {
                return;
            }
            (st.window.clone(), st.sound.clone())
        };
        self.wake_up(true);
        {
            let mut st = self.inner.borrow_mut();
            Self::set_state(&mut st, "happy");
            st.eyes = 2;
            st.mouth = 1;
            Self::draw_state(&mut st);
        }
        self.pulse_class("is-spin", 520);
        self.start_wag(2200.0);
        let ph = self.clone();
        self.do_hop(
            22.0,
            260.0,
            Some(Box::new(move || {
                ph.do_hop(14.0, 220.0, None);
            })),
        );
        for i in 0..6 {
            let ps = self.clone();
            let scb = Closure::<dyn FnMut()>::new(move || {
                ps.spawn_particle("\u{2726}", "sparkle", None);
            });
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                scb.as_ref().unchecked_ref(),
                i * 90,
            );
            scb.forget();
        }
        snd.pet_bark();
        let snd2 = snd.clone();
        let hcb = Closure::<dyn FnMut()>::new(move || snd2.pet_happy());
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            hcb.as_ref().unchecked_ref(),
            240,
        );
        hcb.forget();
        self.show_bubble("SUB-SECOND! \u{1f389}", 3400);

        let pr = self.clone();
        let rcb = Closure::<dyn FnMut()>::new(move || {
            let mut st = pr.inner.borrow_mut();
            if st.state == "happy" {
                Self::set_state(&mut st, "idle");
                st.eyes = 0;
                st.mouth = 0;
                Self::draw_state(&mut st);
            }
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            rcb.as_ref().unchecked_ref(),
            2400,
        );
        rcb.forget();
    }

    pub fn on_palette_open(&self) {
        {
            let mut st = self.inner.borrow_mut();
            if st.state == "hidden" {
                return;
            }
            if st.state == "sleep" {
                Self::stop_sleep_fx(&mut st);
                st.eyes = 0;
                Self::draw_state(&mut st);
            }
            Self::set_state(&mut st, "sit");
        }
        self.pulse_class("is-tilt", 400);
        self.show_bubble("ooh, commands?", 2600);
    }

    pub fn on_copy(&self) {
        let (hidden, snd) = {
            let st = self.inner.borrow();
            (st.state == "hidden", st.sound.clone())
        };
        if hidden {
            return;
        }
        snd.pet_yip(1.1, 0.0);
        self.start_wag(900.0);
        self.show_bubble("copied! \u{1f48c}", 2600);
    }

    pub fn on_audit(&self) {
        let (hidden, snd) = {
            let st = self.inner.borrow();
            (st.state == "hidden", st.sound.clone())
        };
        if hidden {
            return;
        }
        snd.pet_pant(2, 0.0);
        self.start_wag(900.0);
        self.show_bubble("sniff sniff... clean!", 2600);
    }

    fn install_listeners(&self) {
        let (win, doc, pet_btn, ball_el, fine_pointer, reduce_motion) = {
            let st = self.inner.borrow();
            (
                st.window.clone(),
                st.doc.clone(),
                st.pet_btn.clone(),
                st.ball_el.clone(),
                st.fine_pointer,
                st.reduce_motion,
            )
        };

        // Hold-click pickup & drag
        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                let (win_c, btn_c, old_t) = {
                    let mut st = pet.inner.borrow_mut();
                    if st.state == "hidden" {
                        return;
                    }
                    if e.pointer_type() == "mouse" && e.button() != 0 {
                        return;
                    }
                    st.is_pointer_down = true;
                    st.picked_up = false;
                    st.pointer_id = Some(e.pointer_id());
                    st.down_x = f64::from(e.client_x());
                    st.last_drag_x = st.down_x;
                    st.down_y = f64::from(e.client_y());
                    st.drag_vx = 0.0;
                    (st.window.clone(), st.pet_btn.clone(), st.hold_timer.take())
                };
                let _ = btn_c.set_pointer_capture(e.pointer_id());
                if let Some(id) = old_t {
                    win_c.clear_timeout_with_handle(id);
                }
                let pet_t = pet.clone();
                let tcb = Closure::<dyn FnMut()>::new(move || {
                    let coords = {
                        let st = pet_t.inner.borrow();
                        if st.is_pointer_down && !st.picked_up {
                            Some((st.down_x, st.down_y))
                        } else {
                            None
                        }
                    };
                    if let Some((cx, cy)) = coords {
                        pet_t.start_pickup(cx, cy);
                    }
                });
                if let Ok(id) = win_c.set_timeout_with_callback_and_timeout_and_arguments_0(
                    tcb.as_ref().unchecked_ref(),
                    190,
                ) {
                    pet.inner.borrow_mut().hold_timer = Some(id);
                }
                tcb.forget();
            });
            let _ = pet_btn.add_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                let maybe_pickup = {
                    let mut st = pet.inner.borrow_mut();
                    if !st.is_pointer_down || st.pointer_id != Some(e.pointer_id()) {
                        return;
                    }
                    let cx = f64::from(e.client_x());
                    let cy = f64::from(e.client_y());
                    if !st.picked_up {
                        if (cx - st.down_x).hypot(cy - st.down_y) > 8.0 {
                            if let Some(id) = st.hold_timer.take() {
                                st.window.clear_timeout_with_handle(id);
                            }
                            Some((cx, cy))
                        } else {
                            return;
                        }
                    } else {
                        let dx = cx - st.last_drag_x;
                        st.last_drag_x = cx;
                        let pw = Self::pet_width(&st);
                        let iw = win_w(&st.window);
                        let ih = win_h(&st.window);
                        st.x = clamp_pet_x(cx - pw / 2.0, iw, pw).unwrap_or(st.x);
                        if !st.reduce_motion
                            && let Ok(pose) = compute_held_pose(cy, ih, pw, st.drag_vx, dx)
                            && pose.len() >= 3
                        {
                            st.lift = pose[0];
                            st.drag_vx = pose[1];
                            st.dangle = pose[2];
                            if dx.abs() > 1.5 {
                                st.facing = if dx < 0.0 { 180.0 } else { 0.0 };
                            }
                        }
                        Self::apply_transform(&st);
                        None
                    }
                };
                if let Some((cx, cy)) = maybe_pickup {
                    pet.start_pickup(cx, cy);
                }
            });
            let _ = pet_btn.add_event_listener_with_callback("pointermove", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        for ev in ["pointerup", "pointercancel"] {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                let (drop_it, win_c, btn_c) = {
                    let mut st = pet.inner.borrow_mut();
                    if !st.is_pointer_down || st.pointer_id != Some(e.pointer_id()) {
                        return;
                    }
                    st.is_pointer_down = false;
                    if let Some(id) = st.hold_timer.take() {
                        st.window.clear_timeout_with_handle(id);
                    }
                    let was_picked = st.picked_up;
                    if was_picked {
                        st.picked_up = false;
                        st.suppress_next_click = true;
                    }
                    (was_picked, st.window.clone(), st.pet_btn.clone())
                };
                if btn_c.has_pointer_capture(e.pointer_id()) {
                    let _ = btn_c.release_pointer_capture(e.pointer_id());
                }
                if drop_it {
                    let pet_s = pet.clone();
                    let scb = Closure::<dyn FnMut()>::new(move || {
                        pet_s.inner.borrow_mut().suppress_next_click = false;
                    });
                    let _ = win_c.set_timeout_with_callback_and_timeout_and_arguments_0(
                        scb.as_ref().unchecked_ref(),
                        350,
                    );
                    scb.forget();
                    pet.release_drop();
                }
            });
            let _ = pet_btn.add_event_listener_with_callback(ev, cb.as_ref().unchecked_ref());
            cb.forget();
        }

        {
            let cb = Closure::<dyn FnMut(Event)>::new(move |e: Event| e.prevent_default());
            let _ = pet_btn.add_event_listener_with_callback("contextmenu", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| pet.handle_pet_click());
            let _ = pet_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(ball) = ball_el {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| pet.throw_ball());
            let _ = ball.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if fine_pointer {
            let pet_e = self.clone();
            let ecb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let win_c = {
                    let st = pet_e.inner.borrow();
                    if matches!(st.state, "hidden" | "sleep" | "held" | "fall" | "land") {
                        return;
                    }
                    st.window.clone()
                };
                let pet_h = pet_e.clone();
                let hcb = Closure::<dyn FnMut()>::new(move || {
                    let snd = {
                        let mut st = pet_h.inner.borrow_mut();
                        if matches!(st.state, "hidden" | "sleep" | "held" | "fall" | "land") {
                            return;
                        }
                        st.eyes = 2;
                        Self::draw_state(&mut st);
                        st.sound.clone()
                    };
                    snd.pet_purr(1.2);
                    pet_h.spawn_particle("\u{2665}", "heart", None);
                    pet_h.show_bubble("*purrs*... wait, I'm a dog", 2400);
                    let pet_r = pet_h.clone();
                    let w2 = pet_h.inner.borrow().window.clone();
                    let rcb = Closure::<dyn FnMut()>::new(move || {
                        let mut st = pet_r.inner.borrow_mut();
                        if !matches!(st.state, "happy" | "sleep" | "held") {
                            st.eyes = 0;
                            Self::draw_state(&mut st);
                        }
                    });
                    let _ = w2.set_timeout_with_callback_and_timeout_and_arguments_0(
                        rcb.as_ref().unchecked_ref(),
                        1200,
                    );
                    rcb.forget();
                });
                if let Ok(id) = win_c.set_timeout_with_callback_and_timeout_and_arguments_0(
                    hcb.as_ref().unchecked_ref(),
                    650,
                ) {
                    pet_e.inner.borrow_mut().hover_timer = Some(id);
                }
                hcb.forget();
            });
            let _ = pet_btn.add_event_listener_with_callback("pointerenter", ecb.as_ref().unchecked_ref());
            ecb.forget();

            let pet_l = self.clone();
            let lcb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let mut st = pet_l.inner.borrow_mut();
                if let Some(id) = st.hover_timer.take() {
                    st.window.clear_timeout_with_handle(id);
                }
            });
            let _ = pet_btn.add_event_listener_with_callback("pointerleave", lcb.as_ref().unchecked_ref());
            lcb.forget();

            // Cursor follow
            let pet_f = self.clone();
            let fcb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.pointer_type() != "mouse" {
                    return;
                }
                let (wake, start_move) = {
                    let mut st = pet_f.inner.borrow_mut();
                    if matches!(st.state, "hidden" | "held" | "fall" | "land") {
                        return;
                    }
                    st.last_input_ms = now_epoch();
                    st.last_cursor_x = f64::from(e.client_x());
                    let wake = st.state == "sleep" || st.state == "sit";
                    let sm = if !st.reduce_motion && !st.ball_fetching {
                        let pw = Self::pet_width(&st);
                        let iw = win_w(&st.window);
                        if let Ok(res) = compute_follow_target(f64::from(e.client_x()), st.x, iw, pw)
                            && res.len() >= 2
                        {
                            st.target_x = res[0];
                            st.side = res[1];
                        }
                        true
                    } else {
                        false
                    };
                    (wake, sm)
                };
                if wake {
                    pet_f.wake_up(false);
                }
                if start_move {
                    pet_f.ensure_move_loop();
                }
            });
            let _ = doc.add_event_listener_with_callback("pointermove", fcb.as_ref().unchecked_ref());
            fcb.forget();
        } else if !reduce_motion {
            let pet_t = self.clone();
            let tcb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.pointer_type() == "mouse" {
                    return;
                }
                if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok())
                    && el.closest("#pet, #pet-ball").ok().flatten().is_some()
                {
                    return;
                }
                let (win_c, wake) = {
                    let mut st = pet_t.inner.borrow_mut();
                    if matches!(st.state, "hidden" | "held" | "fall" | "land") || st.ball_fetching {
                        return;
                    }
                    st.last_input_ms = now_epoch();
                    (st.window.clone(), st.state == "sleep" || st.state == "sit")
                };
                if wake {
                    pet_t.wake_up(false);
                }
                let cx = f64::from(e.client_x());
                let pet_m = pet_t.clone();
                let mcb = Closure::<dyn FnMut()>::new(move || {
                    {
                        let mut st = pet_m.inner.borrow_mut();
                        let pw = Self::pet_width(&st);
                        let iw = win_w(&st.window);
                        st.target_x = clamp_pet_x(cx - pw / 2.0, iw, pw).unwrap_or(st.x);
                    }
                    pet_m.ensure_move_loop();
                });
                let _ = win_c.set_timeout_with_callback_and_timeout_and_arguments_0(
                    mcb.as_ref().unchecked_ref(),
                    250,
                );
                mcb.forget();
            });
            let _ = doc.add_event_listener_with_callback("pointerup", tcb.as_ref().unchecked_ref());
            tcb.forget();
        }

        // Wake on keydown & scroll
        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let wake = {
                    let mut st = pet.inner.borrow_mut();
                    st.last_input_ms = now_epoch();
                    st.state == "sleep" || st.state == "sit"
                };
                if wake {
                    pet.wake_up(false);
                }
            });
            let _ = doc.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let wake = {
                    let mut st = pet.inner.borrow_mut();
                    st.last_input_ms = now_epoch();
                    st.state == "sleep" || st.state == "sit"
                };
                if wake {
                    pet.wake_up(true);
                }
            });
            let _ = win.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Clamp on resize
        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let mut st = pet.inner.borrow_mut();
                if st.state == "hidden" {
                    return;
                }
                let pw = Self::pet_width(&st);
                let iw = win_w(&st.window);
                st.x = clamp_pet_x(st.x, iw, pw).unwrap_or(st.x);
                st.target_x = clamp_pet_x(st.target_x, iw, pw).unwrap_or(st.target_x);
                Self::apply_transform(&st);
            });
            let _ = win.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Sleep on tab hidden
        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let (hidden, state_hidden, is_sleep, snd) = {
                    let st = pet.inner.borrow();
                    (st.doc.hidden(), st.state == "hidden", st.state == "sleep", st.sound.clone())
                };
                if state_hidden {
                    return;
                }
                if hidden {
                    pet.enter_sleep();
                } else if is_sleep {
                    pet.wake_up(true);
                    snd.pet_happy();
                    pet.start_wag(1200.0);
                }
            });
            let _ = doc.add_event_listener_with_callback("visibilitychange", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Idle monitor (sit 9s, offer play 12s, sleep 28s)
        {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let action = {
                    let mut st = pet.inner.borrow_mut();
                    if st.doc.hidden()
                        || matches!(st.state, "hidden" | "held" | "fall" | "land")
                        || st.ball_fetching
                    {
                        0
                    } else {
                        let idle = now_epoch() - st.last_input_ms;
                        if idle > 28_000.0 && st.state != "sleep" {
                            1
                        } else if idle > 12_000.0 && !st.reduce_motion && st.state == "idle" && !st.ball_active {
                            2
                        } else if idle > 9_000.0 && st.state == "idle" {
                            Self::set_state(&mut st, "sit");
                            0
                        } else {
                            0
                        }
                    }
                };
                match action {
                    1 => pet.enter_sleep(),
                    2 => pet.offer_play(false),
                    _ => {}
                }
            });
            let _ = win.set_interval_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1500,
            );
            cb.forget();
        }

        // PayPal CTA wiggle
        if let Ok(Some(paypal)) = doc.query_selector(".ticket-stub .btn-signal") {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let allow = {
                    let mut st = pet.inner.borrow_mut();
                    if st.state == "hidden" || now_epoch() - st.last_paypal_bubble_ms < 20_000.0 {
                        false
                    } else {
                        st.last_paypal_bubble_ms = now_epoch();
                        true
                    }
                };
                if allow {
                    pet.pulse_class("is-wiggle", 600);
                    pet.start_wag(1200.0);
                    pet.show_bubble("that one! that one!", 2600);
                }
            });
            let _ = paypal.add_event_listener_with_callback("pointerenter", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // FAQ observer bubble
        if let Some(faq) = doc.get_element_by_id("faq") {
            let pet = self.clone();
            let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
                let hit = entries.iter().any(|v| {
                    v.dyn_into::<IntersectionObserverEntry>()
                        .map(|e| e.is_intersecting())
                        .unwrap_or(false)
                });
                let speak = {
                    let mut st = pet.inner.borrow_mut();
                    if hit && !st.faq_spoke && st.state != "hidden" {
                        st.faq_spoke = true;
                        true
                    } else {
                        false
                    }
                };
                if speak {
                    pet.show_bubble("questions? I only know 'sit'", 2600);
                }
            });
            let opts = IntersectionObserverInit::new();
            opts.set_threshold(&wasm_bindgen::JsValue::from_f64(0.3));
            if let Ok(io) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &opts) {
                io.observe(&faq);
            }
            cb.forget();
        }
    }
}

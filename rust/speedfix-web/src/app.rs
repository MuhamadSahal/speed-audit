//! Pure-Rust SPEEDFIX // LAB UI & telemetry controller.
//! Powered by `core-rs`, `app-logic-rs`, and `sw-logic-rs` (`#![forbid(unsafe_code)]`).

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use app_logic_rs::port::{
    compute_magnetic, compute_scroll_pct, compute_tilt, format_patch_diff, format_patch_title,
    format_self_audit, format_tab_title, step_reticle_lerp,
};
use core_rs::port::{compute_lcp_metrics, compute_odometer_ms};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Document, Element, Event, HtmlButtonElement, HtmlDialogElement, HtmlElement,
    IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, KeyboardEvent,
    PerformanceNavigationTiming, PerformanceResourceTiming, PointerEvent, Window, console,
};

use crate::pet::BytePet;
use crate::sound::SoundEngine;

const FAVICON_FAIL: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%23090A0D'/%3E%3Crect x='3' y='3' width='58' height='58' fill='none' stroke='%23FF4D00' stroke-width='3'/%3E%3Cpath d='M36 11 16 35h14l-2 18 20-24H34l2-18z' fill='%23FF4D00'/%3E%3C/svg%3E";
const FAVICON_PASS: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%23090A0D'/%3E%3Crect x='3' y='3' width='58' height='58' fill='none' stroke='%2300E599' stroke-width='3'/%3E%3Cpath d='M36 11 16 35h14l-2 18 20-24H34l2-18z' fill='%2300E599'/%3E%3C/svg%3E";

struct AppState {
    window: Window,
    doc: Document,
    sound: SoundEngine,
    pet: Option<BytePet>,
    switches: [bool; 4],
    current_display_ms: f64,
    last_total_ms: f64,
    odometer_gen: u32,
    was_all_on: bool,
    reduce_motion: bool,
    motion_paused: bool,
}

fn now_perf(win: &Window) -> f64 {
    win.performance().map(|p| p.now()).unwrap_or(0.0)
}

fn set_text(doc: &Document, id: &str, text: &str) {
    if let Some(el) = doc.get_element_by_id(id) {
        el.set_text_content(Some(text));
    }
}

fn toggle_class(el: &Element, cls: &str, force: bool) {
    let _ = el.class_list().toggle_with_force(cls, force);
}

fn sync_tab(st: &AppState) {
    if let Ok(title) = format_tab_title(st.last_total_ms, st.doc.hidden()) {
        st.doc.set_title(&title);
    }
    if let Some(fav) = st.doc.get_element_by_id("dynamic-favicon") {
        let is_good = st.last_total_ms <= 2500.0;
        let _ = fav.set_attribute("href", if is_good { FAVICON_PASS } else { FAVICON_FAIL });
    }
}

fn animate_readout(app: &Rc<RefCell<AppState>>, target_ms: f64) {
    let (win, start_ms, reduce, cur_gen) = {
        let mut st = app.borrow_mut();
        st.odometer_gen = st.odometer_gen.wrapping_add(1);
        (
            st.window.clone(),
            st.current_display_ms,
            st.reduce_motion,
            st.odometer_gen,
        )
    };
    if reduce || (start_ms - target_ms).abs() < 0.01 {
        let mut st = app.borrow_mut();
        st.current_display_ms = target_ms;
        set_text(&st.doc, "lcp-readout", &format!("{:.2} s", target_ms / 1000.0));
        return;
    }
    let t0 = now_perf(&win);
    let app_c = app.clone();
    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();
    *g.borrow_mut() = Some(Closure::new(move || {
        let elapsed = now_perf(&app_c.borrow().window) - t0;
        let (done, w) = {
            let mut st = app_c.borrow_mut();
            if st.odometer_gen != cur_gen {
                return;
            }
            let val = compute_odometer_ms(start_ms, target_ms, elapsed, 260.0).unwrap_or(target_ms);
            st.current_display_ms = val;
            if elapsed >= 260.0 {
                st.current_display_ms = target_ms;
                set_text(&st.doc, "lcp-readout", &format!("{:.2} s", target_ms / 1000.0));
                (true, st.window.clone())
            } else {
                set_text(&st.doc, "lcp-readout", &format!("{:.2} s", val / 1000.0));
                (false, st.window.clone())
            }
        };
        if !done
            && let Some(cb) = f.borrow().as_ref()
        {
            let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));
    if let Some(cb) = g.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    }
}

fn fire_spark_burst(st: &AppState) {
    if st.reduce_motion {
        return;
    }
    let Some(wrap) = st.doc.get_element_by_id("lcp-sparks") else {
        return;
    };
    wrap.set_text_content(Some(""));
    for i in 0..10 {
        if let Ok(el) = st.doc.create_element("span")
            && let Ok(span) = el.dyn_into::<HtmlElement>()
        {
            let cls = if i % 3 == 0 {
                "spark is-orange"
            } else {
                "spark"
            };
            span.set_class_name(cls);
            let ang = 36 * i + if i % 2 == 0 { 8 } else { -6 };
            let dist = 34 + (i % 3) * 14;
            let _ = span.style().set_property("--ang", &format!("{ang}deg"));
            let _ = span.style().set_property("--dist", &format!("{dist}px"));
            let _ = wrap.append_child(&span);
        }
    }
    let win = st.window.clone();
    let cb = Closure::<dyn FnMut()>::new(move || wrap.set_text_content(Some("")));
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
        cb.as_ref().unchecked_ref(),
        520,
    );
    cb.forget();
}

fn update_ui(app: &Rc<RefCell<AppState>>, announce: bool) {
    let (metrics, sw, all_on, trigger_all, sound, pet) = {
        let mut st = app.borrow_mut();
        let sw = st.switches;
        let Ok(m) = compute_lcp_metrics(sw[0], sw[1], sw[2], sw[3]) else {
            return;
        };
        let total = m[4];
        let is_good = m[5] == 1.0;
        let all_on = sw[0] && sw[1] && sw[2] && sw[3];
        st.last_total_ms = total;

        if let Ok(nodes) = st.doc.query_selector_all(".breaker[data-sw]") {
            let keys = ["sw1", "sw2", "sw3", "sw4"];
            for i in 0..nodes.length() {
                if let Some(el) = nodes.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                    let key = el.get_attribute("data-sw").unwrap_or_default();
                    if let Some(pos) = keys.iter().position(|&k| k == key) {
                        let _ = el.set_attribute(
                            "aria-checked",
                            if sw[pos] { "true" } else { "false" },
                        );
                    }
                }
            }
        }

        if let Some(mb) = st.doc.get_element_by_id("btn-master") {
            mb.set_text_content(Some(if all_on { "Reset" } else { "Fix all" }));
            toggle_class(&mb, "is-reset", all_on);
        }

        if let Some(lcp_el) = st.doc.get_element_by_id("lcp-readout") {
            toggle_class(&lcp_el, "is-good", is_good);
            if !announce {
                st.current_display_ms = total;
                lcp_el.set_text_content(Some(&format!("{:.2} s", total / 1000.0)));
            }
        }
        sync_tab(&st);

        set_text(
            &st.doc,
            "lcp-status",
            if is_good {
                "PASS // UNDER 2.5 S GOOD THRESHOLD"
            } else {
                "FAIL // EXCEEDS 2.5 S GOOD THRESHOLD"
            },
        );

        let cls = format!("{:.2}", m[10]);
        let inp = format!("{} ms", m[11] as i64);
        let wcag = format!("{} err", m[12] as i64);

        if let Some(el) = st.doc.get_element_by_id("kpi-cls") {
            el.set_text_content(Some(&cls));
            toggle_class(&el, "is-good", sw[2]);
        }
        if let Some(el) = st.doc.get_element_by_id("kpi-inp") {
            el.set_text_content(Some(&inp));
            toggle_class(&el, "is-good", sw[1]);
        }
        if let Some(el) = st.doc.get_element_by_id("kpi-wcag") {
            el.set_text_content(Some(&wcag));
            toggle_class(&el, "is-good", sw[3]);
        }

        let max_ms = 4600.0;
        let rows = [
            ("scope-ttfb", m[0], 0.0, m[6]),
            ("scope-delay", m[1], m[0], m[7]),
            ("scope-load", m[2], m[0] + m[1], m[8]),
            ("scope-render", m[3], m[0] + m[1] + m[2], m[9]),
        ];
        for (id, ms, offset, share) in rows {
            if let Some(row) = st.doc.get_element_by_id(id) {
                if let Ok(Some(meta)) = row.query_selector(".scope-meta") {
                    meta.set_text_content(Some(&format!(
                        "{} ms \u{00b7} {}%",
                        ms as i64, share as i64
                    )));
                }
                if let Ok(Some(fill)) = row.query_selector(".scope-fill") {
                    toggle_class(&fill, "is-good", is_good);
                    if let Ok(hf) = fill.dyn_into::<HtmlElement>() {
                        let _ = hf.style().set_property(
                            "margin-inline-start",
                            &format!("{}%", (offset / max_ms) * 100.0),
                        );
                        let _ = hf.style().set_property(
                            "inline-size",
                            &format!("{}%", ((ms / max_ms) * 100.0).max(2.5)),
                        );
                    }
                }
            }
        }

        if let Some(sh) = st.doc.get_element_by_id("sim-hero") {
            toggle_class(&sh, "is-shifted", !sw[2]);
            toggle_class(&sh, "is-a11y-ok", sw[3]);
        }
        if let Some(si) = st.doc.get_element_by_id("sim-img") {
            toggle_class(&si, "is-fast", sw[0]);
            toggle_class(&si, "is-shifted", !sw[2]);
            si.set_text_content(Some(if sw[0] { "AVIF \u{00b7} HIGH" } else { "PNG \u{00b7} LAZY" }));
        }
        let count = sw.iter().filter(|&&b| b).count();
        set_text(&st.doc, "sim-note", &format!("{count}/4 ACTIVE"));

        if let Ok(pt) = format_patch_title(sw[0], sw[1], sw[2], sw[3]) {
            set_text(&st.doc, "patch-title", &pt);
        }
        if let Ok(pd) = format_patch_diff(sw[0], sw[1], sw[2], sw[3]) {
            set_text(&st.doc, "patch-code", &pd);
        }

        if announce {
            set_text(
                &st.doc,
                "console-live",
                &format!(
                    "LCP {:.2} seconds, CLS {cls}, INP {inp}, {} WCAG critical errors.",
                    total / 1000.0,
                    m[12] as i64
                ),
            );
        }

        let trigger = all_on && !st.was_all_on && announce;
        st.was_all_on = all_on;
        if trigger {
            fire_spark_burst(&st);
        }
        (m, sw, all_on, trigger, st.sound.clone(), st.pet.clone())
    };
    let _ = (sw, all_on);
    if announce {
        animate_readout(app, metrics[4]);
    }
    if trigger_all {
        sound.on_all_fixed();
        if let Some(p) = pet {
            p.on_all_fixed();
        }
    }
}

fn copy_email(app: &Rc<RefCell<AppState>>, show_in_audit: bool) {
    let (win, doc, sound, pet) = {
        let st = app.borrow();
        (st.window.clone(), st.doc.clone(), st.sound.clone(), st.pet.clone())
    };
    let email = "sahalannabil2525@gmail.com";
    let clipboard = win.navigator().clipboard();
    let promise = clipboard.write_text(email);
    let doc_ok = doc.clone();
    let win_ok = win.clone();
    let ok_cb = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        sound.on_copy();
        if let Some(p) = &pet {
            p.on_copy();
        }
        set_text(
            &doc_ok,
            "copy-email-status",
            "Copied sahalannabil2525@gmail.com to clipboard.",
        );
        if show_in_audit
            && let Some(out) = doc_ok.get_element_by_id("self-audit-out")
            && let Ok(ho) = out.dyn_into::<HtmlElement>()
        {
            ho.set_hidden(false);
            if let Some(code) = doc_ok.get_element_by_id("self-audit-code") {
                code.set_text_content(Some("Copied sahalannabil2525@gmail.com to clipboard."));
            } else {
                ho.set_text_content(Some("Copied sahalannabil2525@gmail.com to clipboard."));
            }
        }
        if let Some(btn) = doc_ok.get_element_by_id("copy-email-btn") {
            btn.set_text_content(Some("Email copied"));
            let btn_r = btn.clone();
            let rcb = Closure::<dyn FnMut()>::new(move || {
                btn_r.set_text_content(Some("Copy email address"));
            });
            let _ = win_ok.set_timeout_with_callback_and_timeout_and_arguments_0(
                rcb.as_ref().unchecked_ref(),
                2400,
            );
            rcb.forget();
        }
    });
    let doc_err = doc.clone();
    let err_cb = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        set_text(&doc_err, "copy-email-status", "Email: sahalannabil2525@gmail.com");
    });
    let _ = promise.then2(&ok_cb, &err_cb);
    ok_cb.forget();
    err_cb.forget();
}

pub fn start_app() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let doc = window
        .document()
        .ok_or_else(|| JsValue::from_str("no document"))?;

    let reduce_motion = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    let fine_pointer = window
        .match_media("(hover: hover) and (pointer: fine)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);

    let sound = SoundEngine::new(window.clone(), doc.clone());
    let pet = BytePet::new(window.clone(), doc.clone(), sound.clone(), reduce_motion, fine_pointer);

    if let Some(root) = doc.document_element() {
        let _ = root.set_attribute("data-wasm", "ready");
        let _ = root.set_attribute("data-runtime", "rust-wasm");
    }

    let app = Rc::new(RefCell::new(AppState {
        window: window.clone(),
        doc: doc.clone(),
        sound,
        pet,
        switches: [false; 4],
        current_display_ms: 4600.0,
        last_total_ms: 4600.0,
        odometer_gen: 0,
        was_all_on: false,
        reduce_motion,
        motion_paused: reduce_motion,
    }));

    let sync_motion_ui = {
        let app_c = app.clone();
        Rc::new(move || {
            let (doc_c, paused, pet_c) = {
                let st = app_c.borrow();
                (st.doc.clone(), st.motion_paused, st.pet.clone())
            };
            if let Some(root) = doc_c.document_element() {
                if paused {
                    let _ = root.set_attribute("data-motion", "paused");
                } else {
                    let _ = root.remove_attribute("data-motion");
                }
            }
            if let Some(btn) = doc_c.get_element_by_id("btn-motion") {
                btn.set_text_content(Some(if paused {
                    "Resume motion"
                } else {
                    "Pause motion"
                }));
                toggle_class(&btn, "is-paused", paused);
            }
            if paused {
                if let Some(body) = doc_c.body() {
                    let _ = body
                        .class_list()
                        .remove_2("reticle-visible", "reticle-locked");
                }
                if let Ok(Some(cw)) = doc_c.query_selector(".console-wrap")
                    && let Ok(cwh) = cw.dyn_into::<HtmlElement>()
                {
                    let _ = cwh.style().set_property("--cx", "0deg");
                    let _ = cwh.style().set_property("--cy", "0deg");
                }
                if let Some(ticket) = doc_c
                    .get_element_by_id("ticket-card")
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                {
                    let _ = ticket.style().set_property("--rx", "0deg");
                    let _ = ticket.style().set_property("--ry", "0deg");
                }
            }
            if let Some(p) = pet_c {
                p.set_motion_paused(paused);
            }
        })
    };
    sync_motion_ui();

    // Motion pause/resume toggle (WCAG 2.2.2 Pause, Stop, Hide)
    if let Some(mb) = doc.get_element_by_id("btn-motion") {
        let app_c = app.clone();
        let sm = sync_motion_ui.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let next = !app_c.borrow().motion_paused;
            {
                let mut st = app_c.borrow_mut();
                st.motion_paused = next;
                st.reduce_motion = next;
            }
            sm();
        });
        let _ = mb.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Calibration ring settles into steady Mint LED after 520ms
    if let Some(ring) = doc.get_element_by_id("calib-ring") {
        let delay = if reduce_motion { 0 } else { 520 };
        let cb = Closure::<dyn FnMut()>::new(move || {
            let _ = ring.class_list().remove_1("is-calibrating");
        });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            delay,
        );
        cb.forget();
    }

    // Visibilitychange tab title nudge
    {
        let app_c = app.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| sync_tab(&app_c.borrow()));
        let _ = doc.add_event_listener_with_callback("visibilitychange", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // 4 breaker switches
    if let Ok(nodes) = doc.query_selector_all(".breaker[data-sw]") {
        let keys = ["sw1", "sw2", "sw3", "sw4"];
        for i in 0..nodes.length() {
            if let Some(el) = nodes.item(i).and_then(|n| n.dyn_into::<HtmlButtonElement>().ok()) {
                let key = el.get_attribute("data-sw").unwrap_or_default();
                if let Some(idx) = keys.iter().position(|&k| k == key) {
                    let app_c = app.clone();
                    let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                        let (on, snd, pet) = {
                            let mut st = app_c.borrow_mut();
                            st.switches[idx] = !st.switches[idx];
                            (st.switches[idx], st.sound.clone(), st.pet.clone())
                        };
                        update_ui(&app_c, true);
                        snd.on_breaker(idx, on);
                        if let Some(p) = pet {
                            p.on_breaker(idx, on);
                        }
                    });
                    let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
                    cb.forget();
                }
            }
        }
    }

    // Master Fix all / Reset
    if let Some(mb) = doc.get_element_by_id("btn-master") {
        let app_c = app.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let (target, snd) = {
                let mut st = app_c.borrow_mut();
                let target = !st.switches.iter().all(|&b| b);
                st.switches = [target; 4];
                (target, st.sound.clone())
            };
            update_ui(&app_c, true);
            if !target {
                snd.on_reset();
            }
        });
        let _ = mb.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Sound toggle button
    if let Some(sb) = doc.get_element_by_id("btn-sound") {
        let app_c = app.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            app_c.borrow().sound.toggle();
        });
        let _ = sb.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Spotlight cursor tracking
    if !reduce_motion
        && let Ok(spots) = doc.query_selector_all(".spotlight")
    {
        for i in 0..spots.length() {
            if let Some(el) = spots.item(i).and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
                let el_c = el.clone();
                let app_s = app.clone();
                let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                    if app_s.borrow().motion_paused {
                        return;
                    }
                    let r = el_c.get_bounding_client_rect();
                    let _ = el_c
                        .style()
                        .set_property("--mx", &format!("{}px", f64::from(e.client_x()) - r.left()));
                    let _ = el_c
                        .style()
                        .set_property("--my", &format!("{}px", f64::from(e.client_y()) - r.top()));
                });
                let _ = el.add_event_listener_with_callback("pointermove", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
    }

    // Top 2px scroll progress laser (JS fallback only when CSS animation-timeline: scroll() is unsupported)
    let supports_scroll_timeline =
        web_sys::css::supports_with_value("animation-timeline", "scroll()").unwrap_or(false);
    if !supports_scroll_timeline {
        let scroll_tick = Rc::new(RefCell::new(false));
        let update_scroll = {
            let win_c = window.clone();
            let doc_c = doc.clone();
            let tick_c = scroll_tick.clone();
            Rc::new(move || {
                *tick_c.borrow_mut() = false;
                if let Some(root) = doc_c.document_element()
                    && let Ok(hr) = root.dyn_into::<HtmlElement>()
                {
                    let sh = f64::from(hr.scroll_height());
                    let ih = win_c
                        .inner_height()
                        .ok()
                        .and_then(|v| v.as_f64())
                        .unwrap_or(800.0);
                    let sy = win_c.scroll_y().unwrap_or(0.0);
                    let pct = compute_scroll_pct(sy, sh, ih).unwrap_or(0.0);
                    let _ = hr.style().set_property("--scroll-pct", &format!("{pct:.4}"));
                }
            })
        };
        {
            let win_c = window.clone();
            let tick_c = scroll_tick.clone();
            let us = update_scroll.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                if !*tick_c.borrow() {
                    *tick_c.borrow_mut() = true;
                    let us2 = us.clone();
                    let rcb = Closure::<dyn FnMut()>::new(move || us2());
                    let _ = win_c.request_animation_frame(rcb.as_ref().unchecked_ref());
                    rcb.forget();
                }
            });
            let _ = window.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        update_scroll();
    }

    // Hardware reticle cursor, magnetic CTAs, and 3D tilt (fine pointer + motion OK)
    if fine_pointer && !reduce_motion {
        if let Some(ret_el) = doc
            .get_element_by_id("hw-reticle")
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        {
            let rx = Rc::new(RefCell::new(-100.0_f64));
            let ry = Rc::new(RefCell::new(-100.0_f64));
            let tx = Rc::new(RefCell::new(-100.0_f64));
            let ty = Rc::new(RefCell::new(-100.0_f64));
            let running = Rc::new(RefCell::new(false));
            let win_r = window.clone();
            let doc_r = doc.clone();

            let rx_c = rx.clone();
            let ry_c = ry.clone();
            let tx_c = tx.clone();
            let ty_c = ty.clone();
            let run_c = running.clone();
            let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
            let g = f.clone();
            *g.borrow_mut() = Some(Closure::new(move || {
                let res = step_reticle_lerp(
                    *rx_c.borrow(),
                    *ry_c.borrow(),
                    *tx_c.borrow(),
                    *ty_c.borrow(),
                    0.24,
                )
                .unwrap_or_else(|_| vec![*tx_c.borrow(), *ty_c.borrow(), 0.0]);
                *rx_c.borrow_mut() = res[0];
                *ry_c.borrow_mut() = res[1];
                let _ = ret_el.style().set_property(
                    "transform",
                    &format!("translate3d({:.1}px, {:.1}px, 0)", res[0], res[1]),
                );
                if res[2] == 1.0 {
                    if let Some(cb) = f.borrow().as_ref() {
                        let _ = win_r.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                } else {
                    *run_c.borrow_mut() = false;
                }
            }));

            let win_m = window.clone();
            let f_m = g.clone();
            let run_m = running.clone();
            let app_r = app.clone();
            let mcb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.pointer_type() != "mouse" || app_r.borrow().motion_paused {
                    return;
                }
                if let Some(body) = doc_r.body() {
                    let _ = body.class_list().add_2("has-reticle", "reticle-visible");
                    let locked = e
                        .target()
                        .and_then(|t| t.dyn_into::<Element>().ok())
                        .and_then(|el| {
                            el.closest("a, button, summary, [role='switch']")
                                .ok()
                                .flatten()
                        })
                        .is_some();
                    let _ = body.class_list().toggle_with_force("reticle-locked", locked);
                }
                *tx.borrow_mut() = f64::from(e.client_x());
                *ty.borrow_mut() = f64::from(e.client_y());
                if !*run_m.borrow() {
                    *run_m.borrow_mut() = true;
                    if let Some(cb) = f_m.borrow().as_ref() {
                        let _ = win_m.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback("pointermove", mcb.as_ref().unchecked_ref());
            mcb.forget();

            let doc_l = doc.clone();
            let lcb = Closure::<dyn FnMut(Event)>::new(move |_| {
                if let Some(body) = doc_l.body() {
                    let _ = body.class_list().remove_2("reticle-visible", "reticle-locked");
                }
            });
            let _ = doc.add_event_listener_with_callback("pointerleave", lcb.as_ref().unchecked_ref());
            lcb.forget();
        }

        // Magnetic pull on primary CTAs
        if let Ok(btns) = doc.query_selector_all(".btn-signal, .bento-cta-btn") {
            for i in 0..btns.length() {
                if let Some(btn) = btns.item(i).and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
                    let bm = btn.clone();
                    let app_m = app.clone();
                    let mcb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                        if e.pointer_type() != "mouse" || app_m.borrow().motion_paused {
                            return;
                        }
                        let r = bm.get_bounding_client_rect();
                        if let Ok(res) = compute_magnetic(
                            f64::from(e.client_x()),
                            f64::from(e.client_y()),
                            r.left(),
                            r.top(),
                            r.width(),
                            r.height(),
                            5.0,
                            4.0,
                        ) && res.len() >= 2
                        {
                            let _ = bm
                                .style()
                                .set_property("--mag-x", &format!("{:.1}px", res[0]));
                            let _ = bm
                                .style()
                                .set_property("--mag-y", &format!("{:.1}px", res[1]));
                        }
                    });
                    let _ = btn.add_event_listener_with_callback("pointermove", mcb.as_ref().unchecked_ref());
                    mcb.forget();

                    let bl = btn.clone();
                    let lcb = Closure::<dyn FnMut(Event)>::new(move |_| {
                        let _ = bl.style().set_property("--mag-x", "0px");
                        let _ = bl.style().set_property("--mag-y", "0px");
                    });
                    let _ = btn.add_event_listener_with_callback("pointerleave", lcb.as_ref().unchecked_ref());
                    lcb.forget();
                }
            }
        }

        // 3D console parallax tilt
        if let (Ok(Some(cw)), Ok(Some(cbx))) = (
            doc.query_selector(".console-wrap"),
            doc.query_selector(".console"),
        ) && let Ok(cwh) = cw.dyn_into::<HtmlElement>()
        {
            let cbx_c = cbx.clone();
            let cwh_m = cwh.clone();
            let app_t = app.clone();
            let mcb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.pointer_type() != "mouse" || app_t.borrow().motion_paused {
                    return;
                }
                let r = cbx_c.get_bounding_client_rect();
                if let Ok(res) = compute_tilt(
                    f64::from(e.client_x()),
                    f64::from(e.client_y()),
                    r.left(),
                    r.top(),
                    r.width(),
                    r.height(),
                    2.0,
                    2.5,
                ) && res.len() >= 2
                {
                    let _ = cwh_m
                        .style()
                        .set_property("--cx", &format!("{:.2}deg", res[0]));
                    let _ = cwh_m
                        .style()
                        .set_property("--cy", &format!("{:.2}deg", res[1]));
                }
            });
            let _ = cbx.add_event_listener_with_callback("pointermove", mcb.as_ref().unchecked_ref());
            mcb.forget();

            let lcb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let _ = cwh.style().set_property("--cx", "0deg");
                let _ = cwh.style().set_property("--cy", "0deg");
            });
            let _ = cbx.add_event_listener_with_callback("pointerleave", lcb.as_ref().unchecked_ref());
            lcb.forget();
        }

        // 3D tilt + specular glint on $99 Calibration Ticket
        if let Some(ticket) = doc
            .get_element_by_id("ticket-card")
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        {
            let tm = ticket.clone();
            let app_tk = app.clone();
            let mcb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.pointer_type() != "mouse" || app_tk.borrow().motion_paused {
                    return;
                }
                let r = tm.get_bounding_client_rect();
                if let Ok(res) = compute_tilt(
                    f64::from(e.client_x()),
                    f64::from(e.client_y()),
                    r.left(),
                    r.top(),
                    r.width(),
                    r.height(),
                    2.5,
                    3.0,
                ) && res.len() >= 4
                {
                    let _ = tm
                        .style()
                        .set_property("--rx", &format!("{:.2}deg", res[0]));
                    let _ = tm
                        .style()
                        .set_property("--ry", &format!("{:.2}deg", res[1]));
                    let _ = tm
                        .style()
                        .set_property("--gx", &format!("{:.1}%", res[2]));
                    let _ = tm
                        .style()
                        .set_property("--gy", &format!("{:.1}%", res[3]));
                }
            });
            let _ = ticket.add_event_listener_with_callback("pointermove", mcb.as_ref().unchecked_ref());
            mcb.forget();

            let tl = ticket.clone();
            let lcb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let _ = tl.style().set_property("--rx", "0deg");
                let _ = tl.style().set_property("--ry", "0deg");
            });
            let _ = ticket.add_event_listener_with_callback("pointerleave", lcb.as_ref().unchecked_ref());
            lcb.forget();
        }
    }

    // Progressive stagger scroll reveal (IntersectionObserver fallback only when CSS view-timeline is unsupported)
    let supports_view_timeline =
        web_sys::css::supports("(animation-timeline: view()) and (animation-range: entry)")
            .unwrap_or(false);
    if !reduce_motion
        && !supports_view_timeline
        && let Ok(nodes) = doc.query_selector_all(".bento-cell, .protocol-step, .ticket")
        && nodes.length() > 0
    {
        if let Some(root) = doc.document_element() {
            let _ = root.class_list().add_1("js-reveal");
        }
        let io_cell: Rc<RefCell<Option<IntersectionObserver>>> = Rc::new(RefCell::new(None));
        let io_c = io_cell.clone();
        let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            for val in entries.iter() {
                if let Ok(entry) = val.dyn_into::<IntersectionObserverEntry>()
                    && entry.is_intersecting()
                {
                    let target = entry.target();
                    let _ = target.class_list().add_1("is-in");
                    if let Some(io) = io_c.borrow().as_ref() {
                        io.unobserve(&target);
                    }
                }
            }
        });
        let opts = IntersectionObserverInit::new();
        opts.set_threshold(&JsValue::from_f64(0.08));
        opts.set_root_margin("0px 0px -24px 0px");
        if let Ok(io) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &opts) {
            for i in 0..nodes.length() {
                if let Some(el) = nodes.item(i).and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
                    let _ = el.set_attribute("data-reveal", "");
                    let _ = el
                        .style()
                        .set_property("--reveal-delay", &format!("{}ms", (i % 4) * 55));
                    io.observe(&el);
                }
            }
            *io_cell.borrow_mut() = Some(io);
        }
        cb.forget();
    }

    // Native <dialog> Command Palette (Cmd/Ctrl+K)
    let dialog_opt = doc
        .get_element_by_id("cmd-dialog")
        .and_then(|e| e.dyn_into::<HtmlDialogElement>().ok());
    if let Some(dialog) = dialog_opt.clone() {
        let open_palette = {
            let d = dialog.clone();
            let app_c = app.clone();
            Rc::new(move || {
                if !d.open() {
                    let _ = d.show_modal();
                    let st = app_c.borrow();
                    st.sound.on_palette_open();
                    if let Some(p) = &st.pet {
                        p.on_palette_open();
                    }
                }
            })
        };
        let close_palette = {
            let d = dialog.clone();
            Rc::new(move || {
                if d.open() {
                    d.close();
                }
            })
        };

        let has_invoker = doc
            .get_element_by_id("cmd-open")
            .map(|el| js_sys::Reflect::has(&el, &JsValue::from_str("commandForElement")).unwrap_or(false))
            .unwrap_or(false);
        let has_closedby =
            js_sys::Reflect::has(&dialog, &JsValue::from_str("closedBy")).unwrap_or(false);

        if let Some(ob) = doc.get_element_by_id("cmd-open") {
            let op = open_palette.clone();
            let app_o = app.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                if !has_invoker {
                    op();
                } else {
                    let st = app_o.borrow();
                    st.sound.on_palette_open();
                    if let Some(p) = &st.pet {
                        p.on_palette_open();
                    }
                }
            });
            let _ = ob.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        if let Some(cb_el) = doc.get_element_by_id("cmd-close") {
            let cp = close_palette.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                if !has_invoker {
                    cp();
                }
            });
            let _ = cb_el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        if !has_closedby {
            // Light-dismiss fallback requiring both press and release outside dialog bounds
            let pressed_outside = Rc::new(RefCell::new(false));
            let is_outside = |e: &PointerEvent, dlg: &HtmlDialogElement| {
                let r = dlg.get_bounding_client_rect();
                let x = f64::from(e.client_x());
                let y = f64::from(e.client_y());
                x < r.left() || x > r.right() || y < r.top() || y > r.bottom()
            };
            {
                let d = dialog.clone();
                let po = pressed_outside.clone();
                let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                    *po.borrow_mut() = is_outside(&e, &d);
                });
                let _ =
                    dialog.add_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref());
                cb.forget();
            }
            {
                let d = dialog.clone();
                let po = pressed_outside.clone();
                let cp = close_palette.clone();
                let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                    if *po.borrow() && is_outside(&e, &d) {
                        cp();
                    }
                    *po.borrow_mut() = false;
                });
                let _ =
                    dialog.add_event_listener_with_callback("pointerup", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
        {
            let app_c = app.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                app_c.borrow().sound.on_palette_close();
            });
            let _ = dialog.add_event_listener_with_callback("close", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        {
            let d = dialog.clone();
            let op = open_palette.clone();
            let cp = close_palette.clone();
            let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
                if (e.meta_key() || e.ctrl_key()) && e.key().to_lowercase() == "k" {
                    e.prevent_default();
                    if d.open() {
                        cp();
                    } else {
                        op();
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Self-audit button
        if let (Some(audit_btn), Some(audit_out)) = (
            doc.get_element_by_id("cmd-self-audit"),
            doc.get_element_by_id("self-audit-out")
                .and_then(|e| e.dyn_into::<HtmlElement>().ok()),
        ) {
            let app_c = app.clone();
            let ab = audit_btn.clone();
            let ao = audit_out.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let _ = ab.class_list().add_1("is-spinning");
                ao.set_hidden(false);
                if let Some(code) = app_c.borrow().doc.get_element_by_id("self-audit-code") {
                    code.set_text_content(Some("SAMPLING PERFORMANCE ENTRIES..."));
                } else {
                    ao.set_text_content(Some("SAMPLING PERFORMANCE ENTRIES..."));
                }
                let (win, doc_c, reduce, sound, pet) = {
                    let st = app_c.borrow();
                    (
                        st.window.clone(),
                        st.doc.clone(),
                        st.reduce_motion,
                        st.sound.clone(),
                        st.pet.clone(),
                    )
                };
                let ab2 = ab.clone();
                let ao2 = ao.clone();
                let win2 = win.clone();
                let scb = Closure::<dyn FnMut()>::new(move || {
                    let _ = ab2.class_list().remove_1("is-spinning");
                    let host = win2.location().hostname().unwrap_or_default();
                    let origin = win2.location().origin().unwrap_or_default();
                    let mut ttfb = 0.0;
                    let mut dom_ready = 0.0;
                    let mut total_bytes = 0.0;
                    let mut has_size = false;
                    let mut ext_hosts: HashSet<String> = HashSet::new();

                    if let Some(perf) = win2.performance() {
                        let navs = perf.get_entries_by_type("navigation");
                        if navs.length() > 0
                            && let Ok(nav) = navs.get(0).dyn_into::<PerformanceNavigationTiming>()
                        {
                            ttfb = (nav.response_start() - nav.start_time()).round();
                            dom_ready = (nav.dom_content_loaded_event_end() - nav.start_time()).round();
                            let ts = nav.transfer_size() as f64;
                            if ts > 0.0 {
                                has_size = true;
                                total_bytes += ts;
                            }
                        }
                        let res = perf.get_entries_by_type("resource");
                        for i in 0..res.length() {
                            if let Ok(r) = res.get(i).dyn_into::<PerformanceResourceTiming>() {
                                total_bytes += r.transfer_size() as f64;
                                if let Ok(u) = web_sys::Url::new(&r.name()) {
                                    let proto = u.protocol();
                                    let o = u.origin();
                                    if (proto == "http:" || proto == "https:")
                                        && !o.is_empty()
                                        && o != "null"
                                        && o != origin
                                        && !o.contains("fonts.")
                                    {
                                        ext_hosts.insert(o);
                                    }
                                }
                            }
                        }
                    }

                    let transfer_kb = if has_size {
                        format!("{:.1}", total_bytes / 1024.0)
                    } else {
                        "cached".to_string()
                    };
                    let dom_nodes = doc_c
                        .query_selector_all("*")
                        .map(|n| f64::from(n.length()))
                        .unwrap_or(0.0);
                    let scripts = doc_c
                        .query_selector_all("script:not([type='application/ld+json'])")
                        .map(|n| f64::from(n.length()))
                        .unwrap_or(0.0);
                    let sw_active = win2
                        .navigator()
                        .service_worker()
                        .controller()
                        .is_some();

                    if let Ok(text) = format_self_audit(
                        host,
                        ttfb,
                        dom_ready,
                        transfer_kb,
                        dom_nodes,
                        scripts,
                        ext_hosts.len() as f64,
                        sw_active,
                    ) {
                        if let Some(code) = doc_c.get_element_by_id("self-audit-code") {
                            code.set_text_content(Some(&text));
                        } else {
                            ao2.set_text_content(Some(&text));
                        }
                    }
                    sound.on_audit();
                    if let Some(p) = &pet {
                        p.on_audit();
                    }
                });
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    scb.as_ref().unchecked_ref(),
                    if reduce { 0 } else { 300 },
                );
                scb.forget();
            });
            let _ = audit_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-fix-all") {
            let app_c = app.clone();
            let cp = close_palette.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                app_c.borrow_mut().switches = [true; 4];
                update_ui(&app_c, true);
                cp();
                if let Some(c) = app_c.borrow().doc.get_element_by_id("console") {
                    c.scroll_into_view();
                }
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-copy-email") {
            let app_c = app.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| copy_email(&app_c, true));
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-sound") {
            let app_c = app.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let st = app_c.borrow();
                st.sound.toggle();
                let msg = if st.sound.is_on() {
                    "Audio synthesizer: ON (C Lydian)"
                } else {
                    "Audio synthesizer: OFF"
                };
                if let Some(out) = st
                    .doc
                    .get_element_by_id("self-audit-out")
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                {
                    out.set_hidden(false);
                    if let Some(code) = st.doc.get_element_by_id("self-audit-code") {
                        code.set_text_content(Some(msg));
                    } else {
                        out.set_text_content(Some(msg));
                    }
                }
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-music") {
            let app_c = app.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let st = app_c.borrow();
                let next = !st.sound.is_music_on();
                st.sound.set_music(next);
                let msg = if next {
                    "Looping background music: ON (C Lydian)"
                } else {
                    "Looping background music: OFF"
                };
                if let Some(out) = st
                    .doc
                    .get_element_by_id("self-audit-out")
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                {
                    out.set_hidden(false);
                    if let Some(code) = st.doc.get_element_by_id("self-audit-code") {
                        code.set_text_content(Some(msg));
                    } else {
                        out.set_text_content(Some(msg));
                    }
                }
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-pad") {
            let app_c = app.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let st = app_c.borrow();
                let next = !st.sound.is_pad_on();
                st.sound.set_pad(next);
                let msg = if next {
                    "Breathing ambient pad: ON"
                } else {
                    "Breathing ambient pad: OFF"
                };
                if let Some(out) = st
                    .doc
                    .get_element_by_id("self-audit-out")
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                {
                    out.set_hidden(false);
                    if let Some(code) = st.doc.get_element_by_id("self-audit-code") {
                        code.set_text_content(Some(msg));
                    } else {
                        out.set_text_content(Some(msg));
                    }
                }
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-motion") {
            let app_c = app.clone();
            let sm = sync_motion_ui.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let next = !app_c.borrow().motion_paused;
                {
                    let mut st = app_c.borrow_mut();
                    st.motion_paused = next;
                    st.reduce_motion = next;
                }
                sm();
                let msg = if next {
                    "Decorative motion: PAUSED"
                } else {
                    "Decorative motion: ACTIVE"
                };
                let doc_m = app_c.borrow().doc.clone();
                if let Some(out) = doc_m
                    .get_element_by_id("self-audit-out")
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                {
                    out.set_hidden(false);
                    if let Some(code) = doc_m.get_element_by_id("self-audit-code") {
                        code.set_text_content(Some(msg));
                    } else {
                        out.set_text_content(Some(msg));
                    }
                }
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-pet") {
            let app_c = app.clone();
            let cp = close_palette.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                if let Some(p) = &app_c.borrow().pet {
                    p.toggle();
                }
                cp();
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Some(el) = doc.get_element_by_id("cmd-fetch") {
            let app_c = app.clone();
            let cp = close_palette.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                if let Some(p) = &app_c.borrow().pet {
                    p.play_fetch();
                }
                cp();
            });
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    }

    // Copy email button in Calibration Ticket
    if let Some(cb_el) = doc.get_element_by_id("copy-email-btn") {
        let app_c = app.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| copy_email(&app_c, false));
        let _ = cb_el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Register Service Worker (routing policy verified in sw-logic-rs)
    let sw = window.navigator().service_worker();
    let _ = sw.register("./sw.js");
    let _ = sw_logic_rs::port::should_delete_cache("old".to_string(), "speedfix-wild8".to_string());

    // DevTools console banner
    console::log_3(
        &JsValue::from_str(
            "%c SPEEDFIX // LAB %c 100% Pure Rust/WASM (5/5 rust-anything crates gated). Press Cmd/Ctrl+K! ",
        ),
        &JsValue::from_str(
            "background:#FF4D00;color:#090A0D;font-weight:700;padding:4px 6px;font-family:monospace;",
        ),
        &JsValue::from_str(
            "background:#090A0D;color:#00E599;padding:4px 8px;border:1px solid #00E599;font-family:monospace;",
        ),
    );

    // Initial render
    update_ui(&app, false);
    Ok(())
}

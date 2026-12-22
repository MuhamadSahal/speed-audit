//! Pure-Rust Web Audio synthesizer, breathing Cmaj9 pad, 8-bar C Lydian music loop,
//! and BYTE's 12 puppy voices. Powered by `sound-logic-rs` and `core-rs`.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use core_rs::port::generate_reverb_chunk;
use js_sys::{Math, Uint8Array};
use sound_logic_rs::port::{
    compute_eq_bars, generate_brown_noise_chunk, generate_white_noise_chunk, get_breaker_synth,
    get_click_scale_freq, get_drone_freq, get_music_step, get_section_bell_freq,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AnalyserNode, AudioBuffer, AudioContext, AudioContextState, BiquadFilterType, ConvolverNode,
    Document, Element, Event, GainNode, HtmlDetailsElement, IntersectionObserver,
    IntersectionObserverEntry, IntersectionObserverInit, OscillatorType, PointerEvent, Window,
};

const LS_SFX: &str = "speedfix:sfx";
const LS_PAD: &str = "speedfix:pad";
const LS_MUSIC: &str = "speedfix:music";
const MUSIC_BPM: f64 = 104.0;
const STEP_SEC: f64 = 60.0 / MUSIC_BPM / 2.0;

const C4: f64 = 261.63;
const D4: f64 = 293.66;
const E4: f64 = 329.63;
const G4: f64 = 392.00;
const A4: f64 = 440.00;
const B4: f64 = 493.88;
const C5: f64 = 523.25;
const D5: f64 = 587.33;
const E5: f64 = 659.25;
const FS5: f64 = 739.99;
const G5: f64 = 783.99;

const PENTA_HIGH: [f64; 5] = [C5, D5, E5, G5, A4];
const CHORD_TONES: [f64; 4] = [C4, E4, G4, B4];

pub struct FallSoundHandle {
    ctx: AudioContext,
    env: GainNode,
    osc1: web_sys::OscillatorNode,
    osc2: web_sys::OscillatorNode,
    vib: web_sys::OscillatorNode,
    stopped: bool,
}

impl FallSoundHandle {
    pub fn stop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        let now = self.ctx.current_time();
        let g = self.env.gain();
        let _ = g.cancel_scheduled_values(now);
        let cur = g.value().max(0.0001);
        let _ = g.set_value_at_time(cur, now);
        let _ = g.exponential_ramp_to_value_at_time(0.0001, now + 0.025);
        let _ = self.vib.stop_with_when(now + 0.03);
        let _ = self.osc1.stop_with_when(now + 0.03);
        let _ = self.osc2.stop_with_when(now + 0.03);
    }
}

struct SoundState {
    window: Window,
    doc: Document,
    ctx: Option<AudioContext>,
    master: Option<GainNode>,
    analyser: Option<AnalyserNode>,
    reverb: Option<ConvolverNode>,
    white_buf: Option<AudioBuffer>,
    brown_buf: Option<AudioBuffer>,
    pad_bus: Option<GainNode>,
    pad_filter: Option<web_sys::BiquadFilterNode>,
    pad_voices: Vec<GainNode>,
    pad_started: bool,
    music_bus: Option<GainNode>,
    music_timer: Option<i32>,
    next_step_time: f64,
    music_step: u32,
    enabled: bool,
    pad_on: bool,
    music_on: bool,
    breaker_state: [bool; 4],
    click_idx: u32,
    last_tick_ms: f64,
    last_sparkle_ms: f64,
    eq_running: bool,
    smooth_level: f64,
    freq_data: Vec<u8>,
}

#[derive(Clone)]
pub struct SoundEngine {
    inner: Rc<RefCell<SoundState>>,
}

fn read_ls(win: &Window, key: &str) -> Option<String> {
    win.local_storage().ok().flatten()?.get_item(key).ok().flatten()
}

fn write_ls(win: &Window, key: &str, val: &str) {
    if let Ok(Some(ls)) = win.local_storage() {
        let _ = ls.set_item(key, val);
    }
}

fn osc_type_from_str(kind: &str) -> OscillatorType {
    match kind {
        "triangle" => OscillatorType::Triangle,
        "sawtooth" => OscillatorType::Sawtooth,
        "square" => OscillatorType::Square,
        _ => OscillatorType::Sine,
    }
}

fn js_now_ms(win: &Window) -> f64 {
    win.performance().map(|p| p.now()).unwrap_or(0.0)
}

impl SoundEngine {
    pub fn new(window: Window, doc: Document) -> Self {
        let enabled = read_ls(&window, LS_SFX).as_deref() == Some("on");
        let pad_on = read_ls(&window, LS_PAD).as_deref() != Some("off");
        let music_on = read_ls(&window, LS_MUSIC).as_deref() != Some("off");

        let engine = Self {
            inner: Rc::new(RefCell::new(SoundState {
                window,
                doc,
                ctx: None,
                master: None,
                analyser: None,
                reverb: None,
                white_buf: None,
                brown_buf: None,
                pad_bus: None,
                pad_filter: None,
                pad_voices: Vec::new(),
                pad_started: false,
                music_bus: None,
                music_timer: None,
                next_step_time: 0.0,
                music_step: 0,
                enabled,
                pad_on,
                music_on,
                breaker_state: [false; 4],
                click_idx: 0,
                last_tick_ms: 0.0,
                last_sparkle_ms: 0.0,
                eq_running: false,
                smooth_level: 0.0,
                freq_data: Vec::new(),
            })),
        };
        engine.sync_ui_and_dataset();
        engine.install_global_listeners();
        engine
    }

    pub fn is_on(&self) -> bool {
        self.inner.borrow().enabled
    }

    pub fn is_pad_on(&self) -> bool {
        self.inner.borrow().pad_on
    }

    pub fn is_music_on(&self) -> bool {
        self.inner.borrow().music_on
    }

    fn sync_ui_and_dataset(&self) {
        let st = self.inner.borrow();
        if let Some(root) = st.doc.document_element() {
            let _ = root.set_attribute("data-sfx", if st.enabled { "on" } else { "off" });
            let _ = root.set_attribute("data-pad", if st.pad_on { "on" } else { "off" });
            let _ = root.set_attribute("data-music", if st.music_on { "on" } else { "off" });
            let ctx_state = match st.ctx.as_ref().map(|c| c.state()) {
                Some(AudioContextState::Running) => "running",
                Some(AudioContextState::Suspended) => "suspended",
                Some(AudioContextState::Closed) => "closed",
                None => "uninitialized",
                Some(_) => "unknown",
            };
            let _ = root.set_attribute("data-ctx", ctx_state);
        }
        if let Some(btn) = st.doc.get_element_by_id("btn-sound") {
            let _ = btn.set_attribute("aria-pressed", if st.enabled { "true" } else { "false" });
        }
        if let Some(lbl) = st.doc.get_element_by_id("sfx-label") {
            lbl.set_text_content(Some(if st.enabled { "SFX: ON" } else { "SFX: OFF" }));
        }
    }

    fn ensure_context(&self) -> Option<AudioContext> {
        {
            let st = self.inner.borrow();
            if let Some(c) = &st.ctx {
                return Some(c.clone());
            }
        }
        let ctx = AudioContext::new().ok()?;
        let master = ctx.create_gain().ok()?;
        master.gain().set_value(0.0);

        let comp = ctx.create_dynamics_compressor().ok()?;
        comp.threshold().set_value(-10.0);
        comp.knee().set_value(12.0);
        comp.ratio().set_value(3.5);

        let analyser = ctx.create_analyser().ok()?;
        analyser.set_fft_size(64);
        analyser.set_smoothing_time_constant(0.72);
        let bins = analyser.frequency_bin_count() as usize;

        let reverb = ctx.create_convolver().ok()?;
        let sr = ctx.sample_rate() as f64;
        let rev_len = (sr * 1.8) as usize;
        if let Ok(buf) = ctx.create_buffer(2, rev_len as u32, ctx.sample_rate()) {
            for ch in 0..2u32 {
                let seed = if ch == 0 { 133_701.0 } else { 420_697.0 };
                let mut f32_data = vec![0.0_f32; rev_len];
                let mut off = 0usize;
                while off < rev_len {
                    let count = (rev_len - off).min(512);
                    if let Ok(chunk) =
                        generate_reverb_chunk(off as f64, count as f64, rev_len as f64, seed, 2.5)
                    {
                        for (i, v) in chunk.into_iter().enumerate() {
                            if off + i < rev_len {
                                f32_data[off + i] = v as f32;
                            }
                        }
                    }
                    off += count;
                }
                let _ = buf.copy_to_channel(&f32_data, ch as i32);
            }
            reverb.set_buffer(Some(&buf));
        }
        let reverb_wet = ctx.create_gain().ok()?;
        reverb_wet.gain().set_value(0.22);

        let _ = reverb.connect_with_audio_node(&reverb_wet);
        let _ = reverb_wet.connect_with_audio_node(&master);
        let _ = master.connect_with_audio_node(&comp);
        let _ = comp.connect_with_audio_node(&analyser);
        let _ = analyser.connect_with_audio_node(&ctx.destination());

        // Cached deterministic white & brown noise buffers from sound-logic-rs
        let noise_len = (sr * 1.5) as usize;
        let white_buf = ctx.create_buffer(1, noise_len as u32, ctx.sample_rate()).ok();
        if let Some(wb) = &white_buf {
            let mut data = vec![0.0_f32; noise_len];
            let mut off = 0usize;
            while off < noise_len {
                let count = (noise_len - off).min(512);
                if let Ok(chunk) = generate_white_noise_chunk(off as f64, count as f64, 77_311.0) {
                    for (i, v) in chunk.into_iter().enumerate() {
                        if off + i < noise_len {
                            data[off + i] = v as f32;
                        }
                    }
                }
                off += count;
            }
            let _ = wb.copy_to_channel(&data, 0);
        }

        let brown_buf = ctx.create_buffer(1, noise_len as u32, ctx.sample_rate()).ok();
        if let Some(bb) = &brown_buf {
            let mut data = vec![0.0_f32; noise_len];
            let mut off = 0usize;
            let mut last = 0.0_f64;
            while off < noise_len {
                let count = (noise_len - off).min(512);
                if let Ok(chunk) =
                    generate_brown_noise_chunk(off as f64, count as f64, 99_421.0, last)
                {
                    if chunk.len() > count {
                        last = chunk[count];
                    }
                    for i in 0..count.min(chunk.len()) {
                        if off + i < noise_len {
                            data[off + i] = chunk[i] as f32;
                        }
                    }
                }
                off += count;
            }
            let _ = bb.copy_to_channel(&data, 0);
        }

        {
            let mut st = self.inner.borrow_mut();
            st.ctx = Some(ctx.clone());
            st.master = Some(master);
            st.analyser = Some(analyser);
            st.reverb = Some(reverb);
            st.white_buf = white_buf;
            st.brown_buf = brown_buf;
            st.freq_data = vec![0u8; bins];
        }
        self.sync_ui_and_dataset();
        Some(ctx)
    }

    fn route_out(&self, node: &web_sys::AudioNode, wet: f32) {
        let st = self.inner.borrow();
        let (Some(ctx), Some(master)) = (&st.ctx, &st.master) else {
            return;
        };
        let _ = node.connect_with_audio_node(master);
        if wet > 0.0
            && let Some(reverb) = &st.reverb
            && let Ok(send) = ctx.create_gain()
        {
            send.gain().set_value(wet);
            let _ = node.connect_with_audio_node(&send);
            let _ = send.connect_with_audio_node(reverb);
        }
    }

    fn ready(&self) -> Option<AudioContext> {
        let st = self.inner.borrow();
        if !st.enabled || st.doc.hidden() {
            return None;
        }
        let ctx = st.ctx.as_ref()?;
        if ctx.state() == AudioContextState::Running {
            Some(ctx.clone())
        } else {
            None
        }
    }

    fn start_pad_graph(&self) {
        let (ctx, breaker_state, pad_on) = {
            let st = self.inner.borrow();
            if st.pad_started {
                return;
            }
            let Some(c) = st.ctx.clone() else {
                return;
            };
            (c, st.breaker_state, st.pad_on)
        };

        let (Ok(pad_bus), Ok(pad_filter), Ok(breath_gain), Ok(lfo), Ok(lfo_depth)) = (
            ctx.create_gain(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
            ctx.create_oscillator(),
            ctx.create_gain(),
        ) else {
            return;
        };

        pad_bus.gain().set_value(if pad_on { 1.0 } else { 0.0 });
        pad_filter.set_type(BiquadFilterType::Lowpass);
        pad_filter.frequency().set_value(820.0);
        pad_filter.q().set_value(0.7);

        breath_gain.gain().set_value(0.85);
        lfo.set_type(OscillatorType::Sine);
        lfo.frequency().set_value(1.0 / 6.0);
        lfo_depth.gain().set_value(0.3);
        let _ = lfo.connect_with_audio_node(&lfo_depth);
        let _ = lfo_depth.connect_with_audio_param(&breath_gain.gain());
        let _ = lfo.start();

        let _ = pad_filter.connect_with_audio_node(&breath_gain);
        let _ = breath_gain.connect_with_audio_node(&pad_bus);
        self.route_out(&pad_bus, 0.25);

        // C2 + G2 base drone via sound-logic-rs
        for i in 0..2 {
            let freq = get_drone_freq(f64::from(i)).unwrap_or(65.41);
            if let (Ok(osc), Ok(g)) = (ctx.create_oscillator(), ctx.create_gain()) {
                osc.set_type(OscillatorType::Sine);
                osc.frequency().set_value(freq as f32);
                g.gain().set_value(0.032);
                let _ = osc.connect_with_audio_node(&g);
                let _ = g.connect_with_audio_node(&pad_filter);
                let _ = osc.start();
            }
        }

        let mut voices = Vec::new();
        for (i, &freq) in CHORD_TONES.iter().enumerate() {
            if let Ok(g) = ctx.create_gain() {
                g.gain().set_value(if breaker_state[i] { 0.024 } else { 0.0 });
                for cents in [-6.0_f32, 6.0_f32] {
                    if let Ok(osc) = ctx.create_oscillator() {
                        osc.set_type(OscillatorType::Triangle);
                        osc.frequency().set_value(freq as f32);
                        osc.detune().set_value(cents);
                        let _ = osc.connect_with_audio_node(&g);
                        let _ = osc.start();
                    }
                }
                let _ = g.connect_with_audio_node(&pad_filter);
                voices.push(g);
            }
        }

        let mut st = self.inner.borrow_mut();
        st.pad_bus = Some(pad_bus);
        st.pad_filter = Some(pad_filter);
        st.pad_voices = voices;
        st.pad_started = true;
    }

    fn sync_pad_voices(&self) {
        let st = self.inner.borrow();
        let (Some(ctx), true) = (&st.ctx, st.pad_started) else {
            return;
        };
        let now = ctx.current_time();
        for (i, v) in st.pad_voices.iter().enumerate() {
            let target = if st.breaker_state[i] { 0.024_f32 } else { 0.0 };
            let g = v.gain();
            let _ = g.cancel_scheduled_values(now);
            let _ = g.set_value_at_time(g.value(), now);
            let _ = g.linear_ramp_to_value_at_time(target, now + 1.2);
        }
    }

    fn update_pad_gain(&self) {
        let st = self.inner.borrow();
        if let (Some(ctx), Some(bus)) = (&st.ctx, &st.pad_bus) {
            let now = ctx.current_time();
            let g = bus.gain();
            let _ = g.cancel_scheduled_values(now);
            let _ = g.set_value_at_time(g.value(), now);
            let target = if st.enabled && st.pad_on { 1.0 } else { 0.0 };
            let _ = g.linear_ramp_to_value_at_time(target, now + 0.5);
        }
    }

    fn ensure_music_bus(&self) {
        let (ctx, want) = {
            let st = self.inner.borrow();
            if st.music_bus.is_some() {
                return;
            }
            let Some(c) = st.ctx.clone() else {
                return;
            };
            (c, st.enabled && st.music_on)
        };
        if let Ok(bus) = ctx.create_gain() {
            bus.gain().set_value(if want { 1.0 } else { 0.0 });
            self.route_out(&bus, 0.24);
            self.inner.borrow_mut().music_bus = Some(bus);
        }
    }

    fn update_music_gain(&self) {
        let st = self.inner.borrow();
        if let (Some(ctx), Some(bus)) = (&st.ctx, &st.music_bus) {
            let now = ctx.current_time();
            let g = bus.gain();
            let _ = g.cancel_scheduled_values(now);
            let _ = g.set_value_at_time(g.value(), now);
            let target = if st.enabled && st.music_on { 1.0 } else { 0.0 };
            let _ = g.linear_ramp_to_value_at_time(target, now + 0.35);
        }
    }

    fn stop_music_loop(&self) {
        let mut st = self.inner.borrow_mut();
        if let Some(id) = st.music_timer.take() {
            st.window.clear_interval_with_handle(id);
        }
    }

    fn start_music_loop(&self) {
        if self.ready().is_none() || !self.inner.borrow().music_on {
            return;
        }
        self.ensure_music_bus();
        self.update_music_gain();
        {
            let mut st = self.inner.borrow_mut();
            if st.music_timer.is_some() {
                return;
            }
            if let Some(ctx) = &st.ctx {
                st.next_step_time = ctx.current_time() + 0.05;
            }
        }
        let eng = self.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            eng.tick_music_scheduler();
        });
        let win = self.inner.borrow().window.clone();
        if let Ok(id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            90,
        ) {
            self.inner.borrow_mut().music_timer = Some(id);
        }
        cb.forget();
    }

    fn tick_music_scheduler(&self) {
        let Some(ctx) = self.ready() else {
            self.stop_music_loop();
            return;
        };
        if !self.inner.borrow().music_on {
            self.stop_music_loop();
            return;
        }
        let now = ctx.current_time();
        let mut st = self.inner.borrow_mut();
        if st.next_step_time < now - 0.1 {
            st.next_step_time = now + 0.04;
        }
        let Some(bus) = st.music_bus.clone() else {
            return;
        };
        let white_buf = st.white_buf.clone();
        while st.next_step_time < now + 0.22 {
            let step_t = st.next_step_time;
            let step_idx = st.music_step;
            st.music_step = (st.music_step + 1) % 64;
            st.next_step_time += STEP_SEC;
            Self::schedule_music_step(&ctx, &bus, white_buf.as_ref(), step_idx, step_t);
        }
    }

    fn schedule_music_step(
        ctx: &AudioContext,
        bus: &GainNode,
        white_buf: Option<&AudioBuffer>,
        step_idx: u32,
        t: f64,
    ) {
        let Ok(data) = get_music_step(f64::from(step_idx)) else {
            return;
        };
        if data.len() < 11 {
            return;
        }
        // Soft warm keys
        if data[0] == 1.0 {
            let dur = data[1];
            let gain_val = data[2] as f32;
            for &freq in &data[3..7] {
                if let (Ok(lp), Ok(env), Ok(o1), Ok(o2), Ok(g2)) = (
                    ctx.create_biquad_filter(),
                    ctx.create_gain(),
                    ctx.create_oscillator(),
                    ctx.create_oscillator(),
                    ctx.create_gain(),
                ) {
                    lp.set_type(BiquadFilterType::Lowpass);
                    lp.frequency().set_value(1350.0);
                    let _ = env.gain().set_value_at_time(0.0001, t);
                    let _ = env.gain().linear_ramp_to_value_at_time(gain_val, t + 0.025);
                    let _ = env
                        .gain()
                        .exponential_ramp_to_value_at_time(0.0001, t + dur);
                    o1.set_type(OscillatorType::Sine);
                    let _ = o1.frequency().set_value_at_time(freq as f32, t);
                    o2.set_type(OscillatorType::Triangle);
                    let _ = o2.frequency().set_value_at_time(freq as f32, t);
                    g2.gain().set_value(0.28);
                    let _ = o1.connect_with_audio_node(&lp);
                    let _ = o2.connect_with_audio_node(&g2);
                    let _ = g2.connect_with_audio_node(&lp);
                    let _ = lp.connect_with_audio_node(&env);
                    let _ = env.connect_with_audio_node(bus);
                    let _ = o1.start_with_when(t);
                    let _ = o2.start_with_when(t);
                    let _ = o1.stop_with_when(t + dur + 0.05);
                    let _ = o2.stop_with_when(t + dur + 0.05);
                }
            }
        }
        // Cozy bouncy bass
        if data[7] == 1.0 {
            let freq = data[8] as f32;
            if let (Ok(lp), Ok(env), Ok(osc)) = (
                ctx.create_biquad_filter(),
                ctx.create_gain(),
                ctx.create_oscillator(),
            ) {
                lp.set_type(BiquadFilterType::Lowpass);
                lp.frequency().set_value(480.0);
                let _ = env.gain().set_value_at_time(0.0001, t);
                let _ = env.gain().linear_ramp_to_value_at_time(0.085, t + 0.012);
                let _ = env
                    .gain()
                    .exponential_ramp_to_value_at_time(0.0001, t + 0.36);
                osc.set_type(OscillatorType::Triangle);
                let _ = osc.frequency().set_value_at_time(freq, t);
                let _ = osc.connect_with_audio_node(&lp);
                let _ = lp.connect_with_audio_node(&env);
                let _ = env.connect_with_audio_node(bus);
                let _ = osc.start_with_when(t);
                let _ = osc.stop_with_when(t + 0.42);
            }
        }
        // Kalimba melody
        let mel = data[9];
        if mel > 0.0
            && let (Ok(lp), Ok(env), Ok(o1), Ok(o2), Ok(g2)) = (
                ctx.create_biquad_filter(),
                ctx.create_gain(),
                ctx.create_oscillator(),
                ctx.create_oscillator(),
                ctx.create_gain(),
            )
        {
            lp.set_type(BiquadFilterType::Lowpass);
            lp.frequency().set_value(2400.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.068, t + 0.006);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.34);
            o1.set_type(OscillatorType::Triangle);
            let _ = o1.frequency().set_value_at_time(mel as f32, t);
            o2.set_type(OscillatorType::Sine);
            let _ = o2.frequency().set_value_at_time((mel * 2.0) as f32, t);
            g2.gain().set_value(0.25);
            let _ = o1.connect_with_audio_node(&lp);
            let _ = o2.connect_with_audio_node(&g2);
            let _ = g2.connect_with_audio_node(&lp);
            let _ = lp.connect_with_audio_node(&env);
            let _ = env.connect_with_audio_node(bus);
            let _ = o1.start_with_when(t);
            let _ = o2.start_with_when(t);
            let _ = o1.stop_with_when(t + 0.4);
            let _ = o2.stop_with_when(t + 0.4);
        }
        // Soft shaker pulse
        if data[10] == 1.0
            && let Some(wb) = white_buf
            && let (Ok(src), Ok(hp), Ok(env)) = (
                ctx.create_buffer_source(),
                ctx.create_biquad_filter(),
                ctx.create_gain(),
            )
        {
            src.set_buffer(Some(wb));
            hp.set_type(BiquadFilterType::Highpass);
            hp.frequency().set_value(6000.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.016, t + 0.003);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.018);
            let _ = src.connect_with_audio_node(&hp);
            let _ = hp.connect_with_audio_node(&env);
            let _ = env.connect_with_audio_node(bus);
            let _ = src
                .start_with_when_and_grain_offset_and_grain_duration(t, Math::random() * 0.5, 0.03);
            let _ = src.stop_with_when(t + 0.04);
        }
    }

    // Core synth voices
    pub fn pluck(&self, freq: f64, delay: f64, dur: f64, gain_val: f32, kind: &str, bend: f64) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time() + delay;
        if let (Ok(filter), Ok(env), Ok(o1), Ok(o2), Ok(g2)) = (
            ctx.create_biquad_filter(),
            ctx.create_gain(),
            ctx.create_oscillator(),
            ctx.create_oscillator(),
            ctx.create_gain(),
        ) {
            filter.set_type(BiquadFilterType::Lowpass);
            filter.frequency().set_value(2600.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(gain_val, t + 0.005);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + dur);
            o1.set_type(osc_type_from_str(kind));
            let _ = o1.frequency().set_value_at_time(freq as f32, t);
            o2.set_type(OscillatorType::Sine);
            let _ = o2.frequency().set_value_at_time((freq * 2.0) as f32, t);
            if bend != 1.0 {
                let end_t = t + dur.min(0.2);
                let _ = o1
                    .frequency()
                    .exponential_ramp_to_value_at_time((freq * bend) as f32, end_t);
                let _ = o2
                    .frequency()
                    .exponential_ramp_to_value_at_time((freq * 2.0 * bend) as f32, end_t);
            }
            g2.gain().set_value(0.35);
            let _ = o1.connect_with_audio_node(&filter);
            let _ = o2.connect_with_audio_node(&g2);
            let _ = g2.connect_with_audio_node(&filter);
            let _ = filter.connect_with_audio_node(&env);
            self.route_out(&env, 0.22);
            let _ = o1.start_with_when(t);
            let _ = o2.start_with_when(t);
            let _ = o1.stop_with_when(t + dur + 0.05);
            let _ = o2.stop_with_when(t + dur + 0.05);
        }
    }

    pub fn bell(&self, freq: f64, delay: f64, dur: f64, gain_val: f32) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time() + delay;
        if let (Ok(carrier), Ok(m), Ok(mg), Ok(env)) = (
            ctx.create_oscillator(),
            ctx.create_oscillator(),
            ctx.create_gain(),
            ctx.create_gain(),
        ) {
            carrier.set_type(OscillatorType::Sine);
            let _ = carrier.frequency().set_value_at_time(freq as f32, t);
            m.set_type(OscillatorType::Sine);
            let _ = m.frequency().set_value_at_time((freq * 3.5) as f32, t);
            let _ = mg.gain().set_value_at_time((freq * 2.0) as f32, t);
            let _ = mg.gain().exponential_ramp_to_value_at_time(0.01, t + dur);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(gain_val, t + 0.005);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + dur);
            let _ = m.connect_with_audio_node(&mg);
            let _ = mg.connect_with_audio_param(&carrier.frequency());
            let _ = carrier.connect_with_audio_node(&env);
            self.route_out(&env, 0.3);
            let _ = m.start_with_when(t);
            let _ = carrier.start_with_when(t);
            let _ = m.stop_with_when(t + dur + 0.05);
            let _ = carrier.stop_with_when(t + dur + 0.05);
        }
    }

    pub fn tick(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        {
            let mut st = self.inner.borrow_mut();
            let now = js_now_ms(&st.window);
            if now - st.last_tick_ms < 60.0 {
                return;
            }
            st.last_tick_ms = now;
        }
        let t = ctx.current_time();
        if let (Ok(osc), Ok(g)) = (ctx.create_oscillator(), ctx.create_gain()) {
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(2200.0, t);
            let _ = g.gain().set_value_at_time(0.0001, t);
            let _ = g.gain().linear_ramp_to_value_at_time(0.028, t + 0.002);
            let _ = g.gain().exponential_ramp_to_value_at_time(0.0001, t + 0.018);
            let _ = osc.connect_with_audio_node(&g);
            self.route_out(&g, 0.05);
            let _ = osc.start_with_when(t);
            let _ = osc.stop_with_when(t + 0.04);
        }
    }

    pub fn whoosh(&self, up: bool) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let Some(wb) = self.inner.borrow().white_buf.clone() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(src), Ok(bp), Ok(g)) = (
            ctx.create_buffer_source(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
        ) {
            src.set_buffer(Some(&wb));
            bp.set_type(BiquadFilterType::Bandpass);
            bp.q().set_value(1.4);
            let _ = bp
                .frequency()
                .set_value_at_time(if up { 400.0 } else { 2400.0 }, t);
            let _ = bp
                .frequency()
                .exponential_ramp_to_value_at_time(if up { 2400.0 } else { 400.0 }, t + 0.28);
            let _ = g.gain().set_value_at_time(0.0001, t);
            let _ = g.gain().linear_ramp_to_value_at_time(0.095, t + 0.08);
            let _ = g.gain().exponential_ramp_to_value_at_time(0.0001, t + 0.28);
            let _ = src.connect_with_audio_node(&bp);
            let _ = bp.connect_with_audio_node(&g);
            self.route_out(&g, 0.2);
            let _ = src.start_with_when(t);
            let _ = src.stop_with_when(t + 0.32);
        }
    }

    // 12 puppy voices
    pub fn pet_yip(&self, pitch: f64, delay: f64) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time() + delay;
        if let (Ok(osc), Ok(vib), Ok(vg), Ok(bp), Ok(env)) = (
            ctx.create_oscillator(),
            ctx.create_oscillator(),
            ctx.create_gain(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
        ) {
            osc.set_type(OscillatorType::Triangle);
            let _ = osc.frequency().set_value_at_time((900.0 * pitch) as f32, t);
            let _ = osc
                .frequency()
                .linear_ramp_to_value_at_time((1650.0 * pitch) as f32, t + 0.045);
            let _ = osc
                .frequency()
                .linear_ramp_to_value_at_time((1150.0 * pitch) as f32, t + 0.11);
            vib.frequency().set_value(32.0);
            vg.gain().set_value(40.0);
            let _ = vib.connect_with_audio_node(&vg);
            let _ = vg.connect_with_audio_param(&osc.frequency());
            bp.set_type(BiquadFilterType::Bandpass);
            bp.frequency().set_value((1800.0 * pitch) as f32);
            bp.q().set_value(3.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.14, t + 0.004);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.134);
            let _ = osc.connect_with_audio_node(&bp);
            let _ = bp.connect_with_audio_node(&env);
            self.route_out(&env, 0.18);
            let _ = vib.start_with_when(t);
            let _ = osc.start_with_when(t);
            let _ = vib.stop_with_when(t + 0.18);
            let _ = osc.stop_with_when(t + 0.18);
        }
    }

    pub fn pet_pant(&self, n: u32, start_delay: f64) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let Some(wb) = self.inner.borrow().white_buf.clone() else {
            return;
        };
        for i in 0..n {
            let t = ctx.current_time() + start_delay + f64::from(i) * 0.14;
            if let (Ok(src), Ok(bp), Ok(env)) = (
                ctx.create_buffer_source(),
                ctx.create_biquad_filter(),
                ctx.create_gain(),
            ) {
                src.set_buffer(Some(&wb));
                bp.set_type(BiquadFilterType::Bandpass);
                bp.frequency()
                    .set_value(if i % 2 == 0 { 1450.0 } else { 1150.0 });
                bp.q().set_value(1.2);
                let _ = env.gain().set_value_at_time(0.0001, t);
                let _ = env.gain().linear_ramp_to_value_at_time(0.07, t + 0.015);
                let _ = env
                    .gain()
                    .exponential_ramp_to_value_at_time(0.0001, t + 0.07);
                let _ = src.connect_with_audio_node(&bp);
                let _ = bp.connect_with_audio_node(&env);
                self.route_out(&env, 0.08);
                let _ = src.start_with_when_and_grain_offset_and_grain_duration(
                    t,
                    Math::random() * 0.5,
                    0.09,
                );
                let _ = src.stop_with_when(t + 0.1);
            }
        }
    }

    pub fn pet_happy(&self) {
        self.pet_yip(1.0, 0.0);
        self.pet_yip(1.18, 0.13);
        self.pet_pant(2, 0.28);
    }

    pub fn pet_bark(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(osc), Ok(lp), Ok(env)) = (
            ctx.create_oscillator(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
        ) {
            osc.set_type(OscillatorType::Sawtooth);
            let _ = osc.frequency().set_value_at_time(430.0, t);
            let _ = osc.frequency().exponential_ramp_to_value_at_time(250.0, t + 0.17);
            lp.set_type(BiquadFilterType::Lowpass);
            lp.frequency().set_value(1600.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.16, t + 0.006);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.18);
            let _ = osc.connect_with_audio_node(&lp);
            let _ = lp.connect_with_audio_node(&env);
            self.route_out(&env, 0.16);
            let _ = osc.start_with_when(t);
            let _ = osc.stop_with_when(t + 0.22);
        }
        if let Some(wb) = self.inner.borrow().white_buf.clone()
            && let (Ok(src), Ok(bp), Ok(env)) = (
                ctx.create_buffer_source(),
                ctx.create_biquad_filter(),
                ctx.create_gain(),
            )
        {
            src.set_buffer(Some(&wb));
            bp.set_type(BiquadFilterType::Bandpass);
            bp.frequency().set_value(900.0);
            bp.q().set_value(1.4);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.11, t + 0.008);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.065);
            let _ = src.connect_with_audio_node(&bp);
            let _ = bp.connect_with_audio_node(&env);
            self.route_out(&env, 0.12);
            let _ = src.start_with_when_and_grain_offset_and_grain_duration(t, 0.0, 0.08);
            let _ = src.stop_with_when(t + 0.1);
        }
    }

    pub fn pet_whimper(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(osc), Ok(vib), Ok(vg), Ok(env)) = (
            ctx.create_oscillator(),
            ctx.create_oscillator(),
            ctx.create_gain(),
            ctx.create_gain(),
        ) {
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(1150.0, t);
            let _ = osc
                .frequency()
                .exponential_ramp_to_value_at_time(720.0, t + 0.38);
            vib.frequency().set_value(7.0);
            vg.gain().set_value(35.0);
            let _ = vib.connect_with_audio_node(&vg);
            let _ = vg.connect_with_audio_param(&osc.frequency());
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.09, t + 0.04);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.4);
            let _ = osc.connect_with_audio_node(&env);
            self.route_out(&env, 0.25);
            let _ = vib.start_with_when(t);
            let _ = osc.start_with_when(t);
            let _ = vib.stop_with_when(t + 0.44);
            let _ = osc.stop_with_when(t + 0.44);
        }
    }

    pub fn pet_purr(&self, dur: f64) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let Some(bb) = self.inner.borrow().brown_buf.clone() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(src), Ok(lp), Ok(am), Ok(lfo), Ok(lg), Ok(env)) = (
            ctx.create_buffer_source(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
            ctx.create_oscillator(),
            ctx.create_gain(),
            ctx.create_gain(),
        ) {
            src.set_buffer(Some(&bb));
            src.set_loop(true);
            lp.set_type(BiquadFilterType::Lowpass);
            lp.frequency().set_value(380.0);
            am.gain().set_value(0.065);
            lfo.set_type(OscillatorType::Sine);
            lfo.frequency().set_value(24.0);
            lg.gain().set_value(0.065);
            let _ = lfo.connect_with_audio_node(&lg);
            let _ = lg.connect_with_audio_param(&am.gain());
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(1.0, t + 0.08);
            let _ = env
                .gain()
                .set_value_at_time(1.0, t + (dur - 0.14).max(0.1));
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + dur);
            let _ = src.connect_with_audio_node(&lp);
            let _ = lp.connect_with_audio_node(&am);
            let _ = am.connect_with_audio_node(&env);
            self.route_out(&env, 0.1);
            let _ = lfo.start_with_when(t);
            let _ = src.start_with_when(t);
            let _ = lfo.stop_with_when(t + dur + 0.05);
            let _ = src.stop_with_when(t + dur + 0.05);
        }
    }

    pub fn pet_snore(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let Some(bb) = self.inner.borrow().brown_buf.clone() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(src), Ok(lp), Ok(env)) = (
            ctx.create_buffer_source(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
        ) {
            src.set_buffer(Some(&bb));
            src.set_loop(true);
            lp.set_type(BiquadFilterType::Lowpass);
            lp.frequency().set_value(300.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.055, t + 0.55);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 1.2);
            let _ = src.connect_with_audio_node(&lp);
            let _ = lp.connect_with_audio_node(&env);
            self.route_out(&env, 0.15);
            let _ = src.start_with_when(t);
            let _ = src.stop_with_when(t + 1.25);
        }
        if let (Ok(osc), Ok(wg)) = (ctx.create_oscillator(), ctx.create_gain()) {
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(1250.0, t + 1.2);
            let _ = osc
                .frequency()
                .exponential_ramp_to_value_at_time(900.0, t + 1.6);
            let _ = wg.gain().set_value_at_time(0.0001, t + 1.2);
            let _ = wg.gain().linear_ramp_to_value_at_time(0.018, t + 1.28);
            let _ = wg
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 1.6);
            let _ = osc.connect_with_audio_node(&wg);
            self.route_out(&wg, 0.25);
            let _ = osc.start_with_when(t + 1.2);
            let _ = osc.stop_with_when(t + 1.65);
        }
    }

    pub fn pet_step(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time();
        let freq = 140.0 + Math::random() * 50.0;
        if let (Ok(osc), Ok(g)) = (ctx.create_oscillator(), ctx.create_gain()) {
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(freq as f32, t);
            let _ = g.gain().set_value_at_time(0.0001, t);
            let _ = g.gain().linear_ramp_to_value_at_time(0.028, t + 0.003);
            let _ = g.gain().exponential_ramp_to_value_at_time(0.0001, t + 0.03);
            let _ = osc.connect_with_audio_node(&g);
            self.route_out(&g, 0.04);
            let _ = osc.start_with_when(t);
            let _ = osc.stop_with_when(t + 0.05);
        }
    }

    pub fn pet_boing(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(osc), Ok(g)) = (ctx.create_oscillator(), ctx.create_gain()) {
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(220.0, t);
            let _ = osc.frequency().exponential_ramp_to_value_at_time(520.0, t + 0.09);
            let _ = g.gain().set_value_at_time(0.0001, t);
            let _ = g.gain().linear_ramp_to_value_at_time(0.10, t + 0.005);
            let _ = g.gain().exponential_ramp_to_value_at_time(0.0001, t + 0.14);
            let _ = osc.connect_with_audio_node(&g);
            self.route_out(&g, 0.18);
            let _ = osc.start_with_when(t);
            let _ = osc.stop_with_when(t + 0.18);
        }
    }

    pub fn pet_pickup(&self) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let t = ctx.current_time();
        if let (Ok(osc), Ok(lp), Ok(env)) = (
            ctx.create_oscillator(),
            ctx.create_biquad_filter(),
            ctx.create_gain(),
        ) {
            osc.set_type(OscillatorType::Triangle);
            let _ = osc.frequency().set_value_at_time(680.0, t);
            let _ = osc
                .frequency()
                .exponential_ramp_to_value_at_time(1350.0, t + 0.09);
            lp.set_type(BiquadFilterType::Lowpass);
            lp.frequency().set_value(2600.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env.gain().linear_ramp_to_value_at_time(0.13, t + 0.008);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.11);
            let _ = osc.connect_with_audio_node(&lp);
            let _ = lp.connect_with_audio_node(&env);
            self.route_out(&env, 0.2);
            let _ = osc.start_with_when(t);
            let _ = osc.stop_with_when(t + 0.15);
        }
        self.pet_yip(1.28, 0.075);
    }

    pub fn pet_fall(&self) -> Option<FallSoundHandle> {
        let ctx = self.ready()?;
        let t = ctx.current_time();
        let (Ok(osc1), Ok(osc2), Ok(g2), Ok(vib), Ok(vg), Ok(env)) = (
            ctx.create_oscillator(),
            ctx.create_oscillator(),
            ctx.create_gain(),
            ctx.create_oscillator(),
            ctx.create_gain(),
            ctx.create_gain(),
        ) else {
            return None;
        };
        osc1.set_type(OscillatorType::Sine);
        let _ = osc1.frequency().set_value_at_time(1420.0, t);
        let _ = osc1
            .frequency()
            .exponential_ramp_to_value_at_time(340.0, t + 0.55);
        osc2.set_type(OscillatorType::Triangle);
        let _ = osc2.frequency().set_value_at_time(2130.0, t);
        let _ = osc2
            .frequency()
            .exponential_ramp_to_value_at_time(510.0, t + 0.55);
        g2.gain().set_value(0.18);
        vib.frequency().set_value(14.0);
        vg.gain().set_value(28.0);
        let _ = vib.connect_with_audio_node(&vg);
        let _ = vg.connect_with_audio_param(&osc1.frequency());
        let _ = vg.connect_with_audio_param(&osc2.frequency());
        let _ = env.gain().set_value_at_time(0.0001, t);
        let _ = env.gain().linear_ramp_to_value_at_time(0.11, t + 0.015);
        let _ = env.gain().set_value_at_time(0.11, t + 0.52);
        let _ = env
            .gain()
            .exponential_ramp_to_value_at_time(0.0001, t + 0.58);
        let _ = osc1.connect_with_audio_node(&env);
        let _ = osc2.connect_with_audio_node(&g2);
        let _ = g2.connect_with_audio_node(&env);
        self.route_out(&env, 0.22);
        let _ = vib.start_with_when(t);
        let _ = osc1.start_with_when(t);
        let _ = osc2.start_with_when(t);
        let _ = vib.stop_with_when(t + 0.62);
        let _ = osc1.stop_with_when(t + 0.62);
        let _ = osc2.stop_with_when(t + 0.62);
        Some(FallSoundHandle {
            ctx,
            env,
            osc1,
            osc2,
            vib,
            stopped: false,
        })
    }

    pub fn pet_thud(&self, impact: f64) {
        let Some(ctx) = self.ready() else {
            return;
        };
        let imp = impact.clamp(0.4, 1.0) as f32;
        let t = ctx.current_time();
        if let (Ok(osc), Ok(env)) = (ctx.create_oscillator(), ctx.create_gain()) {
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(150.0, t);
            let _ = osc.frequency().exponential_ramp_to_value_at_time(44.0, t + 0.11);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env
                .gain()
                .linear_ramp_to_value_at_time(0.24 * imp, t + 0.004);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.13);
            let _ = osc.connect_with_audio_node(&env);
            self.route_out(&env, 0.12);
            let _ = osc.start_with_when(t);
            let _ = osc.stop_with_when(t + 0.16);
        }
        if let Some(wb) = self.inner.borrow().white_buf.clone()
            && let (Ok(src), Ok(lp), Ok(env)) = (
                ctx.create_buffer_source(),
                ctx.create_biquad_filter(),
                ctx.create_gain(),
            )
        {
            src.set_buffer(Some(&wb));
            lp.set_type(BiquadFilterType::Lowpass);
            lp.frequency().set_value(480.0);
            let _ = env.gain().set_value_at_time(0.0001, t);
            let _ = env
                .gain()
                .linear_ramp_to_value_at_time(0.12 * imp, t + 0.006);
            let _ = env
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.075);
            let _ = src.connect_with_audio_node(&lp);
            let _ = lp.connect_with_audio_node(&env);
            self.route_out(&env, 0.1);
            let _ = src.start_with_when_and_grain_offset_and_grain_duration(t, 0.0, 0.09);
            let _ = src.stop_with_when(t + 0.11);
        }
        if let (Ok(pop), Ok(pe)) = (ctx.create_oscillator(), ctx.create_gain()) {
            pop.set_type(OscillatorType::Sine);
            let _ = pop.frequency().set_value_at_time(260.0, t + 0.07);
            let _ = pop
                .frequency()
                .exponential_ramp_to_value_at_time(440.0, t + 0.135);
            let _ = pe.gain().set_value_at_time(0.0001, t + 0.07);
            let _ = pe
                .gain()
                .linear_ramp_to_value_at_time(0.065 * imp, t + 0.076);
            let _ = pe
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, t + 0.15);
            let _ = pop.connect_with_audio_node(&pe);
            self.route_out(&pe, 0.18);
            let _ = pop.start_with_when(t + 0.07);
            let _ = pop.stop_with_when(t + 0.18);
        }
    }

    // Audio-reactive EQ meter
    fn start_eq_loop(&self) {
        {
            let mut st = self.inner.borrow_mut();
            if st.eq_running {
                return;
            }
            st.eq_running = true;
        }
        let eng = self.clone();
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        *g.borrow_mut() = Some(Closure::new(move || {
            let keep = eng.tick_eq();
            if keep {
                let win = eng.inner.borrow().window.clone();
                if let Some(cb) = f.borrow().as_ref() {
                    let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            } else {
                eng.reset_eq_visuals();
            }
        }));
        let win = self.inner.borrow().window.clone();
        if let Some(cb) = g.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    fn reset_eq_visuals(&self) {
        let mut st = self.inner.borrow_mut();
        st.eq_running = false;
        st.smooth_level = 0.0;
        if let Some(root) = st.doc.document_element()
            && let Ok(el) = root.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = el.style().set_property("--audio-level", "0");
        }
        if let Ok(bars) = st.doc.query_selector_all("#sfx-eq i") {
            for i in 0..bars.length() {
                if let Some(el) = bars.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.style().set_property("transform", "scaleY(0.2)");
                }
            }
        }
    }

    fn tick_eq(&self) -> bool {
        let mut st = self.inner.borrow_mut();
        if !st.enabled || st.doc.hidden() {
            return false;
        }
        let Some(analyser) = st.analyser.clone() else {
            return false;
        };
        analyser.get_byte_frequency_data(&mut st.freq_data);
        let _ = Uint8Array::new_with_length(0);

        let mut sum = 0.0_f64;
        for i in 1..=12 {
            sum += f64::from(*st.freq_data.get(i).unwrap_or(&0));
        }
        let avg_byte = sum / 12.0;
        let b2 = f64::from(*st.freq_data.get(2).unwrap_or(&0));
        let b4 = f64::from(*st.freq_data.get(4).unwrap_or(&0));
        let b7 = f64::from(*st.freq_data.get(7).unwrap_or(&0));
        let b11 = f64::from(*st.freq_data.get(11).unwrap_or(&0));
        let Ok(out) = compute_eq_bars(avg_byte, b2, b4, b7, b11, st.smooth_level) else {
            return true;
        };
        if out.len() < 5 {
            return true;
        }
        st.smooth_level = out[0];
        if let Some(root) = st.doc.document_element()
            && let Ok(el) = root.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = el
                .style()
                .set_property("--audio-level", &format!("{:.3}", out[0]));
        }
        if let Ok(bars) = st.doc.query_selector_all("#sfx-eq i") {
            for i in 0..4usize {
                if let Some(el) = bars
                    .item(i as u32)
                    .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el
                        .style()
                        .set_property("transform", &format!("scaleY({:.2})", out[i + 1]));
                }
            }
        }
        true
    }

    pub fn enable(&self) {
        {
            let mut st = self.inner.borrow_mut();
            st.enabled = true;
            write_ls(&st.window, LS_SFX, "on");
        }
        if let Some(ctx) = self.ensure_context() {
            if ctx.state() == AudioContextState::Suspended {
                let eng = self.clone();
                let ctx_c = ctx.clone();
                if let Ok(p) = ctx.resume() {
                    let cb = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |_| {
                        eng.on_resumed(&ctx_c, true);
                    });
                    let _ = p.then(&cb);
                    cb.forget();
                }
            } else {
                self.on_resumed(&ctx, true);
            }
        }
        self.sync_ui_and_dataset();
    }

    fn on_resumed(&self, ctx: &AudioContext, welcome: bool) {
        self.start_pad_graph();
        self.sync_pad_voices();
        self.ensure_music_bus();
        if let Some(master) = self.inner.borrow().master.clone() {
            let now = ctx.current_time();
            let _ = master.gain().cancel_scheduled_values(now);
            let _ = master.gain().set_value_at_time(master.gain().value(), now);
            let _ = master.gain().linear_ramp_to_value_at_time(0.95, now + 0.15);
        }
        self.update_pad_gain();
        self.update_music_gain();
        self.start_music_loop();
        self.start_eq_loop();
        self.sync_ui_and_dataset();
        if welcome {
            self.pluck(C4, 0.0, 0.5, 0.09, "triangle", 1.0);
            self.pluck(E4, 0.045, 0.55, 0.075, "triangle", 1.0);
            self.pluck(G4, 0.09, 0.65, 0.07, "triangle", 1.0);
        }
    }

    pub fn disable(&self) {
        {
            let mut st = self.inner.borrow_mut();
            st.enabled = false;
            write_ls(&st.window, LS_SFX, "off");
            if let (Some(ctx), Some(master)) = (&st.ctx, &st.master) {
                let now = ctx.current_time();
                let _ = master.gain().cancel_scheduled_values(now);
                let _ = master.gain().set_value_at_time(master.gain().value(), now);
                let _ = master.gain().linear_ramp_to_value_at_time(0.0, now + 0.12);
            }
        }
        self.stop_music_loop();
        self.reset_eq_visuals();
        self.sync_ui_and_dataset();
    }

    pub fn toggle(&self) {
        if self.is_on() {
            self.disable();
        } else {
            self.enable();
        }
    }

    pub fn set_pad(&self, on: bool) {
        {
            let mut st = self.inner.borrow_mut();
            st.pad_on = on;
            write_ls(&st.window, LS_PAD, if on { "on" } else { "off" });
        }
        if self.is_on() && self.inner.borrow().ctx.is_some() {
            self.start_pad_graph();
            self.update_pad_gain();
        }
        self.sync_ui_and_dataset();
    }

    pub fn set_music(&self, on: bool) {
        {
            let mut st = self.inner.borrow_mut();
            st.music_on = on;
            write_ls(&st.window, LS_MUSIC, if on { "on" } else { "off" });
        }
        if self.is_on() && self.inner.borrow().ctx.is_some() {
            self.ensure_music_bus();
            self.update_music_gain();
            if on {
                self.start_music_loop();
            } else {
                self.stop_music_loop();
            }
        } else {
            self.stop_music_loop();
        }
        self.sync_ui_and_dataset();
    }

    pub fn unlock_saved(&self) {
        if !self.is_on() {
            return;
        }
        let Some(ctx) = self.ensure_context() else {
            return;
        };
        if ctx.state() == AudioContextState::Suspended {
            let eng = self.clone();
            let ctx_c = ctx.clone();
            if let Ok(p) = ctx.resume() {
                let cb = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |_| {
                    eng.on_resumed(&ctx_c, false);
                });
                let _ = p.then(&cb);
                cb.forget();
            }
        } else {
            self.on_resumed(&ctx, false);
        }
    }

    // Event hooks
    pub fn on_breaker(&self, index: usize, on: bool) {
        if index < 4 {
            self.inner.borrow_mut().breaker_state[index] = on;
        }
        self.sync_pad_voices();
        if let Ok(p) = get_breaker_synth(index as f64, on)
            && p.len() >= 5
        {
            self.pluck(p[0], 0.0, if on { 0.5 } else { 0.35 }, p[2] as f32, "triangle", p[4]);
            if on {
                self.pluck(p[1], 0.04, 0.55, p[3] as f32, "triangle", 1.0);
            }
        }
    }

    pub fn on_all_fixed(&self) {
        self.inner.borrow_mut().breaker_state = [true; 4];
        self.sync_pad_voices();
        let arp = [C4, E4, G4, B4, D5, FS5, G5];
        for (i, &f) in arp.iter().enumerate() {
            self.bell(f, f64::from(i as u32) * 0.065, 1.25, 0.10);
        }
        let st = self.inner.borrow();
        if let (Some(ctx), Some(pf)) = (&st.ctx, &st.pad_filter) {
            let now = ctx.current_time();
            let _ = pf.frequency().cancel_scheduled_values(now);
            let _ = pf.frequency().set_value_at_time(pf.frequency().value(), now);
            let _ = pf.frequency().linear_ramp_to_value_at_time(1600.0, now + 0.4);
            let _ = pf
                .frequency()
                .exponential_ramp_to_value_at_time(820.0, now + 2.4);
        }
    }

    pub fn on_reset(&self) {
        self.inner.borrow_mut().breaker_state = [false; 4];
        self.sync_pad_voices();
        for (i, &f) in [G5, D5, B4, G4].iter().enumerate() {
            self.pluck(f, f64::from(i as u32) * 0.05, 0.38, 0.09, "triangle", 1.0);
        }
    }

    pub fn on_palette_open(&self) {
        self.whoosh(true);
        self.bell(E5, 0.0, 0.7, 0.075);
    }

    pub fn on_palette_close(&self) {
        self.whoosh(false);
    }

    pub fn on_audit(&self) {
        for i in 0..8u32 {
            let idx = (Math::random() * 5.0).floor() as usize;
            let f = PENTA_HIGH[idx.min(4)];
            self.pluck(f, f64::from(i) * 0.04, 0.25, 0.075, "triangle", 1.0);
        }
        self.bell(G5, 0.34, 1.0, 0.095);
    }

    pub fn on_copy(&self) {
        for (i, &f) in [C5, E5, G5].iter().enumerate() {
            self.pluck(f, f64::from(i as u32) * 0.07, 0.45, 0.10, "triangle", 1.0);
        }
    }

    fn install_global_listeners(&self) {
        let doc = self.inner.borrow().doc.clone();

        // Unlock saved audio preference on first user gesture
        for ev in ["pointerdown", "keydown"] {
            let eng = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                eng.unlock_saved();
            });
            let _ = doc.add_event_listener_with_callback(ev, cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Suspend/resume on tab visibilitychange
        {
            let eng = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let (hidden, enabled, ctx_opt) = {
                    let st = eng.inner.borrow();
                    (st.doc.hidden(), st.enabled, st.ctx.clone())
                };
                if let Some(ctx) = ctx_opt {
                    if hidden {
                        eng.stop_music_loop();
                        eng.reset_eq_visuals();
                        if ctx.state() == AudioContextState::Running {
                            let _ = ctx.suspend();
                        }
                    } else if enabled {
                        let eng2 = eng.clone();
                        let ctx2 = ctx.clone();
                        if let Ok(p) = ctx.resume() {
                            let rcb = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |_| {
                                eng2.on_resumed(&ctx2, false);
                            });
                            let _ = p.then(&rcb);
                            rcb.forget();
                        }
                    }
                    eng.sync_ui_and_dataset();
                }
            });
            let _ = doc.add_event_listener_with_callback("visibilitychange", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Delegated hover tick (mouse only)
        {
            let eng = self.clone();
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.pointer_type() != "mouse" {
                    return;
                }
                if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok())
                    && el
                        .closest("a, button, summary, [role='switch']")
                        .ok()
                        .flatten()
                        .is_some()
                {
                    eng.tick();
                }
            });
            let _ = doc.add_event_listener_with_callback("pointerover", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Delegated ascending click melody
        {
            let eng = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
                if let Some(el) = e
                    .target()
                    .and_then(|t| t.dyn_into::<Element>().ok())
                    .and_then(|t| t.closest("a, button").ok().flatten())
                {
                    if el
                        .matches(".breaker, #btn-master, #btn-sound, #pet-btn, #pet-ball")
                        .unwrap_or(false)
                    {
                        return;
                    }
                    if el.id().starts_with("cmd-") {
                        return;
                    }
                    let idx = {
                        let mut st = eng.inner.borrow_mut();
                        let cur = st.click_idx;
                        st.click_idx = cur.wrapping_add(1);
                        cur
                    };
                    if let Ok(freq) = get_click_scale_freq(f64::from(idx)) {
                        eng.pluck(freq, 0.0, 0.32, 0.08, "triangle", 1.0);
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // FAQ toggle harmonic interval (capture phase)
        {
            let eng = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
                if let Some(d) = e
                    .target()
                    .and_then(|t| t.dyn_into::<HtmlDetailsElement>().ok())
                    && d.class_list().contains("faq-item")
                {
                    if d.open() {
                        eng.pluck(G4, 0.0, 0.3, 0.085, "triangle", 1.0);
                        eng.pluck(D5, 0.055, 0.4, 0.075, "triangle", 1.0);
                    } else {
                        eng.pluck(D5, 0.0, 0.25, 0.07, "triangle", 1.0);
                        eng.pluck(G4, 0.055, 0.3, 0.06, "triangle", 1.0);
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback_and_bool(
                "toggle",
                cb.as_ref().unchecked_ref(),
                true,
            );
            cb.forget();
        }

        // PayPal CTA sparkle on hover (throttled 3s)
        if let Ok(Some(paypal)) = doc.query_selector(".ticket-stub .btn-signal") {
            let eng = self.clone();
            let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
                let allow = {
                    let mut st = eng.inner.borrow_mut();
                    let now = js_now_ms(&st.window);
                    if now - st.last_sparkle_ms < 3000.0 {
                        false
                    } else {
                        st.last_sparkle_ms = now;
                        true
                    }
                };
                if allow {
                    for (i, &f) in [E5, FS5, G5].iter().enumerate() {
                        eng.bell(f, f64::from(i as u32) * 0.05, 0.8, 0.06);
                    }
                }
            });
            let _ = paypal.add_event_listener_with_callback("pointerenter", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Section entrance bells (IntersectionObserver threshold 0.35)
        let rung: Rc<RefCell<[bool; 5]>> = Rc::new(RefCell::new([false; 5]));
        let eng = self.clone();
        let ids = ["top", "findings", "process", "book", "faq"];
        let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            for val in entries.iter() {
                if let Ok(entry) = val.dyn_into::<IntersectionObserverEntry>()
                    && entry.is_intersecting()
                {
                    let id = entry.target().id();
                    if let Some(pos) = ids.iter().position(|&s| s == id) {
                        let first = {
                            let mut r = rung.borrow_mut();
                            if r[pos] {
                                false
                            } else {
                                r[pos] = true;
                                true
                            }
                        };
                        if first && let Ok(freq) = get_section_bell_freq(pos as f64) {
                            eng.bell(freq, 0.0, 0.9, 0.065);
                        }
                    }
                }
            }
        });
        let opts = IntersectionObserverInit::new();
        opts.set_threshold(&wasm_bindgen::JsValue::from_f64(0.35));
        if let Ok(io) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &opts) {
            for id in ids {
                if let Some(el) = doc.get_element_by_id(id) {
                    io.observe(&el);
                }
            }
        }
        cb.forget();
    }
}

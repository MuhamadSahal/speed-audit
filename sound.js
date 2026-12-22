(() => {
  // SPEEDFIX // LAB: Zero-asset Web Audio synthesizer (C Lydian / Cmaj9)
  const LS_SFX = "speedfix:sfx";
  const LS_PAD = "speedfix:pad";
  const LS_MUSIC = "speedfix:music";

  const NOTE = {
    C2: 65.41,
    F2: 87.31,
    G2: 98.00,
    A2: 110.00,
    C3: 130.81,
    D3: 146.83,
    E3: 164.81,
    F3: 174.61,
    G3: 196.00,
    A3: 220.00,
    B3: 246.94,
    C4: 261.63,
    D4: 293.66,
    E4: 329.63,
    G4: 392.00,
    A4: 440.00,
    B4: 493.88,
    C5: 523.25,
    D5: 587.33,
    E5: 659.25,
    Fs5: 739.99,
    G5: 783.99,
    A5: 880.00,
    B5: 987.77
  };

  // 8-bar cozy C Lydian / Cmaj9 progression (64 eighth-note steps at 104 BPM)
  const MUSIC_BPM = 104;
  const STEP_SEC = 60 / MUSIC_BPM / 2;
  const MUSIC_CHORDS = [
    { bass: NOTE.C3, keys: [NOTE.E4, NOTE.G4, NOTE.B4, NOTE.D5] }, // Cmaj9
    { bass: NOTE.A2, keys: [NOTE.E4, NOTE.G4, NOTE.B4, NOTE.C5] }, // Am9
    { bass: NOTE.F2, keys: [NOTE.E4, NOTE.A4, NOTE.B4, NOTE.C5] }, // Fmaj7#11
    { bass: NOTE.G2, keys: [NOTE.D4, NOTE.E4, NOTE.G4, NOTE.B4] }, // G6
    { bass: NOTE.E3, keys: [NOTE.D4, NOTE.G4, NOTE.B4, NOTE.E5] }, // Em7
    { bass: NOTE.A2, keys: [NOTE.C4, NOTE.E4, NOTE.G4, NOTE.B4] }, // Am9
    { bass: NOTE.D3, keys: [NOTE.C4, NOTE.E4, NOTE.A4, NOTE.D5] }, // Dm9
    { bass: NOTE.G2, keys: [NOTE.D4, NOTE.E4, NOTE.A4, NOTE.B4] }  // G13
  ];
  const MUSIC_MELODY = [
    // Bar 0 (Cmaj9)
    NOTE.E5, 0, NOTE.G5, 0, NOTE.B5, 0, NOTE.G5, NOTE.E5,
    // Bar 1 (Am9)
    NOTE.C5, 0, 0, NOTE.D5, NOTE.E5, 0, NOTE.G5, 0,
    // Bar 2 (Fmaj7#11)
    NOTE.Fs5, 0, NOTE.E5, 0, NOTE.C5, 0, 0, NOTE.D5,
    // Bar 3 (G6)
    NOTE.E5, 0, NOTE.D5, 0, NOTE.B4, 0, 0, 0,
    // Bar 4 (Em7)
    NOTE.G5, 0, NOTE.E5, 0, NOTE.B5, 0, NOTE.A5, 0,
    // Bar 5 (Am9)
    NOTE.E5, 0, NOTE.C5, 0, NOTE.G5, 0, NOTE.E5, 0,
    // Bar 6 (Dm9)
    NOTE.D5, 0, NOTE.E5, 0, NOTE.Fs5, 0, NOTE.G5, 0,
    // Bar 7 (G13)
    NOTE.A5, 0, NOTE.G5, 0, NOTE.E5, 0, NOTE.D5, 0
  ];

  const CHORD_TONES = [NOTE.C4, NOTE.E4, NOTE.G4, NOTE.B4];
  const HARMONIES = [NOTE.E4, NOTE.G4, NOTE.B4, NOTE.D5];
  const CLICK_SCALE = [NOTE.C4, NOTE.D4, NOTE.E4, NOTE.G4, NOTE.A4, NOTE.C5, NOTE.D5, NOTE.E5];
  const PENTA_HIGH = [NOTE.C5, NOTE.D5, NOTE.E5, NOTE.G5, NOTE.A4];

  let ctx = null;
  let master = null;
  let compressor = null;
  let analyser = null;
  let reverb = null;
  let reverbWet = null;
  let noiseBuffer = null;
  let brownBuffer = null;

  // Pad & music graphs
  let padBus = null;
  let padFilter = null;
  let padLfo = null;
  let padStarted = false;
  const padVoices = []; // per-breaker { gain }

  let musicBus = null;
  let musicTimer = 0;
  let nextStepTime = 0;
  let musicStep = 0;

  let enabled = false;
  let padOn = true;
  let musicOn = true;
  let clickIdx = 0;
  let lastTickMs = 0;
  let lastSparkleMs = 0;
  let eqRaf = 0;
  let smoothLevel = 0;
  let freqData = null;

  const breakerState = [false, false, false, false];

  try {
    enabled = localStorage.getItem(LS_SFX) === "on";
    const savedPad = localStorage.getItem(LS_PAD);
    if (savedPad !== null) padOn = savedPad === "on";
    const savedMusic = localStorage.getItem(LS_MUSIC);
    if (savedMusic !== null) musicOn = savedMusic === "on";
  } catch {
    // Storage unavailable
  }

  function syncDataset() {
    document.documentElement.dataset.sfx = enabled ? "on" : "off";
    document.documentElement.dataset.pad = padOn ? "on" : "off";
    document.documentElement.dataset.music = musicOn ? "on" : "off";
    document.documentElement.dataset.ctx = ctx ? ctx.state : "uninitialized";
  }

  function emitSfxState() {
    syncDataset();
    document.dispatchEvent(new CustomEvent("speedfix:sfx", {
      detail: { on: enabled, pad: padOn, music: musicOn }
    }));
  }

  function buildNoiseBuffers(ac) {
    const len = ac.sampleRate * 1.5;
    const white = ac.createBuffer(1, len, ac.sampleRate);
    const wd = white.getChannelData(0);
    for (let i = 0; i < len; i++) wd[i] = Math.random() * 2 - 1;
    noiseBuffer = white;

    const brown = ac.createBuffer(1, len, ac.sampleRate);
    const bd = brown.getChannelData(0);
    let last = 0;
    for (let i = 0; i < len; i++) {
      const r = Math.random() * 2 - 1;
      last = (last + 0.02 * r) / 1.02;
      bd[i] = last * 3.5;
    }
    brownBuffer = brown;
  }

  function buildImpulse(ac) {
    const len = Math.floor(ac.sampleRate * 1.8);
    const buf = ac.createBuffer(2, len, ac.sampleRate);
    const wasmGen = window.SPEEDFIX_WASM?.generateReverbChunk;
    for (let ch = 0; ch < 2; ch++) {
      const data = buf.getChannelData(ch);
      if (wasmGen) {
        const seed = ch === 0 ? 133701 : 420697;
        for (let off = 0; off < len; off += 512) {
          const count = Math.min(512, len - off);
          const chunk = wasmGen(off, count, len, seed, 2.5);
          data.set(chunk, off);
        }
      } else {
        for (let i = 0; i < len; i++) {
          const decay = Math.pow(1 - i / len, 2.5);
          data[i] = (Math.random() * 2 - 1) * decay;
        }
      }
    }
    return buf;
  }

  function ensureContext() {
    if (ctx) return ctx;
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return null;
      ctx = new AC();

      master = ctx.createGain();
      master.gain.value = 0;

      compressor = ctx.createDynamicsCompressor();
      compressor.threshold.value = -10;
      compressor.knee.value = 12;
      compressor.ratio.value = 3.5;

      analyser = ctx.createAnalyser();
      analyser.fftSize = 64;
      analyser.smoothingTimeConstant = 0.72;
      freqData = new Uint8Array(analyser.frequencyBinCount);

      reverb = ctx.createConvolver();
      reverb.buffer = buildImpulse(ctx);
      reverbWet = ctx.createGain();
      reverbWet.gain.value = 0.22;

      reverb.connect(reverbWet);
      reverbWet.connect(master);
      master.connect(compressor);
      compressor.connect(analyser);
      analyser.connect(ctx.destination);

      buildNoiseBuffers(ctx);
      syncDataset();
      return ctx;
    } catch {
      ctx = null;
      return null;
    }
  }

  function out(node, wet = 0.22) {
    if (!ctx || !master) return;
    node.connect(master);
    if (wet > 0 && reverb) {
      const send = ctx.createGain();
      send.gain.value = wet;
      node.connect(send);
      send.connect(reverb);
      setTimeout(() => {
        try { send.disconnect(); } catch { /* noop */ }
      }, 2600);
    }
  }

  function ready() {
    return enabled && ctx && ctx.state === "running" && !document.hidden;
  }

  function startPadGraph() {
    if (padStarted || !ctx || !master) return;
    padStarted = true;

    padBus = ctx.createGain();
    padBus.gain.value = padOn ? 1 : 0;

    padFilter = ctx.createBiquadFilter();
    padFilter.type = "lowpass";
    padFilter.frequency.value = 820;
    padFilter.Q.value = 0.7;

    // Breath LFO: 1/6 Hz (6s cycle), +/-35% modulation around 0.85
    const breathGain = ctx.createGain();
    breathGain.gain.value = 0.85;
    padLfo = ctx.createOscillator();
    padLfo.type = "sine";
    padLfo.frequency.value = 1 / 6;
    const lfoDepth = ctx.createGain();
    lfoDepth.gain.value = 0.3;
    padLfo.connect(lfoDepth);
    lfoDepth.connect(breathGain.gain);
    padLfo.start();

    padFilter.connect(breathGain);
    breathGain.connect(padBus);
    out(padBus, 0.25);

    // Base drone: C2 + G2 sines
    [NOTE.C2, NOTE.G2].forEach((freq) => {
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = "sine";
      osc.frequency.value = freq;
      g.gain.value = 0.032;
      osc.connect(g);
      g.connect(padFilter);
      osc.start();
    });

    // 4 per-breaker harmonic voices (detuned triangle pairs)
    CHORD_TONES.forEach((freq, i) => {
      const g = ctx.createGain();
      g.gain.value = breakerState[i] ? 0.024 : 0;
      [-6, 6].forEach((cents) => {
        const osc = ctx.createOscillator();
        osc.type = "triangle";
        osc.frequency.value = freq;
        osc.detune.value = cents;
        osc.connect(g);
        osc.start();
      });
      g.connect(padFilter);
      padVoices.push({ gain: g });
    });
  }

  function syncPadVoices() {
    if (!ctx || !padStarted) return;
    const now = ctx.currentTime;
    padVoices.forEach((v, i) => {
      const target = breakerState[i] ? 0.024 : 0;
      v.gain.gain.cancelScheduledValues(now);
      v.gain.gain.setValueAtTime(v.gain.gain.value, now);
      v.gain.gain.linearRampToValueAtTime(target, now + 1.2);
    });
  }

  function updatePadGain() {
    if (!ctx || !padBus) return;
    const now = ctx.currentTime;
    padBus.gain.cancelScheduledValues(now);
    padBus.gain.setValueAtTime(padBus.gain.value, now);
    padBus.gain.linearRampToValueAtTime(enabled && padOn ? 1 : 0, now + 0.5);
  }

  // Cozy looping C Lydian background music scheduler
  function ensureMusicBus() {
    if (!ctx || !master) return null;
    if (!musicBus) {
      musicBus = ctx.createGain();
      musicBus.gain.value = enabled && musicOn ? 1 : 0;
      out(musicBus, 0.24);
    }
    return musicBus;
  }

  function updateMusicGain() {
    if (!ctx || !musicBus) return;
    const now = ctx.currentTime;
    musicBus.gain.cancelScheduledValues(now);
    musicBus.gain.setValueAtTime(musicBus.gain.value, now);
    musicBus.gain.linearRampToValueAtTime(enabled && musicOn ? 1 : 0, now + 0.35);
  }

  function playMusicKey(freq, t, dur, gainVal) {
    if (!ctx || !musicBus) return;
    const lp = ctx.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 1350;

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(gainVal, t + 0.025);
    env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    const osc1 = ctx.createOscillator();
    osc1.type = "sine";
    osc1.frequency.setValueAtTime(freq, t);
    const osc2 = ctx.createOscillator();
    osc2.type = "triangle";
    osc2.frequency.setValueAtTime(freq, t);
    const g2 = ctx.createGain();
    g2.gain.value = 0.28;

    osc1.connect(lp);
    osc2.connect(g2);
    g2.connect(lp);
    lp.connect(env);
    env.connect(musicBus);

    osc1.start(t);
    osc2.start(t);
    osc1.stop(t + dur + 0.05);
    osc2.stop(t + dur + 0.05);
    osc1.onended = () => {
      try { osc1.disconnect(); osc2.disconnect(); g2.disconnect(); lp.disconnect(); env.disconnect(); } catch { /* noop */ }
    };
  }

  function playMusicBass(freq, t) {
    if (!ctx || !musicBus) return;
    const lp = ctx.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 480;

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(0.085, t + 0.012);
    env.gain.exponentialRampToValueAtTime(0.0001, t + 0.36);

    const osc = ctx.createOscillator();
    osc.type = "triangle";
    osc.frequency.setValueAtTime(freq, t);

    osc.connect(lp);
    lp.connect(env);
    env.connect(musicBus);
    osc.start(t);
    osc.stop(t + 0.42);
    osc.onended = () => {
      try { osc.disconnect(); lp.disconnect(); env.disconnect(); } catch { /* noop */ }
    };
  }

  function playMusicKalimba(freq, t) {
    if (!ctx || !musicBus) return;
    const lp = ctx.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 2400;

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(0.068, t + 0.006);
    env.gain.exponentialRampToValueAtTime(0.0001, t + 0.34);

    const osc1 = ctx.createOscillator();
    osc1.type = "triangle";
    osc1.frequency.setValueAtTime(freq, t);

    const osc2 = ctx.createOscillator();
    osc2.type = "sine";
    osc2.frequency.setValueAtTime(freq * 2, t);
    const g2 = ctx.createGain();
    g2.gain.value = 0.25;

    osc1.connect(lp);
    osc2.connect(g2);
    g2.connect(lp);
    lp.connect(env);
    env.connect(musicBus);

    osc1.start(t);
    osc2.start(t);
    osc1.stop(t + 0.4);
    osc2.stop(t + 0.4);
    osc1.onended = () => {
      try { osc1.disconnect(); osc2.disconnect(); g2.disconnect(); lp.disconnect(); env.disconnect(); } catch { /* noop */ }
    };
  }

  function playMusicShaker(t) {
    if (!ctx || !musicBus || !noiseBuffer) return;
    const src = ctx.createBufferSource();
    src.buffer = noiseBuffer;
    const hp = ctx.createBiquadFilter();
    hp.type = "highpass";
    hp.frequency.value = 6000;
    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(0.016, t + 0.003);
    env.gain.exponentialRampToValueAtTime(0.0001, t + 0.018);

    src.connect(hp);
    hp.connect(env);
    env.connect(musicBus);
    src.start(t, Math.random() * 0.5, 0.03);
    src.stop(t + 0.04);
    src.onended = () => {
      try { src.disconnect(); hp.disconnect(); env.disconnect(); } catch { /* noop */ }
    };
  }

  function scheduleMusicStep(stepIdx, t) {
    const barIdx = Math.floor(stepIdx / 8) % MUSIC_CHORDS.length;
    const barStep = stepIdx % 8;
    const chord = MUSIC_CHORDS[barIdx];

    if (barStep === 0) {
      chord.keys.forEach((f) => playMusicKey(f, t, 1.6, 0.03));
    } else if (barStep === 5) {
      chord.keys.forEach((f) => playMusicKey(f, t, 0.65, 0.018));
    }

    if (barStep === 0 || barStep === 3 || barStep === 6) {
      playMusicBass(chord.bass, t);
    }

    const mel = MUSIC_MELODY[stepIdx % MUSIC_MELODY.length];
    if (mel) playMusicKalimba(mel, t);

    if (barStep === 2 || barStep === 6) {
      playMusicShaker(t);
    }
  }

  function stopMusicLoop() {
    if (musicTimer) {
      clearInterval(musicTimer);
      musicTimer = 0;
    }
  }

  function startMusicLoop() {
    if (!enabled || !musicOn || !ctx || ctx.state !== "running" || document.hidden) return;
    ensureMusicBus();
    updateMusicGain();
    if (musicTimer) return;
    nextStepTime = ctx.currentTime + 0.05;
    musicTimer = setInterval(() => {
      if (!enabled || !musicOn || !ctx || ctx.state !== "running" || document.hidden) {
        stopMusicLoop();
        return;
      }
      if (nextStepTime < ctx.currentTime - 0.1) {
        nextStepTime = ctx.currentTime + 0.04;
      }
      while (nextStepTime < ctx.currentTime + 0.22) {
        scheduleMusicStep(musicStep, nextStepTime);
        musicStep = (musicStep + 1) % 64;
        nextStepTime += STEP_SEC;
      }
    }, 90);
  }

  // Voices
  function pluck(freq, opts = {}) {
    if (!ready()) return;
    const t = opts.t !== undefined ? opts.t : ctx.currentTime;
    const dur = opts.dur !== undefined ? opts.dur : 0.45;
    const gainVal = opts.gain !== undefined ? opts.gain : 0.15;
    const type = opts.type || "triangle";
    const wet = opts.wet !== undefined ? opts.wet : 0.22;

    const filter = ctx.createBiquadFilter();
    filter.type = "lowpass";
    filter.frequency.value = 2600;

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(gainVal, t + 0.005);
    env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    const osc1 = ctx.createOscillator();
    osc1.type = type;
    osc1.frequency.setValueAtTime(freq, t);
    if (opts.bend) {
      osc1.frequency.exponentialRampToValueAtTime(freq * opts.bend, t + Math.min(dur, 0.2));
    }

    const osc2 = ctx.createOscillator();
    const g2 = ctx.createGain();
    osc2.type = "sine";
    osc2.frequency.setValueAtTime(freq * 2, t);
    if (opts.bend) {
      osc2.frequency.exponentialRampToValueAtTime(freq * 2 * opts.bend, t + Math.min(dur, 0.2));
    }
    g2.gain.value = 0.35;

    osc1.connect(filter);
    osc2.connect(g2);
    g2.connect(filter);
    filter.connect(env);
    out(env, wet);

    osc1.start(t);
    osc2.start(t);
    osc1.stop(t + dur + 0.05);
    osc2.stop(t + dur + 0.05);
    osc1.onended = () => {
      try {
        osc1.disconnect();
        osc2.disconnect();
        g2.disconnect();
        filter.disconnect();
        env.disconnect();
      } catch { /* noop */ }
    };
  }

  function bell(freq, opts = {}) {
    if (!ready()) return;
    const t = opts.t !== undefined ? opts.t : ctx.currentTime;
    const dur = opts.dur !== undefined ? opts.dur : 1.1;
    const gainVal = opts.gain !== undefined ? opts.gain : 0.12;
    const wet = opts.wet !== undefined ? opts.wet : 0.3;

    const carrier = ctx.createOscillator();
    carrier.type = "sine";
    carrier.frequency.setValueAtTime(freq, t);

    const mod = ctx.createOscillator();
    mod.type = "sine";
    mod.frequency.setValueAtTime(freq * 3.5, t);

    const modGain = ctx.createGain();
    modGain.gain.setValueAtTime(freq * 2, t);
    modGain.gain.exponentialRampToValueAtTime(0.01, t + dur);

    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.linearRampToValueAtTime(gainVal, t + 0.005);
    env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    mod.connect(modGain);
    modGain.connect(carrier.frequency);
    carrier.connect(env);
    out(env, wet);

    mod.start(t);
    carrier.start(t);
    mod.stop(t + dur + 0.05);
    carrier.stop(t + dur + 0.05);
    carrier.onended = () => {
      try {
        mod.disconnect();
        modGain.disconnect();
        carrier.disconnect();
        env.disconnect();
      } catch { /* noop */ }
    };
  }

  function tick() {
    if (!ready()) return;
    const nowMs = performance.now();
    if (nowMs - lastTickMs < 60) return;
    lastTickMs = nowMs;

    const t = ctx.currentTime;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = "sine";
    osc.frequency.setValueAtTime(2200, t);
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(0.028, t + 0.002);
    g.gain.exponentialRampToValueAtTime(0.0001, t + 0.018);

    osc.connect(g);
    out(g, 0.05);
    osc.start(t);
    osc.stop(t + 0.04);
    osc.onended = () => {
      try { osc.disconnect(); g.disconnect(); } catch { /* noop */ }
    };
  }

  function whoosh(up = true) {
    if (!ready() || !noiseBuffer) return;
    const t = ctx.currentTime;
    const src = ctx.createBufferSource();
    src.buffer = noiseBuffer;

    const filter = ctx.createBiquadFilter();
    filter.type = "bandpass";
    filter.Q.value = 1.4;
    filter.frequency.setValueAtTime(up ? 400 : 2400, t);
    filter.frequency.exponentialRampToValueAtTime(up ? 2400 : 400, t + 0.28);

    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(0.095, t + 0.08);
    g.gain.exponentialRampToValueAtTime(0.0001, t + 0.28);

    src.connect(filter);
    filter.connect(g);
    out(g, 0.2);
    src.start(t);
    src.stop(t + 0.32);
    src.onended = () => {
      try { src.disconnect(); filter.disconnect(); g.disconnect(); } catch { /* noop */ }
    };
  }

  // Pet voices (small pup synth)
  const pet = {
    yip(pitch = 1, delay = 0) {
      if (!ready()) return;
      const t = ctx.currentTime + delay;
      const osc = ctx.createOscillator();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(900 * pitch, t);
      osc.frequency.linearRampToValueAtTime(1650 * pitch, t + 0.045);
      osc.frequency.linearRampToValueAtTime(1150 * pitch, t + 0.11);

      const vib = ctx.createOscillator();
      const vibG = ctx.createGain();
      vib.frequency.value = 32;
      vibG.gain.value = 40;
      vib.connect(vibG);
      vibG.connect(osc.frequency);

      const filter = ctx.createBiquadFilter();
      filter.type = "bandpass";
      filter.frequency.value = 1800 * pitch;
      filter.Q.value = 3;

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.14, t + 0.004);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.134);

      osc.connect(filter);
      filter.connect(env);
      out(env, 0.18);

      vib.start(t);
      osc.start(t);
      vib.stop(t + 0.18);
      osc.stop(t + 0.18);
      osc.onended = () => {
        try { vib.disconnect(); vibG.disconnect(); osc.disconnect(); filter.disconnect(); env.disconnect(); } catch { /* noop */ }
      };
    },

    pant(n = 4, startDelay = 0) {
      if (!ready() || !noiseBuffer) return;
      for (let i = 0; i < n; i++) {
        const t = ctx.currentTime + startDelay + i * 0.14;
        const src = ctx.createBufferSource();
        src.buffer = noiseBuffer;
        const filter = ctx.createBiquadFilter();
        filter.type = "bandpass";
        filter.frequency.value = i % 2 === 0 ? 1450 : 1150;
        filter.Q.value = 1.2;

        const env = ctx.createGain();
        env.gain.setValueAtTime(0.0001, t);
        env.gain.linearRampToValueAtTime(0.07, t + 0.015);
        env.gain.exponentialRampToValueAtTime(0.0001, t + 0.07);

        src.connect(filter);
        filter.connect(env);
        out(env, 0.08);
        src.start(t, Math.random() * 0.5, 0.09);
        src.stop(t + 0.1);
        src.onended = () => {
          try { src.disconnect(); filter.disconnect(); env.disconnect(); } catch { /* noop */ }
        };
      }
    },

    happy() {
      if (!ready()) return;
      pet.yip(1, 0);
      pet.yip(1.18, 0.13);
      pet.pant(2, 0.28);
    },

    bark() {
      if (!ready() || !noiseBuffer) return;
      const t = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(430, t);
      osc.frequency.exponentialRampToValueAtTime(250, t + 0.17);

      const lp = ctx.createBiquadFilter();
      lp.type = "lowpass";
      lp.frequency.value = 1600;

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.16, t + 0.006);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.18);

      osc.connect(lp);
      lp.connect(env);
      out(env, 0.16);
      osc.start(t);
      osc.stop(t + 0.22);

      // Breath burst
      const src = ctx.createBufferSource();
      src.buffer = noiseBuffer;
      const bp = ctx.createBiquadFilter();
      bp.type = "bandpass";
      bp.frequency.value = 900;
      bp.Q.value = 1.4;
      const nEnv = ctx.createGain();
      nEnv.gain.setValueAtTime(0.0001, t);
      nEnv.gain.linearRampToValueAtTime(0.11, t + 0.008);
      nEnv.gain.exponentialRampToValueAtTime(0.0001, t + 0.065);
      src.connect(bp);
      bp.connect(nEnv);
      out(nEnv, 0.12);
      src.start(t, 0, 0.08);
      src.stop(t + 0.1);
      osc.onended = () => {
        try { osc.disconnect(); lp.disconnect(); env.disconnect(); src.disconnect(); bp.disconnect(); nEnv.disconnect(); } catch { /* noop */ }
      };
    },

    whimper() {
      if (!ready()) return;
      const t = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(1150, t);
      osc.frequency.exponentialRampToValueAtTime(720, t + 0.38);

      const vib = ctx.createOscillator();
      const vibG = ctx.createGain();
      vib.frequency.value = 7;
      vibG.gain.value = 35;
      vib.connect(vibG);
      vibG.connect(osc.frequency);

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.09, t + 0.04);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.4);

      osc.connect(env);
      out(env, 0.25);
      vib.start(t);
      osc.start(t);
      vib.stop(t + 0.44);
      osc.stop(t + 0.44);
      osc.onended = () => {
        try { vib.disconnect(); vibG.disconnect(); osc.disconnect(); env.disconnect(); } catch { /* noop */ }
      };
    },

    purr(dur = 0.9) {
      if (!ready() || !brownBuffer) return;
      const t = ctx.currentTime;
      const src = ctx.createBufferSource();
      src.buffer = brownBuffer;
      src.loop = true;

      const lp = ctx.createBiquadFilter();
      lp.type = "lowpass";
      lp.frequency.value = 380;

      const am = ctx.createGain();
      am.gain.value = 0.065;

      const lfo = ctx.createOscillator();
      const lfoG = ctx.createGain();
      lfo.type = "sine";
      lfo.frequency.value = 24;
      lfoG.gain.value = 0.065;
      lfo.connect(lfoG);
      lfoG.connect(am.gain);

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(1, t + 0.08);
      env.gain.setValueAtTime(1, t + Math.max(dur - 0.14, 0.1));
      env.gain.exponentialRampToValueAtTime(0.0001, t + dur);

      src.connect(lp);
      lp.connect(am);
      am.connect(env);
      out(env, 0.1);

      lfo.start(t);
      src.start(t);
      lfo.stop(t + dur + 0.05);
      src.stop(t + dur + 0.05);
      src.onended = () => {
        try { lfo.disconnect(); lfoG.disconnect(); src.disconnect(); lp.disconnect(); am.disconnect(); env.disconnect(); } catch { /* noop */ }
      };
    },

    snore() {
      if (!ready() || !brownBuffer) return;
      const t = ctx.currentTime;
      const src = ctx.createBufferSource();
      src.buffer = brownBuffer;
      src.loop = true;

      const lp = ctx.createBiquadFilter();
      lp.type = "lowpass";
      lp.frequency.value = 300;

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.055, t + 0.55);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 1.2);

      src.connect(lp);
      lp.connect(env);
      out(env, 0.15);
      src.start(t);
      src.stop(t + 1.25);

      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(1250, t + 1.2);
      osc.frequency.exponentialRampToValueAtTime(900, t + 1.6);
      const wg = ctx.createGain();
      wg.gain.setValueAtTime(0.0001, t + 1.2);
      wg.gain.linearRampToValueAtTime(0.018, t + 1.28);
      wg.gain.exponentialRampToValueAtTime(0.0001, t + 1.6);
      osc.connect(wg);
      out(wg, 0.25);
      osc.start(t + 1.2);
      osc.stop(t + 1.65);
      osc.onended = () => {
        try { src.disconnect(); lp.disconnect(); env.disconnect(); osc.disconnect(); wg.disconnect(); } catch { /* noop */ }
      };
    },

    step() {
      if (!ready()) return;
      const t = ctx.currentTime;
      const freq = 140 + Math.random() * 50;
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, t);
      const g = ctx.createGain();
      g.gain.setValueAtTime(0.0001, t);
      g.gain.linearRampToValueAtTime(0.028, t + 0.003);
      g.gain.exponentialRampToValueAtTime(0.0001, t + 0.03);
      osc.connect(g);
      out(g, 0.04);
      osc.start(t);
      osc.stop(t + 0.05);
      osc.onended = () => {
        try { osc.disconnect(); g.disconnect(); } catch { /* noop */ }
      };
    },

    boing() {
      if (!ready()) return;
      const t = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(220, t);
      osc.frequency.exponentialRampToValueAtTime(520, t + 0.09);
      const g = ctx.createGain();
      g.gain.setValueAtTime(0.0001, t);
      g.gain.linearRampToValueAtTime(0.10, t + 0.005);
      g.gain.exponentialRampToValueAtTime(0.0001, t + 0.14);
      osc.connect(g);
      out(g, 0.18);
      osc.start(t);
      osc.stop(t + 0.18);
      osc.onended = () => {
        try { osc.disconnect(); g.disconnect(); } catch { /* noop */ }
      };
    },

    pickup() {
      if (!ready()) return;
      const t = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(680, t);
      osc.frequency.exponentialRampToValueAtTime(1350, t + 0.09);

      const lp = ctx.createBiquadFilter();
      lp.type = "lowpass";
      lp.frequency.value = 2600;

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.13, t + 0.008);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.11);

      osc.connect(lp);
      lp.connect(env);
      out(env, 0.2);
      osc.start(t);
      osc.stop(t + 0.15);
      osc.onended = () => {
        try { osc.disconnect(); lp.disconnect(); env.disconnect(); } catch { /* noop */ }
      };
      pet.yip(1.28, 0.075);
    },

    fall() {
      if (!ready()) return { stop() {} };
      const t = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(1420, t);
      osc.frequency.exponentialRampToValueAtTime(340, t + 0.55);

      const osc2 = ctx.createOscillator();
      osc2.type = "triangle";
      osc2.frequency.setValueAtTime(1420 * 1.5, t);
      osc2.frequency.exponentialRampToValueAtTime(340 * 1.5, t + 0.55);
      const g2 = ctx.createGain();
      g2.gain.value = 0.18;

      const vib = ctx.createOscillator();
      const vibG = ctx.createGain();
      vib.frequency.value = 14;
      vibG.gain.value = 28;
      vib.connect(vibG);
      vibG.connect(osc.frequency);
      vibG.connect(osc2.frequency);

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.11, t + 0.015);
      env.gain.setValueAtTime(0.11, t + 0.52);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.58);

      osc.connect(env);
      osc2.connect(g2);
      g2.connect(env);
      out(env, 0.22);

      vib.start(t);
      osc.start(t);
      osc2.start(t);
      vib.stop(t + 0.62);
      osc.stop(t + 0.62);
      osc2.stop(t + 0.62);

      let stopped = false;
      osc.onended = () => {
        try { vib.disconnect(); vibG.disconnect(); osc.disconnect(); osc2.disconnect(); g2.disconnect(); env.disconnect(); } catch { /* noop */ }
      };

      return {
        stop() {
          if (stopped || !ctx) return;
          stopped = true;
          try {
            const now = ctx.currentTime;
            env.gain.cancelScheduledValues(now);
            env.gain.setValueAtTime(Math.max(0.0001, env.gain.value), now);
            env.gain.exponentialRampToValueAtTime(0.0001, now + 0.025);
            vib.stop(now + 0.03);
            osc.stop(now + 0.03);
            osc2.stop(now + 0.03);
          } catch { /* already stopped */ }
        }
      };
    },

    thud(impact = 1) {
      if (!ready()) return;
      const imp = Math.max(0.4, Math.min(1, impact));
      const t = ctx.currentTime;

      // Punchy bass impact thump
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.setValueAtTime(150, t);
      osc.frequency.exponentialRampToValueAtTime(44, t + 0.11);

      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, t);
      env.gain.linearRampToValueAtTime(0.24 * imp, t + 0.004);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.13);

      osc.connect(env);
      out(env, 0.12);
      osc.start(t);
      osc.stop(t + 0.16);

      // Soft dust puff burst
      let src = null;
      let lp = null;
      let nEnv = null;
      if (noiseBuffer) {
        src = ctx.createBufferSource();
        src.buffer = noiseBuffer;
        lp = ctx.createBiquadFilter();
        lp.type = "lowpass";
        lp.frequency.value = 480;
        nEnv = ctx.createGain();
        nEnv.gain.setValueAtTime(0.0001, t);
        nEnv.gain.linearRampToValueAtTime(0.12 * imp, t + 0.006);
        nEnv.gain.exponentialRampToValueAtTime(0.0001, t + 0.075);
        src.connect(lp);
        lp.connect(nEnv);
        out(nEnv, 0.1);
        src.start(t, 0, 0.09);
        src.stop(t + 0.11);
      }

      // Tiny playful recovery pop
      const pop = ctx.createOscillator();
      pop.type = "sine";
      pop.frequency.setValueAtTime(260, t + 0.07);
      pop.frequency.exponentialRampToValueAtTime(440, t + 0.135);
      const pEnv = ctx.createGain();
      pEnv.gain.setValueAtTime(0.0001, t + 0.07);
      pEnv.gain.linearRampToValueAtTime(0.065 * imp, t + 0.076);
      pEnv.gain.exponentialRampToValueAtTime(0.0001, t + 0.15);
      pop.connect(pEnv);
      out(pEnv, 0.18);
      pop.start(t + 0.07);
      pop.stop(t + 0.18);

      osc.onended = () => {
        try {
          osc.disconnect();
          env.disconnect();
          if (src) src.disconnect();
          if (lp) lp.disconnect();
          if (nEnv) nEnv.disconnect();
          pop.disconnect();
          pEnv.disconnect();
        } catch { /* noop */ }
      };
    }
  };

  // Audio-reactive visual loop (--audio-level + 4 #sfx-eq bars)
  function stopEqLoop() {
    if (eqRaf) {
      cancelAnimationFrame(eqRaf);
      eqRaf = 0;
    }
    smoothLevel = 0;
    document.documentElement.style.setProperty("--audio-level", "0");
    document.querySelectorAll("#sfx-eq i").forEach((bar) => {
      bar.style.transform = "scaleY(0.2)";
    });
  }

  function startEqLoop() {
    if (eqRaf || !analyser || !freqData) return;
    const eqBars = Array.from(document.querySelectorAll("#sfx-eq i"));
    const bins = [2, 4, 7, 11];

    function loop() {
      if (!enabled || document.hidden || !analyser) {
        stopEqLoop();
        return;
      }
      analyser.getByteFrequencyData(freqData);
      let sum = 0;
      for (let i = 1; i <= 12; i++) sum += freqData[i] || 0;
      const avg = sum / 12 / 255;
      smoothLevel = smoothLevel * 0.72 + avg * 0.28;
      document.documentElement.style.setProperty("--audio-level", smoothLevel.toFixed(3));
      eqBars.forEach((bar, i) => {
        const val = (freqData[bins[i]] || 0) / 255;
        const scale = Math.max(0.2, Math.min(1, val * 1.4 + smoothLevel * 0.4));
        bar.style.transform = `scaleY(${scale.toFixed(2)})`;
      });
      eqRaf = requestAnimationFrame(loop);
    }
    eqRaf = requestAnimationFrame(loop);
  }

  async function enable() {
    enabled = true;
    try { localStorage.setItem(LS_SFX, "on"); } catch { /* noop */ }
    const ac = ensureContext();
    if (ac) {
      if (ac.state === "suspended") {
        try { await ac.resume(); } catch { /* noop */ }
      }
      startPadGraph();
      syncPadVoices();
      ensureMusicBus();
      const now = ac.currentTime;
      master.gain.cancelScheduledValues(now);
      master.gain.setValueAtTime(master.gain.value, now);
      master.gain.linearRampToValueAtTime(0.95, now + 0.15);
      updatePadGain();
      updateMusicGain();
      startMusicLoop();
      startEqLoop();
    }
    emitSfxState();
    // Welcoming subtle chord if running
    if (ready()) {
      pluck(NOTE.C4, { gain: 0.09, dur: 0.5 });
      pluck(NOTE.E4, { t: ctx.currentTime + 0.045, gain: 0.075, dur: 0.55 });
      pluck(NOTE.G4, { t: ctx.currentTime + 0.09, gain: 0.07, dur: 0.65 });
    }
  }

  function disable() {
    enabled = false;
    try { localStorage.setItem(LS_SFX, "off"); } catch { /* noop */ }
    stopMusicLoop();
    if (ctx && master) {
      const now = ctx.currentTime;
      master.gain.cancelScheduledValues(now);
      master.gain.setValueAtTime(master.gain.value, now);
      master.gain.linearRampToValueAtTime(0, now + 0.12);
    }
    stopEqLoop();
    emitSfxState();
  }

  function toggle() {
    if (enabled) disable();
    else enable();
  }

  function setPad(val) {
    padOn = Boolean(val);
    try { localStorage.setItem(LS_PAD, padOn ? "on" : "off"); } catch { /* noop */ }
    if (enabled && ctx) {
      startPadGraph();
      updatePadGain();
    }
    emitSfxState();
  }

  function setMusic(val) {
    musicOn = Boolean(val);
    try { localStorage.setItem(LS_MUSIC, musicOn ? "on" : "off"); } catch { /* noop */ }
    if (enabled && ctx) {
      ensureMusicBus();
      updateMusicGain();
      if (musicOn) startMusicLoop();
      else stopMusicLoop();
    } else {
      stopMusicLoop();
    }
    emitSfxState();
  }

  // Resume/create AudioContext on first user gesture when saved SFX preference is ON
  function unlockSaved() {
    if (!enabled) return;
    if (!ctx) {
      const ac = ensureContext();
      if (!ac) return;
      startPadGraph();
      syncPadVoices();
      ensureMusicBus();
    }
    if (ctx.state === "suspended") {
      ctx.resume().then(() => {
        if (!enabled || document.hidden) return;
        const now = ctx.currentTime;
        master.gain.cancelScheduledValues(now);
        master.gain.setValueAtTime(master.gain.value, now);
        master.gain.linearRampToValueAtTime(0.95, now + 0.15);
        updatePadGain();
        updateMusicGain();
        startMusicLoop();
        startEqLoop();
        syncDataset();
      }).catch(() => {});
    } else if (ctx.state === "running") {
      const now = ctx.currentTime;
      master.gain.cancelScheduledValues(now);
      master.gain.setValueAtTime(master.gain.value, now);
      master.gain.linearRampToValueAtTime(0.95, now + 0.15);
      updatePadGain();
      updateMusicGain();
      startMusicLoop();
      startEqLoop();
      syncDataset();
    }
  }

  document.addEventListener("pointerdown", unlockSaved, { passive: true });
  document.addEventListener("keydown", unlockSaved, { passive: true });

  document.addEventListener("visibilitychange", () => {
    if (!ctx) return;
    if (document.hidden) {
      stopEqLoop();
      stopMusicLoop();
      if (ctx.state === "running") ctx.suspend().catch(() => {});
    } else if (enabled) {
      ctx.resume().then(() => {
        startMusicLoop();
        startEqLoop();
        syncDataset();
      }).catch(() => {});
    }
    syncDataset();
  });

  // Event mapping from app.js
  document.addEventListener("speedfix:breaker", (e) => {
    const { index = 0, on = false } = e.detail || {};
    if (index >= 0 && index < 4) breakerState[index] = Boolean(on);
    syncPadVoices();
    if (!ready()) return;
    const tone = CHORD_TONES[index] || NOTE.C4;
    if (on) {
      pluck(tone, { gain: 0.14, dur: 0.5 });
      pluck(HARMONIES[index] || NOTE.E4, { t: ctx.currentTime + 0.04, gain: 0.09, dur: 0.55 });
    } else {
      pluck(tone * 0.75, { gain: 0.09, dur: 0.35, bend: 0.92 });
    }
  });

  document.addEventListener("speedfix:allfixed", () => {
    for (let i = 0; i < 4; i++) breakerState[i] = true;
    syncPadVoices();
    if (!ready()) return;
    const arp = [NOTE.C4, NOTE.E4, NOTE.G4, NOTE.B4, NOTE.D5, NOTE.Fs5, NOTE.G5];
    const t0 = ctx.currentTime;
    arp.forEach((f, i) => {
      bell(f, { t: t0 + i * 0.065, dur: 1.25, gain: 0.10 });
    });
    if (padFilter) {
      padFilter.frequency.cancelScheduledValues(t0);
      padFilter.frequency.setValueAtTime(padFilter.frequency.value, t0);
      padFilter.frequency.linearRampToValueAtTime(1600, t0 + 0.4);
      padFilter.frequency.exponentialRampToValueAtTime(820, t0 + 2.4);
    }
  });

  document.addEventListener("speedfix:reset", () => {
    for (let i = 0; i < 4; i++) breakerState[i] = false;
    syncPadVoices();
    if (!ready()) return;
    const desc = [NOTE.G5, NOTE.D5, NOTE.B4, NOTE.G4];
    const t0 = ctx.currentTime;
    desc.forEach((f, i) => {
      pluck(f, { t: t0 + i * 0.05, gain: 0.09, dur: 0.38 });
    });
  });

  document.addEventListener("speedfix:palette-open", () => {
    if (!ready()) return;
    whoosh(true);
    bell(NOTE.E5, { gain: 0.075, dur: 0.7 });
  });

  document.addEventListener("speedfix:palette-close", () => {
    if (!ready()) return;
    whoosh(false);
  });

  document.addEventListener("speedfix:audit", () => {
    if (!ready()) return;
    const t0 = ctx.currentTime;
    for (let i = 0; i < 8; i++) {
      const f = PENTA_HIGH[Math.floor(Math.random() * PENTA_HIGH.length)];
      pluck(f, { t: t0 + i * 0.04, gain: 0.075, dur: 0.25 });
    }
    bell(NOTE.G5, { t: t0 + 0.34, gain: 0.095, dur: 1.0 });
  });

  document.addEventListener("speedfix:copy", () => {
    if (!ready()) return;
    const t0 = ctx.currentTime;
    [NOTE.C5, NOTE.E5, NOTE.G5].forEach((f, i) => {
      pluck(f, { t: t0 + i * 0.07, gain: 0.10, dur: 0.45 });
    });
  });

  // Delegated UI sounds
  document.addEventListener("pointerover", (e) => {
    if (e.pointerType !== "mouse" || !ready()) return;
    if (e.target?.closest("a, button, summary, [role='switch']")) tick();
  }, { passive: true });

  document.addEventListener("click", (e) => {
    if (!ready()) return;
    const el = e.target?.closest("a, button");
    if (!el) return;
    if (el.matches(".breaker, #btn-master, #btn-sound, #pet-btn, #pet-ball")) return;
    if (el.id && el.id.startsWith("cmd-")) return;
    const f = CLICK_SCALE[clickIdx % CLICK_SCALE.length];
    clickIdx++;
    pluck(f, { gain: 0.08, dur: 0.32 });
  });

  document.addEventListener("toggle", (e) => {
    const d = e.target;
    if (!(d instanceof HTMLDetailsElement) || !d.classList.contains("faq-item")) return;
    if (!ready()) return;
    const t0 = ctx.currentTime;
    if (d.open) {
      pluck(NOTE.G4, { t: t0, gain: 0.085, dur: 0.3 });
      pluck(NOTE.D5, { t: t0 + 0.055, gain: 0.075, dur: 0.4 });
    } else {
      pluck(NOTE.D5, { t: t0, gain: 0.07, dur: 0.25 });
      pluck(NOTE.G4, { t: t0 + 0.055, gain: 0.06, dur: 0.3 });
    }
  }, { capture: true });

  // PayPal CTA sparkle on hover (throttled 3s)
  const paypalBtn = document.querySelector(".ticket-stub .btn-signal");
  if (paypalBtn) {
    paypalBtn.addEventListener("pointerenter", () => {
      if (!ready()) return;
      const nowMs = performance.now();
      if (nowMs - lastSparkleMs < 3000) return;
      lastSparkleMs = nowMs;
      const t0 = ctx.currentTime;
      [NOTE.E5, NOTE.Fs5, NOTE.G5].forEach((f, i) => {
        bell(f, { t: t0 + i * 0.05, gain: 0.06, dur: 0.8 });
      });
    });
  }

  // Section entrance bells (once per section per load, only when enabled)
  if ("IntersectionObserver" in window) {
    const sectionNotes = {
      top: NOTE.C5,
      findings: NOTE.D5,
      process: NOTE.E5,
      book: NOTE.G5,
      faq: NOTE.A5
    };
    const rung = new Set();
    const secIO = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        if (!entry.isIntersecting) return;
        const id = entry.target.id;
        if (!id || rung.has(id) || !ready()) return;
        rung.add(id);
        bell(sectionNotes[id], { gain: 0.065, dur: 0.9 });
      });
    }, { threshold: 0.35 });

    Object.keys(sectionNotes).forEach((id) => {
      const el = document.getElementById(id);
      if (el) secIO.observe(el);
    });
  }

  window.SFX = {
    enable,
    disable,
    toggle,
    isOn: () => enabled,
    isPadOn: () => padOn,
    isMusicOn: () => musicOn,
    setPad,
    setMusic,
    pet,
    play: { pluck, bell, tick, whoosh }
  };

  syncDataset();
})();

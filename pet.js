(() => {
  // BYTE: Interactive 16x16 pixel speed pup
  const LS_PET = "speedfix:pet";
  const LS_PETS = "speedfix:pets";
  const LS_HINT = "speedfix:hint";

  const PALETTE = {
    ".": null,
    k: "#1A0E08",
    o: "#FF6320",
    d: "#B83400",
    w: "#FFFFFF",
    n: "#090A0D",
    c: "#F2EFE9",
    p: "#FF8E96",
    m: "#00E599"
  };

  const BASE_ROWS = [
    ".... .... .... ....",
    "..kk .... .... kk..",
    ".kdd k... ...k ddk.",
    ".kdd okkk kkko ddk.",
    ".koo oooo oooo ook.",
    "kooo oooo oooo oook",
    "koow nooo ooow nook",
    "koon nooo ooon nook",
    "kpoo occn ncco oopk",
    ".koo occc ccco ook.",
    "..kd dddm mddd dk..",
    "..ko cccc cccc ok..",
    "..ko occc ccco ok..",
    "..ko oooo oooo ok..",
    "..ko ok.. ..ko ok..",
    "..kk kk.. ..kk kk.."
  ];

  const VARIANTS = {
    blinkR6: "kooo oooo oooo oook",
    happyR6: "kooo nooo ooon oook",
    happyR7: "koon onoo oono nook",
    tongueR9: ".koo occp pcco ook.",
    wagAR10: "..kd dddm mddd dk.o",
    wagAR11: "..ko cccc cccc oko.",
    wagBR11: "..ko cccc cccc okoo",
    legsBR14: "...k ok.. ..ko k...",
    legsBR15: "...k k... ...k k..."
  };

  function stripRow(r) {
    return r.replace(/ /g, "");
  }

  function buildFrame(opts = {}) {
    const eyes = opts.eyes || "open";
    const mouth = opts.mouth || "closed";
    const tail = opts.tail || "none";
    const legs = opts.legs || "A";

    const rows = BASE_ROWS.slice();
    if (eyes === "blink") rows[6] = VARIANTS.blinkR6;
    if (eyes === "happy") {
      rows[6] = VARIANTS.happyR6;
      rows[7] = VARIANTS.happyR7;
    }
    if (mouth === "tongue") rows[9] = VARIANTS.tongueR9;
    if (tail === "A") {
      rows[10] = VARIANTS.wagAR10;
      rows[11] = VARIANTS.wagAR11;
    } else if (tail === "B") {
      rows[11] = VARIANTS.wagBR11;
    }
    if (legs === "B") {
      rows[14] = VARIANTS.legsBR14;
      rows[15] = VARIANTS.legsBR15;
    }

    return rows.map((raw, idx) => {
      const s = stripRow(raw);
      if (s.length !== 16) console.error("BYTE sprite row length error at row " + idx + ": " + s.length);
      return s;
    });
  }

  const petEl = document.getElementById("pet");
  const petBtn = document.getElementById("pet-btn");
  const canvas = document.getElementById("pet-canvas");
  const bubbleEl = document.getElementById("pet-bubble");
  const ballEl = document.getElementById("pet-ball");
  const fxEl = document.getElementById("pet-fx");
  const shadowEl = petEl ? petEl.querySelector(".pet-shadow") : null;
  if (!petEl || !petBtn || !canvas || !bubbleEl || !fxEl) return;

  const ctx2d = canvas.getContext("2d");
  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const finePointer = window.matchMedia("(hover: hover) and (pointer: fine)").matches;

  let hiddenByUser = false;
  try { hiddenByUser = localStorage.getItem(LS_PET) === "off"; } catch { /* noop */ }

  let petCount = 0;
  try { petCount = parseInt(localStorage.getItem(LS_PETS) || "0", 10) || 0; } catch { /* noop */ }

  let fetchCount = 0;
  let lastFrameKey = "";
  const frameState = { eyes: "open", mouth: "closed", tail: "none", legs: "A" };

  function draw() {
    const key = `${frameState.eyes}|${frameState.mouth}|${frameState.tail}|${frameState.legs}|${window.SPEEDFIX_WASM ? "w" : "j"}`;
    if (key === lastFrameKey) return;
    lastFrameKey = key;
    ctx2d.clearRect(0, 0, 16, 16);

    const wasmSprite = window.SPEEDFIX_WASM?.composeByteSprite;
    if (wasmSprite) {
      const eyesMode = frameState.eyes === "blink" ? 1 : (frameState.eyes === "happy" ? 2 : 0);
      const mouthMode = frameState.mouth === "tongue" ? 1 : 0;
      const tailMode = frameState.tail === "A" ? 1 : (frameState.tail === "B" ? 2 : 0);
      const legsMode = frameState.legs === "B" ? 1 : 0;
      const flat = wasmSprite(eyesMode, mouthMode, tailMode, legsMode);
      for (let y = 0; y < 16; y++) {
        for (let x = 0; x < 16; x++) {
          const color = PALETTE[flat[y * 16 + x]];
          if (!color) continue;
          ctx2d.fillStyle = color;
          ctx2d.fillRect(x, y, 1, 1);
        }
      }
      return;
    }

    const rows = buildFrame(frameState);
    for (let y = 0; y < 16; y++) {
      const row = rows[y];
      for (let x = 0; x < 16; x++) {
        const ch = row[x];
        const color = PALETTE[ch];
        if (!color) continue;
        ctx2d.fillStyle = color;
        ctx2d.fillRect(x, y, 1, 1);
      }
    }
  }

  let state = "hidden";
  let x = 24;
  let targetX = 24;
  let hop = 0;
  let lift = 0;
  let dangle = 0;
  let facing = 0; // 0 right, 180 left
  let lastCursorX = 220;
  let lastInputMs = Date.now();
  let lastPlayOfferMs = 0;
  let lastPaypalBubbleMs = 0;
  let faqSpoke = false;
  let moveRaf = 0;
  let hopRaf = 0;
  let fallRaf = 0;
  let fallSound = null;
  let ballRaf = 0;
  let lastLegSwapMs = 0;
  let wagTimer = 0;
  let wagUntil = 0;
  let blinkTimer = 0;
  let bubbleTimer = 0;
  let sleepParticleTimer = 0;
  let snoreTimer = 0;
  let hoverTimer = 0;
  let holdTimer = 0;
  let heldLegTimer = 0;
  let heldFxTimer = 0;
  let heldVoiceTimer = 0;
  let pointerId = null;
  let isPointerDown = false;
  let pickedUp = false;
  let suppressNextClick = false;
  let downX = 0;
  let downY = 0;
  let lastDragX = 0;
  let dragVx = 0;
  let ballExpireTimer = 0;
  let ballActive = false;
  let ballX = 0;
  let ballY = 0;
  let ballCarrying = false;
  let ballFetching = false;
  let side = 1;

  function petWidth() {
    return window.innerWidth <= 640 ? 48 : 64;
  }

  function clampX(val) {
    return Math.max(8, Math.min(window.innerWidth - petWidth() - 8, val));
  }

  function setState(next) {
    state = next;
    petEl.dataset.state = next;
    petEl.dataset.visible = next === "hidden" ? "false" : "true";
  }

  function applyTransform() {
    const totalLift = hop + lift;
    petEl.style.transform = `translate3d(${x.toFixed(1)}px, 0, 0)`;
    petEl.style.setProperty("--lift", totalLift.toFixed(1) + "px");
    petEl.dataset.lift = String(Math.round(totalLift));
    petBtn.style.setProperty("--hop", (-totalLift).toFixed(1) + "px");
    petBtn.style.setProperty("--flip", facing + "deg");
    petBtn.style.setProperty("--dangle", dangle.toFixed(1) + "deg");
    if (shadowEl) {
      const sx = Math.max(0.28, 1 - totalLift / 420);
      const op = Math.max(0.18, 1 - totalLift / 520);
      shadowEl.style.transform = `scaleX(${sx.toFixed(2)})`;
      shadowEl.style.opacity = op.toFixed(2);
    }
    if (ballCarrying && ballEl) {
      const mouthX = facing === 180 ? x + 6 : x + petWidth() - 18;
      ballEl.style.transform = `translate3d(${mouthX.toFixed(1)}px, -22px, 0)`;
    }
    bubbleEl.classList.toggle("is-below", window.innerHeight - totalLift - petWidth() < 86);
  }

  function showBubble(text, ms = 2600) {
    if (state === "hidden") return;
    bubbleEl.textContent = text;
    bubbleEl.classList.add("is-show");
    // Flip bubble anchor edge cleanly if near right side of viewport
    bubbleEl.classList.toggle("is-right", x > window.innerWidth - 190);
    bubbleEl.classList.toggle("is-below", window.innerHeight - (hop + lift) - petWidth() < 86);
    if (bubbleTimer) clearTimeout(bubbleTimer);
    bubbleTimer = setTimeout(() => {
      bubbleEl.classList.remove("is-show");
    }, ms);
  }

  function spawnParticle(char, kind, customX, customY) {
    if (state === "hidden" || reduceMotion) return;
    const span = document.createElement("span");
    span.className = "pet-particle is-" + kind;
    span.textContent = char;
    const px = customX !== undefined ? customX : x + petWidth() * (0.25 + Math.random() * 0.5);
    const py = customY !== undefined ? customY : window.innerHeight - petWidth() - 18 - (hop + lift);
    span.style.left = px.toFixed(1) + "px";
    span.style.top = py.toFixed(1) + "px";
    const dx = kind === "dust"
      ? (customX !== undefined && customX < x + petWidth() / 2 ? -1 : 1) * (14 + Math.random() * 26)
      : (Math.random() - 0.5) * 32;
    span.style.setProperty("--dx", dx.toFixed(1) + "px");
    fxEl.appendChild(span);
    span.addEventListener("animationend", () => span.remove(), { once: true });
    setTimeout(() => span.remove(), 1100);
  }

  function pulseClass(cls, ms = 260) {
    if (reduceMotion) return;
    petBtn.classList.remove(cls);
    void petBtn.offsetWidth;
    petBtn.classList.add(cls);
    setTimeout(() => petBtn.classList.remove(cls), ms);
  }

  function doHop(height = 18, dur = 320, onLand) {
    if (reduceMotion) {
      if (onLand) onLand();
      return;
    }
    if (hopRaf) cancelAnimationFrame(hopRaf);
    const t0 = performance.now();
    pulseClass("is-stretch", 120);
    function tick(now) {
      const p = Math.min((now - t0) / dur, 1);
      hop = Math.sin(p * Math.PI) * height;
      applyTransform();
      if (p < 1) {
        hopRaf = requestAnimationFrame(tick);
      } else {
        hop = 0;
        hopRaf = 0;
        applyTransform();
        pulseClass("is-squash", 160);
        if (onLand) onLand();
      }
    }
    hopRaf = requestAnimationFrame(tick);
  }

  function startWag(ms = 1200) {
    if (reduceMotion) return;
    wagUntil = Math.max(wagUntil, Date.now() + ms);
    if (wagTimer) return;
    wagTimer = setInterval(() => {
      if (document.hidden || state === "sleep" || state === "hidden" || Date.now() > wagUntil) {
        clearInterval(wagTimer);
        wagTimer = 0;
        frameState.tail = "none";
        draw();
        return;
      }
      frameState.tail = frameState.tail === "A" ? "B" : "A";
      draw();
    }, 180);
  }

  function scheduleBlink() {
    if (blinkTimer) clearTimeout(blinkTimer);
    if (document.hidden || state === "hidden") return;
    const delay = 2800 + Math.random() * 3200;
    blinkTimer = setTimeout(() => {
      if (state !== "sleep" && state !== "happy" && state !== "hidden") {
        frameState.eyes = "blink";
        draw();
        setTimeout(() => {
          if (state !== "sleep" && state !== "happy") {
            frameState.eyes = "open";
            draw();
          }
        }, 120);
      }
      scheduleBlink();
    }, delay);
  }

  function startSleepFx() {
    stopSleepFx();
    if (reduceMotion) return;
    sleepParticleTimer = setInterval(() => {
      if (document.hidden || state !== "sleep") return;
      spawnParticle("z", "z");
    }, 1600);
    snoreTimer = setInterval(() => {
      if (document.hidden || state !== "sleep") return;
      window.SFX?.pet?.snore();
    }, 3600);
  }

  function stopSleepFx() {
    if (sleepParticleTimer) { clearInterval(sleepParticleTimer); sleepParticleTimer = 0; }
    if (snoreTimer) { clearInterval(snoreTimer); snoreTimer = 0; }
  }

  function enterSleep() {
    if (state === "hidden" || state === "sleep" || ballFetching) return;
    stopSleepFx();
    setState("sleep");
    frameState.eyes = "blink";
    frameState.mouth = "closed";
    frameState.tail = "none";
    frameState.legs = "A";
    draw();
    startSleepFx();
  }

  function wakeUp(quiet = false) {
    if (state !== "sleep" && state !== "sit") return;
    const wasSleep = state === "sleep";
    stopSleepFx();
    setState("idle");
    frameState.eyes = "open";
    draw();
    if (wasSleep) {
      pulseClass("is-stretch", 300);
      if (!quiet) window.SFX?.pet?.yip(0.9);
      startWag(900);
    }
  }

  function ensureMoveLoop() {
    if (reduceMotion || moveRaf || state === "hidden") return;
    function step() {
      if (document.hidden || state === "hidden") {
        moveRaf = 0;
        return;
      }
      const dist = targetX - x;
      const abs = Math.abs(dist);
      if (abs <= 2) {
        x = targetX;
        hop = 0;
        frameState.legs = "A";
        draw();
        applyTransform();
        moveRaf = 0;
        if (ballFetching && !ballCarrying) {
          // Pick up ball and head back to cursor
          ballCarrying = true;
          setState("fetch");
          targetX = clampX(lastCursorX - side * 64);
          ensureMoveLoop();
          return;
        }
        if (ballFetching && ballCarrying) {
          // Drop ball and celebrate
          ballFetching = false;
          ballCarrying = false;
          hideBall();
          fetchCount++;
          setState("happy");
          frameState.eyes = "happy";
          frameState.mouth = "tongue";
          draw();
          startWag(1600);
          window.SFX?.pet?.happy();
          doHop(16, 300);
          spawnParticle("♥", "heart");
          showBubble(`fetch #${fetchCount}! again?`);
          setTimeout(() => {
            if (state === "happy") {
              setState("idle");
              frameState.eyes = "open";
              frameState.mouth = "closed";
              draw();
            }
          }, 1800);
          return;
        }
        if (state === "walk" || state === "run") {
          setState("idle");
        }
        return;
      }

      const running = abs > 260 || ballFetching;
      const speed = running ? 5.5 : 2.2;
      facing = dist < 0 ? 180 : 0;
      x += Math.sign(dist) * Math.min(speed, abs);
      setState(running ? (ballFetching ? "fetch" : "run") : "walk");

      const now = performance.now();
      const legInterval = running ? 110 : 160;
      if (now - lastLegSwapMs >= legInterval) {
        lastLegSwapMs = now;
        frameState.legs = frameState.legs === "A" ? "B" : "A";
        if (running) hop = frameState.legs === "B" ? 3 : 0;
        draw();
        window.SFX?.pet?.step();
      }

      applyTransform();
      moveRaf = requestAnimationFrame(step);
    }
    moveRaf = requestAnimationFrame(step);
  }

  function hideBall() {
    ballActive = false;
    ballCarrying = false;
    ballFetching = false;
    if (ballRaf) { cancelAnimationFrame(ballRaf); ballRaf = 0; }
    if (ballExpireTimer) { clearTimeout(ballExpireTimer); ballExpireTimer = 0; }
    if (ballEl) ballEl.hidden = true;
  }

  function offerPlay(force = false) {
    if (!ballEl || state === "hidden" || ballFetching) return;
    if (!force && (state !== "idle" || Date.now() - lastPlayOfferMs < 40000)) return;
    lastPlayOfferMs = Date.now();
    ballActive = true;
    ballCarrying = false;
    ballX = clampX(x + (x > window.innerWidth / 2 ? -32 : petWidth() + 18));
    ballY = 0;
    ballEl.hidden = false;
    ballEl.style.transform = `translate3d(${ballX.toFixed(1)}px, 0px, 0)`;

    pulseClass("is-bow", 600);
    startWag(1600);
    window.SFX?.pet?.pant(3);
    showBubble("throw it? 🎾", 3600);

    if (ballExpireTimer) clearTimeout(ballExpireTimer);
    ballExpireTimer = setTimeout(() => {
      if (ballActive && !ballFetching) {
        hideBall();
      }
    }, 15000);
  }

  function throwBall() {
    if (!ballEl || !ballActive || ballFetching) return;
    if (ballExpireTimer) { clearTimeout(ballExpireTimer); ballExpireTimer = 0; }
    ballFetching = true;
    ballCarrying = false;
    setState("fetch");
    showBubble("got it!!", 1800);
    window.SFX?.pet?.pant(3);

    // Pick destination >= 280px away from current ballX
    const dir = ballX < window.innerWidth / 2 ? 1 : -1;
    const minDist = Math.min(280, Math.max(120, window.innerWidth - 100));
    const destX = clampX(ballX + dir * (minDist + Math.random() * 180));
    let vx = (destX - ballX) / 48;
    vx = Math.max(-9, Math.min(9, vx));
    if (Math.abs(vx) < 4) vx = dir * 6.5;
    let vy = -11;
    let bounces = 0;
    const gravity = 0.55;

    function tickBall() {
      if (document.hidden || state === "hidden") {
        hideBall();
        return;
      }
      ballX = Math.max(10, Math.min(window.innerWidth - 24, ballX + vx));
      ballY += vy;
      vy += gravity;
      if (ballY >= 0) {
        ballY = 0;
        if (bounces < 2) {
          bounces++;
          vy = -Math.abs(vy) * 0.45;
          vx *= 0.72;
          window.SFX?.pet?.boing();
        } else {
          vy = 0;
          vx = 0;
          ballEl.style.transform = `translate3d(${ballX.toFixed(1)}px, 0px, 0)`;
          ballRaf = 0;
          targetX = clampX(ballX - petWidth() / 2);
          ensureMoveLoop();
          return;
        }
      }
      ballEl.style.transform = `translate3d(${ballX.toFixed(1)}px, ${ballY.toFixed(1)}px, 0)`;
      ballRaf = requestAnimationFrame(tickBall);
    }
    ballRaf = requestAnimationFrame(tickBall);
  }

  function clearHeldTimers() {
    if (holdTimer) { clearTimeout(holdTimer); holdTimer = 0; }
    if (heldLegTimer) { clearInterval(heldLegTimer); heldLegTimer = 0; }
    if (heldFxTimer) { clearInterval(heldFxTimer); heldFxTimer = 0; }
    if (heldVoiceTimer) { clearInterval(heldVoiceTimer); heldVoiceTimer = 0; }
  }

  function startPickup(cx, cy) {
    if (state === "hidden") return;
    if (window.SFX && !window.SFX.isOn()) {
      window.SFX.enable();
    }
    pickedUp = true;
    lastInputMs = Date.now();
    if (hoverTimer) { clearTimeout(hoverTimer); hoverTimer = 0; }
    if (moveRaf) { cancelAnimationFrame(moveRaf); moveRaf = 0; }
    if (hopRaf) { cancelAnimationFrame(hopRaf); hopRaf = 0; }
    if (fallRaf) { cancelAnimationFrame(fallRaf); fallRaf = 0; }
    if (fallSound) { fallSound.stop(); fallSound = null; }
    stopSleepFx();
    hideBall();

    setState("held");
    petBtn.classList.remove("is-falling", "is-splat", "is-squash", "is-stretch", "is-bow", "is-wiggle", "is-tilt");
    petBtn.classList.add("is-held");

    frameState.eyes = "happy";
    frameState.mouth = "tongue";
    frameState.tail = "A";
    draw();

    x = clampX(cx - petWidth() / 2);
    lift = reduceMotion
      ? 0
      : Math.max(36, Math.min(window.innerHeight - petWidth() - 24, window.innerHeight - 12 - petWidth() / 2 - cy));
    hop = 0;
    dangle = 0;
    applyTransform();

    window.SFX?.pet?.pickup();

    const lines = ["wheee!! ♥", "up up up! ♪", "i'm flying!!", "hold me forever ♥", "*happy dangling*"];
    showBubble(lines[Math.floor(Math.random() * lines.length)], 2800);

    spawnParticle("♥", "heart");
    setTimeout(() => spawnParticle("♪", "note"), 90);
    setTimeout(() => spawnParticle("✦", "sparkle"), 180);

    heldLegTimer = setInterval(() => {
      if (state !== "held") return;
      frameState.legs = frameState.legs === "A" ? "B" : "A";
      frameState.tail = frameState.tail === "A" ? "B" : "A";
      draw();
    }, 95);

    let fxToggle = 0;
    heldFxTimer = setInterval(() => {
      if (state !== "held" || document.hidden) return;
      const kinds = [["♥", "heart"], ["♪", "note"], ["✦", "sparkle"]];
      const pick = kinds[fxToggle % kinds.length];
      fxToggle++;
      spawnParticle(pick[0], pick[1]);
    }, 460);

    heldVoiceTimer = setInterval(() => {
      if (state !== "held" || document.hidden) return;
      if (Math.random() < 0.5) window.SFX?.pet?.pant(2);
      else window.SFX?.pet?.yip(1.22);
    }, 1900);
  }

  function handleGroundHit(impactVy) {
    if (fallSound) { fallSound.stop(); fallSound = null; }
    const impact = Math.max(0.45, Math.min(1, impactVy / 20));
    setState("land");
    window.SFX?.pet?.thud(impact);
    pulseClass("is-splat", 420);

    frameState.eyes = "blink";
    frameState.mouth = "closed";
    frameState.legs = "A";
    draw();

    const footY = window.innerHeight - 16;
    const center = x + petWidth() / 2;
    for (let i = 0; i < 6; i++) {
      const sideSign = i % 2 === 0 ? -1 : 1;
      const offset = sideSign * (10 + Math.random() * 18);
      spawnParticle(i % 2 === 0 ? "•" : "▪", "dust", center + offset, footY);
    }

    applyTransform();

    if (impact > 0.55) {
      setTimeout(() => {
        if (state === "land") doHop(Math.round(impact * 18), 210);
      }, 130);
    }

    setTimeout(() => {
      if (state !== "land") return;
      frameState.eyes = "happy";
      draw();
      startWag(1200);
      const lines = ["oof! nailed it", "10/10 landing!", "*dusts off paws*", "again! drop me again!"];
      showBubble(lines[Math.floor(Math.random() * lines.length)], 2400);
    }, 320);

    setTimeout(() => {
      if (state === "land") {
        setState("idle");
        frameState.eyes = "open";
        frameState.mouth = "closed";
        draw();
      }
    }, 1300);
  }

  function releaseDrop() {
    clearHeldTimers();
    petBtn.classList.remove("is-held");
    dangle = 0;

    if (reduceMotion || lift <= 2) {
      lift = 0;
      hop = 0;
      setState("idle");
      frameState.eyes = "open";
      frameState.mouth = "closed";
      frameState.legs = "A";
      frameState.tail = "none";
      draw();
      applyTransform();
      window.SFX?.pet?.thud(0.5);
      showBubble("safe landing! ♥");
      return;
    }

    setState("fall");
    petBtn.classList.add("is-falling");
    frameState.eyes = "open";
    frameState.mouth = "tongue";
    draw();

    const fallLines = ["whoaaa!!", "incoming!!", "geronimo!!"];
    showBubble(fallLines[Math.floor(Math.random() * fallLines.length)], 1600);
    fallSound = window.SFX?.pet?.fall() || null;

    let vy = 0;
    let vx = Math.max(-9, Math.min(9, dragVx * 0.45));
    const gravity = 0.85;
    let lastFlail = performance.now();

    function stepFall() {
      if (document.hidden || state === "hidden") {
        if (fallSound) { fallSound.stop(); fallSound = null; }
        petBtn.classList.remove("is-falling");
        lift = 0;
        dangle = 0;
        fallRaf = 0;
        if (state !== "hidden") setState("idle");
        applyTransform();
        return;
      }

      const wasmFall = window.SPEEDFIX_WASM?.stepPetFall;
      if (wasmFall) {
        const res = wasmFall(lift, vy, x, vx, 8, window.innerWidth - petWidth() - 8, gravity);
        lift = res[0];
        vy = res[1];
        x = res[2];
        vx = res[3];
        dangle = res[4];
        const now = performance.now();
        if (now - lastFlail >= 75) {
          lastFlail = now;
          frameState.legs = frameState.legs === "A" ? "B" : "A";
          draw();
        }
        if (res[5] === 1) {
          lift = 0;
          dangle = 0;
          fallRaf = 0;
          petBtn.classList.remove("is-falling");
          handleGroundHit(vy);
          return;
        }
        applyTransform();
        fallRaf = requestAnimationFrame(stepFall);
        return;
      }

      vy += gravity;
      lift -= vy;
      x += vx;
      if (x < 8) {
        x = 8;
        vx = Math.abs(vx) * 0.5;
      } else if (x > window.innerWidth - petWidth() - 8) {
        x = window.innerWidth - petWidth() - 8;
        vx = -Math.abs(vx) * 0.5;
      }
      vx *= 0.985;
      dangle = Math.max(-18, Math.min(18, vx * 2.2));

      const now = performance.now();
      if (now - lastFlail >= 75) {
        lastFlail = now;
        frameState.legs = frameState.legs === "A" ? "B" : "A";
        draw();
      }

      if (lift <= 0) {
        lift = 0;
        dangle = 0;
        fallRaf = 0;
        petBtn.classList.remove("is-falling");
        handleGroundHit(vy);
        return;
      }

      applyTransform();
      fallRaf = requestAnimationFrame(stepFall);
    }

    fallRaf = requestAnimationFrame(stepFall);
  }

  function handlePetClick() {
    if (suppressNextClick) {
      suppressNextClick = false;
      return;
    }
    if (state === "held" || state === "fall" || state === "land") return;
    if (window.SFX && !window.SFX.isOn()) {
      window.SFX.enable();
    }
    lastInputMs = Date.now();
    if (state === "sleep" || state === "sit") stopSleepFx();
    setState("happy");
    frameState.eyes = "happy";
    frameState.mouth = "tongue";
    draw();
    startWag(1600);
    doHop(18, 320);

    for (let i = 0; i < 3; i++) {
      setTimeout(() => spawnParticle("♥", "heart"), i * 110);
    }

    petCount++;
    try { localStorage.setItem(LS_PETS, String(petCount)); } catch { /* noop */ }

    if (petCount % 10 === 0) {
      window.SFX?.pet?.bark();
      pulseClass("is-spin", 520);
      showBubble(`${petCount} pets! best day ever`);
    } else {
      window.SFX?.pet?.happy();
      const lines = [
        "yip! ♥",
        "again! again!",
        "*wags tail*",
        "1.80s or bust!",
        "you're my favorite human",
        "*happy zoomies*"
      ];
      showBubble(lines[Math.floor(Math.random() * lines.length)]);
    }

    setTimeout(() => {
      if (state === "happy") {
        setState("idle");
        frameState.eyes = "open";
        frameState.mouth = "closed";
        draw();
      }
    }, 1500);
  }

  function arrive() {
    if (hiddenByUser) {
      setState("hidden");
      return;
    }
    if (reduceMotion) {
      x = Math.max(12, window.innerWidth - petWidth() - 18);
      targetX = x;
      setState("idle");
      draw();
      applyTransform();
      if (window.SFX && !window.SFX.isOn()) {
        try {
          if (!localStorage.getItem(LS_HINT)) {
            showBubble("psst... tap me for sound 🔊", 4000);
            localStorage.setItem(LS_HINT, "1");
          }
        } catch { /* noop */ }
      }
      return;
    }

    x = 24;
    targetX = 24;
    hop = 120;
    setState("idle");
    draw();
    applyTransform();

    // Drop in with bounce
    const t0 = performance.now();
    function drop(now) {
      const p = Math.min((now - t0) / 520, 1);
      if (p < 0.68) {
        const k = p / 0.68;
        hop = (1 - k * k) * 120;
      } else {
        const k = (p - 0.68) / 0.32;
        hop = Math.sin(k * Math.PI) * 16;
      }
      applyTransform();
      if (p < 1) {
        requestAnimationFrame(drop);
      } else {
        hop = 0;
        applyTransform();
        pulseClass("is-squash", 160);
        window.SFX?.pet?.yip(1);
        startWag(1200);
        scheduleBlink();
        try {
          if (window.SFX && !window.SFX.isOn() && !localStorage.getItem(LS_HINT)) {
            showBubble("psst... tap me for sound 🔊", 4000);
            localStorage.setItem(LS_HINT, "1");
          }
        } catch { /* noop */ }
      }
    }
    requestAnimationFrame(drop);
  }

  function hidePet() {
    hiddenByUser = true;
    try { localStorage.setItem(LS_PET, "off"); } catch { /* noop */ }
    clearHeldTimers();
    stopSleepFx();
    hideBall();
    if (moveRaf) { cancelAnimationFrame(moveRaf); moveRaf = 0; }
    if (fallRaf) { cancelAnimationFrame(fallRaf); fallRaf = 0; }
    if (fallSound) { fallSound.stop(); fallSound = null; }
    if (blinkTimer) { clearTimeout(blinkTimer); blinkTimer = 0; }
    lift = 0;
    dangle = 0;
    petBtn.classList.remove("is-held", "is-falling", "is-splat");
    setState("hidden");
  }

  function showPet() {
    hiddenByUser = false;
    try { localStorage.setItem(LS_PET, "on"); } catch { /* noop */ }
    lastInputMs = Date.now();
    arrive();
  }

  function togglePet() {
    if (state === "hidden") showPet();
    else hidePet();
  }

  // Event listeners
  petBtn.addEventListener("pointerdown", (e) => {
    if (state === "hidden") return;
    if (e.pointerType === "mouse" && e.button !== 0) return;
    isPointerDown = true;
    pickedUp = false;
    pointerId = e.pointerId;
    downX = lastDragX = e.clientX;
    downY = e.clientY;
    dragVx = 0;
    try { petBtn.setPointerCapture(e.pointerId); } catch { /* noop */ }
    if (holdTimer) clearTimeout(holdTimer);
    holdTimer = setTimeout(() => {
      if (isPointerDown && !pickedUp) startPickup(downX, downY);
    }, 190);
  });

  petBtn.addEventListener("pointermove", (e) => {
    if (!isPointerDown || e.pointerId !== pointerId) return;
    if (!pickedUp) {
      if (Math.hypot(e.clientX - downX, e.clientY - downY) > 8) {
        if (holdTimer) { clearTimeout(holdTimer); holdTimer = 0; }
        startPickup(e.clientX, e.clientY);
      }
      return;
    }
    const dx = e.clientX - lastDragX;
    lastDragX = e.clientX;
    dragVx = dragVx * 0.55 + dx * 0.45;
    x = clampX(e.clientX - petWidth() / 2);
    if (!reduceMotion) {
      const desiredLift = Math.max(
        28,
        Math.min(window.innerHeight - petWidth() - 24, window.innerHeight - 12 - petWidth() / 2 - e.clientY)
      );
      lift = desiredLift;
      dangle = Math.max(-22, Math.min(22, -dragVx * 1.6));
      if (Math.abs(dx) > 1.5) facing = dx < 0 ? 180 : 0;
    }
    applyTransform();
  });

  function onPetPointerEnd(e) {
    if (!isPointerDown || e.pointerId !== pointerId) return;
    isPointerDown = false;
    if (holdTimer) { clearTimeout(holdTimer); holdTimer = 0; }
    try {
      if (petBtn.hasPointerCapture(e.pointerId)) petBtn.releasePointerCapture(e.pointerId);
    } catch { /* noop */ }
    if (pickedUp) {
      pickedUp = false;
      suppressNextClick = true;
      setTimeout(() => { suppressNextClick = false; }, 350);
      releaseDrop();
    }
  }

  petBtn.addEventListener("pointerup", onPetPointerEnd);
  petBtn.addEventListener("pointercancel", onPetPointerEnd);
  petBtn.addEventListener("contextmenu", (e) => e.preventDefault());
  petBtn.addEventListener("click", handlePetClick);
  if (ballEl) ballEl.addEventListener("click", throwBall);

  if (finePointer) {
    petBtn.addEventListener("pointerenter", () => {
      if (state === "hidden" || state === "sleep" || state === "held" || state === "fall" || state === "land") return;
      hoverTimer = setTimeout(() => {
        if (state === "hidden" || state === "sleep" || state === "held" || state === "fall" || state === "land") return;
        frameState.eyes = "happy";
        draw();
        window.SFX?.pet?.purr(1.2);
        spawnParticle("♥", "heart");
        showBubble("*purrs*... wait, I'm a dog");
        setTimeout(() => {
          if (state !== "happy" && state !== "sleep" && state !== "held") {
            frameState.eyes = "open";
            draw();
          }
        }, 1200);
      }, 650);
    });
    petBtn.addEventListener("pointerleave", () => {
      if (hoverTimer) { clearTimeout(hoverTimer); hoverTimer = 0; }
    });

    document.addEventListener("pointermove", (e) => {
      if (e.pointerType !== "mouse" || state === "hidden" || state === "held" || state === "fall" || state === "land") return;
      lastInputMs = Date.now();
      lastCursorX = e.clientX;
      if (state === "sleep" || state === "sit") wakeUp(false);
      if (reduceMotion || ballFetching) return;
      side = e.clientX > x + petWidth() / 2 ? 1 : -1;
      targetX = clampX(e.clientX - side * 64);
      ensureMoveLoop();
    }, { passive: true });
  }

  if (!finePointer && !reduceMotion) {
    document.addEventListener("pointerup", (e) => {
      if (e.pointerType === "mouse" || state === "hidden" || state === "held" || state === "fall" || state === "land" || ballFetching) return;
      if (e.target?.closest("#pet, #pet-ball")) return;
      lastInputMs = Date.now();
      if (state === "sleep" || state === "sit") wakeUp(false);
      setTimeout(() => {
        targetX = clampX(e.clientX - petWidth() / 2);
        ensureMoveLoop();
      }, 250);
    }, { passive: true });
  }

  document.addEventListener("keydown", () => {
    lastInputMs = Date.now();
    if (state === "sleep" || state === "sit") wakeUp(false);
  }, { passive: true });

  window.addEventListener("scroll", () => {
    lastInputMs = Date.now();
    if (state === "sleep" || state === "sit") wakeUp(true);
  }, { passive: true });

  window.addEventListener("resize", () => {
    if (state === "hidden") return;
    x = clampX(x);
    targetX = clampX(targetX);
    applyTransform();
  });

  document.addEventListener("visibilitychange", () => {
    if (state === "hidden") return;
    if (document.hidden) {
      enterSleep();
    } else if (state === "sleep") {
      wakeUp(true);
      window.SFX?.pet?.happy();
      startWag(1200);
    }
  });

  // Idle monitor (sit at 9s, play offer at 12s, sleep at 28s)
  setInterval(() => {
    if (document.hidden || state === "hidden" || state === "held" || state === "fall" || state === "land" || ballFetching) return;
    const idleMs = Date.now() - lastInputMs;
    if (idleMs > 28000 && state !== "sleep") {
      enterSleep();
    } else if (idleMs > 12000 && !reduceMotion && state === "idle" && !ballActive) {
      offerPlay(false);
    } else if (idleMs > 9000 && state === "idle") {
      setState("sit");
    }
  }, 1500);

  // Page event reactions
  document.addEventListener("speedfix:breaker", (e) => {
    if (state === "hidden") return;
    const { index = 0, on = false } = e.detail || {};
    if (state === "sleep" || state === "sit") wakeUp(true);
    if (on) {
      doHop(10, 220);
      startWag(1000);
      window.SFX?.pet?.yip(1 + index * 0.08);
    } else {
      frameState.eyes = "blink";
      draw();
      window.SFX?.pet?.whimper();
      if (Math.random() < 0.5) showBubble("aww");
      setTimeout(() => {
        if (state !== "sleep") {
          frameState.eyes = "open";
          draw();
        }
      }, 450);
    }
  });

  document.addEventListener("speedfix:allfixed", () => {
    if (state === "hidden") return;
    if (state === "sleep" || state === "sit") wakeUp(true);
    setState("happy");
    frameState.eyes = "happy";
    frameState.mouth = "tongue";
    draw();
    pulseClass("is-spin", 520);
    startWag(2200);
    doHop(22, 260, () => doHop(14, 220));
    for (let i = 0; i < 6; i++) {
      setTimeout(() => spawnParticle("✦", "sparkle"), i * 90);
    }
    window.SFX?.pet?.bark();
    setTimeout(() => window.SFX?.pet?.happy(), 240);
    showBubble("SUB-SECOND! 🎉", 3400);
    setTimeout(() => {
      if (state === "happy") {
        setState("idle");
        frameState.eyes = "open";
        frameState.mouth = "closed";
        draw();
      }
    }, 2400);
  });

  document.addEventListener("speedfix:palette-open", () => {
    if (state === "hidden") return;
    if (state === "sleep") wakeUp(true);
    setState("sit");
    pulseClass("is-tilt", 400);
    showBubble("ooh, commands?");
  });

  document.addEventListener("speedfix:copy", () => {
    if (state === "hidden") return;
    window.SFX?.pet?.yip(1.1);
    startWag(900);
    showBubble("copied! 💌");
  });

  document.addEventListener("speedfix:audit", () => {
    if (state === "hidden") return;
    window.SFX?.pet?.pant(2);
    startWag(900);
    showBubble("sniff sniff... clean!");
  });

  const paypalBtn = document.querySelector(".ticket-stub .btn-signal");
  if (paypalBtn) {
    paypalBtn.addEventListener("pointerenter", () => {
      if (state === "hidden") return;
      const now = Date.now();
      if (now - lastPaypalBubbleMs < 20000) return;
      lastPaypalBubbleMs = now;
      pulseClass("is-wiggle", 600);
      startWag(1200);
      showBubble("that one! that one!");
    });
  }

  if ("IntersectionObserver" in window) {
    const faq = document.getElementById("faq");
    if (faq) {
      const faqIO = new IntersectionObserver((entries) => {
        if (entries.some((en) => en.isIntersecting) && !faqSpoke && state !== "hidden") {
          faqSpoke = true;
          showBubble("questions? I only know 'sit'");
        }
      }, { threshold: 0.3 });
      faqIO.observe(faq);
    }
  }

  window.BYTE = {
    toggle: togglePet,
    play: () => {
      if (state === "hidden") showPet();
      setTimeout(() => offerPlay(true), state === "hidden" ? 600 : 20);
    },
    pet: handlePetClick,
    say: showBubble,
    getState: () => state,
    getLift: () => Math.round(lift)
  };

  // Arrive cleanly 1200ms after load
  if (document.readyState === "complete") {
    setTimeout(arrive, 1200);
  } else {
    window.addEventListener("load", () => setTimeout(arrive, 1200), { once: true });
  }
})();

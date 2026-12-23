(() => {
  'use strict';

  const ACT_DODGE_L = 1;
  const ACT_DODGE_R = 2;
  const ACT_BLOCK = 3;
  const ACT_PUNCH_L = 4;
  const ACT_PUNCH_R = 5;
  const ACT_SPECIAL = 6;

  const SFX_BELL = 1 << 0;
  const SFX_WHOOSH = 1 << 1;
  const SFX_HIT = 1 << 2;
  const SFX_COUNTER = 1 << 3;
  const SFX_BLOCK = 1 << 4;
  const SFX_TELEGRAPH = 1 << 5;
  const SFX_HURT = 1 << 6;
  const SFX_DODGE = 1 << 7;
  const SFX_STAR = 1 << 8;
  const SFX_COUNT = 1 << 9;
  const SFX_CROWD = 1 << 10;
  const SFX_WIN = 1 << 11;
  const SFX_LOSE = 1 << 12;

  const canvas = document.getElementById('game');
  const ctx = canvas.getContext('2d', { alpha: false });
  ctx.imageSmoothingEnabled = false;

  const loadingEl = document.getElementById('loading');
  const btnSound = document.getElementById('btnSound');
  const btnPause = document.getElementById('btnPause');
  const btnRestart = document.getElementById('btnRestart');
  const btnSpecial = document.getElementById('btnSpecial');
  const onlinePanel = document.getElementById('onlinePanel');
  const emoteBar = document.getElementById('emoteBar');
  const btnConnect = document.getElementById('btnConnect');
  const inName = document.getElementById('inName');
  const inRoom = document.getElementById('inRoom');
  const inWs = document.getElementById('inWs');
  const netRole = document.getElementById('netRole');
  const netRoomInfo = document.getElementById('netRoomInfo');
  const flowBg = document.getElementById('flowBg');

  // --- Audio: ElevenLabs MP3 auto-hook + procedural 8-bit fallback ---
  let audioCtx = null;
  let soundOn = true;
  const mp3Clips = {};
  const OPTIONAL_CLIPS = ['bell', 'punch_heavy', 'crowd_cheer', 'round_1', 'fight', 'counter', 'knockout', 'champion'];

  function preloadOptionalAudio() {
    // Only probes audio files when enabled via assets/config.json (keeps console zero-404!)
    OPTIONAL_CLIPS.forEach((id) => {
      const a = new Audio(`assets/audio/${id}.mp3`);
      a.preload = 'none';
      a.addEventListener('canplaythrough', () => { mp3Clips[id] = a; }, { once: true });
      a.addEventListener('error', () => {}, { once: true });
      a.load();
    });
  }

  function playClip(id) {
    if (!soundOn || !mp3Clips[id]) return false;
    try {
      const c = mp3Clips[id].cloneNode();
      c.volume = 0.65;
      c.play().catch(() => {});
      return true;
    } catch {
      return false;
    }
  }

  function ensureAudio() {
    if (!soundOn) return null;
    if (!audioCtx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return null;
      audioCtx = new AC();
    }
    if (audioCtx.state === 'suspended') audioCtx.resume().catch(() => {});
    return audioCtx;
  }

  function tone(f0, f1, dur, type = 'square', vol = 0.08, delay = 0) {
    const ac = ensureAudio();
    if (!ac) return;
    const t = ac.currentTime + delay;
    const o = ac.createOscillator();
    const g = ac.createGain();
    o.type = type;
    o.frequency.setValueAtTime(f0, t);
    if (f1 !== f0) o.frequency.exponentialRampToValueAtTime(Math.max(20, f1), t + dur);
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(vol, t + 0.008);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g);
    g.connect(ac.destination);
    o.start(t);
    o.stop(t + dur + 0.02);
  }

  function noise(dur, vol = 0.09, freq = 900, delay = 0) {
    const ac = ensureAudio();
    if (!ac) return;
    const t = ac.currentTime + delay;
    const len = Math.floor(ac.sampleRate * dur);
    const buf = ac.createBuffer(1, len, ac.sampleRate);
    const data = buf.getChannelData(0);
    for (let i = 0; i < len; i++) data[i] = Math.random() * 2 - 1;
    const src = ac.createBufferSource();
    src.buffer = buf;
    const f = ac.createBiquadFilter();
    f.type = 'bandpass';
    f.frequency.setValueAtTime(freq, t);
    const g = ac.createGain();
    g.gain.setValueAtTime(vol, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    src.connect(f);
    f.connect(g);
    g.connect(ac.destination);
    src.start(t);
  }

  function playSfxMask(mask) {
    if (!soundOn || !mask) return;
    if (mask & SFX_BELL) {
      if (!playClip('bell')) {
        tone(1180, 1140, 0.34, 'triangle', 0.10, 0);
        tone(2360, 2290, 0.20, 'sine', 0.05, 0);
      }
    }
    if (mask & SFX_WHOOSH) { noise(0.08, 0.05, 1300); tone(280, 120, 0.07, 'triangle', 0.04); }
    if (mask & SFX_HIT) { if (!playClip('punch_heavy')) { tone(220, 70, 0.11, 'square', 0.09); noise(0.09, 0.10, 950); } }
    if (mask & SFX_COUNTER) { tone(520, 1040, 0.10, 'square', 0.09); tone(780, 1560, 0.14, 'triangle', 0.09, 0.05); noise(0.16, 0.14, 1400); }
    if (mask & SFX_BLOCK) { tone(140, 68, 0.08, 'triangle', 0.10); noise(0.06, 0.08, 420); }
    if (mask & SFX_TELEGRAPH) { tone(880, 1240, 0.09, 'triangle', 0.07); }
    if (mask & SFX_HURT) { tone(150, 52, 0.22, 'sawtooth', 0.12); noise(0.16, 0.14, 520); }
    if (mask & SFX_DODGE) { tone(340, 520, 0.08, 'triangle', 0.05); }
    if (mask & SFX_STAR) {
      [523, 659, 784, 1047].forEach((n, i) => tone(n, n, 0.09, 'square', 0.06, i * 0.06));
    }
    if (mask & SFX_COUNT) { tone(420, 400, 0.12, 'square', 0.07); }
    if (mask & SFX_CROWD) { if (!playClip('crowd_cheer')) { noise(0.55, 0.06, 1200); } }
    if (mask & SFX_WIN) {
      if (!playClip('knockout')) {
        [523, 659, 784, 1047].forEach((n, i) => tone(n, n, 0.14, 'square', 0.07, i * 0.11));
      }
    }
    if (mask & SFX_LOSE) {
      [392, 349, 311, 262].forEach((n, i) => tone(n, n * 0.95, 0.20, 'sawtooth', 0.07, i * 0.16));
    }
  }

  function vibrate(level) {
    if (!level || !navigator.vibrate) return;
    try {
      navigator.vibrate(level === 3 ? [40, 20, 60] : level === 2 ? 32 : 14);
    } catch {}
  }

  // Optional Google Flow arena art check (atmospheric stadium backdrop around the ring!)
  function tryLoadFlowBg() {
    const img = new Image();
    img.onload = () => {
      const bd = document.getElementById('flowBackdrop');
      if (bd) {
        bd.style.backgroundImage = `url("${img.src}")`;
        bd.classList.add('loaded');
      }
      flowBg.src = img.src;
      flowBg.style.display = 'block';
    };
    img.onerror = () => {};
    img.src = 'assets/flow/arena_pedrada.webp';
  }

  // --- WASM + Network State ---
  let wasm = null;
  let fbView = null;
  let imgData = null;
  let mode = 0;
  let ws = null;
  let myRole = '';
  let lastStars = -1;

  function sendInput(playerIdx, act, down) {
    ensureAudio();
    if (!wasm) return;
    if (mode === 2 && ws && ws.readyState === WebSocket.OPEN) {
      if (myRole === 'p1' || myRole === 'p2') {
        ws.send(JSON.stringify({ t: 'input', a: act, d: down ? 1 : 0 }));
      }
      return;
    }
    wasm.game_input(playerIdx, act, down ? 1 : 0);
  }

  // --- Read Discord .boxe deep-link params ---
  const qs = new URLSearchParams(location.search);
  const urlRoom = (qs.get('room') || '').toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 6);
  const urlName = (qs.get('name') || '').slice(0, 14);
  const urlRole = (qs.get('role') || '').toLowerCase();
  const urlVs = (qs.get('vs') || '').slice(0, 14);
  const urlWs = (qs.get('ws') || '').trim();
  const autoOnline = qs.get('mode') === 'online' || !!urlRoom;

  function connectOnline() {
    const url = (inWs.value || '').trim() || `ws://${location.hostname || 'localhost'}:8080`;
    if (ws) { try { ws.close(); } catch {} ws = null; }
    netRole.textContent = `Conectando em ${url}...`;
    try {
      ws = new WebSocket(url);
      ws.binaryType = 'arraybuffer';
    } catch {
      netRole.textContent = 'URL WebSocket invalida.';
      return;
    }

    ws.addEventListener('open', () => {
      ws.send(JSON.stringify({
        t: 'join',
        room: (inRoom.value || 'RING').toUpperCase(),
        name: (inName.value || 'BOXEADOR').trim(),
        role: urlRole || '',
      }));
    });

    ws.addEventListener('message', (ev) => {
      if (typeof ev.data === 'string') {
        try {
          const msg = JSON.parse(ev.data);
          if (msg.t === 'role') {
            myRole = msg.role;
            const label = myRole === 'p1'
              ? 'Voce: P1 (Canto Azul)'
              : myRole === 'p2'
                ? 'Voce: P2 (Canto Vermelho)'
                : myRole === 'spec'
                  ? 'Voce: Plateia (so assistindo & torcendo!)'
                  : 'Voce: Fila Rei do Ringue (torcida)';
            netRole.textContent = urlVs && (myRole === 'p1' || myRole === 'p2')
              ? `${label} | Duelo vs ${urlVs}`
              : label;
          } else if (msg.t === 'room') {
            netRoomInfo.textContent = `Sala ${msg.code} | ${msg.p1 || '...'} vs ${msg.p2 || '...'} | Fila: ${msg.queue} | Total: ${msg.total}`;
          } else if (msg.t === 'match_end') {
            netRole.textContent = `Fim! ${msg.winner} venceu ${msg.loser} (${msg.reason})!`;
          } else if (msg.t === 'emote' && wasm) {
            wasm.game_emote(msg.e || 1);
          }
        } catch {}
        return;
      }

      if (wasm && ev.data instanceof ArrayBuffer && ev.data.byteLength >= 32) {
        const bytes = new Uint8Array(ev.data);
        const snapPtr = wasm.game_net_buf_ptr();
        new Uint8Array(wasm.memory.buffer, snapPtr, 28).set(bytes.subarray(0, 28));
        wasm.game_apply_net(snapPtr, 28);
        const sfxMask = new DataView(ev.data).getUint32(28, true);
        playSfxMask(sfxMask);
      }
    });

    ws.addEventListener('close', () => {
      myRole = '';
      netRole.textContent = 'Desconectado (inicie ringue-server ou informe WSS)';
    });

    ws.addEventListener('error', () => {
      netRole.textContent = 'Nao foi possivel conectar ao servidor multiplayer.';
    });
  }

  // Optional ElevenLabs / Google Flow assets enabled by web/assets/config.json
  async function loadOptionalConfig() {
    try {
      const r = await fetch('assets/config.json', { cache: 'no-store' });
      if (!r.ok) return;
      const cfg = await r.json();
      if (cfg.elevenlabsAudio) preloadOptionalAudio();
      if (cfg.flowBg) tryLoadFlowBg();
    } catch {}
  }

  // --- Boot WASM ---
  async function boot() {
    inWs.value = urlWs || (location.protocol === 'https:' ? 'wss://SEU-SERVIDOR-RINGUE' : 'ws://localhost:8080');
    if (urlName) inName.value = urlName;
    if (urlRoom) inRoom.value = urlRoom;
    loadOptionalConfig();

    const resp = await fetch('ringue_wasm.wasm');
    const bytes = await resp.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
    wasm.game_init();
    const w = wasm.fb_width();
    const h = wasm.fb_height();
    canvas.width = w;
    canvas.height = h;
    imgData = ctx.createImageData(w, h);
    loadingEl.style.display = 'none';

    if (autoOnline) {
      document.querySelectorAll('[data-mode]').forEach((b) => {
        b.classList.toggle('active', b.getAttribute('data-mode') === '2');
      });
      mode = 2;
      onlinePanel.classList.add('open');
      emoteBar.classList.add('open');
      wasm.game_set_mode(2, 0);
      if (urlWs || location.protocol === 'http:') {
        connectOnline();
      } else {
        netRole.textContent = `Sala ${urlRoom || 'RING'} pronta! Informe o servidor WSS acima e clique em Conectar.`;
      }
    }

    let lastTs = performance.now();
    function frame(ts) {
      const dt = Math.min(50, Math.max(1, ts - lastTs));
      lastTs = ts;
      pollGamepad();

      if (mode !== 2 || !ws || ws.readyState !== WebSocket.OPEN) {
        const sfxMask = wasm.game_tick(dt);
        playSfxMask(sfxMask);
        vibrate(wasm.game_haptic());
      } else {
        // Keep ambient crowd animations lively even between server packets
        wasm.game_tick(0.0);
      }

      const stars = wasm.game_stars();
      if (stars !== lastStars) {
        lastStars = stars;
        btnSpecial.classList.toggle('ready', stars > 0);
        btnSpecial.innerHTML = stars > 0 ? `★ ESP (${stars})<span>ESPAÇO</span>` : `★ ESP<span>ESPAÇO</span>`;
      }

      wasm.game_render();
      const ptr = wasm.fb_ptr();
      fbView = new Uint8ClampedArray(wasm.memory.buffer, ptr, w * h * 4);
      imgData.data.set(fbView);
      ctx.putImageData(imgData, 0, 0);
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }

  // --- Mode switching ---
  document.querySelectorAll('[data-mode]').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('[data-mode]').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      mode = Number(btn.getAttribute('data-mode'));
      onlinePanel.classList.toggle('open', mode === 2);
      emoteBar.classList.toggle('open', mode === 2);
      if (wasm) wasm.game_set_mode(mode, 0);
    });
  });

  btnConnect.addEventListener('click', connectOnline);
  btnSound.addEventListener('click', () => {
    soundOn = !soundOn;
    btnSound.textContent = soundOn ? 'Som: ON' : 'Som: OFF';
    btnSound.classList.toggle('active', soundOn);
    if (soundOn) ensureAudio();
  });
  btnPause.addEventListener('click', () => {
    if (wasm) wasm.game_pause_toggle();
  });
  btnRestart.addEventListener('click', () => {
    if (wasm) wasm.game_start();
  });

  document.querySelectorAll('[data-emote]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const code = Number(btn.getAttribute('data-emote'));
      if (mode === 2 && ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ t: 'emote', e: code }));
      } else if (wasm) {
        wasm.game_emote(code);
      }
    });
  });

  // --- Keyboard (PC Solo & 2P Local) ---
  const soloMap = {
    ArrowLeft: ACT_DODGE_L, KeyA: ACT_DODGE_L,
    ArrowRight: ACT_DODGE_R, KeyD: ACT_DODGE_R,
    ArrowDown: ACT_BLOCK, KeyS: ACT_BLOCK,
    KeyJ: ACT_PUNCH_L, KeyZ: ACT_PUNCH_L,
    KeyK: ACT_PUNCH_R, KeyX: ACT_PUNCH_R,
    Space: ACT_SPECIAL, ArrowUp: ACT_SPECIAL, KeyW: ACT_SPECIAL, Enter: ACT_SPECIAL,
  };
  const p1Map = { KeyA: ACT_DODGE_L, KeyD: ACT_DODGE_R, KeyS: ACT_BLOCK, KeyF: ACT_PUNCH_L, KeyG: ACT_PUNCH_R, KeyW: ACT_SPECIAL, Space: ACT_SPECIAL };
  const p2Map = { ArrowLeft: ACT_DODGE_L, ArrowRight: ACT_DODGE_R, ArrowDown: ACT_BLOCK, KeyK: ACT_PUNCH_L, KeyL: ACT_PUNCH_R, ArrowUp: ACT_SPECIAL, Enter: ACT_SPECIAL };

  window.addEventListener('keydown', (e) => {
    if (document.activeElement && document.activeElement.tagName === 'INPUT') return;
    if (e.code === 'KeyP') { if (wasm) wasm.game_pause_toggle(); return; }
    if (e.code === 'KeyM') { btnSound.click(); return; }

    if (mode === 1) {
      const a1 = p1Map[e.code];
      const a2 = p2Map[e.code];
      if (a1 && (!e.repeat || a1 === ACT_BLOCK)) { e.preventDefault(); sendInput(0, a1, true); }
      if (a2 && (!e.repeat || a2 === ACT_BLOCK)) { e.preventDefault(); sendInput(1, a2, true); }
      return;
    }

    const act = soloMap[e.code];
    if (!act) return;
    if (e.code === 'Space' || e.code.startsWith('Arrow')) e.preventDefault();
    if (e.repeat && act !== ACT_BLOCK) return;
    sendInput(0, act, true);
    const el = document.querySelector(`[data-act="${act}"]`);
    if (el) el.classList.add('pressed');
  });

  window.addEventListener('keyup', (e) => {
    if (mode === 1) {
      if (p1Map[e.code] === ACT_BLOCK) sendInput(0, ACT_BLOCK, false);
      if (p2Map[e.code] === ACT_BLOCK) sendInput(1, ACT_BLOCK, false);
      return;
    }
    const act = soloMap[e.code];
    if (!act) return;
    if (act === ACT_BLOCK) sendInput(0, ACT_BLOCK, false);
    const el = document.querySelector(`[data-act="${act}"]`);
    if (el) el.classList.remove('pressed');
  });

  // --- On-screen touch buttons ---
  document.querySelectorAll('[data-act]').forEach((btn) => {
    const act = Number(btn.getAttribute('data-act'));
    btn.addEventListener('pointerdown', (e) => {
      e.preventDefault();
      btn.classList.add('pressed');
      sendInput(0, act, true);
    });
    const up = () => {
      btn.classList.remove('pressed');
      if (act === ACT_BLOCK) sendInput(0, ACT_BLOCK, false);
    };
    btn.addEventListener('pointerup', up);
    btn.addEventListener('pointerleave', up);
    btn.addEventListener('pointercancel', up);
  });

  // --- Direct canvas touch gestures (swipe dodge / tap punch) ---
  let touchStart = null;
  canvas.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    ensureAudio();
    if (!wasm) return;
    const st = wasm.game_state();
    if (st === 0 || st === 6 || st === 7 || st === 8 || st === 4) {
      sendInput(0, ACT_SPECIAL, true);
      return;
    }
    touchStart = { x: e.clientX, y: e.clientY, t: performance.now() };
  });

  canvas.addEventListener('pointerup', (e) => {
    if (!touchStart) return;
    const dx = e.clientX - touchStart.x;
    const dy = e.clientY - touchStart.y;
    const rect = canvas.getBoundingClientRect();
    touchStart = null;
    if (Math.abs(dx) > 28 && Math.abs(dx) > Math.abs(dy)) {
      sendInput(0, dx < 0 ? ACT_DODGE_L : ACT_DODGE_R, true);
    } else if (dy > 28) {
      sendInput(0, ACT_BLOCK, true);
      setTimeout(() => sendInput(0, ACT_BLOCK, false), 320);
    } else {
      const rx = (e.clientX - rect.left) / rect.width;
      if (rx < 0.35) sendInput(0, ACT_PUNCH_L, true);
      else if (rx > 0.65) sendInput(0, ACT_PUNCH_R, true);
      else sendInput(0, ACT_SPECIAL, true);
    }
  });

  // --- Gamepad API (PC Xbox / PlayStation / USB controllers) ---
  let gpPrev = {};
  function pollGamepad() {
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    const gp = pads && pads[0];
    if (!gp) return;
    const check = (key, pressed, act) => {
      if (pressed && !gpPrev[key]) sendInput(0, act, true);
      if (!pressed && gpPrev[key] && act === ACT_BLOCK) sendInput(0, act, false);
      gpPrev[key] = pressed;
    };
    const ax = gp.axes[0] || 0;
    const ay = gp.axes[1] || 0;
    check('l', gp.buttons[14]?.pressed || ax < -0.5, ACT_DODGE_L);
    check('r', gp.buttons[15]?.pressed || ax > 0.5, ACT_DODGE_R);
    check('d', gp.buttons[13]?.pressed || ay > 0.5 || gp.buttons[4]?.pressed, ACT_BLOCK);
    check('x', gp.buttons[2]?.pressed || gp.buttons[0]?.pressed, ACT_PUNCH_L);
    check('b', gp.buttons[1]?.pressed || gp.buttons[5]?.pressed, ACT_PUNCH_R);
    check('y', gp.buttons[3]?.pressed || gp.buttons[9]?.pressed, ACT_SPECIAL);
  }

  boot().catch((err) => {
    loadingEl.textContent = 'ERRO AO CARREGAR WASM';
    console.error(err);
  });
})();

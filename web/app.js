(() => {
  'use strict';

  const ACT_DODGE_L = 1;
  const ACT_DODGE_R = 2;
  const ACT_BLOCK = 3;
  const ACT_PUNCH_L = 4;
  const ACT_PUNCH_R = 5;
  const ACT_SPECIAL = 6;
  const ACT_BODY_L = 8;
  const ACT_BODY_R = 9;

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
  const SFX_PERFECT = 1 << 13;
  const SFX_GUARD_BREAK = 1 << 14;
  const SFX_FURY = 1 << 15;
  const SFX_FEINT = 1 << 16;

  const SNAP_LEN = 48;

  const STATE_TITLE = 0;
  const STATE_INTRO = 1;
  const STATE_FIGHT = 2;
  const STATE_OPP_DOWN = 3;
  const STATE_PLAYER_DOWN = 4;
  const STATE_ROUND_END = 5;
  const STATE_WIN = 6;
  const STATE_CHAMPION = 7;
  const STATE_GAME_OVER = 8;

  const RIVAL_META = [
    { name: 'PEDRADA', full: 'JOÃO "PEDRADA"', record: '4-1-0', tip: 'Guarda alta? Bata no corpo! Baixa? Na cabeça!' },
    { name: 'RAIO', full: 'BRUNA "RAIO"', record: '11-0-0', tip: 'Cuidado com as fintas! Só esquive quando piscar !' },
    { name: 'MARTELO', full: 'TITÃ "MARTELO"', record: '24-0-0', tip: 'Ele adapta a guarda! Alterne cabeça, corpo e esquiva perfeita.' },
  ];

  // --- DOM refs ---
  const stageWrap = document.getElementById('stageWrap');
  const outerBg = document.getElementById('outerBg');
  const arenaArt = document.getElementById('arenaArt');
  const canvas = document.getElementById('game');
  const ctx = canvas.getContext('2d', { alpha: true });
  ctx.imageSmoothingEnabled = false;

  const loadingEl = document.getElementById('loading');
  const hudEl = document.getElementById('hud');
  const p1Corner = document.getElementById('p1Corner');
  const p2Corner = document.getElementById('p2Corner');
  const p1Name = document.getElementById('p1Name');
  const p2Name = document.getElementById('p2Name');
  const p1Hp = document.getElementById('p1Hp');
  const p1Trail = document.getElementById('p1Trail');
  const p1Stam = document.getElementById('p1Stam');
  const p2Hp = document.getElementById('p2Hp');
  const p2Trail = document.getElementById('p2Trail');
  const p2Guard = document.getElementById('p2Guard');
  const p2Fury = document.getElementById('p2Fury');
  const hudPing = document.getElementById('hudPing');
  const starEls = Array.from(document.querySelectorAll('#p1Stars .star'));
  const kdEls = [document.getElementById('kd1'), document.getElementById('kd2'), document.getElementById('kd3')];
  const hudRound = document.getElementById('hudRound');
  const hudTime = document.getElementById('hudTime');
  const hudScore = document.getElementById('hudScore');
  const comboBadge = document.getElementById('comboBadge');
  const comboNum = document.getElementById('comboNum');

  const ovTitle = document.getElementById('ovTitle');
  const ovIntro = document.getElementById('ovIntro');
  const introMeta = document.getElementById('introMeta');
  const introMain = document.getElementById('introMain');
  const introTip = document.getElementById('introTip');
  const ovCount = document.getElementById('ovCount');
  const countCard = document.getElementById('countCard');
  const countLabel = document.getElementById('countLabel');
  const countNum = document.getElementById('countNum');
  const mashWrap = document.getElementById('mashWrap');
  const mashTip = document.getElementById('mashTip');
  const mashFill = document.getElementById('mashFill');
  const ovRoundEnd = document.getElementById('ovRoundEnd');
  const ovVerdict = document.getElementById('ovVerdict');
  const verdictCard = document.getElementById('verdictCard');
  const verdictSub = document.getElementById('verdictSub');
  const verdictTitle = document.getElementById('verdictTitle');
  const verdictScore = document.getElementById('verdictScore');
  const btnVerdictNext = document.getElementById('btnVerdictNext');
  const btnVerdictMenu = document.getElementById('btnVerdictMenu');
  const ovPause = document.getElementById('ovPause');

  const btnSound = document.getElementById('btnSound');
  const cornerTools = document.getElementById('cornerTools');
  const mobileBar = document.getElementById('mobileBar');
  const rivalCards = Array.from(document.querySelectorAll('.rival-card'));

  const SVG_SOUND_ON = '<svg viewBox="0 0 24 24"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/><path d="M18.8 5.2a9.5 9.5 0 0 1 0 13.6"/></svg>';
  const SVG_SOUND_OFF = '<svg viewBox="0 0 24 24"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M22 9l-6 6M16 9l6 6"/></svg>';

  function placeCornerTools() {
    if (!cornerTools || !mobileBar) return;
    if (window.matchMedia('(max-width: 680px)').matches) {
      if (cornerTools.parentElement !== mobileBar) mobileBar.appendChild(cornerTools);
    } else if (cornerTools.parentElement !== document.body) {
      document.body.insertBefore(cornerTools, document.body.firstChild.nextSibling);
    }
  }
  placeCornerTools();
  window.addEventListener('resize', placeCornerTools);
  const btnPadToggle = document.getElementById('btnPadToggle');
  const btnPause = document.getElementById('btnPause');
  const btnMenu = document.getElementById('btnMenu');
  const btnStart = document.getElementById('btnStart');
  const btnMode2P = document.getElementById('btnMode2P');
  const btnModeOnline = document.getElementById('btnModeOnline');
  const btnResume = document.getElementById('btnResume');
  const btnPauseRestart = document.getElementById('btnPauseRestart');
  const touchDock = document.getElementById('touchDock');
  const btnSpecial = document.getElementById('btnSpecial');
  const keyEsp = document.getElementById('keyEsp');

  const onlineDrawer = document.getElementById('onlineDrawer');
  const btnCloseOnline = document.getElementById('btnCloseOnline');
  const emoteBar = document.getElementById('emoteBar');
  const btnConnect = document.getElementById('btnConnect');
  const btnCopyInvite = document.getElementById('btnCopyInvite');
  const inName = document.getElementById('inName');
  const inRoom = document.getElementById('inRoom');
  const inWs = document.getElementById('inWs');
  const netRole = document.getElementById('netRole');
  const netRoomInfo = document.getElementById('netRoomInfo');

  // --- Arena backdrop sync ---
  let flowBgLoaded = false;
  function setupArenaArt() {
    outerBg.style.backgroundImage = `url("assets/flow/arena_pedrada.webp")`;
    arenaArt.addEventListener('load', () => { flowBgLoaded = true; });
    arenaArt.addEventListener('error', () => {
      flowBgLoaded = false;
      arenaArt.style.display = 'none';
    });
    if (arenaArt.complete && arenaArt.naturalWidth > 0) flowBgLoaded = true;
  }

  // --- Audio: ElevenLabs MP3 hook + Punchy Web Audio arcade synth ---
  let audioCtx = null;
  let noiseBuf = null;
  let soundOn = true;
  let comboPitchStep = 0;
  const mp3Clips = {};
  const OPTIONAL_CLIPS = ['bell', 'punch_heavy', 'crowd_cheer', 'round_1', 'fight', 'counter', 'knockout', 'champion'];

  function preloadOptionalAudio() {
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
      const len = Math.floor(audioCtx.sampleRate * 0.6);
      noiseBuf = audioCtx.createBuffer(1, len, audioCtx.sampleRate);
      const d = noiseBuf.getChannelData(0);
      let b0 = 0;
      for (let i = 0; i < len; i++) {
        const w = Math.random() * 2 - 1;
        b0 = 0.92 * b0 + w * 0.25;
        d[i] = w * 0.5 + b0 * 0.5;
      }
    }
    if (audioCtx.state === 'suspended') audioCtx.resume().catch(() => {});
    return audioCtx;
  }

  function tone(f0, f1, dur, type = 'triangle', vol = 0.1, delay = 0) {
    const ac = ensureAudio();
    if (!ac) return;
    const t = ac.currentTime + delay;
    const o = ac.createOscillator();
    const g = ac.createGain();
    o.type = type;
    o.frequency.setValueAtTime(f0, t);
    if (f1 !== f0) o.frequency.exponentialRampToValueAtTime(Math.max(24, f1), t + dur);
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(vol, t + 0.006);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g);
    g.connect(ac.destination);
    o.start(t);
    o.stop(t + dur + 0.02);
  }

  function slap(dur, vol, freq, q = 1.1, delay = 0) {
    const ac = ensureAudio();
    if (!ac || !noiseBuf) return;
    const t = ac.currentTime + delay;
    const src = ac.createBufferSource();
    src.buffer = noiseBuf;
    const f = ac.createBiquadFilter();
    f.type = 'bandpass';
    f.frequency.setValueAtTime(freq, t);
    f.Q.value = q;
    const g = ac.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(vol, t + 0.005);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    src.connect(f);
    f.connect(g);
    g.connect(ac.destination);
    src.start(t);
    src.stop(t + dur + 0.02);
  }

  function playSfxMask(mask) {
    if (!soundOn || !mask) return;
    if (mask & SFX_BELL) {
      if (!playClip('bell')) {
        tone(1046, 1020, 0.55, 'triangle', 0.11, 0);
        tone(2092, 2060, 0.36, 'sine', 0.06, 0);
        tone(3136, 3080, 0.18, 'sine', 0.03, 0);
      }
    }
    if (mask & SFX_WHOOSH) {
      slap(0.07, 0.09, 1450, 0.8);
      tone(280, 95, 0.06, 'sine', 0.045);
    }
    if (mask & SFX_HIT) {
      if (!playClip('punch_heavy')) {
        const pitch = 1 + Math.min(comboPitchStep, 6) * 0.06;
        // Meatier leather thump + bass punch!
        tone(145 * pitch, 42, 0.13, 'triangle', 0.19);
        tone(260 * pitch, 90, 0.07, 'square', 0.06);
        slap(0.09, 0.22, 920 * pitch, 0.9);
      }
    }
    if (mask & SFX_COUNTER) {
      tone(160, 36, 0.18, 'triangle', 0.22);
      tone(520, 1080, 0.09, 'square', 0.07);
      tone(780, 1560, 0.16, 'triangle', 0.09, 0.04);
      slap(0.16, 0.25, 1300, 0.85);
    }
    if (mask & SFX_BLOCK) {
      tone(110, 48, 0.08, 'triangle', 0.14);
      slap(0.06, 0.14, 380, 1.4);
    }
    if (mask & SFX_TELEGRAPH) {
      tone(660, 1040, 0.085, 'triangle', 0.08);
      tone(1320, 1560, 0.06, 'sine', 0.04, 0.02);
    }
    if (mask & SFX_HURT) {
      tone(135, 38, 0.22, 'sawtooth', 0.14);
      slap(0.16, 0.24, 460, 0.9);
    }
    if (mask & SFX_DODGE) {
      slap(0.08, 0.06, 1800, 1.6);
      tone(300, 520, 0.06, 'sine', 0.05);
    }
    if (mask & SFX_STAR) {
      [523, 659, 784, 1047].forEach((n, i) => tone(n, n * 1.02, 0.11, 'triangle', 0.09, i * 0.045));
    }
    if (mask & SFX_COUNT) {
      tone(392, 360, 0.14, 'triangle', 0.10);
      slap(0.04, 0.06, 600, 1.2);
    }
    if (mask & SFX_CROWD) {
      if (!playClip('crowd_cheer')) {
        slap(0.55, 0.10, 1050, 0.55);
      }
    }
    if (mask & SFX_WIN) {
      if (!playClip('knockout')) {
        [523, 659, 784, 1047].forEach((n, i) => tone(n, n, 0.18, 'triangle', 0.09, i * 0.09));
      }
    }
    if (mask & SFX_LOSE) {
      [392, 349, 311, 233].forEach((n, i) => tone(n, n * 0.92, 0.22, 'sawtooth', 0.07, i * 0.14));
    }
    if (mask & SFX_PERFECT) {
      // Shimmering slow-mo perfect dodge chime!
      tone(587, 1175, 0.18, 'sine', 0.14, 0);
      tone(880, 1760, 0.24, 'triangle', 0.11, 0.03);
      slap(0.14, 0.10, 2200, 1.5);
    }
    if (mask & SFX_GUARD_BREAK) {
      // Glass/shield shatter crunch!
      tone(220, 48, 0.22, 'sawtooth', 0.16, 0);
      tone(920, 180, 0.16, 'square', 0.08, 0.02);
      slap(0.20, 0.26, 1500, 0.6);
    }
    if (mask & SFX_FURY) {
      tone(110, 220, 0.30, 'sawtooth', 0.12, 0);
      tone(220, 110, 0.25, 'triangle', 0.10, 0.12);
    }
    if (mask & SFX_FEINT) {
      slap(0.05, 0.06, 2100, 1.8);
    }
  }

  function vibrate(level) {
    if (!level || !navigator.vibrate) return;
    try {
      navigator.vibrate(level === 3 ? [36, 18, 52] : level === 2 ? 26 : 12);
    } catch {}
  }

  // --- WASM + Network State ---
  let wasm = null;
  let fbView = null;
  let imgData = null;
  let mode = 0;
  let selectedOpp = 0;
  let ws = null;
  let myRole = '';
  let roomP1Name = 'P1';
  let roomP2Name = 'P2';
  let pingTimer = null;
  let lastPingMs = -1;
  let reconnectTries = 0;
  let reconnectTimer = null;
  let manualClose = false;
  let lastState = -1;
  let lastStars = -1;
  let lastSec = -1;
  let lastScore = -1;
  let lastCombo = -1;
  let lastCount = -1;
  let trailP1 = 100;
  let trailP2 = 100;

  // Discord .boxe deep-link params
  const qs = new URLSearchParams(location.search);
  const urlRoom = (qs.get('room') || '').toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 6);
  const urlName = (qs.get('name') || '').slice(0, 14);
  const urlRole = (qs.get('role') || '').toLowerCase();
  const urlVs = (qs.get('vs') || '').slice(0, 14);
  const urlWs = (qs.get('ws') || '').trim();
  const autoOnline = qs.get('mode') === 'online' || !!urlRoom;

  function setOverlay(el, show) {
    el.classList.toggle('show', !!show);
  }

  function highlightAct(act, on) {
    const k = document.querySelector(`[data-k="${act}"]`);
    if (k) k.classList.toggle('lit', on);
    const b = document.querySelector(`.tbtn[data-act="${act}"]`);
    if (b) b.classList.toggle('pressed', on);
  }

  function sendInput(playerIdx, act, down) {
    ensureAudio();
    if (!wasm) return;
    if (playerIdx === 0) highlightAct(act, down);
    if (mode === 2 && ws && ws.readyState === WebSocket.OPEN) {
      if (myRole === 'p1' || myRole === 'p2') {
        ws.send(JSON.stringify({ t: 'input', a: act, d: down ? 1 : 0 }));
      }
      return;
    }
    wasm.game_input(playerIdx, act, down ? 1 : 0);
  }

  function stopPing() {
    if (pingTimer) { clearInterval(pingTimer); pingTimer = null; }
    lastPingMs = -1;
    hudPing.classList.remove('on');
  }

  function startPing() {
    stopPing();
    pingTimer = setInterval(() => {
      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ t: 'ping', ts: Math.floor(performance.now()) }));
      }
    }, 2000);
  }

  function connectOnline(isRetry = false) {
    const url = (inWs.value || '').trim() || `ws://${location.hostname || 'localhost'}:8080`;
    manualClose = false;
    if (reconnectTimer) { clearTimeout(reconnectTimer); reconnectTimer = null; }
    if (!isRetry) reconnectTries = 0;
    if (ws) { try { ws.close(); } catch {} ws = null; }
    stopPing();
    netRole.textContent = isRetry ? `Reconectando (${reconnectTries}/3)...` : `Conectando em ${url}...`;
    try {
      ws = new WebSocket(url);
      ws.binaryType = 'arraybuffer';
    } catch {
      netRole.textContent = 'URL WebSocket inválida.';
      return;
    }

    ws.addEventListener('open', () => {
      reconnectTries = 0;
      ws.send(JSON.stringify({
        t: 'join',
        room: (inRoom.value || 'RING').toUpperCase(),
        name: (inName.value || 'BOXEADOR').trim(),
        role: urlRole || myRole || '',
      }));
      startPing();
    });

    ws.addEventListener('message', (ev) => {
      if (typeof ev.data === 'string') {
        try {
          const msg = JSON.parse(ev.data);
          if (msg.t === 'pong' && typeof msg.ts === 'number') {
            lastPingMs = Math.max(1, Math.round(performance.now() - msg.ts));
            hudPing.textContent = `${lastPingMs} ms`;
            hudPing.classList.add('on');
            hudPing.classList.toggle('warn', lastPingMs >= 80 && lastPingMs < 150);
            hudPing.classList.toggle('bad', lastPingMs >= 150);
          } else if (msg.t === 'role') {
            myRole = msg.role;
            if (wasm && wasm.game_set_viewer) {
              wasm.game_set_viewer(myRole === 'p2' ? 1 : 0);
            }
            const label = myRole === 'p1'
              ? 'Você: P1 (Canto Azul)'
              : myRole === 'p2'
                ? 'Você: P2 (Canto Vermelho)'
                : myRole === 'spec'
                  ? 'Plateia (torcendo!)'
                  : 'Na fila Rei do Ringue';
            netRole.textContent = urlVs && (myRole === 'p1' || myRole === 'p2')
              ? `${label} · vs ${urlVs}`
              : label;
          } else if (msg.t === 'room') {
            roomP1Name = (msg.p1 || 'P1').toUpperCase().slice(0, 10);
            roomP2Name = (msg.p2 || 'P2').toUpperCase().slice(0, 10);
            netRoomInfo.textContent = `Sala ${msg.code} · ${msg.p1 || '...'} vs ${msg.p2 || '...'} · Fila: ${msg.queue}`;
          } else if (msg.t === 'match_end') {
            netRole.textContent = `${msg.winner} venceu ${msg.loser} (${msg.reason})!`;
          } else if (msg.t === 'emote' && wasm) {
            wasm.game_emote(msg.e || 1);
          }
        } catch {}
        return;
      }

      if (wasm && ev.data instanceof ArrayBuffer && ev.data.byteLength >= 32) {
        const bytes = new Uint8Array(ev.data);
        const snapLen = ev.data.byteLength >= SNAP_LEN + 4 ? SNAP_LEN : (ev.data.byteLength >= 44 ? 40 : 28);
        const snapPtr = wasm.game_net_buf_ptr();
        new Uint8Array(wasm.memory.buffer, snapPtr, snapLen).set(bytes.subarray(0, snapLen));
        wasm.game_apply_net(snapPtr, snapLen);
        const sfxMask = new DataView(ev.data).getUint32(snapLen, true);
        playSfxMask(sfxMask);
      }
    });

    ws.addEventListener('close', () => {
      stopPing();
      if (manualClose || mode !== 2) {
        myRole = '';
        if (wasm && wasm.game_set_viewer) wasm.game_set_viewer(0);
        netRole.textContent = 'Desconectado';
        return;
      }
      if (reconnectTries < 3) {
        reconnectTries += 1;
        const delay = reconnectTries * 1200;
        netRole.textContent = `Conexão caiu · tentando em ${Math.round(delay / 1000)}s...`;
        reconnectTimer = setTimeout(() => connectOnline(true), delay);
      } else {
        myRole = '';
        if (wasm && wasm.game_set_viewer) wasm.game_set_viewer(0);
        netRole.textContent = 'Desconectado';
      }
    });

    ws.addEventListener('error', () => {
      netRole.textContent = 'Falha ao conectar no servidor.';
    });
  }

  function syncHud() {
    if (!wasm) return;
    const st = wasm.game_state();
    const paused = wasm.game_paused() !== 0;
    const oppIdx = wasm.game_opp_index();
    const meta = RIVAL_META[oppIdx] || RIVAL_META[0];
    stageWrap.setAttribute('data-opp', String(oppIdx));

    // Toggle HUD visibility
    const showHud = st !== STATE_TITLE;
    hudEl.classList.toggle('visible', showHud);
    rivalCards.forEach((c) => c.classList.toggle('active', Number(c.getAttribute('data-opp')) === oppIdx));

    // Symmetric P2 perspective swaps HUD slots so left = YOU, right = OPPONENT always!
    const isP2View = mode === 2 && myRole === 'p2';
    if (mode === 1) {
      p1Corner.textContent = 'P1';
      p2Corner.textContent = 'P2';
      p1Name.textContent = 'P1';
      p2Name.textContent = 'P2';
    } else if (mode === 2) {
      p1Corner.textContent = isP2View ? 'P2' : 'P1';
      p2Corner.textContent = isP2View ? 'P1' : 'P2';
      p1Name.textContent = isP2View ? roomP2Name : roomP1Name;
      p2Name.textContent = isP2View ? roomP1Name : roomP2Name;
    } else {
      p1Corner.textContent = 'P1';
      p2Corner.textContent = 'RIVAL';
      p1Name.textContent = 'VOCÊ';
      p2Name.textContent = meta.name;
    }

    // Bars + delayed damage trails (swapped cleanly in P2 view!)
    const hpRaw1 = wasm.game_p1_hp() / Math.max(1, wasm.game_p1_max_hp()) * 100;
    const hpRaw2 = wasm.game_p2_hp() / Math.max(1, wasm.game_p2_max_hp()) * 100;
    const h1 = Math.max(0, Math.min(100, isP2View ? hpRaw2 : hpRaw1));
    const h2 = Math.max(0, Math.min(100, isP2View ? hpRaw1 : hpRaw2));
    p1Hp.style.width = `${h1}%`;
    p2Hp.style.width = `${h2}%`;
    p1Hp.classList.toggle('warn', h1 <= 45 && h1 > 22);
    p1Hp.classList.toggle('crit', h1 <= 22);

    if (h1 > trailP1) trailP1 = h1;
    else trailP1 += (h1 - trailP1) * 0.08;
    if (h2 > trailP2) trailP2 = h2;
    else trailP2 += (h2 - trailP2) * 0.08;
    p1Trail.style.width = `${Math.max(h1, trailP1)}%`;
    p2Trail.style.width = `${Math.max(h2, trailP2)}%`;

    const myStam = isP2View && wasm.game_p2_stamina ? wasm.game_p2_stamina() : wasm.game_p1_stamina();
    const stam = Math.max(0, Math.min(100, myStam));
    p1Stam.style.width = `${stam}%`;
    const myExhaust = isP2View
      ? (wasm.game_p2_exhaust ? wasm.game_p2_exhaust() !== 0 : false)
      : (wasm.game_p1_exhaust() !== 0);
    p1Stam.classList.toggle('exhausted', myExhaust);

    // Opponent Guard Zone & Fury Chips
    const oppGuardZone = wasm.game_p2_guard_zone
      ? (isP2View ? wasm.game_p1_guard_zone() : wasm.game_p2_guard_zone())
      : (wasm.game_p2_guarding() ? 1 : 0);
    const oppGuardBroken = wasm.game_p2_guard_break
      ? (isP2View ? wasm.game_p1_guard_break() !== 0 : wasm.game_p2_guard_break() !== 0)
      : false;
    const oppFury = wasm.game_p2_fury
      ? (isP2View ? wasm.game_p1_fury() !== 0 : wasm.game_p2_fury() !== 0)
      : false;

    if (oppGuardBroken) {
      p2Guard.textContent = 'QUEBROU!';
      p2Guard.className = 'guard-chip on broken';
    } else if (oppGuardZone === 1) {
      p2Guard.textContent = 'G. ALTA';
      p2Guard.className = 'guard-chip on';
    } else if (oppGuardZone === 2) {
      p2Guard.textContent = 'G. BAIXA';
      p2Guard.className = 'guard-chip on low';
    } else {
      p2Guard.className = 'guard-chip';
    }
    p2Fury.classList.toggle('on', oppFury);

    const kds = isP2View ? wasm.game_p1_kds() : wasm.game_p2_kds();
    kdEls.forEach((el, i) => el.classList.toggle('on', i < kds));

    const stars = wasm.game_stars();
    if (stars !== lastStars) {
      lastStars = stars;
      starEls.forEach((el, i) => el.classList.toggle('on', i < stars));
      btnSpecial.classList.toggle('ready', stars > 0);
      keyEsp.classList.toggle('ready', stars > 0);
      btnSpecial.innerHTML = stars > 0
        ? `★ Esp (${stars})<small>Espaço</small>`
        : `★ Esp<small>Espaço</small>`;
    }

    const r = wasm.game_round();
    const mr = wasm.game_max_rounds();
    hudRound.textContent = `R${r}/${mr}`;

    const sec = Math.max(0, Math.ceil(wasm.game_round_time()));
    if (sec !== lastSec) {
      lastSec = sec;
      const m = Math.floor(sec / 60);
      const s = String(sec % 60).padStart(2, '0');
      hudTime.textContent = `${m}:${s}`;
      hudTime.classList.toggle('low', sec <= 10);
    }

    const score = wasm.game_score();
    if (score !== lastScore) {
      lastScore = score;
      hudScore.textContent = String(Math.min(99999, score)).padStart(5, '0');
    }

    const combo = wasm.game_combo();
    comboPitchStep = combo;
    if (combo !== lastCombo) {
      lastCombo = combo;
      if (combo >= 2 && st === STATE_FIGHT) {
        comboNum.textContent = `${combo}×`;
        comboBadge.classList.add('show');
      } else {
        comboBadge.classList.remove('show');
      }
    }

    // Overlays
    setOverlay(ovTitle, st === STATE_TITLE);
    setOverlay(ovIntro, st === STATE_INTRO);
    setOverlay(ovCount, st === STATE_OPP_DOWN || st === STATE_PLAYER_DOWN);
    setOverlay(ovRoundEnd, st === STATE_ROUND_END);
    setOverlay(ovVerdict, st === STATE_WIN || st === STATE_CHAMPION || st === STATE_GAME_OVER);
    setOverlay(ovPause, paused);

    if (st === STATE_INTRO) {
      introMeta.textContent = mode === 1
        ? 'DUELO LOCAL · P1 VS P2'
        : mode === 2
          ? `${roomP1Name} VS ${roomP2Name}`
          : `${meta.full} · ${meta.record}`;
      introMain.textContent = wasm.game_state_timer() > 0.55 ? `ROUND ${r}` : 'LUTE!';
      introMain.style.color = wasm.game_state_timer() > 0.55 ? '#f5b82e' : '#42e388';
      introTip.textContent = mode === 0 ? meta.tip : 'Golpe no corpo fura defesa alta · siga a seta < >!';
    }

    if (st === STATE_OPP_DOWN || st === STATE_PLAYER_DOWN) {
      const rc = wasm.game_ref_count();
      const isP1Down = st === STATE_PLAYER_DOWN;
      const isMyDown = mode === 2 ? (isP2View ? !isP1Down : isP1Down) : isP1Down;
      const downName = mode === 1
        ? (isP1Down ? 'P1' : 'P2')
        : mode === 2
          ? (isP1Down ? roomP1Name : roomP2Name)
          : meta.name;
      countCard.classList.toggle('red', isMyDown);
      countCard.classList.toggle('green', !isMyDown);
      countLabel.textContent = isMyDown ? 'VOCÊ CAIU!' : `${downName} NO CHÃO!`;
      countNum.textContent = rc === 0 ? '!' : String(Math.min(10, rc));
      countNum.classList.toggle('danger', isMyDown);
      const showMash = mode === 1 ? true : isMyDown;
      mashWrap.style.display = showMash ? 'block' : 'none';
      if (showMash) {
        const kdsDown = isP1Down ? wasm.game_p1_round_kds() : wasm.game_p2_round_kds();
        if (kdsDown >= 3) {
          mashTip.textContent = '3 QUEDAS — NOCAUTE TÉCNICO!';
          mashFill.style.width = '0%';
        } else {
          mashTip.textContent = mode === 1 && !isP1Down
            ? 'P2: aperte ENTER ou SOCO para levantar!'
            : 'Aperte ESPAÇO ou SOCO para levantar!';
          mashFill.style.width = `${Math.min(100, wasm.game_mash())}%`;
        }
      }
      if (rc !== lastCount) {
        lastCount = rc;
      }
    }

    if (st !== lastState) {
      lastState = st;
      if (mode === 2 && (st === STATE_WIN || st === STATE_CHAMPION || st === STATE_GAME_OVER)) {
        const p2Won = st === STATE_GAME_OVER;
        const winnerName = p2Won ? roomP2Name : roomP1Name;
        const iWon = myRole === 'p2' ? p2Won : myRole === 'p1' ? !p2Won : true;
        verdictCard.className = myRole === 'spec' || myRole === 'queue'
          ? 'banner-card'
          : (iWon ? 'banner-card green' : 'banner-card red');
        verdictSub.textContent = wasm.game_round_time() <= 0 ? 'Por Decisão!' : 'Nocaute!';
        verdictTitle.textContent = myRole === 'spec' || myRole === 'queue'
          ? `${winnerName}!`
          : (iWon ? 'Vitória' : 'Derrota');
        verdictScore.textContent = `${roomP1Name} vs ${roomP2Name}`;
        btnVerdictNext.textContent = 'Próxima em 3s...';
      } else if (st === STATE_WIN) {
        verdictCard.className = 'banner-card green';
        verdictSub.textContent = mode === 1 ? 'P1 Venceu!' : 'Nocaute!';
        verdictTitle.textContent = mode === 1 ? 'Vitória P1' : 'Vitória';
        verdictScore.textContent = `${String(score).padStart(5, '0')} PTS`;
        btnVerdictNext.textContent = mode === 0 && oppIdx + 1 < RIVAL_META.length ? 'Próximo Rival' : 'Revanche';
      } else if (st === STATE_CHAMPION) {
        verdictCard.className = 'banner-card';
        verdictSub.textContent = 'Cinturão de Ouro';
        verdictTitle.textContent = 'Campeão!';
        verdictScore.textContent = `${String(score).padStart(5, '0')} PTS`;
        btnVerdictNext.textContent = 'Jogar de novo';
      } else if (st === STATE_GAME_OVER) {
        verdictCard.className = mode === 1 ? 'banner-card green' : 'banner-card red';
        verdictSub.textContent = mode === 1 ? 'P2 Venceu!' : 'Fim de Luta';
        verdictTitle.textContent = mode === 1 ? 'Vitória P2' : 'Derrota';
        verdictScore.textContent = `${String(score).padStart(5, '0')} PTS`;
        btnVerdictNext.textContent = 'Revanche';
      }
      if (st === STATE_FIGHT) {
        trailP1 = h1;
        trailP2 = h2;
      }
    }
  }

  async function loadOptionalConfig() {
    try {
      const r = await fetch('assets/config.json', { cache: 'no-store' });
      if (!r.ok) return;
      const cfg = await r.json();
      if (cfg.elevenlabsAudio) preloadOptionalAudio();
      if (cfg.flowBg === false) {
        arenaArt.style.display = 'none';
        flowBgLoaded = false;
      }
    } catch {}
  }

  async function boot() {
    setupArenaArt();
    inWs.value = urlWs || (location.protocol === 'https:' ? 'wss://SEU-SERVIDOR-RINGUE' : 'ws://localhost:8080');
    if (urlName) inName.value = urlName;
    if (urlRoom) inRoom.value = urlRoom;
    await loadOptionalConfig();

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
      mode = 2;
      wasm.game_set_mode(2, 0);
      onlineDrawer.classList.add('open');
      emoteBar.classList.add('open');
      if (urlWs || location.protocol === 'http:') {
        connectOnline();
      } else {
        netRole.textContent = `Sala ${urlRoom || 'RING'} pronta · informe o WSS e conecte.`;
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
        // Silky 60–120fps visual animation ticks between server packets!
        if (wasm.game_tick_fx) wasm.game_tick_fx(dt);
      }

      if (wasm.game_render_transparent) {
        wasm.game_render_transparent(flowBgLoaded ? 1 : 0);
      } else {
        wasm.game_render();
      }
      const ptr = wasm.fb_ptr();
      fbView = new Uint8ClampedArray(wasm.memory.buffer, ptr, w * h * 4);
      imgData.data.set(fbView);
      ctx.putImageData(imgData, 0, 0);

      syncHud();
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }

  // --- Title & Navigation UI ---
  document.querySelectorAll('.rival-card').forEach((card) => {
    card.addEventListener('click', () => {
      ensureAudio();
      document.querySelectorAll('.rival-card').forEach((c) => c.classList.remove('active'));
      card.classList.add('active');
      selectedOpp = Number(card.getAttribute('data-opp'));
      stageWrap.setAttribute('data-opp', String(selectedOpp));
      if (wasm && wasm.game_select_opp) wasm.game_select_opp(selectedOpp);
    });
  });

  btnStart.addEventListener('click', () => {
    ensureAudio();
    mode = 0;
    onlineDrawer.classList.remove('open');
    emoteBar.classList.remove('open');
    if (wasm) {
      wasm.game_set_mode(0, selectedOpp);
      if (wasm.game_start_opp) wasm.game_start_opp(selectedOpp);
      else wasm.game_start();
    }
  });

  btnMode2P.addEventListener('click', () => {
    ensureAudio();
    mode = 1;
    onlineDrawer.classList.remove('open');
    emoteBar.classList.remove('open');
    if (wasm) {
      wasm.game_set_mode(1, 0);
      wasm.game_start();
    }
  });

  btnModeOnline.addEventListener('click', () => {
    ensureAudio();
    mode = 2;
    onlineDrawer.classList.add('open');
    emoteBar.classList.add('open');
    if (wasm) wasm.game_set_mode(2, 0);
  });

  btnCloseOnline.addEventListener('click', () => {
    onlineDrawer.classList.remove('open');
    if (wasm && wasm.game_state() === STATE_TITLE && (!ws || ws.readyState !== WebSocket.OPEN)) {
      mode = 0;
      wasm.game_set_mode(0, selectedOpp);
    }
  });

  btnConnect.addEventListener('click', () => connectOnline(false));

  btnCopyInvite.addEventListener('click', async () => {
    const code = (inRoom.value || 'RING').toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 6) || 'RING';
    const base = `${location.origin}${location.pathname}`;
    const u = new URL(base);
    u.searchParams.set('mode', 'online');
    u.searchParams.set('room', code);
    const wsv = (inWs.value || '').trim();
    if (wsv && !wsv.includes('SEU-SERVIDOR')) u.searchParams.set('ws', wsv);
    try {
      await navigator.clipboard.writeText(u.toString());
      btnCopyInvite.textContent = 'Copiado!';
      setTimeout(() => { btnCopyInvite.textContent = 'Copiar link'; }, 1400);
    } catch {
      btnCopyInvite.textContent = code;
    }
  });

  btnSound.addEventListener('click', () => {
    soundOn = !soundOn;
    btnSound.innerHTML = soundOn ? SVG_SOUND_ON : SVG_SOUND_OFF;
    btnSound.classList.toggle('off', !soundOn);
    if (soundOn) ensureAudio();
  });

  btnPadToggle.addEventListener('click', () => {
    const open = touchDock.classList.toggle('show');
    btnPadToggle.classList.toggle('active', open);
  });

  btnPause.addEventListener('click', () => {
    if (wasm) wasm.game_pause_toggle();
  });

  btnResume.addEventListener('click', () => {
    if (wasm) wasm.game_pause_toggle();
  });

  btnPauseRestart.addEventListener('click', () => {
    if (wasm) {
      if (wasm.game_start_opp) wasm.game_start_opp(selectedOpp);
      else wasm.game_start();
    }
  });

  function goMenu() {
    manualClose = true;
    stopPing();
    if (ws) { try { ws.close(); } catch {} ws = null; }
    if (wasm && wasm.game_set_viewer) wasm.game_set_viewer(0);
    if (wasm) wasm.game_set_mode(mode === 2 ? 0 : mode, selectedOpp);
    if (mode === 2) {
      onlineDrawer.classList.remove('open');
      mode = 0;
    }
  }
  btnMenu.addEventListener('click', goMenu);
  btnVerdictMenu.addEventListener('click', goMenu);

  btnVerdictNext.addEventListener('click', () => {
    ensureAudio();
    sendInput(0, ACT_SPECIAL, true);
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

  // --- Keyboard (PC Solo & 2P Local with Head + Body punches!) ---
  const soloMap = {
    ArrowLeft: ACT_DODGE_L, KeyA: ACT_DODGE_L,
    ArrowRight: ACT_DODGE_R, KeyD: ACT_DODGE_R,
    ArrowDown: ACT_BLOCK, KeyS: ACT_BLOCK,
    KeyJ: ACT_PUNCH_L, KeyZ: ACT_PUNCH_L,
    KeyK: ACT_PUNCH_R, KeyX: ACT_PUNCH_R,
    KeyU: ACT_BODY_L, KeyQ: ACT_BODY_L,
    KeyI: ACT_BODY_R, KeyE: ACT_BODY_R,
    Space: ACT_SPECIAL, ArrowUp: ACT_SPECIAL, KeyW: ACT_SPECIAL, Enter: ACT_SPECIAL,
  };
  const p1Map = { KeyA: ACT_DODGE_L, KeyD: ACT_DODGE_R, KeyS: ACT_BLOCK, KeyF: ACT_PUNCH_L, KeyG: ACT_PUNCH_R, KeyR: ACT_BODY_L, KeyT: ACT_BODY_R, KeyW: ACT_SPECIAL, Space: ACT_SPECIAL };
  const p2Map = { ArrowLeft: ACT_DODGE_L, ArrowRight: ACT_DODGE_R, ArrowDown: ACT_BLOCK, KeyK: ACT_PUNCH_L, KeyL: ACT_PUNCH_R, KeyI: ACT_BODY_L, KeyO: ACT_BODY_R, ArrowUp: ACT_SPECIAL, Enter: ACT_SPECIAL };

  window.addEventListener('keydown', (e) => {
    if (document.activeElement && document.activeElement.tagName === 'INPUT') return;
    if (e.code === 'KeyP' || e.code === 'Escape') {
      if (onlineDrawer.classList.contains('open')) { onlineDrawer.classList.remove('open'); return; }
      if (wasm) wasm.game_pause_toggle();
      return;
    }
    if (e.code === 'KeyM') { btnSound.click(); return; }

    if (mode === 1) {
      const a1 = p1Map[e.code];
      const a2 = p2Map[e.code];
      if (a1 && (!e.repeat || a1 === ACT_BLOCK)) { e.preventDefault(); sendInput(0, a1, true); }
      if (a2 && (!e.repeat || a2 === ACT_BLOCK)) { e.preventDefault(); sendInput(1, a2, true); }
      return;
    }

    let act = soloMap[e.code];
    if (!act) return;
    // Allow Shift+J/K for Body punches as an alternate muscle-memory shortcut!
    if (e.shiftKey) {
      if (act === ACT_PUNCH_L) act = ACT_BODY_L;
      else if (act === ACT_PUNCH_R) act = ACT_BODY_R;
    }
    if (e.code === 'Space' || e.code.startsWith('Arrow')) e.preventDefault();
    if (e.repeat && act !== ACT_BLOCK) return;
    sendInput(0, act, true);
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
    else highlightAct(act, false);
  });

  // --- Clickable keycaps & tactile touch buttons ---
  document.querySelectorAll('.tbtn[data-act], .key-group[data-act]').forEach((btn) => {
    const act = Number(btn.getAttribute('data-act'));
    btn.addEventListener('pointerdown', (e) => {
      e.preventDefault();
      try { btn.setPointerCapture(e.pointerId); } catch {}
      sendInput(0, act, true);
    });
    const up = () => {
      if (act === ACT_BLOCK) sendInput(0, ACT_BLOCK, false);
      else highlightAct(act, false);
    };
    btn.addEventListener('pointerup', up);
    btn.addEventListener('pointercancel', up);
  });

  // --- Instant ring swipe gestures (fires on pointermove, zero lift delay!) ---
  let drag = null;
  canvas.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    ensureAudio();
    if (!wasm) return;
    const st = wasm.game_state();
    if (st === STATE_PLAYER_DOWN || (st === STATE_OPP_DOWN && mode === 2 && myRole === 'p2')) {
      sendInput(0, ACT_SPECIAL, true);
      setTimeout(() => highlightAct(ACT_SPECIAL, false), 90);
      return;
    }
    if (st !== STATE_FIGHT) return;
    try { canvas.setPointerCapture(e.pointerId); } catch {}
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, triggered: false, blocking: false };
  });

  canvas.addEventListener('pointermove', (e) => {
    if (!drag || drag.id !== e.pointerId || drag.triggered) return;
    const dx = e.clientX - drag.x;
    const dy = e.clientY - drag.y;
    if (Math.abs(dx) > 18 && Math.abs(dx) > Math.abs(dy)) {
      drag.triggered = true;
      sendInput(0, dx < 0 ? ACT_DODGE_L : ACT_DODGE_R, true);
      setTimeout(() => highlightAct(dx < 0 ? ACT_DODGE_L : ACT_DODGE_R, false), 140);
    } else if (dy > 20 && Math.abs(dy) > Math.abs(dx)) {
      drag.triggered = true;
      drag.blocking = true;
      sendInput(0, ACT_BLOCK, true);
    }
  });

  function endDrag(e) {
    if (!drag || drag.id !== e.pointerId) return;
    const d = drag;
    drag = null;
    if (d.blocking) {
      sendInput(0, ACT_BLOCK, false);
      return;
    }
    if (!d.triggered && wasm && wasm.game_state() === STATE_FIGHT) {
      const rect = canvas.getBoundingClientRect();
      const rx = (e.clientX - rect.left) / rect.width;
      const ry = (e.clientY - rect.top) / rect.height;
      const isLow = ry > 0.54;
      const act = (rx > 0.38 && rx < 0.62 && wasm.game_stars() > 0 && !isLow)
        ? ACT_SPECIAL
        : isLow
          ? (rx < 0.5 ? ACT_BODY_L : ACT_BODY_R)
          : (rx < 0.5 ? ACT_PUNCH_L : ACT_PUNCH_R);
      sendInput(0, act, true);
      setTimeout(() => highlightAct(act, false), 100);
    }
  }
  canvas.addEventListener('pointerup', endDrag);
  canvas.addEventListener('pointercancel', endDrag);

  // --- Gamepad API (PC controllers) ---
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
    check('d', gp.buttons[13]?.pressed || ay > 0.5 || gp.buttons[4]?.pressed || gp.buttons[6]?.pressed, ACT_BLOCK);
    check('a', gp.buttons[0]?.pressed, ACT_PUNCH_L);
    check('b', gp.buttons[1]?.pressed, ACT_PUNCH_R);
    check('x', gp.buttons[2]?.pressed, ACT_BODY_L);
    check('y', gp.buttons[3]?.pressed, ACT_BODY_R);
    check('sp', gp.buttons[5]?.pressed || gp.buttons[7]?.pressed || gp.buttons[9]?.pressed, ACT_SPECIAL);
  }

  boot().catch((err) => {
    loadingEl.textContent = 'ERRO AO CARREGAR O JOGO';
    console.error(err);
  });
})();

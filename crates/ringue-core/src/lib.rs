pub mod roster;

pub use roster::{BoxerProfile, BoxerStyle, ROSTER};

// --- Action codes shared between WASM, JS, and WebSocket server ---
pub const ACT_DODGE_L: u32 = 1;
pub const ACT_DODGE_R: u32 = 2;
pub const ACT_BLOCK: u32 = 3;
pub const ACT_PUNCH_L: u32 = 4;
pub const ACT_PUNCH_R: u32 = 5;
pub const ACT_SPECIAL: u32 = 6;
pub const ACT_START: u32 = 7;
pub const ACT_BODY_L: u32 = 8;
pub const ACT_BODY_R: u32 = 9;

// --- Game mode codes ---
pub const MODE_ARCADE: u8 = 0;
pub const MODE_LOCAL_2P: u8 = 1;
pub const MODE_ONLINE: u8 = 2;

// --- Snapshot v3 length (bytes) ---
pub const SNAP_LEN: usize = 48;
pub const SNAP_PROTO_VER: u8 = 3;

// --- SFX event bitmask returned from tick() ---
pub const SFX_BELL: u32 = 1 << 0;
pub const SFX_WHOOSH: u32 = 1 << 1;
pub const SFX_HIT: u32 = 1 << 2;
pub const SFX_COUNTER: u32 = 1 << 3;
pub const SFX_BLOCK: u32 = 1 << 4;
pub const SFX_TELEGRAPH: u32 = 1 << 5;
pub const SFX_HURT: u32 = 1 << 6;
pub const SFX_DODGE: u32 = 1 << 7;
pub const SFX_STAR: u32 = 1 << 8;
pub const SFX_COUNT: u32 = 1 << 9;
pub const SFX_CROWD: u32 = 1 << 10;
pub const SFX_WIN: u32 = 1 << 11;
pub const SFX_LOSE: u32 = 1 << 12;
pub const SFX_PERFECT: u32 = 1 << 13;
pub const SFX_GUARD_BREAK: u32 = 1 << 14;
pub const SFX_FURY: u32 = 1 << 15;
pub const SFX_FEINT: u32 = 1 << 16;

// --- Floater event codes (compact, zero heap allocation in core!) ---
pub const FLOAT_NONE: u8 = 0;
pub const FLOAT_COUNTER: u8 = 1;
pub const FLOAT_SPECIAL: u8 = 2;
pub const FLOAT_BLOCK: u8 = 3;
pub const FLOAT_DODGE: u8 = 4;
pub const FLOAT_EXHAUST: u8 = 5;
pub const FLOAT_DOWN: u8 = 6;
pub const FLOAT_ROSE: u8 = 7;
pub const FLOAT_HEAVY: u8 = 8;
pub const FLOAT_STAND: u8 = 9;
pub const FLOAT_COMBO: u8 = 10;
pub const FLOAT_EMOTE_CLAP: u8 = 11;
pub const FLOAT_EMOTE_FIRE: u8 = 12;
pub const FLOAT_EMOTE_SHOCK: u8 = 13;
pub const FLOAT_PERFECT: u8 = 14;
pub const FLOAT_GUARD_BREAK: u8 = 15;
pub const FLOAT_BODY: u8 = 16;
pub const FLOAT_FURY: u8 = 17;
pub const FLOAT_FEINT: u8 = 18;
pub const FLOAT_WRONG_SIDE: u8 = 19;

// --- Perfect dodge timing window (seconds from start of dodge) ---
pub const PERFECT_DODGE_WINDOW: f32 = 0.14;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Title = 0,
    Intro = 1,
    Fight = 2,
    OppDown = 3,
    PlayerDown = 4,
    RoundEnd = 5,
    WinBout = 6,
    Champion = 7,
    GameOver = 8,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FighterAction {
    Idle = 0,
    DodgeL = 1,
    DodgeR = 2,
    Block = 3,
    PunchL = 4,
    PunchR = 5,
    Special = 6,
    Hurt = 7,
    Down = 8,
    Telegraph = 9,
    Attack = 10,
    Recover = 11,
    Stun = 12,
    Hit = 13,
    BodyL = 14,
    BodyR = 15,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardZone {
    None = 0,
    High = 1,
    Low = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackType {
    JabL = 0,
    JabR = 1,
    HookL = 2,
    HookR = 3,
    Upper = 4,
    BodyL = 5,
    BodyR = 6,
}

impl AttackType {
    #[inline]
    pub fn is_low(self) -> bool {
        matches!(self, AttackType::BodyL | AttackType::BodyR)
    }

    /// Safe dodge direction for the DEFENDER (-1 = DodgeL, 1 = DodgeR, 0 = either).
    /// Visual rule: attacks winding up on screen-LEFT are dodged with -> (Right);
    /// attacks winding up on screen-RIGHT are dodged with <- (Left).
    #[inline]
    pub fn safe_dodge_dir(self) -> i8 {
        match self {
            AttackType::JabL | AttackType::HookR | AttackType::BodyL => 1,
            AttackType::JabR | AttackType::HookL | AttackType::BodyR => -1,
            AttackType::Upper => 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: u32,
    pub size: u8,
}

impl Particle {
    pub const EMPTY: Self = Self {
        x: 0.0,
        y: 0.0,
        vx: 0.0,
        vy: 0.0,
        life: 0.0,
        max_life: 1.0,
        color: 0xffffff,
        size: 2,
    };
}

#[derive(Clone, Copy, Debug)]
pub struct Floater {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub life: f32,
    pub code: u8,
    pub val: u8,
    pub color: u32,
    pub scale: u8,
}

impl Floater {
    pub const EMPTY: Self = Self {
        x: 0.0,
        y: 0.0,
        vy: 0.0,
        life: 0.0,
        code: FLOAT_NONE,
        val: 0,
        color: 0xffd447,
        scale: 1,
    };
}

pub const MAX_PARTICLES: usize = 56;
pub const MAX_FLOATERS: usize = 12;

#[derive(Clone, Copy, Debug)]
pub struct Fighter {
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub stars: u8,
    pub knockdowns: u8,
    pub round_kds: u8,
    pub action: FighterAction,
    pub attack_type: AttackType,
    pub timer: f32,
    pub duration: f32,
    pub hit_applied: bool,
    pub exhaust_timer: f32,
    pub block_held: bool,
    pub combo_left: u8,
    pub hit_flash: f32,
    pub hit_side: i8,
    pub guarding: bool,
    pub guard_zone: GuardZone,
    pub guard_hp: f32,
    pub guard_timer: f32,
    pub guard_break: bool,
    pub feinting: bool,
    pub fury: bool,
    pub will_rise_at: u8,
    pub buf_action: u32,
    pub buf_timer: f32,
    pub hit_jiggle: f32,
}

impl Fighter {
    pub fn new(max_hp: f32) -> Self {
        Self {
            hp: max_hp,
            max_hp,
            stamina: 100.0,
            max_stamina: 100.0,
            stars: 0,
            knockdowns: 0,
            round_kds: 0,
            action: FighterAction::Idle,
            attack_type: AttackType::JabL,
            timer: 0.0,
            duration: 0.0,
            hit_applied: false,
            exhaust_timer: 0.0,
            block_held: false,
            combo_left: 0,
            hit_flash: 0.0,
            hit_side: 0,
            guarding: false,
            guard_zone: GuardZone::None,
            guard_hp: 100.0,
            guard_timer: 0.0,
            guard_break: false,
            feinting: false,
            fury: false,
            will_rise_at: 5,
            buf_action: 0,
            buf_timer: 0.0,
            hit_jiggle: 0.0,
        }
    }

    #[inline]
    pub fn is_punching(&self) -> bool {
        matches!(
            self.action,
            FighterAction::PunchL
                | FighterAction::PunchR
                | FighterAction::BodyL
                | FighterAction::BodyR
                | FighterAction::Special
        )
    }

    #[inline]
    pub fn is_body_punch(&self) -> bool {
        matches!(self.action, FighterAction::BodyL | FighterAction::BodyR)
    }

    #[inline]
    pub fn dodge_elapsed(&self) -> f32 {
        if matches!(self.action, FighterAction::DodgeL | FighterAction::DodgeR) {
            (self.duration - self.timer).max(0.0)
        } else {
            9.9
        }
    }
}

pub struct Game {
    pub mode: u8,
    pub state: GameState,
    pub paused: bool,
    pub opp_index: usize,
    pub round: u8,
    pub max_rounds: u8,
    pub round_time: f32,
    pub score: u32,
    pub state_timer: f32,
    pub global_time: f32,
    pub hitstop: f32,
    pub slowmo_timer: f32,
    pub slowmo_owner: u8, // 0 = p1, 1 = p2, 2 = none
    pub shake_time: f32,
    pub shake_mag: f32,
    pub flash_alpha: f32,
    pub flash_color: u32,
    pub ev_seq: u8,
    pub ev_code: u8,
    pub ev_val: u8,
    pub ev_flags: u8,
    pub ev_flash_kind: u8,
    pub ev_side: i8,
    pub crowd_excite: f32,
    pub ref_count: u8,
    pub ref_count_timer: f32,
    pub mash_progress: f32,
    pub last_combo: u8,
    pub last_hit_height: u8, // 0 = head, 1 = body
    pub same_height_streak: u8,
    pub ai_pattern_step: u8,
    pub p1: Fighter,
    pub p2: Fighter,
    pub particles: [Particle; MAX_PARTICLES],
    pub floaters: [Floater; MAX_FLOATERS],
    pub pending_sfx: u32,
    pub pending_haptic: u8,
    pub rng_state: u32,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        let mut g = Self {
            mode: MODE_ARCADE,
            state: GameState::Title,
            paused: false,
            opp_index: 0,
            round: 1,
            max_rounds: 3,
            round_time: 60.0,
            score: 0,
            state_timer: 0.0,
            global_time: 0.0,
            hitstop: 0.0,
            slowmo_timer: 0.0,
            slowmo_owner: 2,
            shake_time: 0.0,
            shake_mag: 0.0,
            flash_alpha: 0.0,
            flash_color: 0xffffff,
            ev_seq: 0,
            ev_code: FLOAT_NONE,
            ev_val: 0,
            ev_flags: 0,
            ev_flash_kind: 0,
            ev_side: 0,
            crowd_excite: 0.0,
            ref_count: 0,
            ref_count_timer: 0.0,
            mash_progress: 0.0,
            last_combo: 0,
            last_hit_height: 0,
            same_height_streak: 0,
            ai_pattern_step: 0,
            p1: Fighter::new(100.0),
            p2: Fighter::new(ROSTER[0].max_hp),
            particles: [Particle::EMPTY; MAX_PARTICLES],
            floaters: [Floater::EMPTY; MAX_FLOATERS],
            pending_sfx: 0,
            pending_haptic: 0,
            rng_state: 0x9e37_79b9,
        };
        g.p2.timer = 1.05;
        g
    }

    pub fn rand_f32(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = if x == 0 { 0x6d2b_79f5 } else { x };
        (self.rng_state & 0x00ff_ffff) as f32 / 16_777_216.0
    }

    pub fn profile(&self) -> &'static BoxerProfile {
        &ROSTER[self.opp_index % ROSTER.len()]
    }

    pub fn set_mode(&mut self, mode: u8, opp_idx: usize) {
        self.mode = mode;
        self.opp_index = opp_idx % ROSTER.len();
        if mode == MODE_ARCADE {
            self.p2 = Fighter::new(self.profile().max_hp);
            self.p2.timer = 1.05;
        } else {
            self.p2 = Fighter::new(100.0);
        }
        self.p1 = Fighter::new(100.0);
        self.state = GameState::Title;
        self.paused = false;
        self.slowmo_timer = 0.0;
        self.slowmo_owner = 2;
    }

    pub fn setup_bout(&mut self, idx: usize, reset_score: bool) {
        self.opp_index = idx % ROSTER.len();
        let max_hp = if self.mode == MODE_ARCADE {
            self.profile().max_hp
        } else {
            100.0
        };
        self.p1 = Fighter::new(100.0);
        self.p2 = Fighter::new(max_hp);
        self.p2.timer = 1.05;
        self.round = 1;
        self.round_time = 60.0;
        if reset_score {
            self.score = 0;
        }
        self.last_combo = 0;
        self.same_height_streak = 0;
        self.ai_pattern_step = 0;
        self.slowmo_timer = 0.0;
        self.slowmo_owner = 2;
        self.mash_progress = 0.0;
        self.paused = false;
        self.particles = [Particle::EMPTY; MAX_PARTICLES];
        self.floaters = [Floater::EMPTY; MAX_FLOATERS];
        self.start_intro();
    }

    pub fn start_intro(&mut self) {
        self.state = GameState::Intro;
        self.state_timer = 1.45;
        self.p1.action = FighterAction::Idle;
        self.p1.timer = 0.0;
        self.p1.buf_action = 0;
        self.p1.buf_timer = 0.0;
        self.p1.guard_zone = GuardZone::None;
        self.p1.guard_hp = 100.0;
        self.p1.guard_break = false;
        self.p2.action = FighterAction::Idle;
        self.p2.timer = 0.65;
        self.p2.combo_left = 0;
        self.p2.guarding = false;
        self.p2.guard_zone = GuardZone::None;
        self.p2.guard_hp = 100.0;
        self.p2.guard_break = false;
        self.p2.feinting = false;
        self.p2.buf_action = 0;
        self.p2.buf_timer = 0.0;
        self.slowmo_timer = 0.0;
        self.pending_sfx |= SFX_BELL;
        self.crowd_excite = 0.7;
    }

    fn start_next_round(&mut self) {
        self.round += 1;
        self.round_time = 60.0;
        self.p1.hp = (self.p1.hp + 26.0).min(self.p1.max_hp);
        self.p1.stamina = self.p1.max_stamina;
        self.p1.round_kds = 0;
        let opp_heal = (self.p2.max_hp * 0.2).round();
        self.p2.hp = (self.p2.hp + opp_heal).min(self.p2.max_hp);
        self.p2.stamina = self.p2.max_stamina;
        self.p2.round_kds = 0;
        self.start_intro();
    }

    pub fn toggle_pause(&mut self) {
        if self.mode == MODE_ONLINE {
            return;
        }
        if self.state == GameState::Fight || self.state == GameState::Intro {
            self.paused = !self.paused;
        }
    }

    pub fn trigger_emote(&mut self, code: u8) {
        let fcode = match code {
            1 => FLOAT_EMOTE_CLAP,
            2 => FLOAT_EMOTE_FIRE,
            _ => FLOAT_EMOTE_SHOCK,
        };
        let x = 44.0 + self.rand_f32() * 168.0;
        let y = 62.0 + self.rand_f32() * 26.0;
        self.spawn_floater(x, y, fcode, 0, 0xffd447, 1);
        self.crowd_excite = (self.crowd_excite + 0.35).min(1.0);
        self.pending_sfx |= SFX_CROWD;
    }

    pub fn add_shake(&mut self, mag: f32, dur: f32) {
        if mag > self.shake_mag {
            self.shake_mag = mag;
        }
        if dur > self.shake_time {
            self.shake_time = dur;
        }
    }

    pub fn add_flash(&mut self, color: u32, alpha: f32) {
        self.flash_color = color;
        if alpha > self.flash_alpha {
            self.flash_alpha = alpha;
        }
        self.ev_flash_kind = match color {
            0xffe88a | 0xffd447 => 2,
            0xff2c48 => 3,
            0x7beeff => 4,
            0xff5a2a => 5,
            _ => 1,
        };
    }

    fn record_fx_event(
        &mut self,
        code: u8,
        val: u8,
        target_is_p1: bool,
        is_body: bool,
        heavy: bool,
        is_special: bool,
        side: i8,
    ) {
        self.ev_seq = self.ev_seq.wrapping_add(1);
        if self.ev_seq == 0 {
            self.ev_seq = 1;
        }
        self.ev_code = code;
        self.ev_val = val;
        self.ev_flags = (target_is_p1 as u8)
            | ((is_body as u8) << 1)
            | ((heavy as u8) << 2)
            | ((is_special as u8) << 3);
        self.ev_side = side;
    }

    fn spawn_particles(&mut self, x: f32, y: f32, color: u32, count: usize, speed: f32) {
        let mut spawned = 0;
        for i in 0..MAX_PARTICLES {
            if spawned >= count {
                break;
            }
            if self.particles[i].life <= 0.0 {
                let ang = (core::f32::consts::TAU * spawned as f32) / count.max(1) as f32
                    + (self.rand_f32() - 0.5) * 0.6;
                let spd = speed * (0.45 + self.rand_f32() * 0.7);
                let max_life = 0.25 + self.rand_f32() * 0.28;
                let size = if self.rand_f32() > 0.45 { 3 } else { 2 };
                let p = &mut self.particles[i];
                p.x = x;
                p.y = y;
                p.vx = ang.cos() * spd;
                p.vy = ang.sin() * spd - 12.0;
                p.max_life = max_life;
                p.life = max_life;
                p.color = color;
                p.size = size;
                spawned += 1;
            }
        }
    }

    fn spawn_floater(&mut self, x: f32, y: f32, code: u8, val: u8, color: u32, scale: u8) {
        for f in self.floaters.iter_mut() {
            if f.life <= 0.0 {
                *f = Floater {
                    x,
                    y,
                    vy: -26.0,
                    life: 0.90,
                    code,
                    val,
                    color,
                    scale,
                };
                return;
            }
        }
    }

    fn set_guard(&mut self, is_p2: bool, zone: GuardZone, dur: f32) {
        let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
        f.guard_zone = zone;
        f.guarding = zone != GuardZone::None;
        f.guard_timer = dur;
    }

    pub fn input(&mut self, player_idx: u8, action: u32, down: bool) {
        if self.paused {
            return;
        }

        if action == ACT_BLOCK && !down {
            let f = if player_idx == 1 {
                &mut self.p2
            } else {
                &mut self.p1
            };
            f.block_held = false;
            if f.action == FighterAction::Block {
                f.action = FighterAction::Idle;
                f.guard_zone = GuardZone::None;
                f.guarding = false;
            }
            return;
        }

        if !down {
            return;
        }

        if self.state == GameState::Title {
            self.setup_bout(self.opp_index, true);
            return;
        }

        if self.state == GameState::WinBout {
            if self.mode == MODE_ARCADE && self.opp_index + 1 < ROSTER.len() {
                self.setup_bout(self.opp_index + 1, false);
            } else {
                self.setup_bout(0, true);
            }
            return;
        }

        if self.state == GameState::Champion || self.state == GameState::GameOver {
            self.setup_bout(0, true);
            return;
        }

        if self.state == GameState::PlayerDown && player_idx == 0 {
            if matches!(
                action,
                ACT_SPECIAL | ACT_PUNCH_L | ACT_PUNCH_R | ACT_BODY_L | ACT_BODY_R
            ) {
                self.mash_progress += 11.0 + self.rand_f32() * 5.0;
                self.add_shake(1.5, 0.05);
                self.pending_sfx |= SFX_DODGE;
                if self.mash_progress >= 100.0 && self.ref_count < 10 && self.p1.round_kds < 3 {
                    let pct = (0.62 - self.p1.knockdowns as f32 * 0.14).max(0.32);
                    self.p1.hp = (self.p1.max_hp * pct).round();
                    self.p1.stamina = self.p1.max_stamina;
                    self.p1.guard_hp = 100.0;
                    self.p1.exhaust_timer = 0.0;
                    self.p1.action = FighterAction::Idle;
                    self.state = GameState::Fight;
                    self.p2.action = FighterAction::Idle;
                    self.p2.timer = 1.0;
                    self.spawn_floater(128.0, 122.0, FLOAT_STAND, 0, 0x4ef08a, 2);
                    self.record_fx_event(FLOAT_STAND, 0, true, false, false, false, 0);
                    self.pending_sfx |= SFX_CROWD;
                    self.crowd_excite = 0.85;
                }
            }
            return;
        }

        if self.state == GameState::OppDown && player_idx == 1 && self.mode != MODE_ARCADE {
            if matches!(
                action,
                ACT_SPECIAL | ACT_PUNCH_L | ACT_PUNCH_R | ACT_BODY_L | ACT_BODY_R
            ) {
                self.mash_progress += 11.0 + self.rand_f32() * 5.0;
                self.add_shake(1.5, 0.05);
                self.pending_sfx |= SFX_DODGE;
                if self.mash_progress >= 100.0 && self.ref_count < 10 && self.p2.round_kds < 3 {
                    let pct = (0.62 - self.p2.knockdowns as f32 * 0.14).max(0.32);
                    self.p2.hp = (self.p2.max_hp * pct).round();
                    self.p2.stamina = self.p2.max_stamina;
                    self.p2.guard_hp = 100.0;
                    self.p2.exhaust_timer = 0.0;
                    self.p2.action = FighterAction::Idle;
                    self.state = GameState::Fight;
                    self.p1.action = FighterAction::Idle;
                    self.p1.timer = 0.0;
                    self.spawn_floater(128.0, 74.0, FLOAT_STAND, 0, 0x4ef08a, 2);
                    self.record_fx_event(FLOAT_STAND, 0, false, false, false, false, 0);
                    self.pending_sfx |= SFX_CROWD;
                    self.crowd_excite = 0.85;
                }
            }
            return;
        }

        if self.state != GameState::Fight {
            return;
        }

        if player_idx == 1 && (self.mode == MODE_LOCAL_2P || self.mode == MODE_ONLINE) {
            self.handle_fighter_action(true, action);
            return;
        }

        self.handle_fighter_action(false, action);
    }

    fn handle_fighter_action(&mut self, is_p2: bool, action: u32) {
        let (exhausted, cur_action, cur_timer, hit_applied, has_stars) = {
            let f = if is_p2 { &self.p2 } else { &self.p1 };
            (
                f.exhaust_timer > 0.0,
                f.action,
                f.timer,
                f.hit_applied,
                f.stars > 0,
            )
        };

        if action == ACT_BLOCK {
            if exhausted {
                return;
            }
            let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
            f.block_held = true;
            if f.action == FighterAction::Idle {
                f.action = FighterAction::Block;
                f.guard_zone = GuardZone::High;
                f.guarding = true;
            }
            return;
        }

        if exhausted && action != ACT_DODGE_L && action != ACT_DODGE_R {
            let y = if is_p2 { 76.0 } else { 130.0 };
            self.spawn_floater(128.0, y, FLOAT_EXHAUST, 0, 0x9ea6ff, 1);
            return;
        }

        let is_dodge = action == ACT_DODGE_L || action == ACT_DODGE_R;
        let is_punch = matches!(
            action,
            ACT_PUNCH_L | ACT_PUNCH_R | ACT_BODY_L | ACT_BODY_R | ACT_SPECIAL
        );

        let cur_is_punch = matches!(
            cur_action,
            FighterAction::PunchL
                | FighterAction::PunchR
                | FighterAction::BodyL
                | FighterAction::BodyR
        );

        let can_dodge_cancel = is_dodge && cur_is_punch && hit_applied;

        let can_chain_punch = is_punch
            && cur_is_punch
            && cur_timer < 0.08
            && !matches!(
                (cur_action, action),
                (FighterAction::PunchL, ACT_PUNCH_L)
                    | (FighterAction::PunchR, ACT_PUNCH_R)
                    | (FighterAction::BodyL, ACT_BODY_L)
                    | (FighterAction::BodyR, ACT_BODY_R)
            );

        let can_act = cur_action == FighterAction::Idle
            || cur_action == FighterAction::Block
            || ((cur_action == FighterAction::DodgeL || cur_action == FighterAction::DodgeR)
                && cur_timer < 0.14)
            || can_dodge_cancel
            || can_chain_punch;

        if !can_act {
            let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
            f.buf_action = action;
            f.buf_timer = 0.18;
            return;
        }

        match action {
            ACT_DODGE_L | ACT_DODGE_R => {
                if (cur_action == FighterAction::DodgeL && action == ACT_DODGE_L)
                    || (cur_action == FighterAction::DodgeR && action == ACT_DODGE_R)
                {
                    return;
                }
                let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                f.buf_action = 0;
                f.buf_timer = 0.0;
                f.guard_zone = GuardZone::None;
                f.guarding = false;
                f.action = if action == ACT_DODGE_L {
                    FighterAction::DodgeL
                } else {
                    FighterAction::DodgeR
                };
                f.duration = 0.30;
                f.timer = 0.30;
                // Dodge now has a real stamina cost; clean/perfect dodge refunds big!
                f.stamina = (f.stamina - 4.0).max(0.0);
                self.pending_sfx |= SFX_DODGE;
            }
            ACT_PUNCH_L | ACT_PUNCH_R | ACT_BODY_L | ACT_BODY_R => {
                let is_pvp = self.mode != MODE_ARCADE;
                let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                f.buf_action = 0;
                f.buf_timer = 0.0;
                f.guard_zone = GuardZone::None;
                f.guarding = false;
                let (act, atype, cost, dur) = match action {
                    ACT_PUNCH_L => (
                        FighterAction::PunchL,
                        AttackType::JabL,
                        9.0,
                        if is_pvp { 0.28 } else { 0.18 },
                    ),
                    ACT_PUNCH_R => (
                        FighterAction::PunchR,
                        AttackType::JabR,
                        9.0,
                        if is_pvp { 0.28 } else { 0.18 },
                    ),
                    ACT_BODY_L => (
                        FighterAction::BodyL,
                        AttackType::BodyL,
                        10.0,
                        if is_pvp { 0.31 } else { 0.21 },
                    ),
                    _ => (
                        FighterAction::BodyR,
                        AttackType::BodyR,
                        10.0,
                        if is_pvp { 0.31 } else { 0.21 },
                    ),
                };
                f.action = act;
                f.attack_type = atype;
                f.duration = dur;
                f.timer = dur;
                f.hit_applied = false;
                f.stamina = (f.stamina - cost).max(0.0);
                if f.stamina <= 0.0 {
                    f.exhaust_timer = 1.2;
                    let y = if is_p2 { 76.0 } else { 130.0 };
                    self.spawn_floater(128.0, y, FLOAT_EXHAUST, 0, 0xff8fa3, 1);
                }
                self.pending_sfx |= SFX_WHOOSH;
            }
            ACT_SPECIAL => {
                let is_pvp = self.mode != MODE_ARCADE;
                if has_stars {
                    let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                    f.buf_action = 0;
                    f.buf_timer = 0.0;
                    f.guard_zone = GuardZone::None;
                    f.guarding = false;
                    f.stars -= 1;
                    f.action = FighterAction::Special;
                    f.attack_type = AttackType::Upper;
                    let dur = if is_pvp { 0.42 } else { 0.36 };
                    f.duration = dur;
                    f.timer = dur;
                    f.hit_applied = false;
                    self.add_flash(0xffe88a, 0.38);
                    self.pending_sfx |= SFX_STAR;
                } else {
                    let pick = if cur_action == FighterAction::PunchL {
                        (FighterAction::PunchR, AttackType::JabR)
                    } else if cur_action == FighterAction::PunchR {
                        (FighterAction::PunchL, AttackType::JabL)
                    } else if self.rand_f32() > 0.5 {
                        (FighterAction::PunchL, AttackType::JabL)
                    } else {
                        (FighterAction::PunchR, AttackType::JabR)
                    };
                    let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                    f.buf_action = 0;
                    f.buf_timer = 0.0;
                    f.guard_zone = GuardZone::None;
                    f.guarding = false;
                    f.action = pick.0;
                    f.attack_type = pick.1;
                    let dur = if is_pvp { 0.28 } else { 0.18 };
                    f.duration = dur;
                    f.timer = dur;
                    f.hit_applied = false;
                    f.stamina = (f.stamina - 9.0).max(0.0);
                    self.pending_sfx |= SFX_WHOOSH;
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, raw_dt: f32) -> u32 {
        let dt_full = raw_dt.clamp(0.001, 0.05);
        self.pending_sfx = 0;
        self.pending_haptic = 0;
        self.global_time += dt_full;

        self.crowd_excite = (self.crowd_excite - dt_full * 0.35).max(0.0);

        for p in self.particles.iter_mut() {
            if p.life > 0.0 {
                p.life -= dt_full;
                p.x += p.vx * dt_full;
                p.y += p.vy * dt_full;
                p.vy += 120.0 * dt_full;
            }
        }
        for f in self.floaters.iter_mut() {
            if f.life > 0.0 {
                f.life -= dt_full;
                f.y += f.vy * dt_full;
                f.vy *= 0.94;
            }
        }

        if self.flash_alpha > 0.0 {
            self.flash_alpha = (self.flash_alpha - dt_full * 3.2).max(0.0);
        }
        if self.shake_time > 0.0 {
            self.shake_time = (self.shake_time - dt_full).max(0.0);
        } else {
            self.shake_mag = 0.0;
        }
        if self.p1.hit_jiggle > 0.0 {
            self.p1.hit_jiggle = (self.p1.hit_jiggle - dt_full * 6.0).max(0.0);
        }
        if self.p2.hit_jiggle > 0.0 {
            self.p2.hit_jiggle = (self.p2.hit_jiggle - dt_full * 6.0).max(0.0);
        }

        if self.paused {
            return self.pending_sfx;
        }

        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt_full).max(0.0);
            if self.p1.buf_timer > 0.0 {
                self.p1.buf_timer = (self.p1.buf_timer - dt_full * 0.5).max(0.0);
            }
            if self.p2.buf_timer > 0.0 {
                self.p2.buf_timer = (self.p2.buf_timer - dt_full * 0.5).max(0.0);
            }
            return self.pending_sfx;
        }

        // Perfect Dodge dramatic slow-mo (slows the rival, keeps the dodger responsive!)
        let dt_world = if self.slowmo_timer > 0.0 {
            self.slowmo_timer = (self.slowmo_timer - dt_full).max(0.0);
            if self.slowmo_timer <= 0.0 {
                self.slowmo_owner = 2;
            }
            dt_full * 0.35
        } else {
            self.slowmo_owner = 2;
            dt_full
        };

        match self.state {
            GameState::Intro => {
                self.state_timer -= dt_full;
                if self.state_timer <= 0.0 {
                    self.state = GameState::Fight;
                }
            }
            GameState::RoundEnd => {
                self.state_timer -= dt_full;
                if self.state_timer <= 0.0 {
                    self.start_next_round();
                }
            }
            GameState::OppDown => {
                self.p2.timer += dt_full;
                self.ref_count_timer -= dt_full;
                if self.mode != MODE_ARCADE {
                    if self.p2.round_kds >= 3 {
                        if self.ref_count_timer <= 0.0 {
                            self.ref_count += 1;
                            self.ref_count_timer = 0.65;
                            self.pending_sfx |= SFX_COUNT;
                            if self.ref_count >= 3 {
                                self.pending_sfx |= SFX_BELL | SFX_WIN;
                                self.score += 2000;
                                self.state = GameState::WinBout;
                                self.crowd_excite = 1.0;
                            }
                        }
                    } else if self.ref_count_timer <= 0.0 {
                        self.ref_count += 1;
                        self.ref_count_timer = 0.85;
                        if self.ref_count <= 10 {
                            self.pending_sfx |= SFX_COUNT;
                        }
                        if self.ref_count >= 10 {
                            self.pending_sfx |= SFX_BELL | SFX_WIN;
                            self.score += 2000;
                            self.state = GameState::WinBout;
                            self.crowd_excite = 1.0;
                        }
                    }
                } else if self.ref_count_timer <= 0.0 {
                    self.ref_count += 1;
                    self.ref_count_timer = 0.78;
                    if self.ref_count <= 10 {
                        self.pending_sfx |= SFX_COUNT;
                    }
                    if self.ref_count == self.p2.will_rise_at {
                        let pct = if self.p2.knockdowns == 1 { 0.58 } else { 0.36 };
                        self.p2.hp = (self.p2.max_hp * pct).round();
                        self.p2.guard_hp = 100.0;
                        self.p2.guard_break = false;
                        self.p2.action = FighterAction::Idle;
                        self.p2.timer = 0.9;
                        self.state = GameState::Fight;
                        self.spawn_floater(128.0, 72.0, FLOAT_ROSE, 0, 0xffd447, 1);
                        self.pending_sfx |= SFX_CROWD;
                        self.check_fury();
                    } else if self.ref_count >= 10
                        || (self.p2.will_rise_at > 10 && self.ref_count >= 3)
                    {
                        self.pending_sfx |= SFX_BELL | SFX_WIN;
                        self.score += 2000 + (3u32.saturating_sub(self.round as u32)) * 500;
                        self.state = if self.opp_index + 1 >= ROSTER.len() {
                            GameState::Champion
                        } else {
                            GameState::WinBout
                        };
                        self.crowd_excite = 1.0;
                    }
                }
            }
            GameState::PlayerDown => {
                self.ref_count_timer -= dt_full;
                if self.p1.round_kds >= 3 {
                    if self.ref_count_timer <= 0.0 {
                        self.ref_count += 1;
                        self.ref_count_timer = 0.65;
                        self.pending_sfx |= SFX_COUNT;
                        if self.ref_count >= 3 {
                            self.pending_sfx |= SFX_BELL;
                            self.state = GameState::GameOver;
                        }
                    }
                } else if self.ref_count_timer <= 0.0 {
                    self.ref_count += 1;
                    self.ref_count_timer = 0.85;
                    if self.ref_count <= 10 {
                        self.pending_sfx |= SFX_COUNT;
                    }
                    if self.ref_count >= 10 {
                        self.pending_sfx |= SFX_BELL;
                        self.state = GameState::GameOver;
                    }
                }
            }
            GameState::Fight => {
                self.tick_fight(dt_full, dt_world);
            }
            _ => {}
        }

        self.pending_sfx
    }

    fn tick_fight(&mut self, dt_full: f32, dt_world: f32) {
        self.round_time -= dt_world;
        if self.round_time <= 0.0 {
            self.round_time = 0.0;
            self.pending_sfx |= SFX_BELL;
            if self.round >= self.max_rounds {
                let p1_score = self.p1.hp / self.p1.max_hp - self.p1.knockdowns as f32 * 0.25;
                let p2_score = self.p2.hp / self.p2.max_hp - self.p2.knockdowns as f32 * 0.25;
                if p1_score >= p2_score {
                    self.pending_sfx |= SFX_WIN;
                    self.score += 1200;
                    self.state = if self.mode == MODE_ARCADE && self.opp_index + 1 >= ROSTER.len() {
                        GameState::Champion
                    } else {
                        GameState::WinBout
                    };
                } else {
                    self.pending_sfx |= SFX_LOSE;
                    self.state = GameState::GameOver;
                }
            } else {
                self.state = GameState::RoundEnd;
                self.state_timer = 2.2;
            }
            return;
        }

        let p1_dt = if self.slowmo_timer > 0.0 && self.slowmo_owner == 0 {
            dt_full
        } else {
            dt_world
        };
        let p2_dt = if self.slowmo_timer > 0.0 && self.slowmo_owner == 1 {
            dt_full
        } else {
            dt_world
        };

        self.tick_player_fighter(false, p1_dt);

        if self.p2.hit_flash > 0.0 {
            self.p2.hit_flash = (self.p2.hit_flash - dt_full).max(0.0);
        }
        if self.p1.hit_flash > 0.0 {
            self.p1.hit_flash = (self.p1.hit_flash - dt_full).max(0.0);
        }
        if self.mode == MODE_ARCADE {
            self.tick_ai(dt_world);
        } else {
            self.tick_player_fighter(true, p2_dt);
        }
    }

    fn tick_player_fighter(&mut self, is_p2: bool, dt: f32) {
        let is_pvp = self.mode != MODE_ARCADE;
        let mut fire_punch = false;
        let mut buffered: u32 = 0;
        {
            let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
            if f.buf_timer > 0.0 {
                f.buf_timer = (f.buf_timer - dt).max(0.0);
                if f.buf_timer <= 0.0 {
                    f.buf_action = 0;
                }
            }
            if f.exhaust_timer > 0.0 {
                f.exhaust_timer = (f.exhaust_timer - dt).max(0.0);
                f.stamina = (f.stamina + 26.0 * dt).min(f.max_stamina);
                if f.exhaust_timer <= 0.0 {
                    f.guard_break = false;
                    f.guard_hp = 60.0;
                }
            } else if f.action == FighterAction::Idle {
                f.stamina = (f.stamina + 15.0 * dt).min(f.max_stamina);
                f.guard_hp = (f.guard_hp + 20.0 * dt).min(100.0);
            } else if f.action == FighterAction::Block {
                f.stamina = (f.stamina + 4.0 * dt).min(f.max_stamina);
            }

            match f.action {
                FighterAction::PunchL
                | FighterAction::PunchR
                | FighterAction::BodyL
                | FighterAction::BodyR
                | FighterAction::Special => {
                    f.timer -= dt;
                    let elapsed = f.duration - f.timer;
                    let hit_at = match f.action {
                        FighterAction::Special => {
                            if is_pvp { 0.19 } else { 0.13 }
                        }
                        FighterAction::BodyL | FighterAction::BodyR => {
                            if is_pvp { 0.16 } else { 0.075 }
                        }
                        _ => {
                            if is_pvp { 0.14 } else { 0.055 }
                        }
                    };
                    if !f.hit_applied && elapsed >= hit_at {
                        f.hit_applied = true;
                        fire_punch = true;
                    }
                    if f.timer <= 0.0 {
                        f.action = if f.block_held && f.exhaust_timer <= 0.0 {
                            f.guard_zone = GuardZone::High;
                            f.guarding = true;
                            FighterAction::Block
                        } else {
                            FighterAction::Idle
                        };
                    }
                }
                FighterAction::DodgeL | FighterAction::DodgeR | FighterAction::Hurt | FighterAction::Stun => {
                    f.timer -= dt;
                    if f.timer <= 0.0 {
                        f.guard_break = false;
                        f.action = if f.block_held && f.exhaust_timer <= 0.0 {
                            f.guard_zone = GuardZone::High;
                            f.guarding = true;
                            FighterAction::Block
                        } else {
                            FighterAction::Idle
                        };
                    }
                }
                _ => {}
            }

            let is_p = f.is_punching() && !matches!(f.action, FighterAction::Special);
            if f.buf_action != 0
                && (f.action == FighterAction::Idle
                    || f.action == FighterAction::Block
                    || (is_p
                        && f.hit_applied
                        && (f.buf_action == ACT_DODGE_L
                            || f.buf_action == ACT_DODGE_R
                            || f.timer < 0.08)))
            {
                buffered = f.buf_action;
                f.buf_action = 0;
                f.buf_timer = 0.0;
            }
        }

        if fire_punch {
            if is_p2 {
                self.resolve_pvp_punch(true);
            } else if self.mode == MODE_ARCADE {
                self.resolve_player_punch_vs_ai();
            } else {
                self.resolve_pvp_punch(false);
            }
        }

        if buffered != 0 && self.state == GameState::Fight {
            self.handle_fighter_action(is_p2, buffered);
        }
    }

    fn check_fury(&mut self) {
        if self.mode != MODE_ARCADE || self.p2.fury || self.p2.hp <= 0.0 {
            return;
        }
        let pct = self.p2.hp / self.p2.max_hp.max(1.0);
        if pct <= self.profile().fury_hp_pct {
            self.p2.fury = true;
            self.add_flash(0xff5a2a, 0.35);
            self.add_shake(4.0, 0.22);
            self.pending_sfx |= SFX_FURY | SFX_CROWD;
            self.crowd_excite = 1.0;
            self.spawn_floater(128.0, 56.0, FLOAT_FURY, 0, 0xff6b35, 2);
        }
    }

    /// Symmetric mirrored PvP resolution with directional dodge, Head vs Body, Guard Break & Perfect Dodge!
    fn resolve_pvp_punch(&mut self, attacker_is_p2: bool) {
        let (atk_action, atk_type) = {
            let a = if attacker_is_p2 { &self.p2 } else { &self.p1 };
            (a.action, a.attack_type)
        };
        let (def_action, def_dodge_elapsed, def_exhaust) = {
            let d = if attacker_is_p2 { &self.p1 } else { &self.p2 };
            (d.action, d.dodge_elapsed(), d.exhaust_timer > 0.0)
        };

        let is_special = atk_action == FighterAction::Special;
        let is_body = matches!(atk_action, FighterAction::BodyL | FighterAction::BodyR);
        let is_left_hand = matches!(atk_action, FighterAction::PunchL | FighterAction::BodyL);
        let side: i8 = if is_left_hand { -1 } else { 1 };

        // Symmetrical mirrored dodging:
        // Attacker's LEFT hand crosses to defender's RIGHT cheek -> defender dodges LEFT to slip away!
        // Attacker's RIGHT hand crosses to defender's LEFT cheek -> defender dodges RIGHT to slip away!
        let correct_dodge = if is_special {
            matches!(def_action, FighterAction::DodgeL | FighterAction::DodgeR)
        } else if is_left_hand {
            def_action == FighterAction::DodgeL
        } else {
            def_action == FighterAction::DodgeR
        };
        let wrong_dodge = !is_special
            && matches!(def_action, FighterAction::DodgeL | FighterAction::DodgeR)
            && !correct_dodge;

        let fy = if attacker_is_p2 { 114.0 } else { 70.0 };

        if correct_dodge {
            let is_perfect = def_dodge_elapsed <= PERFECT_DODGE_WINDOW;
            let d = if attacker_is_p2 { &mut self.p1 } else { &mut self.p2 };
            if is_perfect {
                d.stamina = (d.stamina + 28.0).min(d.max_stamina);
                if d.stars < 3 {
                    d.stars += 1;
                    self.pending_sfx |= SFX_STAR;
                }
                self.slowmo_timer = 0.26;
                self.slowmo_owner = if attacker_is_p2 { 0 } else { 1 };
                self.add_flash(0x7beeff, 0.32);
                self.pending_sfx |= SFX_PERFECT;
                self.spawn_floater(128.0, fy, FLOAT_PERFECT, 0, 0x6ff0ff, 2);
                self.record_fx_event(FLOAT_PERFECT, 0, attacker_is_p2, false, true, false, side);
            } else {
                d.stamina = (d.stamina + 18.0).min(d.max_stamina);
                self.spawn_floater(128.0, fy, FLOAT_DODGE, 0, 0x4ef08a, 1);
                self.record_fx_event(FLOAT_DODGE, 0, attacker_is_p2, false, false, false, side);
            }
            return;
        }

        // High block absorbs Head punches, while Body punches crack guard!
        if !is_special && def_action == FighterAction::Block && !def_exhaust {
            if !is_body {
                let (broke, d_st) = {
                    let d = if attacker_is_p2 { &mut self.p1 } else { &mut self.p2 };
                    d.hp = (d.hp - 2.0).max(1.0);
                    d.stamina = (d.stamina - 13.0).max(0.0);
                    d.guard_hp = (d.guard_hp - 18.0).max(0.0);
                    let broke = d.stamina <= 0.0 || d.guard_hp <= 0.0;
                    if broke {
                        d.exhaust_timer = 1.65;
                        d.guard_break = true;
                        d.guard_zone = GuardZone::None;
                        d.guarding = false;
                        d.action = FighterAction::Stun;
                        d.timer = 0.95;
                        d.duration = 0.95;
                    }
                    (broke, d.stamina)
                };
                if broke {
                    self.pending_sfx |= SFX_GUARD_BREAK;
                    self.add_shake(4.8, 0.20);
                    self.add_flash(0x7beeff, 0.35);
                    self.spawn_floater(128.0, fy, FLOAT_GUARD_BREAK, 0, 0xff8fa3, 2);
                    self.record_fx_event(FLOAT_GUARD_BREAK, 0, attacker_is_p2, false, true, false, side);
                } else {
                    self.pending_sfx |= SFX_BLOCK;
                    self.add_shake(1.8, 0.07);
                    self.spawn_particles(128.0 + side as f32 * 10.0, fy + 10.0, 0x9ed8ff, 6, 55.0);
                    self.spawn_floater(128.0, fy, FLOAT_BLOCK, 0, 0x9ed8ff, 1);
                    self.record_fx_event(FLOAT_BLOCK, 0, attacker_is_p2, false, false, false, side);
                }
                let _ = d_st;
                return;
            } else {
                // Body punch pierces High guard! Cracks guard HP and drains stamina hard!
                let broke = {
                    let d = if attacker_is_p2 { &mut self.p1 } else { &mut self.p2 };
                    d.hp = (d.hp - 6.0).max(1.0);
                    d.stamina = (d.stamina - 22.0).max(0.0);
                    d.guard_hp = (d.guard_hp - 48.0).max(0.0);
                    d.hit_flash = 0.12;
                    d.hit_jiggle = 0.65;
                    let broke = d.stamina <= 0.0 || d.guard_hp <= 0.0;
                    if broke {
                        d.exhaust_timer = 1.8;
                        d.guard_break = true;
                        d.guard_zone = GuardZone::None;
                        d.guarding = false;
                        d.action = FighterAction::Stun;
                        d.timer = 1.1;
                        d.duration = 1.1;
                    }
                    broke
                };
                if broke {
                    self.pending_sfx |= SFX_GUARD_BREAK;
                    self.add_shake(5.2, 0.22);
                    self.add_flash(0xffd447, 0.35);
                    self.spawn_floater(128.0, fy, FLOAT_GUARD_BREAK, 0, 0xffd447, 2);
                    self.record_fx_event(FLOAT_GUARD_BREAK, 0, attacker_is_p2, true, true, false, side);
                } else {
                    self.pending_sfx |= SFX_HIT;
                    self.add_shake(2.8, 0.10);
                    self.spawn_particles(128.0 + side as f32 * 10.0, fy + 28.0, 0xffc857, 8, 68.0);
                    self.spawn_floater(128.0, fy + 6.0, FLOAT_BODY, 0, 0xffc857, 1);
                    self.record_fx_event(FLOAT_BODY, 0, attacker_is_p2, true, false, false, side);
                }
                return;
            }
        }

        let is_counter = matches!(
            def_action,
            FighterAction::PunchL
                | FighterAction::PunchR
                | FighterAction::BodyL
                | FighterAction::BodyR
                | FighterAction::Special
        );
        let base_dmg = if is_special {
            34.0
        } else if is_body {
            8.0
        } else {
            10.0
        };
        let dmg = if is_counter && !is_special {
            base_dmg * 1.5
        } else if wrong_dodge {
            base_dmg * 1.2
        } else {
            base_dmg
        };

        if is_counter && !is_special {
            let a = if attacker_is_p2 { &mut self.p2 } else { &mut self.p1 };
            a.stars = (a.stars + 1).min(3);
            self.pending_sfx |= SFX_STAR;
        }

        if is_body {
            let d = if attacker_is_p2 { &mut self.p1 } else { &mut self.p2 };
            d.stamina = (d.stamina - 16.0).max(0.0);
            d.guard_hp = (d.guard_hp - 25.0).max(0.0);
        }

        if attacker_is_p2 {
            self.apply_p1_damage(dmg, is_special || is_counter || wrong_dodge, side, is_body);
        } else {
            self.apply_opp_damage(dmg, side, is_special || is_counter || wrong_dodge, is_special, is_body);
        }

        let ev_code = if is_counter {
            self.spawn_floater(128.0, fy - 4.0, FLOAT_COUNTER, 0, 0xffd447, 1);
            FLOAT_COUNTER
        } else if is_special {
            self.spawn_floater(128.0, fy - 4.0, FLOAT_SPECIAL, 0, 0xffd447, 2);
            FLOAT_SPECIAL
        } else if wrong_dodge {
            self.spawn_floater(128.0, fy - 2.0, FLOAT_WRONG_SIDE, 0, 0xff6b6b, 1);
            FLOAT_WRONG_SIDE
        } else if is_body {
            self.spawn_floater(128.0, fy + 8.0, FLOAT_BODY, 0, 0xffc857, 1);
            FLOAT_BODY
        } else {
            FLOAT_NONE
        };
        if self.state == GameState::Fight {
            self.record_fx_event(
                ev_code,
                0,
                attacker_is_p2,
                is_body,
                is_special || is_counter || wrong_dodge,
                is_special,
                side,
            );
        }
        let _ = atk_type;
    }

    fn resolve_player_punch_vs_ai(&mut self) {
        let is_special = self.p1.action == FighterAction::Special;
        let is_body = self.p1.is_body_punch();
        let is_left = matches!(self.p1.action, FighterAction::PunchL | FighterAction::BodyL);
        let side: i8 = if is_left { -1 } else { 1 };
        let stun_dur = self.profile().stun_duration;
        let guard_ch = self.profile().guard_chance;
        let low_ch = self.profile().low_guard_chance;
        let style = self.profile().style;

        let cur_h = if is_body { 1 } else { 0 };
        if cur_h == self.last_hit_height {
            self.same_height_streak = self.same_height_streak.saturating_add(1);
        } else {
            self.same_height_streak = 1;
            self.last_hit_height = cur_h;
        }

        // Counter-punch during real telegraph (NOT during a feint!)
        if self.p2.action == FighterAction::Telegraph && !self.p2.feinting {
            let dmg = if is_special {
                38.0
            } else if is_body {
                14.0
            } else {
                17.0
            };
            if !is_special && self.p1.stars < 3 {
                self.p1.stars += 1;
                self.pending_sfx |= SFX_STAR;
            }
            self.apply_opp_damage(dmg, side, true, is_special, is_body);
            if self.p2.hp > 0.0 {
                self.p2.action = FighterAction::Stun;
                self.p2.timer = stun_dur + 0.25;
                self.p2.combo_left = 0;
                self.p2.guard_zone = GuardZone::None;
                self.p2.guarding = false;
            }
            self.last_combo = 1;
            self.score += if is_special { 650 } else { 280 };
            self.spawn_floater(
                128.0,
                62.0,
                if is_special { FLOAT_SPECIAL } else { FLOAT_COUNTER },
                0,
                0xffd447,
                if is_special { 2 } else { 1 },
            );
            self.crowd_excite = 1.0;
            self.pending_sfx |= SFX_CROWD;
            self.check_fury();
            return;
        }

        // Punish / Combo state
        if matches!(
            self.p2.action,
            FighterAction::Stun | FighterAction::Recover | FighterAction::Hit
        ) {
            self.last_combo = self.last_combo.saturating_add(1);
            let bonus = (self.last_combo / 2).min(4) as f32;
            let base = if is_body { 8.5 } else { 10.0 };
            let dmg = if is_special { 42.0 } else { base + bonus };
            self.apply_opp_damage(dmg, side, is_special, is_special, is_body);
            self.score += if is_special {
                750
            } else {
                130 + self.last_combo as u32 * 25
            };
            if is_special {
                self.spawn_floater(128.0, 58.0, FLOAT_SPECIAL, 0, 0xffd447, 2);
            } else if self.last_combo >= 3 {
                self.spawn_floater(
                    128.0 + side as f32 * 22.0,
                    72.0,
                    FLOAT_COMBO,
                    self.last_combo,
                    0x4de2ff,
                    1,
                );
            } else if is_body {
                self.spawn_floater(128.0 + side as f32 * 16.0, 92.0, FLOAT_BODY, 0, 0xffc857, 1);
            }
            if is_body {
                self.p2.stamina = (self.p2.stamina - 14.0).max(0.0);
            }
            if self.p2.hp > 0.0 {
                if self.last_combo < 5 && !is_special {
                    self.p2.action = FighterAction::Stun;
                    self.p2.timer = self.p2.timer.max(0.42);
                } else if is_special {
                    self.p2.action = FighterAction::Stun;
                    self.p2.timer = 0.72;
                } else {
                    // Rival recovers and smartly guards the height you just spammed!
                    self.p2.action = FighterAction::Idle;
                    self.p2.timer = 0.62;
                    let zone = if is_body {
                        GuardZone::Low
                    } else {
                        GuardZone::High
                    };
                    self.set_guard(true, zone, 0.95);
                    self.last_combo = 0;
                }
            }
            self.check_fury();
            return;
        }

        // Transparent Directional Guard (High vs Low)!
        let gz = self.p2.guard_zone;
        let blocked_exact = !is_special
            && ((gz == GuardZone::High && !is_body) || (gz == GuardZone::Low && is_body));
        let opened_opposite = !is_special
            && ((gz == GuardZone::High && is_body) || (gz == GuardZone::Low && !is_body));

        if blocked_exact {
            self.p2.hp = (self.p2.hp - 1.5).max(1.0);
            self.p2.hit_flash = 0.08;
            self.p2.hit_side = side;
            self.p2.hit_jiggle = 0.4;
            self.p2.guard_hp = (self.p2.guard_hp - 16.0).max(0.0);
            self.p1.stamina = (self.p1.stamina - 10.0).max(0.0);
            self.add_shake(1.6, 0.06);
            self.pending_sfx |= SFX_BLOCK;
            self.spawn_particles(
                128.0 + side as f32 * 12.0,
                if is_body { 98.0 } else { 78.0 },
                0xc8e4ff,
                6,
                55.0,
            );
            self.spawn_floater(128.0 + side as f32 * 16.0, 70.0, FLOAT_BLOCK, 0, 0xb8d4ff, 1);
            if self.p1.stamina <= 0.0 {
                self.p1.exhaust_timer = 1.35;
                self.spawn_floater(128.0, 128.0, FLOAT_EXHAUST, 0, 0xff8fa3, 1);
            }
            return;
        }

        if opened_opposite {
            // Hitting the UNGUARDED zone cracks their guard wide open!
            let dmg = if is_body { 11.5 } else { 14.5 };
            self.p2.guard_zone = GuardZone::None;
            self.p2.guarding = false;
            self.p2.guard_timer = 0.0;
            self.p2.guard_break = true;
            self.p2.guard_hp = 25.0;
            self.p2.stamina = (self.p2.stamina - 22.0).max(0.0);
            self.apply_opp_damage(dmg, side, true, false, is_body);
            self.pending_sfx |= SFX_GUARD_BREAK;
            self.score += 240;
            self.spawn_floater(128.0, 62.0, FLOAT_GUARD_BREAK, 0, 0xffd447, 2);
            if self.p2.hp > 0.0 {
                self.p2.action = FighterAction::Stun;
                self.p2.timer = (stun_dur * 0.85).max(0.85);
            }
            self.last_combo = 1;
            self.check_fury();
            return;
        }

        // Clean neutral hit!
        let dmg = if is_special {
            34.0
        } else if is_body {
            7.5
        } else {
            9.5
        };
        self.apply_opp_damage(dmg, side, is_special, is_special, is_body);
        if is_body {
            self.p2.stamina = (self.p2.stamina - 12.0).max(0.0);
            self.spawn_floater(128.0 + side as f32 * 14.0, 92.0, FLOAT_BODY, 0, 0xffc857, 1);
        }
        self.score += if is_special { 520 } else { 95 };
        if self.p2.hp > 0.0 {
            self.p2.action = FighterAction::Hit;
            self.p2.timer = 0.22;
            // After taking a clean hit, raise visible guard (Martelo adapts directly to your spam!)
            let should_guard = !is_special
                && (self.rand_f32() < guard_ch
                    || (style == BoxerStyle::Martelo && self.same_height_streak >= 2));
            if should_guard {
                let zone = if style == BoxerStyle::Martelo && self.same_height_streak >= 2 {
                    if is_body {
                        GuardZone::Low
                    } else {
                        GuardZone::High
                    }
                } else if self.rand_f32() < low_ch {
                    GuardZone::Low
                } else {
                    GuardZone::High
                };
                let dur = if style == BoxerStyle::Martelo {
                    1.05
                } else {
                    0.82
                };
                self.set_guard(true, zone, dur);
            }
        }
        self.check_fury();
    }

    fn apply_opp_damage(&mut self, dmg: f32, side: i8, heavy: bool, is_special: bool, is_body: bool) {
        self.p2.hp = (self.p2.hp - dmg).max(0.0);
        self.p2.hit_flash = if is_special { 0.20 } else { 0.12 };
        self.p2.hit_side = side;
        self.p2.hit_jiggle = if is_special {
            1.0
        } else if heavy {
            0.78
        } else {
            0.45
        };
        self.hitstop = if is_special {
            0.075
        } else if heavy {
            0.045
        } else {
            0.022
        };
        self.add_shake(
            if is_special {
                6.0
            } else if heavy {
                3.8
            } else {
                2.2
            },
            if is_special { 0.24 } else { 0.12 },
        );
        self.pending_haptic = if is_special { 3 } else if heavy { 2 } else { 1 };
        if heavy {
            self.add_flash(
                if is_special { 0xffe88a } else { 0xffffff },
                if is_special { 0.55 } else { 0.28 },
            );
            self.pending_sfx |= SFX_COUNTER;
        } else {
            self.pending_sfx |= SFX_HIT;
        }
        let py = if is_body { 104.0 } else { 78.0 };
        self.spawn_particles(
            128.0 + side as f32 * 10.0,
            py,
            if is_special {
                0xffd447
            } else if is_body {
                0xffc857
            } else {
                0xfff4c2
            },
            if is_special { 16 } else { 9 },
            if is_special { 105.0 } else { 75.0 },
        );
        self.crowd_excite = (self.crowd_excite + if heavy { 0.5 } else { 0.15 }).min(1.0);

        if self.p2.hp <= 0.0 {
            self.trigger_opp_down();
        }
    }

    fn trigger_opp_down(&mut self) {
        self.state = GameState::OppDown;
        self.p2.action = FighterAction::Down;
        self.p2.guard_zone = GuardZone::None;
        self.p2.guarding = false;
        self.p2.feinting = false;
        self.p2.knockdowns += 1;
        self.p2.round_kds += 1;
        self.p2.timer = 0.0;
        self.ref_count = 0;
        self.ref_count_timer = 0.9;
        self.mash_progress = 0.0;
        self.last_combo = 0;
        self.hitstop = 0.12;
        self.slowmo_timer = 0.0;
        self.slowmo_owner = 2;
        self.add_shake(6.0, 0.35);
        self.add_flash(0xffffff, 0.75);
        self.pending_haptic = 3;
        self.score += 1000;
        self.crowd_excite = 1.0;
        self.pending_sfx |= SFX_HIT | SFX_CROWD;
        self.spawn_floater(128.0, 62.0, FLOAT_DOWN, 0, 0xffd447, 2);
        self.record_fx_event(FLOAT_DOWN, 0, false, false, true, false, 0);

        if self.mode != MODE_ARCADE || self.p2.round_kds >= 3 || self.p2.knockdowns >= 3 {
            self.p2.will_rise_at = 99;
        } else {
            self.p2.will_rise_at = if self.p2.knockdowns == 1 {
                4 + self.opp_index as u8
            } else {
                7 + (self.opp_index as u8).min(2)
            };
        }
    }

    /// Lightweight visual-only tick for smooth 60–120fps animations between server packets online.
    pub fn tick_fx_only(&mut self, raw_dt: f32) {
        let dt = raw_dt.clamp(0.001, 0.05);
        self.global_time += dt;
        self.crowd_excite = (self.crowd_excite - dt * 0.35).max(0.0);
        for p in self.particles.iter_mut() {
            if p.life > 0.0 {
                p.life -= dt;
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.vy += 120.0 * dt;
            }
        }
        for f in self.floaters.iter_mut() {
            if f.life > 0.0 {
                f.life -= dt;
                f.y += f.vy * dt;
                f.vy *= 0.94;
            }
        }
        if self.flash_alpha > 0.0 {
            self.flash_alpha = (self.flash_alpha - dt * 3.2).max(0.0);
        }
        if self.shake_time > 0.0 {
            self.shake_time = (self.shake_time - dt).max(0.0);
        } else {
            self.shake_mag = 0.0;
        }
        if self.p1.hit_jiggle > 0.0 {
            self.p1.hit_jiggle = (self.p1.hit_jiggle - dt * 6.0).max(0.0);
        }
        if self.p2.hit_jiggle > 0.0 {
            self.p2.hit_jiggle = (self.p2.hit_jiggle - dt * 6.0).max(0.0);
        }
        if self.p1.hit_flash > 0.0 {
            self.p1.hit_flash = (self.p1.hit_flash - dt).max(0.0);
        }
        if self.p2.hit_flash > 0.0 {
            self.p2.hit_flash = (self.p2.hit_flash - dt).max(0.0);
        }
    }

    fn apply_p1_damage(&mut self, dmg: f32, heavy: bool, side: i8, is_body: bool) {
        self.p1.hp = (self.p1.hp - dmg).max(0.0);
        self.p1.action = FighterAction::Hurt;
        self.p1.guard_zone = GuardZone::None;
        self.p1.guarding = false;
        self.p1.timer = 0.26;
        self.p1.duration = 0.26;
        self.p1.hit_flash = 0.15;
        self.p1.hit_side = side;
        self.p1.hit_jiggle = if heavy { 1.0 } else { 0.7 };
        self.p1.stamina = (self.p1.stamina - 8.0).max(0.0);
        self.hitstop = if heavy { 0.055 } else { 0.032 };
        self.add_shake(if heavy { 6.2 } else { 4.2 }, 0.24);
        self.add_flash(0xff2c48, if heavy { 0.45 } else { 0.30 });
        self.pending_haptic = 3;
        self.pending_sfx |= SFX_HURT;
        let py = if is_body { 148.0 } else { 128.0 };
        self.spawn_particles(128.0 + side as f32 * 8.0, py, if is_body { 0xffc857 } else { 0xff4f64 }, 12, 85.0);
        self.last_combo = 0;

        if self.p1.hp <= 0.0 {
            self.state = GameState::PlayerDown;
            self.p1.action = FighterAction::Down;
            self.p1.knockdowns += 1;
            self.p1.round_kds += 1;
            self.ref_count = 0;
            self.ref_count_timer = 0.9;
            self.mash_progress = 0.0;
            self.slowmo_timer = 0.0;
            self.slowmo_owner = 2;
            self.pending_sfx |= SFX_LOSE;
            self.spawn_floater(128.0, 110.0, FLOAT_DOWN, 0, 0xff4f64, 2);
            self.record_fx_event(FLOAT_DOWN, 0, true, false, true, false, 0);
        }
    }

    fn choose_ai_attack(&mut self) -> (AttackType, bool, u8) {
        let prof = self.profile();
        let fury = self.p2.fury;
        let step = self.ai_pattern_step;
        self.ai_pattern_step = step.wrapping_add(1);
        let r = self.rand_f32();
        let feint_ch = if fury {
            prof.feint_chance * 1.35
        } else {
            prof.feint_chance
        };
        let will_feint = r < feint_ch;

        match prof.style {
            // Pedrada: honest heavy brawler, 1-2 Cruzado + Gancho in fury!
            BoxerStyle::Pedrada => {
                let atk = match step % 4 {
                    0 => AttackType::JabL,
                    1 => AttackType::HookL,
                    2 => AttackType::BodyR,
                    _ => AttackType::Upper,
                };
                let combo = if fury && step % 2 == 0 {
                    1
                } else if r < prof.double_chance {
                    1
                } else {
                    0
                };
                (atk, will_feint && atk != AttackType::Upper, combo)
            }
            // Raio: fast feints + body/head triple strings!
            BoxerStyle::Raio => {
                let atk = match step % 5 {
                    0 => AttackType::JabR,
                    1 => AttackType::BodyL,
                    2 => AttackType::HookR,
                    3 => AttackType::BodyR,
                    _ => AttackType::HookL,
                };
                let combo = if fury {
                    if step % 2 == 0 { 2 } else { 1 }
                } else if r < prof.double_chance {
                    1
                } else {
                    0
                };
                (atk, will_feint, combo)
            }
            // Martelo: calculated body-to-uppercut traps + fury onslaught!
            BoxerStyle::Martelo => {
                let atk = match step % 4 {
                    0 => AttackType::BodyL,
                    1 => AttackType::Upper,
                    2 => AttackType::HookR,
                    _ => AttackType::HookL,
                };
                let combo = if fury && atk == AttackType::BodyL {
                    2
                } else if r < prof.double_chance {
                    1
                } else {
                    0
                };
                (atk, will_feint && atk != AttackType::Upper, combo)
            }
        }
    }

    fn tick_ai(&mut self, dt: f32) {
        if self.p2.guard_timer > 0.0 {
            self.p2.guard_timer -= dt;
            if self.p2.guard_timer <= 0.0 {
                self.p2.guard_zone = GuardZone::None;
                self.p2.guarding = false;
            }
        }
        if self.p2.action == FighterAction::Idle {
            self.p2.stamina = (self.p2.stamina + 14.0 * dt).min(self.p2.max_stamina);
            self.p2.guard_hp = (self.p2.guard_hp + 18.0 * dt).min(100.0);
        }
        self.p2.timer -= dt;

        let fury_speed = if self.p2.fury { 0.82 } else { 1.0 };

        match self.p2.action {
            FighterAction::Idle => {
                if self.p2.timer <= 0.0 {
                    let (t, is_feint, combo) = self.choose_ai_attack();
                    let prof = self.profile();
                    let dur = if is_feint {
                        0.28
                    } else if t == AttackType::Upper {
                        prof.upper_telegraph * fury_speed
                    } else {
                        prof.telegraph_time * fury_speed
                    };
                    self.p2.attack_type = t;
                    self.p2.action = FighterAction::Telegraph;
                    self.p2.duration = dur;
                    self.p2.timer = dur;
                    self.p2.guard_zone = GuardZone::None;
                    self.p2.guarding = false;
                    self.p2.guard_break = false;
                    self.p2.feinting = is_feint;
                    if is_feint {
                        self.pending_sfx |= SFX_FEINT;
                        // A feint baits once and pivots into a single real strike; no forced double combo!
                        self.p2.combo_left = 0;
                    } else {
                        self.pending_sfx |= SFX_TELEGRAPH;
                        if self.p2.combo_left == 0 {
                            self.p2.combo_left = combo;
                        }
                    }
                }
            }
            FighterAction::Telegraph => {
                if self.p2.timer <= 0.0 {
                    if self.p2.feinting {
                        // Fake-out! Immediately pivot into a real opposite-side strike!
                        self.p2.feinting = false;
                        self.p2.attack_type = match self.p2.attack_type {
                            AttackType::JabL | AttackType::BodyL | AttackType::HookR => AttackType::JabR,
                            _ => AttackType::JabL,
                        };
                        let dur = (self.profile().telegraph_time * 0.72 * fury_speed).max(0.32);
                        self.p2.duration = dur;
                        self.p2.timer = dur;
                        self.pending_sfx |= SFX_TELEGRAPH;
                        self.spawn_floater(128.0, 58.0, FLOAT_FEINT, 0, 0xd8e2ec, 1);
                    } else {
                        let atk_spd = self.profile().attack_speed * fury_speed;
                        self.p2.action = FighterAction::Attack;
                        self.p2.duration = atk_spd;
                        self.p2.timer = atk_spd;
                        self.resolve_ai_attack();
                    }
                }
            }
            FighterAction::Attack => {
                if self.p2.timer <= 0.0 {
                    if self.p2.combo_left > 0 && self.state == GameState::Fight {
                        self.p2.combo_left -= 1;
                        let style = self.profile().style;
                        self.p2.attack_type = if style == BoxerStyle::Martelo
                            && self.p2.attack_type == AttackType::BodyL
                        {
                            AttackType::Upper
                        } else {
                            match self.p2.attack_type {
                                AttackType::HookL | AttackType::JabL | AttackType::BodyL => AttackType::HookR,
                                _ => AttackType::HookL,
                            }
                        };
                        let dur = if self.p2.attack_type == AttackType::Upper {
                            (self.profile().upper_telegraph * 0.80 * fury_speed).max(0.42)
                        } else {
                            (self.profile().telegraph_time * 0.78 * fury_speed).max(0.34)
                        };
                        self.p2.action = FighterAction::Telegraph;
                        self.p2.duration = dur;
                        self.p2.timer = dur;
                        self.pending_sfx |= SFX_TELEGRAPH;
                    } else {
                        let min_i = self.profile().idle_min * fury_speed;
                        let max_i = self.profile().idle_max * fury_speed;
                        let wait = min_i + self.rand_f32() * (max_i - min_i);
                        self.p2.action = FighterAction::Idle;
                        self.p2.timer = wait;
                    }
                }
            }
            FighterAction::Recover | FighterAction::Stun | FighterAction::Hit => {
                if self.p2.timer <= 0.0 {
                    self.p2.guard_break = false;
                    let wait = (0.55 + self.rand_f32() * 0.45) * fury_speed;
                    self.p2.action = FighterAction::Idle;
                    self.p2.timer = wait;
                    self.last_combo = 0;
                    if self.rand_f32() < self.profile().guard_chance * 0.65 {
                        let z = if self.rand_f32() < self.profile().low_guard_chance {
                            GuardZone::Low
                        } else {
                            GuardZone::High
                        };
                        self.set_guard(true, z, 0.85);
                    }
                }
            }
            _ => {}
        }
    }

    fn resolve_ai_attack(&mut self) {
        let t = self.p2.attack_type;
        let safe = t.safe_dodge_dir();
        let dodged_dir = match safe {
            -1 => self.p1.action == FighterAction::DodgeL,
            1 => self.p1.action == FighterAction::DodgeR,
            _ => matches!(self.p1.action, FighterAction::DodgeL | FighterAction::DodgeR),
        };
        let wrong_dodge = safe != 0
            && matches!(self.p1.action, FighterAction::DodgeL | FighterAction::DodgeR)
            && !dodged_dir;

        if dodged_dir {
            let is_perfect = self.p1.dodge_elapsed() <= PERFECT_DODGE_WINDOW;
            if is_perfect {
                self.score += 320;
                self.p1.stamina = (self.p1.stamina + 28.0).min(self.p1.max_stamina);
                if (t == AttackType::Upper || self.p2.fury) && self.p1.stars < 3 {
                    self.p1.stars += 1;
                    self.pending_sfx |= SFX_STAR;
                }
                self.slowmo_timer = 0.28;
                self.slowmo_owner = 0;
                self.add_flash(0x7beeff, 0.32);
                self.pending_sfx |= SFX_PERFECT;
                self.spawn_floater(128.0, 112.0, FLOAT_PERFECT, 0, 0x6ff0ff, 2);
                self.p2.action = FighterAction::Recover;
                self.p2.timer = self.profile().stun_duration + 0.40;
            } else {
                self.score += 120;
                self.p1.stamina = (self.p1.stamina + 18.0).min(self.p1.max_stamina);
                self.spawn_floater(128.0, 114.0, FLOAT_DODGE, 0, 0x4ef08a, 1);
                self.p2.action = FighterAction::Recover;
                self.p2.timer = self.profile().stun_duration;
            }
            self.crowd_excite = (self.crowd_excite + 0.30).min(1.0);
            return;
        }

        let is_upper = t == AttackType::Upper;
        let is_low = t.is_low();
        let fury_mul = if self.p2.fury { 1.15 } else { 1.0 };
        let base_dmg = if is_upper {
            self.profile().upper_damage
        } else if is_low {
            self.profile().body_damage
        } else {
            self.profile().damage
        };
        let raw_dmg = (base_dmg * fury_mul * if wrong_dodge { 1.15 } else { 1.0 }).round();

        if self.p1.action == FighterAction::Block && self.p1.exhaust_timer <= 0.0 {
            let (chip, stam_cost, label) = if is_upper {
                ((raw_dmg * 0.42).round(), 26.0, FLOAT_HEAVY)
            } else if is_low {
                ((raw_dmg * 0.30).round(), 20.0, FLOAT_BODY)
            } else {
                (2.0, 12.0, FLOAT_BLOCK)
            };
            self.p1.hp = (self.p1.hp - chip).max(1.0);
            self.p1.stamina = (self.p1.stamina - stam_cost).max(0.0);
            self.p1.guard_hp = (self.p1.guard_hp - if is_upper { 45.0 } else if is_low { 30.0 } else { 15.0 }).max(0.0);
            self.add_shake(if is_upper { 3.5 } else { 2.0 }, 0.12);
            self.pending_sfx |= SFX_BLOCK;
            self.spawn_particles(128.0, 128.0, 0x9ed8ff, 6, 55.0);
            self.spawn_floater(128.0, 116.0, label, 0, 0x9ed8ff, 1);
            if self.p1.stamina <= 0.0 || self.p1.guard_hp <= 0.0 {
                self.p1.exhaust_timer = 1.65;
                self.p1.guard_break = true;
                self.p1.guard_zone = GuardZone::None;
                self.p1.guarding = false;
                self.pending_sfx |= SFX_GUARD_BREAK;
                self.spawn_floater(128.0, 130.0, FLOAT_GUARD_BREAK, 0, 0xff8fa3, 2);
            }
            return;
        }

        let side = if matches!(t, AttackType::JabL | AttackType::HookR | AttackType::BodyL) {
            -1
        } else {
            1
        };
        if wrong_dodge {
            self.spawn_floater(128.0, 108.0, FLOAT_WRONG_SIDE, 0, 0xff6b6b, 1);
        }
        self.apply_p1_damage(raw_dmg, is_upper || wrong_dodge, side, is_low);
    }

    /// Protocol v3: compact 48-byte binary snapshot with replicated FX events for 60 Hz online sync.
    pub fn pack_snapshot(&self) -> [u8; SNAP_LEN] {
        let mut b = [0u8; SNAP_LEN];
        b[0] = self.state as u8;
        b[1] = self.round;
        b[2] = (self.round_time.max(0.0).min(255.0)) as u8;
        b[3] = self.opp_index as u8;
        b[4] = self.ref_count;
        b[5] = self.p1.hp.round().clamp(0.0, 255.0) as u8;
        b[6] = self.p1.stamina.round().clamp(0.0, 100.0) as u8;
        b[7] = self.p1.stars;
        b[8] = self.p1.knockdowns;
        b[9] = self.p1.action as u8;
        b[10] = (self.p1.timer.clamp(0.0, 2.55) * 100.0) as u8;
        b[11] = (self.p1.duration.clamp(0.0, 2.55) * 100.0) as u8;
        b[12] = self.p2.hp.round().clamp(0.0, 255.0) as u8;
        b[13] = self.p2.stamina.round().clamp(0.0, 100.0) as u8;
        b[14] = self.p2.stars;
        b[15] = self.p2.knockdowns;
        b[16] = self.p2.action as u8;
        b[17] = (self.p2.timer.clamp(0.0, 2.55) * 100.0) as u8;
        b[18] = (self.p2.duration.clamp(0.0, 2.55) * 100.0) as u8;
        b[19] = (self.crowd_excite.clamp(0.0, 1.0) * 100.0) as u8;
        let sc = self.score.to_le_bytes();
        b[20..24].copy_from_slice(&sc);
        b[24] = self.p2.attack_type as u8;
        b[25] = self.mash_progress.clamp(0.0, 100.0) as u8;
        b[26] = if self.p2.hit_flash > 0.0 { 1 } else { 0 }
            | if self.p1.hit_flash > 0.0 { 2 } else { 0 }
            | if self.p1.exhaust_timer > 0.0 { 4 } else { 0 }
            | if self.p2.exhaust_timer > 0.0 { 8 } else { 0 }
            | if self.p1.fury { 16 } else { 0 }
            | if self.p2.fury { 32 } else { 0 }
            | if self.slowmo_timer > 0.0 { 64 } else { 0 }
            | if self.p1.guard_break { 128 } else { 0 };
        b[27] = self.mode;
        // --- Protocol v2 extended fields ---
        b[28] = self.p1.round_kds;
        b[29] = self.p2.round_kds;
        b[30] = (self.p1.guard_zone as u8 & 0x3)
            | ((self.p2.guard_zone as u8 & 0x3) << 2)
            | if self.p1.hit_applied { 1 << 4 } else { 0 }
            | if self.p2.hit_applied { 1 << 5 } else { 0 }
            | if self.p2.feinting { 1 << 6 } else { 0 }
            | if self.p2.guard_break { 1 << 7 } else { 0 };
        b[31] = self.p1.attack_type as u8;
        b[32] = self.p1.guard_hp.round().clamp(0.0, 100.0) as u8;
        b[33] = self.p2.guard_hp.round().clamp(0.0, 100.0) as u8;
        b[34] = self.p1.hit_side as u8;
        b[35] = self.p2.hit_side as u8;
        b[36] = self.last_combo;
        b[37] = (self.p1.hit_jiggle.clamp(0.0, 1.0) * 255.0) as u8;
        b[38] = (self.p2.hit_jiggle.clamp(0.0, 1.0) * 255.0) as u8;
        b[39] = SNAP_PROTO_VER;
        // --- Protocol v3 FX event fields ---
        b[40] = self.ev_seq;
        b[41] = self.ev_code;
        b[42] = self.ev_val;
        b[43] = self.ev_flags;
        b[44] = self.ev_flash_kind;
        b[45] = (self.shake_mag.clamp(0.0, 12.75) * 20.0) as u8;
        b[46] = self.ev_side as u8;
        b[47] = (self.hitstop.clamp(0.0, 0.25) * 1000.0) as u8;
        b
    }

    pub fn apply_snapshot(&mut self, b: &[u8]) {
        self.apply_snapshot_for_viewer(b, false);
    }

    pub fn apply_snapshot_for_viewer(&mut self, b: &[u8], viewer_is_p2: bool) {
        if b.len() < 28 {
            return;
        }
        self.state = match b[0] {
            1 => GameState::Intro,
            2 => GameState::Fight,
            3 => GameState::OppDown,
            4 => GameState::PlayerDown,
            5 => GameState::RoundEnd,
            6 => GameState::WinBout,
            7 => GameState::Champion,
            8 => GameState::GameOver,
            _ => GameState::Title,
        };
        self.round = b[1].max(1);
        self.round_time = b[2] as f32;
        self.opp_index = (b[3] as usize) % ROSTER.len();
        self.ref_count = b[4];

        self.p1.hp = b[5] as f32;
        self.p1.stamina = b[6] as f32;
        self.p1.stars = b[7];
        self.p1.knockdowns = b[8];
        self.p1.action = decode_action(b[9]);
        self.p1.timer = b[10] as f32 / 100.0;
        self.p1.duration = (b[11] as f32 / 100.0).max(0.01);

        self.p2.hp = b[12] as f32;
        self.p2.stamina = b[13] as f32;
        self.p2.stars = b[14];
        self.p2.knockdowns = b[15];
        self.p2.action = decode_action(b[16]);
        self.p2.timer = b[17] as f32 / 100.0;
        self.p2.duration = (b[18] as f32 / 100.0).max(0.01);

        self.crowd_excite = b[19] as f32 / 100.0;
        self.score = u32::from_le_bytes([b[20], b[21], b[22], b[23]]);
        self.p2.attack_type = decode_attack(b[24]);
        self.mash_progress = b[25] as f32;
        self.p2.hit_flash = if (b[26] & 1) != 0 { 0.1 } else { 0.0 };
        self.p1.hit_flash = if (b[26] & 2) != 0 { 0.1 } else { 0.0 };
        self.p1.exhaust_timer = if (b[26] & 4) != 0 { 0.5 } else { 0.0 };
        self.p2.exhaust_timer = if (b[26] & 8) != 0 { 0.5 } else { 0.0 };
        self.p1.fury = (b[26] & 16) != 0;
        self.p2.fury = (b[26] & 32) != 0;
        self.slowmo_timer = if (b[26] & 64) != 0 { 0.12 } else { 0.0 };
        self.p1.guard_break = (b[26] & 128) != 0;
        self.mode = b[27];

        if b.len() >= 40 {
            self.p1.round_kds = b[28];
            self.p2.round_kds = b[29];
            self.p1.guard_zone = decode_guard(b[30] & 0x3);
            self.p1.guarding = self.p1.guard_zone != GuardZone::None;
            self.p2.guard_zone = decode_guard((b[30] >> 2) & 0x3);
            self.p2.guarding = self.p2.guard_zone != GuardZone::None;
            self.p1.hit_applied = (b[30] & (1 << 4)) != 0;
            self.p2.hit_applied = (b[30] & (1 << 5)) != 0;
            self.p2.feinting = (b[30] & (1 << 6)) != 0;
            self.p2.guard_break = (b[30] & (1 << 7)) != 0;
            self.p1.attack_type = decode_attack(b[31]);
            self.p1.guard_hp = b[32] as f32;
            self.p2.guard_hp = b[33] as f32;
            self.p1.hit_side = b[34] as i8;
            self.p2.hit_side = b[35] as i8;
            self.last_combo = b[36];
            self.p1.hit_jiggle = b[37] as f32 / 255.0;
            self.p2.hit_jiggle = b[38] as f32 / 255.0;
        }

        if b.len() >= SNAP_LEN {
            let new_seq = b[40];
            let shake = b[45] as f32 / 20.0;
            if new_seq != 0 && new_seq != self.ev_seq && self.state != GameState::Title {
                self.ev_seq = new_seq;
                let code = b[41];
                let val = b[42];
                let flags = b[43];
                let target_is_p1 = (flags & 1) != 0;
                let is_body = (flags & 2) != 0;
                let heavy = (flags & 4) != 0;
                let is_special = (flags & 8) != 0;
                let flash_kind = b[44];
                let side = b[46] as i8;

                // Mirror vertical impact height so the viewer always sees their opponent at top & self at bottom!
                let hit_me = if viewer_is_p2 { !target_is_p1 } else { target_is_p1 };
                let fy = if hit_me {
                    if is_body { 132.0 } else { 114.0 }
                } else if is_body {
                    98.0
                } else {
                    70.0
                };
                let py = if hit_me {
                    if is_body { 148.0 } else { 128.0 }
                } else if is_body {
                    104.0
                } else {
                    78.0
                };
                let px_side = if hit_me { -side } else { side };

                if shake > 0.2 {
                    self.add_shake(shake, if is_special { 0.24 } else if heavy { 0.16 } else { 0.09 });
                }
                if flash_kind > 0 && (heavy || is_special || code == FLOAT_GUARD_BREAK || code == FLOAT_PERFECT) {
                    let col = match flash_kind {
                        2 => 0xffe88a,
                        3 => 0xff2c48,
                        4 => 0x7beeff,
                        5 => 0xff5a2a,
                        _ => 0xffffff,
                    };
                    self.add_flash(col, if is_special { 0.50 } else { 0.28 });
                }

                // Replicate hit/block sparks cleanly on the client
                let (pcol, pcnt, pspd) = match code {
                    FLOAT_BLOCK => (0x9ed8ff, 6, 55.0),
                    FLOAT_GUARD_BREAK => (0xffd447, 14, 96.0),
                    FLOAT_PERFECT => (0x7beeff, 10, 82.0),
                    FLOAT_DODGE => (0x4ef08a, 4, 48.0),
                    FLOAT_STAND => (0x4ef08a, 8, 60.0),
                    _ if is_special => (0xffd447, 16, 105.0),
                    _ if is_body => (0xffc857, 9, 75.0),
                    _ if hit_me => (0xff4f64, 11, 85.0),
                    _ => (0xfff4c2, 9, 75.0),
                };
                self.spawn_particles(128.0 + px_side as f32 * 10.0, py, pcol, pcnt, pspd);

                if code != FLOAT_NONE {
                    let (fcol, fscale) = match code {
                        FLOAT_COUNTER => (0xffd447, 1),
                        FLOAT_SPECIAL => (0xffd447, 2),
                        FLOAT_BLOCK => (0x9ed8ff, 1),
                        FLOAT_DODGE => (0x4ef08a, 1),
                        FLOAT_PERFECT => (0x6ff0ff, 2),
                        FLOAT_GUARD_BREAK => (0xffd447, 2),
                        FLOAT_BODY => (0xffc857, 1),
                        FLOAT_WRONG_SIDE => (0xff6b6b, 1),
                        FLOAT_DOWN => (if hit_me { 0xff4f64 } else { 0xffd447 }, 2),
                        FLOAT_STAND => (0x4ef08a, 2),
                        FLOAT_FURY => (0xff6b35, 2),
                        _ => (0xffd447, 1),
                    };
                    self.spawn_floater(128.0, fy, code, val, fcol, fscale);
                }
            } else if new_seq == 0 {
                self.ev_seq = 0;
            }
        }
    }
}

fn decode_guard(v: u8) -> GuardZone {
    match v {
        1 => GuardZone::High,
        2 => GuardZone::Low,
        _ => GuardZone::None,
    }
}

fn decode_attack(v: u8) -> AttackType {
    match v {
        1 => AttackType::JabR,
        2 => AttackType::HookL,
        3 => AttackType::HookR,
        4 => AttackType::Upper,
        5 => AttackType::BodyL,
        6 => AttackType::BodyR,
        _ => AttackType::JabL,
    }
}

fn decode_action(v: u8) -> FighterAction {
    match v {
        1 => FighterAction::DodgeL,
        2 => FighterAction::DodgeR,
        3 => FighterAction::Block,
        4 => FighterAction::PunchL,
        5 => FighterAction::PunchR,
        6 => FighterAction::Special,
        7 => FighterAction::Hurt,
        8 => FighterAction::Down,
        9 => FighterAction::Telegraph,
        10 => FighterAction::Attack,
        11 => FighterAction::Recover,
        12 => FighterAction::Stun,
        13 => FighterAction::Hit,
        14 => FighterAction::BodyL,
        15 => FighterAction::BodyR,
        _ => FighterAction::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_punch_awards_star_and_stuns() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        for _ in 0..80 {
            g.tick(0.03);
        }
        assert_eq!(g.state, GameState::Fight);

        g.p2.action = FighterAction::Telegraph;
        g.p2.feinting = false;
        g.p2.timer = 0.6;
        g.p2.duration = 0.6;

        g.input(0, ACT_PUNCH_L, true);
        for _ in 0..8 {
            g.tick(0.03);
        }
        assert_eq!(g.p1.stars, 1);
        assert_eq!(g.p2.action, FighterAction::Stun);
        assert!(g.p2.hp < g.p2.max_hp);
    }

    #[test]
    fn snapshot_v2_roundtrip_preserves_extended_state() {
        let mut g = Game::new();
        g.setup_bout(2, true);
        g.state = GameState::Fight;
        g.p1.hp = 77.0;
        g.p1.stars = 2;
        g.p1.round_kds = 1;
        g.p1.guard_zone = GuardZone::High;
        g.p1.guard_hp = 64.0;
        g.p2.hp = 42.0;
        g.p2.round_kds = 2;
        g.p2.guard_zone = GuardZone::Low;
        g.p2.guard_hp = 33.0;
        g.p2.fury = true;
        g.p2.attack_type = AttackType::BodyR;
        g.score = 1337;
        let snap = g.pack_snapshot();
        assert_eq!(snap.len(), SNAP_LEN);
        assert_eq!(snap[39], SNAP_PROTO_VER);

        let mut g2 = Game::new();
        g2.apply_snapshot(&snap);
        assert_eq!(g2.state, GameState::Fight);
        assert_eq!(g2.p1.hp as u32, 77);
        assert_eq!(g2.p1.stars, 2);
        assert_eq!(g2.p1.round_kds, 1);
        assert_eq!(g2.p1.guard_zone, GuardZone::High);
        assert_eq!(g2.p1.guard_hp as u32, 64);
        assert_eq!(g2.p2.hp as u32, 42);
        assert_eq!(g2.p2.round_kds, 2);
        assert_eq!(g2.p2.guard_zone, GuardZone::Low);
        assert_eq!(g2.p2.guard_hp as u32, 33);
        assert!(g2.p2.fury);
        assert_eq!(g2.p2.attack_type, AttackType::BodyR);
        assert_eq!(g2.score, 1337);
        assert_eq!(g2.opp_index, 2);
    }

    #[test]
    fn body_shot_breaks_high_guard_and_head_breaks_low_guard() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.p2.guard_zone = GuardZone::High;
        g.p2.guarding = true;
        g.p2.guard_timer = 1.0;

        // Head punch should bounce off High guard
        g.input(0, ACT_PUNCH_L, true);
        for _ in 0..8 {
            g.tick(0.02);
        }
        assert_eq!(g.p2.guard_zone, GuardZone::High);

        // Wait for recovery, then Body shot should break High guard wide open!
        for _ in 0..10 {
            g.tick(0.02);
        }
        g.input(0, ACT_BODY_R, true);
        for _ in 0..10 {
            g.tick(0.02);
        }
        assert_eq!(g.p2.guard_zone, GuardZone::None);
        assert!(g.p2.guard_break);
        assert_eq!(g.p2.action, FighterAction::Stun);
    }

    #[test]
    fn pvp_directional_dodge_matters() {
        let mut g = Game::new();
        g.set_mode(MODE_LOCAL_2P, 0);
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        // P1 throws Left punch (0.14s windup in PvP) -> P2 dodging LEFT slips cleanly!
        g.input(0, ACT_PUNCH_L, true);
        for _ in 0..4 {
            g.tick(0.02);
        }
        g.input(1, ACT_DODGE_L, true);
        for _ in 0..10 {
            g.tick(0.02);
        }
        assert_eq!(g.p2.hp, g.p2.max_hp);

        // Reset: P1 throws Left punch -> P2 dodging RIGHT eats hit!
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.input(0, ACT_PUNCH_L, true);
        for _ in 0..4 {
            g.tick(0.02);
        }
        g.input(1, ACT_DODGE_R, true);
        for _ in 0..10 {
            g.tick(0.02);
        }
        assert!(g.p2.hp < g.p2.max_hp);
    }

    #[test]
    fn p2_can_rise_in_pvp_opp_down() {
        let mut g = Game::new();
        g.set_mode(MODE_ONLINE, 0);
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.p2.hp = 5.0;
        g.apply_opp_damage(10.0, -1, false, false, false);
        assert_eq!(g.state, GameState::OppDown);
        assert_eq!(g.p2.knockdowns, 1);

        // P2 mashes to get back up before count 10!
        for _ in 0..12 {
            if g.state != GameState::OppDown {
                break;
            }
            g.input(1, ACT_SPECIAL, true);
        }
        assert_eq!(g.state, GameState::Fight);
        assert!(g.p2.hp > 0.0);
        assert_eq!(g.p2.action, FighterAction::Idle);
    }

    #[test]
    fn snapshot_v3_replays_fx_events_for_p2() {
        let mut server = Game::new();
        server.set_mode(MODE_ONLINE, 0);
        server.setup_bout(0, true);
        server.state = GameState::Fight;
        server.input(0, ACT_BODY_L, true);
        for _ in 0..10 {
            server.tick(0.02);
        }
        let snap = server.pack_snapshot();
        assert_eq!(snap.len(), SNAP_LEN);
        assert_eq!(snap[39], SNAP_PROTO_VER);
        assert!(snap[40] > 0);

        let mut client_p2 = Game::new();
        client_p2.set_mode(MODE_ONLINE, 0);
        client_p2.apply_snapshot_for_viewer(&snap, true);
        assert!(client_p2.floaters.iter().any(|f| f.life > 0.0));
        assert!(client_p2.particles.iter().any(|p| p.life > 0.0));
        assert!(client_p2.shake_mag > 0.0);
    }

    #[test]
    fn perfect_dodge_slows_rival_not_player() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.p2.action = FighterAction::Telegraph;
        g.p2.attack_type = AttackType::Upper;
        g.p2.timer = 0.02;
        g.p2.duration = 0.5;
        g.p2.feinting = false;

        g.input(0, ACT_DODGE_R, true);
        g.tick(0.025);
        assert!(g.slowmo_timer > 0.0);
        assert_eq!(g.slowmo_owner, 0);
        let p1_before = g.p1.timer;
        let p2_before = g.p2.timer;
        g.tick(0.05);
        let p1_spent = p1_before - g.p1.timer;
        let p2_spent = p2_before - g.p2.timer;
        assert!(p1_spent > p2_spent * 2.0, "p1_spent={p1_spent} p2_spent={p2_spent}");
    }

    #[test]
    fn feint_does_not_force_pedrada_double_combo() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.p2.action = FighterAction::Telegraph;
        g.p2.feinting = true;
        g.p2.combo_left = 0;
        g.p2.timer = 0.01;
        g.p2.duration = 0.28;
        g.tick(0.02);
        assert!(!g.p2.feinting);
        assert_eq!(g.p2.combo_left, 0);
    }

    #[test]
    fn perfect_dodge_triggers_slowmo_and_star() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.p2.action = FighterAction::Telegraph;
        g.p2.attack_type = AttackType::Upper;
        g.p2.timer = 0.04;
        g.p2.duration = 0.5;
        g.p2.feinting = false;

        // Player dodges right as the uppercut lands (within 0.14s window!)
        g.input(0, ACT_DODGE_R, true);
        for _ in 0..4 {
            g.tick(0.02);
        }
        assert!(g.slowmo_timer > 0.0);
        assert_eq!(g.p1.stars, 1);
        assert_eq!(g.p2.action, FighterAction::Recover);
    }

    #[test]
    fn input_buffer_and_dodge_cancel_work() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.input(0, ACT_PUNCH_L, true);
        assert_eq!(g.p1.action, FighterAction::PunchL);
        g.input(0, ACT_DODGE_L, true);
        assert_eq!(g.p1.buf_action, ACT_DODGE_L);
        for _ in 0..4 {
            g.tick(0.02);
        }
        assert!(g.p2.hp < g.p2.max_hp);
        assert_eq!(g.p1.action, FighterAction::DodgeL);
    }
}

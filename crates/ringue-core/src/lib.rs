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

// --- Game mode codes ---
pub const MODE_ARCADE: u8 = 0;
pub const MODE_LOCAL_2P: u8 = 1;
pub const MODE_ONLINE: u8 = 2;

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
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackType {
    JabL = 0,
    JabR = 1,
    HookL = 2,
    HookR = 3,
    Upper = 4,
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

pub const MAX_PARTICLES: usize = 52;
pub const MAX_FLOATERS: usize = 10;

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
    pub guard_timer: f32,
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
            guard_timer: 0.0,
            will_rise_at: 5,
            buf_action: 0,
            buf_timer: 0.0,
            hit_jiggle: 0.0,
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
    pub shake_time: f32,
    pub shake_mag: f32,
    pub flash_alpha: f32,
    pub flash_color: u32,
    pub crowd_excite: f32,
    pub ref_count: u8,
    pub ref_count_timer: f32,
    pub mash_progress: f32,
    pub last_combo: u8,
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
            shake_time: 0.0,
            shake_mag: 0.0,
            flash_alpha: 0.0,
            flash_color: 0xffffff,
            crowd_excite: 0.0,
            ref_count: 0,
            ref_count_timer: 0.0,
            mash_progress: 0.0,
            last_combo: 0,
            p1: Fighter::new(100.0),
            p2: Fighter::new(ROSTER[0].max_hp),
            particles: [Particle::EMPTY; MAX_PARTICLES],
            floaters: [Floater::EMPTY; MAX_FLOATERS],
            pending_sfx: 0,
            pending_haptic: 0,
            rng_state: 0x9e37_79b9,
        };
        g.p2.timer = 1.1;
        g
    }

    pub fn rand_f32(&mut self) -> f32 {
        // xorshift32 (fast, deterministic across WASM and native server!)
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
            self.p2.timer = 1.1;
        } else {
            self.p2 = Fighter::new(100.0);
        }
        self.p1 = Fighter::new(100.0);
        self.state = GameState::Title;
        self.paused = false;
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
        self.p2.timer = 1.1;
        self.round = 1;
        self.round_time = 60.0;
        if reset_score {
            self.score = 0;
        }
        self.last_combo = 0;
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
        self.p2.action = FighterAction::Idle;
        self.p2.timer = 0.65;
        self.p2.combo_left = 0;
        self.p2.guarding = false;
        self.p2.buf_action = 0;
        self.p2.buf_timer = 0.0;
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
                    life: 0.85,
                    code,
                    val,
                    color,
                    scale,
                };
                return;
            }
        }
    }

    pub fn input(&mut self, player_idx: u8, action: u32, down: bool) {
        if self.paused {
            return;
        }

        if action == ACT_BLOCK && !down {
            let f = if player_idx == 1 { &mut self.p2 } else { &mut self.p1 };
            f.block_held = false;
            if f.action == FighterAction::Block {
                f.action = FighterAction::Idle;
            }
            return;
        }

        if !down {
            return;
        }

        if self.state == GameState::Title {
            self.setup_bout(0, true);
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

        if self.state == GameState::PlayerDown {
            if action == ACT_SPECIAL || action == ACT_PUNCH_L || action == ACT_PUNCH_R {
                self.mash_progress += 11.0 + self.rand_f32() * 5.0;
                self.add_shake(1.5, 0.05);
                self.pending_sfx |= SFX_DODGE;
                if self.mash_progress >= 100.0 && self.ref_count < 10 && self.p1.round_kds < 3 {
                    let pct = (0.62 - self.p1.knockdowns as f32 * 0.14).max(0.32);
                    self.p1.hp = (self.p1.max_hp * pct).round();
                    self.p1.stamina = self.p1.max_stamina;
                    self.p1.action = FighterAction::Idle;
                    self.state = GameState::Fight;
                    self.p2.action = FighterAction::Idle;
                    self.p2.timer = 1.0;
                    self.spawn_floater(128.0, 122.0, FLOAT_STAND, 0, 0x4ef08a, 2);
                    self.pending_sfx |= SFX_CROWD;
                    self.crowd_excite = 0.85;
                }
            }
            return;
        }

        if self.state != GameState::Fight {
            return;
        }

        // PvP second player input (Local 2P or Online)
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
            let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
            f.block_held = true;
            if f.action == FighterAction::Idle {
                f.action = FighterAction::Block;
            }
            return;
        }

        if exhausted && action != ACT_DODGE_L && action != ACT_DODGE_R {
            let y = if is_p2 { 76.0 } else { 130.0 };
            self.spawn_floater(128.0, y, FLOAT_EXHAUST, 0, 0x9ea6ff, 1);
            return;
        }

        let is_dodge = action == ACT_DODGE_L || action == ACT_DODGE_R;
        let is_punch = action == ACT_PUNCH_L || action == ACT_PUNCH_R || action == ACT_SPECIAL;

        // Snappy fighting-game cancels:
        // 1) Dodge-cancel from a punch once its active hit frame has fired (huge feel upgrade!)
        // 2) Rapid 1-2 combo cancel into opposite hand or special near end of punch recovery
        // 3) Instant punch/dodge out of the tail end of a dodge
        let can_dodge_cancel = is_dodge
            && matches!(cur_action, FighterAction::PunchL | FighterAction::PunchR)
            && hit_applied;

        let can_chain_punch = is_punch
            && ((cur_action == FighterAction::PunchL && action != ACT_PUNCH_L && cur_timer < 0.075)
                || (cur_action == FighterAction::PunchR
                    && action != ACT_PUNCH_R
                    && cur_timer < 0.075));

        let can_act = cur_action == FighterAction::Idle
            || cur_action == FighterAction::Block
            || ((cur_action == FighterAction::DodgeL || cur_action == FighterAction::DodgeR)
                && cur_timer < 0.14)
            || can_dodge_cancel
            || can_chain_punch;

        if !can_act {
            // Buffer input for 180ms so pressing slightly early fires on frame 1!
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
                f.action = if action == ACT_DODGE_L {
                    FighterAction::DodgeL
                } else {
                    FighterAction::DodgeR
                };
                f.duration = 0.30;
                f.timer = 0.30;
                f.stamina = (f.stamina + 5.0).min(f.max_stamina);
                self.pending_sfx |= SFX_DODGE;
            }
            ACT_PUNCH_L | ACT_PUNCH_R => {
                let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                f.buf_action = 0;
                f.buf_timer = 0.0;
                f.action = if action == ACT_PUNCH_L {
                    FighterAction::PunchL
                } else {
                    FighterAction::PunchR
                };
                f.duration = 0.18;
                f.timer = 0.18;
                f.hit_applied = false;
                f.stamina = (f.stamina - 6.0).max(0.0);
                self.pending_sfx |= SFX_WHOOSH;
            }
            ACT_SPECIAL => {
                if has_stars {
                    let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                    f.buf_action = 0;
                    f.buf_timer = 0.0;
                    f.stars -= 1;
                    f.action = FighterAction::Special;
                    f.duration = 0.36;
                    f.timer = 0.36;
                    f.hit_applied = false;
                    self.add_flash(0xffe88a, 0.38);
                    self.pending_sfx |= SFX_STAR;
                } else {
                    let pick = if cur_action == FighterAction::PunchL {
                        FighterAction::PunchR
                    } else if cur_action == FighterAction::PunchR {
                        FighterAction::PunchL
                    } else if self.rand_f32() > 0.5 {
                        FighterAction::PunchL
                    } else {
                        FighterAction::PunchR
                    };
                    let f = if is_p2 { &mut self.p2 } else { &mut self.p1 };
                    f.buf_action = 0;
                    f.buf_timer = 0.0;
                    f.action = pick;
                    f.duration = 0.18;
                    f.timer = 0.18;
                    f.hit_applied = false;
                    f.stamina = (f.stamina - 6.0).max(0.0);
                    self.pending_sfx |= SFX_WHOOSH;
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, raw_dt: f32) -> u32 {
        let dt = raw_dt.clamp(0.001, 0.05);
        self.pending_sfx = 0;
        self.pending_haptic = 0;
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

        if self.paused {
            return self.pending_sfx;
        }

        // Non-freezing hitstop: particles/flash/shake stay alive & input buffer stays warm!
        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt).max(0.0);
            if self.p1.buf_timer > 0.0 {
                self.p1.buf_timer = (self.p1.buf_timer - dt * 0.5).max(0.0);
            }
            if self.p2.buf_timer > 0.0 {
                self.p2.buf_timer = (self.p2.buf_timer - dt * 0.5).max(0.0);
            }
            return self.pending_sfx;
        }

        match self.state {
            GameState::Intro => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.state = GameState::Fight;
                }
            }
            GameState::RoundEnd => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.start_next_round();
                }
            }
            GameState::OppDown => {
                self.p2.timer += dt;
                self.ref_count_timer -= dt;
                if self.ref_count_timer <= 0.0 {
                    self.ref_count += 1;
                    self.ref_count_timer = 0.78;
                    if self.ref_count <= 10 {
                        self.pending_sfx |= SFX_COUNT;
                    }
                    if self.mode == MODE_ARCADE && self.ref_count == self.p2.will_rise_at {
                        let pct = if self.p2.knockdowns == 1 { 0.58 } else { 0.36 };
                        self.p2.hp = (self.p2.max_hp * pct).round();
                        self.p2.action = FighterAction::Idle;
                        self.p2.timer = 1.0;
                        self.state = GameState::Fight;
                        self.spawn_floater(128.0, 72.0, FLOAT_ROSE, 0, 0xffd447, 1);
                        self.pending_sfx |= SFX_CROWD;
                    } else if self.ref_count >= 10
                        || (self.p2.will_rise_at > 10 && self.ref_count >= 3)
                    {
                        self.pending_sfx |= SFX_BELL | SFX_WIN;
                        self.score += 2000 + (3u32.saturating_sub(self.round as u32)) * 500;
                        self.state = if self.mode == MODE_ARCADE && self.opp_index + 1 >= ROSTER.len()
                        {
                            GameState::Champion
                        } else {
                            GameState::WinBout
                        };
                        self.crowd_excite = 1.0;
                    }
                }
            }
            GameState::PlayerDown => {
                self.ref_count_timer -= dt;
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
                self.tick_fight(dt);
            }
            _ => {}
        }

        self.pending_sfx
    }

    fn tick_fight(&mut self, dt: f32) {
        self.round_time -= dt;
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

        // Update P1
        self.tick_player_fighter(false, dt);

        // Update P2 (Human in PvP, AI in Arcade)
        if self.p2.hit_flash > 0.0 {
            self.p2.hit_flash = (self.p2.hit_flash - dt).max(0.0);
        }
        if self.p1.hit_flash > 0.0 {
            self.p1.hit_flash = (self.p1.hit_flash - dt).max(0.0);
        }
        if self.mode == MODE_ARCADE {
            self.tick_ai(dt);
        } else {
            self.tick_player_fighter(true, dt);
        }
    }

    fn tick_player_fighter(&mut self, is_p2: bool, dt: f32) {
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
                f.stamina = (f.stamina + 34.0 * dt).min(f.max_stamina);
            } else if f.action == FighterAction::Idle {
                f.stamina = (f.stamina + 22.0 * dt).min(f.max_stamina);
            } else if f.action == FighterAction::Block {
                f.stamina = (f.stamina + 9.0 * dt).min(f.max_stamina);
            }

            match f.action {
                FighterAction::PunchL | FighterAction::PunchR | FighterAction::Special => {
                    f.timer -= dt;
                    let elapsed = f.duration - f.timer;
                    let hit_at = if f.action == FighterAction::Special {
                        0.13
                    } else {
                        0.055
                    };
                    if !f.hit_applied && elapsed >= hit_at {
                        f.hit_applied = true;
                        fire_punch = true;
                    }
                    if f.timer <= 0.0 {
                        f.action = if f.block_held {
                            FighterAction::Block
                        } else {
                            FighterAction::Idle
                        };
                    }
                }
                FighterAction::DodgeL | FighterAction::DodgeR | FighterAction::Hurt => {
                    f.timer -= dt;
                    if f.timer <= 0.0 {
                        f.action = if f.block_held {
                            FighterAction::Block
                        } else {
                            FighterAction::Idle
                        };
                    }
                }
                _ => {}
            }

            if f.buf_action != 0
                && (f.action == FighterAction::Idle
                    || f.action == FighterAction::Block
                    || (matches!(f.action, FighterAction::PunchL | FighterAction::PunchR)
                        && f.hit_applied
                        && (f.buf_action == ACT_DODGE_L
                            || f.buf_action == ACT_DODGE_R
                            || f.timer < 0.075)))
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

    fn resolve_pvp_punch(&mut self, attacker_is_p2: bool) {
        let atk_action = if attacker_is_p2 {
            self.p2.action
        } else {
            self.p1.action
        };
        let def_action = if attacker_is_p2 {
            self.p1.action
        } else {
            self.p2.action
        };
        let is_special = atk_action == FighterAction::Special;
        let side: i8 = if atk_action == FighterAction::PunchL { -1 } else { 1 };

        // Dodged?
        if !is_special && (def_action == FighterAction::DodgeL || def_action == FighterAction::DodgeR)
        {
            let d = if attacker_is_p2 { &mut self.p1 } else { &mut self.p2 };
            d.stamina = (d.stamina + 16.0).min(d.max_stamina);
            self.spawn_floater(128.0, if attacker_is_p2 { 114.0 } else { 70.0 }, FLOAT_DODGE, 0, 0x4ef08a, 1);
            return;
        }

        // Blocked?
        if !is_special && def_action == FighterAction::Block {
            let d = if attacker_is_p2 { &mut self.p1 } else { &mut self.p2 };
            d.hp = (d.hp - 2.0).max(1.0);
            d.stamina = (d.stamina - 11.0).max(0.0);
            let exhausted = d.stamina <= 0.0;
            if exhausted {
                d.exhaust_timer = 1.4;
            }
            self.pending_sfx |= SFX_BLOCK;
            self.add_shake(1.8, 0.07);
            self.spawn_floater(128.0, if attacker_is_p2 { 116.0 } else { 72.0 }, FLOAT_BLOCK, 0, 0x9ed8ff, 1);
            return;
        }

        // Counter while defender is winding up a punch!
        let is_counter = matches!(
            def_action,
            FighterAction::PunchL | FighterAction::PunchR | FighterAction::Special
        );
        let dmg = if is_special {
            34.0
        } else if is_counter {
            16.0
        } else {
            10.0
        };

        if is_counter && !is_special {
            let a = if attacker_is_p2 { &mut self.p2 } else { &mut self.p1 };
            a.stars = (a.stars + 1).min(3);
            self.pending_sfx |= SFX_STAR;
        }

        if attacker_is_p2 {
            self.apply_p1_damage(dmg, is_special || is_counter);
        } else {
            self.apply_opp_damage(dmg, side, is_special || is_counter, is_special);
        }
        if is_counter {
            self.spawn_floater(128.0, if attacker_is_p2 { 112.0 } else { 64.0 }, FLOAT_COUNTER, 0, 0xffd447, 1);
        }
    }

    fn resolve_player_punch_vs_ai(&mut self) {
        let is_special = self.p1.action == FighterAction::Special;
        let side: i8 = if self.p1.action == FighterAction::PunchL { -1 } else { 1 };
        let stun_dur = self.profile().stun_duration;
        let guard_ch = self.profile().guard_chance;

        if self.p2.action == FighterAction::Telegraph {
            let dmg = if is_special { 38.0 } else { 16.0 };
            if !is_special && self.p1.stars < 3 {
                self.p1.stars += 1;
                self.pending_sfx |= SFX_STAR;
            }
            self.apply_opp_damage(dmg, side, true, is_special);
            if self.p2.hp > 0.0 {
                self.p2.action = FighterAction::Stun;
                self.p2.timer = stun_dur + 0.25;
                self.p2.combo_left = 0;
            }
            self.last_combo = 1;
            self.score += if is_special { 600 } else { 250 };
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
            return;
        }

        if matches!(
            self.p2.action,
            FighterAction::Stun | FighterAction::Recover | FighterAction::Hit
        ) {
            self.last_combo = self.last_combo.saturating_add(1);
            let bonus = (self.last_combo / 2).min(4) as f32;
            let dmg = if is_special { 40.0 } else { 10.0 + bonus };
            self.apply_opp_damage(dmg, side, is_special, is_special);
            self.score += if is_special {
                700
            } else {
                120 + self.last_combo as u32 * 20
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
            }
            if self.p2.hp > 0.0 {
                if self.last_combo < 5 && !is_special {
                    self.p2.action = FighterAction::Stun;
                    self.p2.timer = self.p2.timer.max(0.45);
                } else if is_special {
                    self.p2.action = FighterAction::Stun;
                    self.p2.timer = 0.75;
                } else {
                    self.p2.action = FighterAction::Idle;
                    self.p2.timer = 0.65;
                    self.p2.guarding = true;
                    self.p2.guard_timer = 0.45;
                    self.last_combo = 0;
                }
            }
            return;
        }

        // Transparent visual guard! Only blocks when opponent actually has guard raised.
        let blocked = !is_special && self.p2.guarding;
        if blocked {
            self.p2.hp = (self.p2.hp - 2.0).max(1.0);
            self.p2.hit_flash = 0.08;
            self.p2.hit_side = side;
            self.p2.hit_jiggle = 0.45;
            self.p1.stamina = (self.p1.stamina - 8.0).max(0.0);
            self.add_shake(1.6, 0.06);
            self.pending_sfx |= SFX_BLOCK;
            self.spawn_particles(128.0 + side as f32 * 12.0, 82.0, 0xc8e4ff, 6, 55.0);
            self.spawn_floater(128.0 + side as f32 * 16.0, 70.0, FLOAT_BLOCK, 0, 0xb8d4ff, 1);
            if self.p1.stamina <= 0.0 {
                self.p1.exhaust_timer = 1.35;
                self.spawn_floater(128.0, 128.0, FLOAT_EXHAUST, 0, 0xff8fa3, 1);
            }
            return;
        }

        let dmg = if is_special { 34.0 } else { 9.0 };
        self.apply_opp_damage(dmg, side, is_special, is_special);
        self.score += if is_special { 500 } else { 90 };
        if self.p2.hp > 0.0 {
            self.p2.action = FighterAction::Hit;
            self.p2.timer = 0.22;
            // After taking a clean hit on idle, rival may raise guard cleanly (telegraphed!)
            if !is_special && self.rand_f32() < guard_ch {
                self.p2.guarding = true;
                self.p2.guard_timer = 0.68;
            }
        }
    }

    fn apply_opp_damage(&mut self, dmg: f32, side: i8, heavy: bool, is_special: bool) {
        self.p2.hp = (self.p2.hp - dmg).max(0.0);
        self.p2.hit_flash = if is_special { 0.20 } else { 0.12 };
        self.p2.hit_side = side;
        self.p2.hit_jiggle = if is_special { 1.0 } else if heavy { 0.78 } else { 0.45 };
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
        self.spawn_particles(
            128.0 + side as f32 * 10.0,
            74.0,
            if is_special { 0xffd447 } else { 0xfff4c2 },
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
        self.p2.knockdowns += 1;
        self.p2.round_kds += 1;
        self.p2.timer = 0.0;
        self.ref_count = 0;
        self.ref_count_timer = 0.9;
        self.last_combo = 0;
        self.hitstop = 0.12;
        self.add_shake(6.0, 0.35);
        self.add_flash(0xffffff, 0.75);
        self.pending_haptic = 3;
        self.score += 1000;
        self.crowd_excite = 1.0;
        self.pending_sfx |= SFX_HIT | SFX_CROWD;
        self.spawn_floater(128.0, 62.0, FLOAT_DOWN, 0, 0xffd447, 2);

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

    fn apply_p1_damage(&mut self, dmg: f32, heavy: bool) {
        self.p1.hp = (self.p1.hp - dmg).max(0.0);
        self.p1.action = FighterAction::Hurt;
        self.p1.timer = 0.26;
        self.p1.duration = 0.26;
        self.p1.hit_flash = 0.15;
        self.p1.hit_jiggle = if heavy { 1.0 } else { 0.7 };
        self.p1.stamina = (self.p1.stamina - 8.0).max(0.0);
        self.hitstop = if heavy { 0.055 } else { 0.032 };
        self.add_shake(if heavy { 6.2 } else { 4.2 }, 0.24);
        self.add_flash(0xff2c48, if heavy { 0.45 } else { 0.30 });
        self.pending_haptic = 3;
        self.pending_sfx |= SFX_HURT;
        self.spawn_particles(128.0, 132.0, 0xff4f64, 12, 85.0);
        self.last_combo = 0;

        if self.p1.hp <= 0.0 {
            self.state = GameState::PlayerDown;
            self.p1.action = FighterAction::Down;
            self.p1.knockdowns += 1;
            self.p1.round_kds += 1;
            self.ref_count = 0;
            self.ref_count_timer = 0.9;
            self.mash_progress = 0.0;
            self.pending_sfx |= SFX_LOSE;
            self.spawn_floater(128.0, 110.0, FLOAT_DOWN, 0, 0xff4f64, 2);
        }
    }

    fn tick_ai(&mut self, dt: f32) {
        if self.p2.guard_timer > 0.0 {
            self.p2.guard_timer -= dt;
            if self.p2.guard_timer <= 0.0 {
                self.p2.guarding = false;
            }
        }
        self.p2.timer -= dt;

        match self.p2.action {
            FighterAction::Idle => {
                if self.p2.timer <= 0.0 {
                    let r = self.rand_f32();
                    let t = if r < 0.18 {
                        AttackType::Upper
                    } else if r < 0.42 {
                        AttackType::HookL
                    } else if r < 0.66 {
                        AttackType::HookR
                    } else if r < 0.83 {
                        AttackType::JabL
                    } else {
                        AttackType::JabR
                    };
                    let prof = self.profile();
                    let dur = if t == AttackType::Upper {
                        prof.upper_telegraph
                    } else {
                        prof.telegraph_time
                    };
                    let dbl = prof.double_chance;
                    self.p2.attack_type = t;
                    self.p2.action = FighterAction::Telegraph;
                    self.p2.duration = dur;
                    self.p2.timer = dur;
                    self.p2.guarding = false;
                    self.pending_sfx |= SFX_TELEGRAPH;
                    if self.p2.combo_left == 0 && self.rand_f32() < dbl {
                        self.p2.combo_left = 1;
                    }
                }
            }
            FighterAction::Telegraph => {
                if self.p2.timer <= 0.0 {
                    let atk_spd = self.profile().attack_speed;
                    self.p2.action = FighterAction::Attack;
                    self.p2.duration = atk_spd;
                    self.p2.timer = atk_spd;
                    self.resolve_ai_attack();
                }
            }
            FighterAction::Attack => {
                if self.p2.timer <= 0.0 {
                    if self.p2.combo_left > 0 && self.state == GameState::Fight {
                        self.p2.combo_left -= 1;
                        self.p2.attack_type = match self.p2.attack_type {
                            AttackType::HookL | AttackType::JabL => AttackType::HookR,
                            _ => AttackType::HookL,
                        };
                        let dur = (self.profile().telegraph_time * 0.8).max(0.36);
                        self.p2.action = FighterAction::Telegraph;
                        self.p2.duration = dur;
                        self.p2.timer = dur;
                        self.pending_sfx |= SFX_TELEGRAPH;
                    } else {
                        let min_i = self.profile().idle_min;
                        let max_i = self.profile().idle_max;
                        let wait = min_i + self.rand_f32() * (max_i - min_i);
                        self.p2.action = FighterAction::Idle;
                        self.p2.timer = wait;
                    }
                }
            }
            FighterAction::Recover | FighterAction::Stun | FighterAction::Hit => {
                if self.p2.timer <= 0.0 {
                    let wait = 0.65 + self.rand_f32() * 0.55;
                    self.p2.action = FighterAction::Idle;
                    self.p2.timer = wait;
                    self.last_combo = 0;
                }
            }
            _ => {}
        }
    }

    fn resolve_ai_attack(&mut self) {
        let t = self.p2.attack_type;
        let dodged = (self.p1.action == FighterAction::DodgeL
            && matches!(t, AttackType::JabL | AttackType::JabR | AttackType::HookL | AttackType::Upper))
            || (self.p1.action == FighterAction::DodgeR
                && matches!(t, AttackType::JabL | AttackType::JabR | AttackType::HookR | AttackType::Upper));

        if dodged {
            self.score += 100;
            self.p1.stamina = (self.p1.stamina + 18.0).min(self.p1.max_stamina);
            self.spawn_floater(128.0, 114.0, FLOAT_DODGE, 0, 0x4ef08a, 1);
            self.p2.action = FighterAction::Recover;
            self.p2.timer = self.profile().stun_duration;
            self.crowd_excite = (self.crowd_excite + 0.25).min(1.0);
            return;
        }

        let is_upper = t == AttackType::Upper;
        let raw_dmg = if is_upper {
            self.profile().upper_damage
        } else {
            self.profile().damage
        };

        if self.p1.action == FighterAction::Block && self.p1.exhaust_timer <= 0.0 {
            let chip = if is_upper { (raw_dmg * 0.4).round() } else { 2.0 };
            self.p1.hp = (self.p1.hp - chip).max(1.0);
            self.p1.stamina = (self.p1.stamina - if is_upper { 24.0 } else { 12.0 }).max(0.0);
            self.add_shake(if is_upper { 3.5 } else { 2.0 }, 0.12);
            self.pending_sfx |= SFX_BLOCK;
            self.spawn_particles(128.0, 128.0, 0x9ed8ff, 6, 55.0);
            self.spawn_floater(
                128.0,
                116.0,
                if is_upper { FLOAT_HEAVY } else { FLOAT_BLOCK },
                0,
                0x9ed8ff,
                1,
            );
            if self.p1.stamina <= 0.0 {
                self.p1.exhaust_timer = 1.6;
                self.spawn_floater(128.0, 130.0, FLOAT_EXHAUST, 0, 0xff8fa3, 1);
            }
            return;
        }

        self.apply_p1_damage(raw_dmg, is_upper);
    }

    /// Compact 28-byte binary snapshot for low-bandwidth multiplayer sync.
    pub fn pack_snapshot(&self) -> [u8; 28] {
        let mut b = [0u8; 28];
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
            | if self.p1.exhaust_timer > 0.0 { 4 } else { 0 };
        b[27] = self.mode;
        b
    }

    pub fn apply_snapshot(&mut self, b: &[u8]) {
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
        self.p2.attack_type = match b[24] {
            1 => AttackType::JabR,
            2 => AttackType::HookL,
            3 => AttackType::HookR,
            4 => AttackType::Upper,
            _ => AttackType::JabL,
        };
        self.mash_progress = b[25] as f32;
        self.p2.hit_flash = if (b[26] & 1) != 0 { 0.1 } else { 0.0 };
        self.p1.hit_flash = if (b[26] & 2) != 0 { 0.1 } else { 0.0 };
        self.p1.exhaust_timer = if (b[26] & 4) != 0 { 0.5 } else { 0.0 };
        self.mode = b[27];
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
        // Skip intro
        for _ in 0..80 {
            g.tick(0.03);
        }
        assert_eq!(g.state, GameState::Fight);

        // Force opponent telegraph
        g.p2.action = FighterAction::Telegraph;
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
    fn snapshot_roundtrip_preserves_state() {
        let mut g = Game::new();
        g.setup_bout(1, true);
        g.state = GameState::Fight;
        g.p1.hp = 77.0;
        g.p1.stars = 2;
        g.p2.hp = 42.0;
        g.score = 1337;
        let snap = g.pack_snapshot();

        let mut g2 = Game::new();
        g2.apply_snapshot(&snap);
        assert_eq!(g2.state, GameState::Fight);
        assert_eq!(g2.p1.hp as u32, 77);
        assert_eq!(g2.p1.stars, 2);
        assert_eq!(g2.p2.hp as u32, 42);
        assert_eq!(g2.score, 1337);
        assert_eq!(g2.opp_index, 1);
    }

    #[test]
    fn pvp_local_allows_both_players() {
        let mut g = Game::new();
        g.set_mode(MODE_LOCAL_2P, 0);
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        g.input(1, ACT_PUNCH_R, true);
        for _ in 0..10 {
            g.tick(0.025);
        }
        assert!(g.p1.hp < g.p1.max_hp);
    }

    #[test]
    fn input_buffer_and_dodge_cancel_work() {
        let mut g = Game::new();
        g.setup_bout(0, true);
        g.state = GameState::Fight;
        // Throw punch L
        g.input(0, ACT_PUNCH_L, true);
        assert_eq!(g.p1.action, FighterAction::PunchL);
        // Buffer dodge L before punch hits (early input!)
        g.input(0, ACT_DODGE_L, true);
        assert_eq!(g.p1.buf_action, ACT_DODGE_L);
        // Advance past hit frame (0.055s) -> punch hits AND dodge fires smoothly!
        for _ in 0..4 {
            g.tick(0.02);
        }
        assert!(g.p2.hp < g.p2.max_hp);
        assert_eq!(g.p1.action, FighterAction::DodgeL);
    }
}

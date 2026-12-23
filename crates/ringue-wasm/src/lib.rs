mod font;
mod render;

use core::cell::UnsafeCell;
use font::{H, W};
use render::{render_game, Framebuffer};
use ringue_core::{Game, SNAP_LEN};

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}

static GAME: SyncCell<Option<Game>> = SyncCell(UnsafeCell::new(None));
static FB: SyncCell<Framebuffer> = SyncCell(UnsafeCell::new(Framebuffer::new()));
static SNAP: SyncCell<[u8; SNAP_LEN]> = SyncCell(UnsafeCell::new([0; SNAP_LEN]));
static VIEWER_ROLE: SyncCell<u8> = SyncCell(UnsafeCell::new(0)); // 0 = P1/Arcade/Spec, 1 = P2

#[inline]
unsafe fn game_mut() -> &'static mut Game {
    let slot = &mut *GAME.0.get();
    if slot.is_none() {
        *slot = Some(Game::new());
    }
    slot.as_mut().unwrap_unchecked()
}

#[no_mangle]
pub extern "C" fn fb_ptr() -> *const u8 {
    unsafe { (*FB.0.get()).data.as_ptr() }
}

#[no_mangle]
pub extern "C" fn fb_width() -> u32 {
    W as u32
}

#[no_mangle]
pub extern "C" fn fb_height() -> u32 {
    H as u32
}

#[no_mangle]
pub extern "C" fn game_init() {
    unsafe {
        *GAME.0.get() = Some(Game::new());
        *VIEWER_ROLE.0.get() = 0;
    }
}

#[no_mangle]
pub extern "C" fn game_set_viewer(role: u32) {
    unsafe {
        *VIEWER_ROLE.0.get() = if role == 1 { 1 } else { 0 };
    }
}

#[no_mangle]
pub extern "C" fn game_set_mode(mode: u32, opp_idx: u32) {
    unsafe {
        game_mut().set_mode(mode as u8, opp_idx as usize);
        if mode != 2 {
            *VIEWER_ROLE.0.get() = 0;
        }
    }
}

#[no_mangle]
pub extern "C" fn game_select_opp(opp_idx: u32) {
    unsafe {
        let g = game_mut();
        let len = ringue_core::ROSTER.len();
        g.opp_index = (opp_idx as usize) % len;
        g.p2 = ringue_core::Fighter::new(g.profile().max_hp);
    }
}

#[no_mangle]
pub extern "C" fn game_start() {
    unsafe {
        let g = game_mut();
        let opp = g.opp_index;
        g.setup_bout(opp, true);
    }
}

#[no_mangle]
pub extern "C" fn game_start_opp(opp_idx: u32) {
    unsafe {
        game_mut().setup_bout(opp_idx as usize, true);
    }
}

#[no_mangle]
pub extern "C" fn game_pause_toggle() {
    unsafe {
        game_mut().toggle_pause();
    }
}

#[no_mangle]
pub extern "C" fn game_input(player_idx: u32, action: u32, down: u32) {
    unsafe {
        game_mut().input(player_idx as u8, action, down != 0);
    }
}

#[no_mangle]
pub extern "C" fn game_emote(code: u32) {
    unsafe {
        game_mut().trigger_emote(code as u8);
    }
}

#[no_mangle]
pub extern "C" fn game_tick(dt_ms: f32) -> u32 {
    unsafe { game_mut().tick(dt_ms / 1000.0) }
}

#[no_mangle]
pub extern "C" fn game_tick_fx(dt_ms: f32) {
    unsafe { game_mut().tick_fx_only(dt_ms / 1000.0) }
}

#[no_mangle]
pub extern "C" fn game_haptic() -> u32 {
    unsafe { game_mut().pending_haptic as u32 }
}

#[no_mangle]
pub extern "C" fn game_state() -> u32 {
    unsafe { game_mut().state as u32 }
}

#[no_mangle]
pub extern "C" fn game_state_timer() -> f32 {
    unsafe { game_mut().state_timer }
}

#[no_mangle]
pub extern "C" fn game_paused() -> u32 {
    unsafe { game_mut().paused as u32 }
}

#[no_mangle]
pub extern "C" fn game_mode() -> u32 {
    unsafe { game_mut().mode as u32 }
}

#[no_mangle]
pub extern "C" fn game_opp_index() -> u32 {
    unsafe { game_mut().opp_index as u32 }
}

#[no_mangle]
pub extern "C" fn game_round() -> u32 {
    unsafe { game_mut().round as u32 }
}

#[no_mangle]
pub extern "C" fn game_max_rounds() -> u32 {
    unsafe { game_mut().max_rounds as u32 }
}

#[no_mangle]
pub extern "C" fn game_round_time() -> f32 {
    unsafe { game_mut().round_time }
}

#[no_mangle]
pub extern "C" fn game_score() -> u32 {
    unsafe { game_mut().score }
}

#[no_mangle]
pub extern "C" fn game_combo() -> u32 {
    unsafe { game_mut().last_combo as u32 }
}

#[no_mangle]
pub extern "C" fn game_stars() -> u32 {
    unsafe {
        if *VIEWER_ROLE.0.get() == 1 {
            game_mut().p2.stars as u32
        } else {
            game_mut().p1.stars as u32
        }
    }
}

#[no_mangle]
pub extern "C" fn game_p1_stars() -> u32 {
    unsafe { game_mut().p1.stars as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_stars() -> u32 {
    unsafe { game_mut().p2.stars as u32 }
}

#[no_mangle]
pub extern "C" fn game_ref_count() -> u32 {
    unsafe { game_mut().ref_count as u32 }
}

#[no_mangle]
pub extern "C" fn game_mash() -> f32 {
    unsafe { game_mut().mash_progress }
}

#[no_mangle]
pub extern "C" fn game_p1_hp() -> f32 {
    unsafe { game_mut().p1.hp }
}

#[no_mangle]
pub extern "C" fn game_p1_max_hp() -> f32 {
    unsafe { game_mut().p1.max_hp }
}

#[no_mangle]
pub extern "C" fn game_p1_stamina() -> f32 {
    unsafe { game_mut().p1.stamina }
}

#[no_mangle]
pub extern "C" fn game_p1_guard_zone() -> u32 {
    unsafe { game_mut().p1.guard_zone as u32 }
}

#[no_mangle]
pub extern "C" fn game_p1_guard_break() -> u32 {
    unsafe { game_mut().p1.guard_break as u32 }
}

#[no_mangle]
pub extern "C" fn game_p1_guard_hp() -> f32 {
    unsafe { game_mut().p1.guard_hp }
}

#[no_mangle]
pub extern "C" fn game_p1_fury() -> u32 {
    unsafe { game_mut().p1.fury as u32 }
}

#[no_mangle]
pub extern "C" fn game_p1_kds() -> u32 {
    unsafe { game_mut().p1.knockdowns as u32 }
}

#[no_mangle]
pub extern "C" fn game_p1_round_kds() -> u32 {
    unsafe { game_mut().p1.round_kds as u32 }
}

#[no_mangle]
pub extern "C" fn game_p1_exhaust() -> u32 {
    unsafe { (game_mut().p1.exhaust_timer > 0.0) as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_hp() -> f32 {
    unsafe { game_mut().p2.hp }
}

#[no_mangle]
pub extern "C" fn game_p2_max_hp() -> f32 {
    unsafe { game_mut().p2.max_hp }
}

#[no_mangle]
pub extern "C" fn game_p2_stamina() -> f32 {
    unsafe { game_mut().p2.stamina }
}

#[no_mangle]
pub extern "C" fn game_p2_kds() -> u32 {
    unsafe { game_mut().p2.knockdowns as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_round_kds() -> u32 {
    unsafe { game_mut().p2.round_kds as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_guarding() -> u32 {
    unsafe { game_mut().p2.guarding as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_guard_zone() -> u32 {
    unsafe { game_mut().p2.guard_zone as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_guard_break() -> u32 {
    unsafe { game_mut().p2.guard_break as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_guard_hp() -> f32 {
    unsafe { game_mut().p2.guard_hp }
}

#[no_mangle]
pub extern "C" fn game_p2_exhaust() -> u32 {
    unsafe { (game_mut().p2.exhaust_timer > 0.0) as u32 }
}

#[no_mangle]
pub extern "C" fn game_p2_fury() -> u32 {
    unsafe { game_mut().p2.fury as u32 }
}

#[no_mangle]
pub extern "C" fn game_slowmo() -> u32 {
    unsafe { (game_mut().slowmo_timer > 0.0) as u32 }
}

#[no_mangle]
pub extern "C" fn game_render_transparent(transparent_bg: u32) {
    unsafe {
        render_game(
            &mut *FB.0.get(),
            game_mut(),
            transparent_bg != 0,
            *VIEWER_ROLE.0.get() == 1,
        );
    }
}

#[no_mangle]
pub extern "C" fn game_render() {
    unsafe {
        render_game(
            &mut *FB.0.get(),
            game_mut(),
            true,
            *VIEWER_ROLE.0.get() == 1,
        );
    }
}

#[no_mangle]
pub extern "C" fn game_export_net_ptr() -> *const u8 {
    unsafe {
        let s = game_mut().pack_snapshot();
        *SNAP.0.get() = s;
        (*SNAP.0.get()).as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn game_export_net_len() -> u32 {
    SNAP_LEN as u32
}

#[no_mangle]
pub extern "C" fn game_apply_net(ptr: *const u8, len: u32) {
    if ptr.is_null() || len < 28 {
        return;
    }
    unsafe {
        let slice = core::slice::from_raw_parts(ptr, len as usize);
        let viewer_is_p2 = *VIEWER_ROLE.0.get() == 1;
        game_mut().apply_snapshot_for_viewer(slice, viewer_is_p2);
    }
}

#[no_mangle]
pub extern "C" fn game_net_buf_ptr() -> *mut u8 {
    unsafe { (*SNAP.0.get()).as_mut_ptr() }
}

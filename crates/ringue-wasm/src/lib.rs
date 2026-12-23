mod font;
mod render;

use core::cell::UnsafeCell;
use font::{H, W};
use render::{render_game, Framebuffer};
use ringue_core::Game;

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}

static GAME: SyncCell<Option<Game>> = SyncCell(UnsafeCell::new(None));
static FB: SyncCell<Framebuffer> = SyncCell(UnsafeCell::new(Framebuffer::new()));
static SNAP: SyncCell<[u8; 28]> = SyncCell(UnsafeCell::new([0; 28]));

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
    }
}

#[no_mangle]
pub extern "C" fn game_set_mode(mode: u32, opp_idx: u32) {
    unsafe {
        game_mut().set_mode(mode as u8, opp_idx as usize);
    }
}

#[no_mangle]
pub extern "C" fn game_start() {
    unsafe {
        game_mut().setup_bout(0, true);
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
pub extern "C" fn game_haptic() -> u32 {
    unsafe { game_mut().pending_haptic as u32 }
}

#[no_mangle]
pub extern "C" fn game_state() -> u32 {
    unsafe { game_mut().state as u32 }
}

#[no_mangle]
pub extern "C" fn game_stars() -> u32 {
    unsafe { game_mut().p1.stars as u32 }
}

#[no_mangle]
pub extern "C" fn game_ref_count() -> u32 {
    unsafe { game_mut().ref_count as u32 }
}

#[no_mangle]
pub extern "C" fn game_render() {
    unsafe {
        render_game(&mut *FB.0.get(), game_mut());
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
    28
}

#[no_mangle]
pub extern "C" fn game_apply_net(ptr: *const u8, len: u32) {
    if ptr.is_null() || len < 28 {
        return;
    }
    unsafe {
        let slice = core::slice::from_raw_parts(ptr, len as usize);
        game_mut().apply_snapshot(slice);
    }
}

#[no_mangle]
pub extern "C" fn game_net_buf_ptr() -> *mut u8 {
    unsafe { (*SNAP.0.get()).as_mut_ptr() }
}

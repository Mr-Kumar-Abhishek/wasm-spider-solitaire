#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use spider_core::{Pile, SpiderGame};

struct StateCell(UnsafeCell<SpiderGame>);

// SAFETY: WebAssembly execution is single-threaded.
unsafe impl Sync for StateCell {}

static STATE: StateCell = StateCell(UnsafeCell::new(SpiderGame {
    stock: Pile::new(),
    tableau: [
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
        Pile::new(),
    ],
    completed: 0,
    suits_mode: 1,
    score: 500,
    moves: 0,
    seed: 1,
}));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_state<R>(f: impl FnOnce(&mut SpiderGame) -> R) -> R {
    // SAFETY: Single-threaded WASM / synchronized unit test access.
    let state = unsafe { &mut *STATE.0.get() };
    f(state)
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_init(seed_lo: u32, seed_hi: u32, suits: u32) {
    let seed = u64::from(seed_lo) | (u64::from(seed_hi) << 32);
    with_state(|g| *g = SpiderGame::new(seed, suits as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_deal() -> u32 {
    with_state(|g| u32::from(g.deal_row()))
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_move(sc: u32, si: u32, dc: u32) -> u32 {
    with_state(|g| u32::from(g.move_run(sc as usize, si as usize, dc as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_stock_deals() -> u32 {
    with_state(|g| (g.stock.len() / 10) as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_tab_len(t: u32) -> u32 {
    with_state(|g| g.tableau.get(t as usize).map_or(0, |p| p.len() as u32))
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_tab_card(t: u32, i: u32) -> u32 {
    with_state(|g| {
        g.tableau
            .get(t as usize)
            .and_then(|p| p.get(i as usize))
            .map_or(0, |c| u32::from(c.pack()))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_completed() -> u32 {
    with_state(|g| u32::from(g.completed))
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_score() -> u32 {
    with_state(|g| g.score)
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_moves() -> u32 {
    with_state(|g| g.moves)
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_is_won() -> u32 {
    with_state(|g| u32::from(g.is_won()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn wasm_ffi_deals_and_tracks_stock_deals() {
        let _g = TEST_LOCK.lock().unwrap();
        sp_init(42, 0, 1);
        assert_eq!(sp_stock_deals(), 5);
        assert_eq!(sp_tab_len(0), 6);
        assert_eq!(sp_tab_len(4), 5);
        assert_eq!(sp_deal(), 1);
        assert_eq!(sp_stock_deals(), 4);
        assert_eq!(sp_tab_len(0), 7);
    }

    #[test]
    fn wasm_ffi_exposes_score_completed_and_win() {
        let _g = TEST_LOCK.lock().unwrap();
        sp_init(77, 0, 4);
        assert_eq!(sp_score(), 500);
        assert_eq!(sp_completed(), 0);
        assert_eq!(sp_is_won(), 0);
    }
}

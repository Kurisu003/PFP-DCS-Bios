#![allow(non_snake_case)]
#![allow(unused_parens)]

use hidapi::{ HidApi, HidDevice };
use std::collections::HashMap;
use std::io::{self, Write};

use std::sync::{LazyLock, Mutex, OnceLock, RwLock};
use std::time::Instant;
use std::{thread, time::Duration};

use crate::types::PFP_KEYCODES;

static PRESSED_BUTTONS: LazyLock<RwLock<[u8; 72]>> =
    LazyLock::new(|| RwLock::new([0; 72]));

const DEBOUNCE_MS: u64 = 2;

#[derive(Clone, Copy, Debug)]
struct PressInfo {
    down_since: Option<Instant>,
    reported: bool,
}

static BUTTON_STATE: OnceLock<Mutex<HashMap<usize, PressInfo>>> = OnceLock::new();
fn state_map() -> &'static Mutex<HashMap<usize, PressInfo>> {
    BUTTON_STATE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn format_inputs(input_raw: &[u8]) -> Vec<u8> {
    let raw_shortened: &[u8] = &input_raw[1..10];
    let mut out = Vec::with_capacity(raw_shortened.len() * 8);
    for &byte in raw_shortened {
        for bit in 0..8 {
            out.push(((byte >> bit) & 1) as u8);
        }
    }
    out
}

fn update_pressed_buttons(formatted_inputs: Vec<u8>) {
    let mut buttons = PRESSED_BUTTONS.write().expect("pressed_buttons poisoned");
    buttons.copy_from_slice(&formatted_inputs);
}

// returns the character of the button that is pressed
// if multiple buttons are pressed returns the one furthest up in list
// valid buttons are 0..9, A..Z, Space, /, .
pub fn get_button_pressed_char() -> String {
    let guard = PRESSED_BUTTONS.read().expect("pressed_buttons poisoned");
    let now = Instant::now();
    let mut smap = state_map().lock().expect("debounce state poisoned");

    // Helper: returns true exactly once per qualifying press (held >= DEBOUNCE_MS)
    let mut is_debounced_pressed = |idx: usize, pressed: bool| -> bool {
        let entry = smap.entry(idx).or_insert(PressInfo {
            down_since: None,
            reported: false,
        });

        match (pressed, entry.down_since) {
            // Rising edge: start timing
            (true, None) => {
                entry.down_since = Some(now);
                entry.reported = false;
                false
            }
            // Still held: check duration and report once
            (true, Some(since)) => {
                if !entry.reported && now.duration_since(since) >= Duration::from_millis(DEBOUNCE_MS) {
                    entry.reported = true;
                    true
                } else {
                    false
                }
            }
            // Released: reset state
            (false, _) => {
                entry.down_since = None;
                entry.reported = false;
                false
            }
        }
    };

    // numbers first: indices 28..=37 map to '0'..'9' (0-based by 28)
    for i in 28..=37 {
        if is_debounced_pressed(i, guard.get(i) == Some(&1)) {
            let ch = char::from_digit((i as u32) - 28, 10).unwrap();
            return ch.to_string();
        }
    }

    if is_debounced_pressed(38, guard.get(38) == Some(&1)) {
        return ".".to_string();
    }
    if is_debounced_pressed(39, guard.get(39) == Some(&1)) {
        return "0".to_string();
    }

    // letters: 41 -> 'A', ..., 66 -> 'Z'
    for i in 41usize..=66 {
        if is_debounced_pressed(i, guard.get(i) == Some(&1)) {
            let ch = (b'A' + (i as u8 - 41)) as char;
            return ch.to_string();
        }
    }

    if is_debounced_pressed(69, guard.get(69) == Some(&1)) {
        return "/".to_string();
    }

    String::new()
}

pub fn is_button_pressed(button: &str) -> bool{
    let guard = PRESSED_BUTTONS.read().expect("pressed_buttons poisoned");

    let index = match PFP_KEYCODES.get(button) {
        Some(&i) => i as usize,
        None => return false, // unknown button
    };
    return guard.get(index).copied().unwrap_or(0) == 1;
}

// copy sent to keep original reference in main
pub fn poll_nonblocking(dev: &HidDevice) -> hidapi::HidResult<()> {
    dev.set_blocking_mode(false)?; // switch to non-blocking
    let mut buf = [0u8; 64];
    loop {
        match dev.read(&mut buf) {
            Ok(n) if n > 0 => {
                let report = &buf[..n];
                // println!("{:?}",report);
                update_pressed_buttons(format_inputs(report));
            }
            Ok(_) => {
                // no data right now
                thread::sleep(Duration::from_millis(5));
            }
            Err(e) => {
                // handle I/O error (disconnect, etc.)
                eprintln!("hid read error: {e}");
                break;
            }
        }
    }
    Ok(())
}
//! The settings menu over the game: toggled with F10, driven by a pad's
//! d-pad or left stick, A and B and the shoulders, or by the keyboard's
//! arrows, Enter, Escape, Tab and the page keys (`crate::modules::gameinput`
//! gives the buttons held at each of its polls). While it is open, and
//! until everything is let go after it closes, the title is given no pad
//! or keyboard input. Drawn by `larp_gpu::overlay`.

mod fov;

use std::time::{Duration, Instant};

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};

use larp_game::settings::{Page, Target, When};
use larp_gpu::overlay::{self, Band, Panel, Row, Span, Tone};

use crate::modules::gameinput::mnk;
use crate::vehicle::AutoCenterMode;

use super::{Pick, QUEUED, State, file, save_choice, state};

/// The menu's actions, as bits of what is held.
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const CONFIRM: u32 = 0x10;
pub const BACK: u32 = 0x20;
pub const PREV_PAGE: u32 = 0x40;
pub const NEXT_PAGE: u32 = 0x80;
pub const TOGGLE: u32 = 0x100;
/// F7 switches the `first_person` option even when the menu is closed.
pub const FIRST_PERSON: u32 = 0x200;

const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
/// A direction held repeats after this, then this often.
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
/// 9yyv fork: window for the second Enter that confirms Restart Game.
const RESTART_CONFIRM_WINDOW: Duration = Duration::from_secs(3);

const COLUMNS: u16 = 142;
/// Options shown at once; the list scrolls past them.
const VISIBLE: usize = 14;
const LABEL_AT: u16 = 4;
const VALUE_AT: u16 = 70;
const WHEN_AT: u16 = 122;
/// Rows of the selected option's description.
const ABOUT_ROWS: usize = 2;
/// Rows of when its change takes effect.
const EFFECT_ROWS: usize = 2;

const PAGES: [Page; 2] = [Page::Picture, Page::Untested];
const CONTROLS_PAGE: usize = 2;
/// Absolut fork: the F7 quick menu's page (synthetic, like Controls):
/// a curated subset of existing options, opened with F7 when the
/// launcher enabled it (`LARP_ABSOLUT_MENU=1`). Not a `Page` of the
/// title's: its rows are chosen by key in [`on_page`].
const ABSOLUT_PAGE: usize = 3;
const PAGE_COUNT: usize = 4;

/// Absolut fork: the quick-menu rows, by settings key, in display order.
const ABSOLUT_KEYS: [&str; 8] = [
    "frame_rate",
    "upscaler",
    "upscaler_mode",
    "frame_generation",
    "frame_generator",
    "reflex",
    "frame_warp",
    "ray_reconstruction",
];

/// Absolut fork: the quick menu's categories (Oden-like shape), each a
/// subset of existing options by key. Only real options are listed.
const ABSOLUT_CATS: [(&str, &[&str]); 6] = [
    (
        "Performance",
        &[
            "frame_rate",
            "upscaler",
            "upscaler_mode",
            "frame_generation",
            "frame_generator",
            "reflex",
            "frame_warp",
            "ray_reconstruction",
        ],
    ),
    ("Player", &["first_person", "first_person_fov", "aim_vignette"]),
    (
        "World",
        &["crowd_density", "traffic_density", "texture_detail", "draw_scale"],
    ),
    (
        "Camera",
        &[
            "frame_warp_ahead",
            "frame_warp_reach",
            "motion_blur",
            "motion_blur_limit",
            "motion_blur_scale",
            "depth_of_field",
            "vignette",
        ],
    ),
    (
        "Picture",
        &[
            "upscaler_sharpening",
            "upscaler_sharpener",
            "taa",
            "gamma",
            "hdr",
            "dark_edges",
            "heat_haze",
        ],
    ),
    ("Display", &["display_mode", "sync_interval"]),
];

fn absolut_rows(s: &State, cat: usize) -> Vec<usize> {
    ABSOLUT_CATS
        .get(cat)
        .map(|(_, keys)| {
            keys.iter()
                .filter_map(|key| s.opts.iter().position(|o| o.def.key == *key))
                .collect()
        })
        .unwrap_or_default()
}

fn absolut_cycle(s: &mut State, rows: &[usize], at: usize, dir: i32) {
    let Some(&o) = rows.get(at) else {
        return;
    };
    let n = s.opts[o].def.choices.len();
    if n == 0 {
        return;
    }
    let cur = index(s.opts[o].wanted) as i32;
    let next = (cur + dir).rem_euclid((n + 1) as i32) as usize;
    change(s, o, pick(next));
}

/// Absolut fork: input while the quick menu is open (edge presses only;
/// `s.menu.held` was already updated by the caller).
fn absolut_input(s: &mut State, pressed: u32) {
    match s.menu.absolut_cat {
        None => {
            let last = ABSOLUT_CATS.len() - 1;
            if pressed & UP != 0 {
                s.menu.absolut_cat_cursor = s.menu.absolut_cat_cursor.saturating_sub(1);
            }
            if pressed & DOWN != 0 {
                s.menu.absolut_cat_cursor = (s.menu.absolut_cat_cursor + 1).min(last);
            }
            if pressed & CONFIRM != 0 {
                s.menu.absolut_cat = Some(s.menu.absolut_cat_cursor.min(last));
                s.menu.cursor[ABSOLUT_PAGE] = 0;
            } else if pressed & BACK != 0 {
                close(s);
            }
        }
        Some(cat) => {
            let rows = absolut_rows(s, cat);
            let cur = s.menu.cursor[ABSOLUT_PAGE].min(rows.len().saturating_sub(1));
            if pressed & BACK != 0 {
                s.menu.absolut_cat = None;
            } else if pressed & UP != 0 {
                s.menu.cursor[ABSOLUT_PAGE] = cur.saturating_sub(1);
            } else if pressed & DOWN != 0 {
                s.menu.cursor[ABSOLUT_PAGE] = (cur + 1).min(rows.len().saturating_sub(1));
            } else if pressed & (CONFIRM | RIGHT) != 0 {
                absolut_cycle(s, &rows, cur, 1);
            } else if pressed & LEFT != 0 {
                absolut_cycle(s, &rows, cur, -1);
            }
        }
    }
}

const AIM_SENS_STEPS: &[f32] = &[
    0.0004, 0.0006, 0.0008, 0.0010, 0.0012, 0.0015, 0.0018, 0.0022, 0.0026, 0.0030, 0.0040, 0.0050,
    0.0060,
];

const STICK_SENS_STEPS: &[f32] = &[0.045, 0.075, 0.100, 0.135, 0.175, 0.220, 0.280, 0.350];

#[derive(Clone, Copy, Debug)]
enum ControlRow {
    AimSensitivity,
    StickSensitivity,
    InvertY,
    SprintMode,
    KeyboardDriving,
    VehicleAutoCenter,
    NativeActions,
    WheelWeaponSwitch,
    PromptStyle,
    Bind(usize),
    ResetDefaults,
}

fn control_rows() -> Vec<ControlRow> {
    let mut rows = vec![
        ControlRow::AimSensitivity,
        ControlRow::StickSensitivity,
        ControlRow::InvertY,
        ControlRow::SprintMode,
        ControlRow::KeyboardDriving,
        ControlRow::VehicleAutoCenter,
        ControlRow::NativeActions,
        ControlRow::WheelWeaponSwitch,
        ControlRow::PromptStyle,
    ];
    for i in 0..mnk::CONTROLS.len() {
        rows.push(ControlRow::Bind(i));
    }
    rows.push(ControlRow::ResetDefaults);
    rows
}

fn nearest_idx(steps: &[f32], cur: f32) -> usize {
    steps
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (*a - cur).abs().total_cmp(&(*b - cur).abs()))
        .map_or(0, |(i, _)| i)
}

#[derive(Clone, Copy, Debug)]
struct Rebind {
    control_idx: usize,
    /// Wait for the Enter/A press that started rebinding to be released first.
    wait_release: bool,
}

#[derive(Default)]
pub(super) struct Menu {
    open: bool,
    page: usize,
    /// Per page: the option the cursor is on and the first one shown.
    cursor: [usize; PAGE_COUNT],
    top: [usize; PAGE_COUNT],
    /// While a value is being chosen: its index in the option's picks
    /// (0 the default on settings pages).
    edit: Option<usize>,
    /// Present only while the FOV row is visible in the Picture panel.
    slider: Option<fov::Slider>,
    /// While listening for a key or Mouse1..Mouse5 click to rebind.
    rebind: Option<Rebind>,
    /// Swallow keys until all keys are released after a rebind finishes.
    rebind_swallow: bool,
    /// What was held at the last poll.
    held: u32,
    /// The direction repeating and when it repeats next.
    repeat: Option<(u32, Instant)>,
    /// Closed, and the title gets nothing until all is let go.
    swallow: bool,
    /// A line for the next panel (status / feedback note).
    note: Option<String>,
    /// 9yyv fork: the cursor is on the synthetic Restart Game row above
    /// the options (it has no option index of its own).
    restart_cursor: bool,
    /// 9yyv fork: Restart Game was armed by Enter; a second Enter before
    /// this instant runs it. Any navigation or Back disarms it.
    restart_armed: Option<Instant>,
    /// 9yyv fork: keyboard focus is on the tab row (entered with Up
    /// past Restart Game, or Left/Right on the options); Left/Right
    /// move the indicator, Enter switches page, Esc/Down returns focus
    /// to the options. Mouse clicks on a tab switch too: while F10 is
    /// open the look releases capture (mnk's poll early-returns), so
    /// the cursor is free — proven by the FOV slider drag — and the
    /// click is taken only on a fresh press edge over a tab pill.
    tabs_focus: bool,
    tabs_cursor: usize,
    /// The left mouse button was held at the last poll (tab click edge).
    tab_mouse_held: bool,
    /// Absolut fork: quick-menu view: `None` = categories, `Some(i)` = items of category i.
    absolut_cat: Option<usize>,
    absolut_cat_cursor: usize,
}

/// The options of settings page `page`, by index into the state's: not one given
/// at the launch alone.
fn on_page(s: &State, page: usize) -> Vec<usize> {
    if page == ABSOLUT_PAGE {
        return ABSOLUT_KEYS
            .iter()
            .filter_map(|key| s.opts.iter().position(|o| o.def.key == *key))
            .collect();
    }
    (0..s.opts.len())
        .filter(|&i| {
            s.opts[i].def.page == PAGES[page]
                && !s.opts[i].def.at_launch()
                && !s.opts[i].def.ini_only()
        })
        .collect()
}

fn index(pick: Pick) -> usize {
    pick.map_or(0, |i| i + 1)
}

fn pick(index: usize) -> Pick {
    index.checked_sub(1)
}

/// Hide Native when the active profile, output or backend cannot use it.
/// Recheck on confirmation too, in case the backend changed while editing.
fn hidden(def: &larp_game::settings::Setting, index: usize) -> bool {
    matches!(def.target, Target::UpscalerScale)
        && pick(index).is_some_and(|i| def.choices[i].value == 1.0)
        && !larp_gpu::dlss::native_available()
}

/// The next choice from `from` by `step` (1 or `n - 1`) of `n`, past those
/// the menu leaves out.
fn step_choice(def: &larp_game::settings::Setting, from: usize, step: usize, n: usize) -> usize {
    let mut at = from;
    for _ in 0..n {
        at = (at + step) % n;
        if !hidden(def, at) {
            break;
        }
    }
    at
}

/// The menu's share of a poll of the input (without raw keyboard keys).
pub fn input(held: u32, anything: bool) -> bool {
    input_with_keys(held, anything, &[])
}

/// The menu's share of a poll of the input: `held` actions, `anything` pressed,
/// and `raw_vks` (currently held keyboard virtual keys for live key rebinding).
/// Returns true if the title is to get no input from this poll.
pub fn input_with_keys(held: u32, anything: bool, raw_vks: &[u8]) -> bool {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return false;
    };

    // While listening for a rebind, capture the next keyboard key or Mouse1..Mouse5 click.
    if s.menu.open
        && let Some(mut rb) = s.menu.rebind
    {
        if rb.wait_release {
            mnk::set_capturing_rebind(false);
            let _ = mnk::take_rebind_mouse_vk();
            if (held & CONFIRM) == 0 && raw_vks.is_empty() {
                rb.wait_release = false;
                s.menu.rebind = Some(rb);
                mnk::set_capturing_rebind(true);
            }
            s.menu.held = held;
            return true;
        }
        let is_modifier = |vk: u8| matches!(vk, 0x10..=0x12 | 0xA0..=0xA5);
        let key_vk = mnk::take_rebind_mouse_vk()
            .or_else(|| {
                raw_vks
                    .iter()
                    .copied()
                    .find(|&vk| vk != 0 && !is_modifier(vk))
            })
            .or_else(|| raw_vks.iter().copied().find(|&vk| vk != 0));
        if let Some(vk) = key_vk {
            mnk::set_capturing_rebind(false);
            if vk == 0x79
            /* VK_F10 */
            {
                close(s);
                s.menu.held = held;
                return true;
            }
            s.menu.rebind = None;
            s.menu.rebind_swallow = true;
            let meta = mnk::CONTROLS[rb.control_idx];
            if vk == 0x1B
            /* Esc */
            {
                s.menu.note = Some("Rebind cancelled.".to_owned());
            } else if vk == 0x2E
            /* Delete */
            {
                s.menu.note = Some(match mnk::set_binding(meta.key, None) {
                    Ok(path) => format!(
                        "Cleared {} (saved {}).",
                        meta.label,
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("bindings.ini")
                    ),
                    Err(e) => format!("Cleared {}, could not save ({e}).", meta.label),
                });
            } else {
                let name = mnk::vk_name(vk);
                s.menu.note = Some(match mnk::set_binding(meta.key, Some(vk)) {
                    Ok(path) => format!(
                        "Bound {} -> {name} ({}).",
                        meta.label,
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("bindings.ini")
                    ),
                    Err(e) => format!("Could not bind {} -> {name} ({e}).", meta.label),
                });
            }
            show(s);
        }
        s.menu.held = held;
        return true;
    }

    if s.menu.open && s.menu.rebind_swallow {
        let _ = mnk::take_rebind_mouse_vk();
        if raw_vks.is_empty() && held == 0 {
            s.menu.rebind_swallow = false;
        }
        s.menu.held = held;
        return true;
    }

    let pressed = held & !s.menu.held;
    s.menu.held = held;
    if s.menu.open && s.menu.page == ABSOLUT_PAGE {
        absolut_input(s, pressed);
        if s.menu.open {
            show(s);
        }
        return true;
    }
    if pressed & FIRST_PERSON != 0
        && let Some(o) = s
            .opts
            .iter()
            .position(|o| o.def.target == Target::FirstPerson)
    {
        change(s, o, Some(usize::from(!crate::firstperson::on())));
        if s.menu.open {
            show(s);
        }
    }
    if pressed & TOGGLE != 0 {
        if s.menu.open {
            close(s);
        } else {
            s.menu.open = true;
            s.menu.swallow = false;
            show(s);
        }
        return true;
    }
    if !s.menu.open {
        if s.menu.swallow && anything {
            return true;
        }
        s.menu.swallow = false;
        return false;
    }
    let now = Instant::now();
    let mut act = pressed;
    match s.menu.repeat {
        _ if pressed & DIRECTIONS != 0 => {
            let d = pressed & DIRECTIONS;
            s.menu.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
        }
        Some((d, _)) if held & d == 0 => s.menu.repeat = None,
        Some((d, at)) if now >= at => {
            act |= d;
            s.menu.repeat = Some((d, now + REPEAT_EVERY));
        }
        _ => {}
    }
    if act != 0 {
        if s.menu.tabs_focus {
            act_on_tabs(s, act);
        } else {
            act_on(s, act);
        }
        if s.menu.open {
            show(s);
        }
    } else if restart_expired(s) {
        // 9yyv fork: an arm that timed out with no input still refreshes
        // the panel so the confirm prompt disappears on its own.
        show(s);
    } else if tabs_mouse(s) {
        show(s);
    } else if fov::mouse(s) {
        show(s);
    }
    true
}

fn close(s: &mut State) {
    fov::cancel(s);
    s.menu.slider = None;
    mnk::set_capturing_rebind(false);
    s.menu.open = false;
    s.menu.edit = None;
    s.menu.rebind = None;
    s.menu.rebind_swallow = false;
    s.menu.repeat = None;
    s.menu.note = None;
    s.menu.restart_cursor = false;
    s.menu.restart_armed = None;
    s.menu.tabs_focus = false;
    s.menu.tab_mouse_held = false;
    s.menu.swallow = true;
    overlay::hide();
    overlay::hide_corner();
}

fn control_choice_count(row: ControlRow) -> usize {
    match row {
        ControlRow::AimSensitivity => AIM_SENS_STEPS.len(),
        ControlRow::StickSensitivity => STICK_SENS_STEPS.len(),
        ControlRow::InvertY
        | ControlRow::KeyboardDriving
        | ControlRow::NativeActions
        | ControlRow::WheelWeaponSwitch => 2,
        ControlRow::SprintMode => mnk::SprintMode::ALL.len(),
        ControlRow::VehicleAutoCenter => 3,
        ControlRow::PromptStyle => mnk::PromptMode::ALL.len(),
        ControlRow::Bind(_) | ControlRow::ResetDefaults => 0,
    }
}

fn control_current_idx(row: ControlRow) -> usize {
    match row {
        ControlRow::AimSensitivity => nearest_idx(AIM_SENS_STEPS, mnk::aim_sensitivity()),
        ControlRow::StickSensitivity => nearest_idx(STICK_SENS_STEPS, mnk::stick_sensitivity()),
        ControlRow::InvertY => usize::from(mnk::invert_y()),
        ControlRow::SprintMode => mnk::SprintMode::ALL
            .iter()
            .position(|&m| m == mnk::sprint_mode())
            .unwrap_or(0),
        ControlRow::KeyboardDriving => usize::from(mnk::keyboard_driving_setting()),
        ControlRow::VehicleAutoCenter => match mnk::vehicle_auto_center_mode() {
            AutoCenterMode::Off => 0,
            AutoCenterMode::Auto => 1,
            AutoCenterMode::On => 2,
        },
        ControlRow::NativeActions => usize::from(mnk::native_actions_enabled()),
        ControlRow::WheelWeaponSwitch => usize::from(mnk::wheel_weapon_switch_enabled()),
        ControlRow::PromptStyle => mnk::PromptMode::ALL
            .iter()
            .position(|&m| m == mnk::prompt_mode())
            .unwrap_or(0),
        ControlRow::Bind(_) | ControlRow::ResetDefaults => 0,
    }
}

fn control_choice_text(row: ControlRow, idx: usize) -> String {
    match row {
        ControlRow::AimSensitivity => {
            format!("{:.4}", AIM_SENS_STEPS[idx.min(AIM_SENS_STEPS.len() - 1)])
        }
        ControlRow::StickSensitivity => {
            format!(
                "{:.3}",
                STICK_SENS_STEPS[idx.min(STICK_SENS_STEPS.len() - 1)]
            )
        }
        ControlRow::InvertY
        | ControlRow::KeyboardDriving
        | ControlRow::NativeActions
        | ControlRow::WheelWeaponSwitch => if idx != 0 { "on" } else { "off" }.to_owned(),
        ControlRow::SprintMode => mnk::SprintMode::ALL
            .get(idx)
            .copied()
            .unwrap_or_default()
            .as_str()
            .to_owned(),
        ControlRow::VehicleAutoCenter => match idx {
            0 => "off",
            1 => "auto (1.5s)",
            _ => "on",
        }
        .to_owned(),
        ControlRow::PromptStyle => mnk::PromptMode::ALL
            .get(idx)
            .copied()
            .unwrap_or_default()
            .as_str()
            .to_owned(),
        ControlRow::Bind(_) | ControlRow::ResetDefaults => String::new(),
    }
}

fn apply_control_choice(s: &mut State, row: ControlRow, idx: usize) {
    let file_label = |p: &std::path::Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("bindings.ini")
            .to_owned()
    };
    let res = match row {
        ControlRow::AimSensitivity => {
            let v = AIM_SENS_STEPS[idx.min(AIM_SENS_STEPS.len() - 1)];
            mnk::set_aim_sensitivity(v)
                .map(|p| format!("AimSensitivity -> {v:.4} ({})", file_label(&p)))
        }
        ControlRow::StickSensitivity => {
            let v = STICK_SENS_STEPS[idx.min(STICK_SENS_STEPS.len() - 1)];
            mnk::set_stick_sensitivity(v)
                .map(|p| format!("Sensitivity -> {v:.3} ({})", file_label(&p)))
        }
        ControlRow::InvertY => {
            let on = idx != 0;
            mnk::set_invert_y(on).map(|p| {
                format!(
                    "InvertY -> {} ({})",
                    if on { "on" } else { "off" },
                    file_label(&p)
                )
            })
        }
        ControlRow::SprintMode => {
            let mode = mnk::SprintMode::ALL.get(idx).copied().unwrap_or_default();
            mnk::set_sprint_mode(mode)
                .map(|p| format!("SprintMode -> {} ({})", mode.as_str(), file_label(&p)))
        }
        ControlRow::KeyboardDriving => {
            let on = idx != 0;
            mnk::set_keyboard_driving(on).map(|p| {
                format!(
                    "KeyboardDriving -> {} ({})",
                    if on { "on" } else { "off" },
                    file_label(&p)
                )
            })
        }
        ControlRow::VehicleAutoCenter => {
            let mode = match idx {
                0 => AutoCenterMode::Off,
                1 => AutoCenterMode::Auto,
                _ => AutoCenterMode::On,
            };
            mnk::set_vehicle_auto_center_mode(mode).map(|p| {
                format!(
                    "VehicleAutoCenter -> {} ({})",
                    mode.as_str(),
                    file_label(&p)
                )
            })
        }
        ControlRow::NativeActions => {
            let on = idx != 0;
            mnk::set_native_actions_enabled(on).map(|p| {
                format!(
                    "NativeActions -> {} ({})",
                    if on { "on" } else { "off" },
                    file_label(&p)
                )
            })
        }
        ControlRow::WheelWeaponSwitch => {
            let on = idx != 0;
            mnk::set_wheel_weapon_switch_enabled(on).map(|p| {
                format!(
                    "WheelWeaponSwitch -> {} ({})",
                    if on { "on" } else { "off" },
                    file_label(&p)
                )
            })
        }
        ControlRow::PromptStyle => {
            let mode = mnk::PromptMode::ALL.get(idx).copied().unwrap_or_default();
            mnk::set_prompt_mode(mode).map(|p| {
                format!(
                    "Prompts -> {} (next start, {})",
                    mode.as_str(),
                    file_label(&p)
                )
            })
        }
        ControlRow::Bind(_) | ControlRow::ResetDefaults => return,
    };
    s.menu.note = Some(match res {
        Ok(msg) => msg,
        Err(e) => format!("Could not save bindings.ini ({e})."),
    });
}

fn act_on_controls(s: &mut State, act: u32) {
    let list = control_rows();
    let at = s.menu.cursor[CONTROLS_PAGE].min(list.len().saturating_sub(1));
    let Some(&row) = list.get(at) else { return };
    s.menu.note = None;
    // 9yyv fork: the Restart Game row lives on the settings pages only.
    s.menu.restart_armed = None;
    s.menu.restart_cursor = false;

    if let Some(e) = s.menu.edit {
        let n = control_choice_count(row).max(1);
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some((e + n - 1) % n);
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some((e + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            apply_control_choice(s, row, e);
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }

    if act & UP != 0 {
        if at == 0 {
            // 9yyv fork: Up past the first control focuses the tabs.
            s.menu.tabs_focus = true;
            s.menu.tabs_cursor = s.menu.page;
        } else {
            s.menu.cursor[CONTROLS_PAGE] = at - 1;
        }
    } else if act & DOWN != 0 {
        s.menu.cursor[CONTROLS_PAGE] = (at + 1) % list.len();
    } else if act & (LEFT | PREV_PAGE) != 0 {
        // 9yyv fork: Left/Right move the tab indicator (the page
        // itself switches on Enter in act_on_tabs, as in GimzzyLarp).
        s.menu.tabs_focus = true;
        s.menu.tabs_cursor = (s.menu.page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.tabs_focus = true;
        s.menu.tabs_cursor = (s.menu.page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        if !mnk::enabled() {
            s.menu.note = Some(
                "Mouse & Keyboard inactive (check Enabled=1 or bindings.ini syntax).".to_owned(),
            );
            return;
        }
        match row {
            ControlRow::Bind(i) => {
                s.menu.rebind = Some(Rebind {
                    control_idx: i,
                    wait_release: true,
                });
                return;
            }
            ControlRow::ResetDefaults => {
                s.menu.note = Some(match mnk::reset_defaults() {
                    Ok(p) => format!(
                        "Reset controls to defaults ({}).",
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("bindings.ini")
                    ),
                    Err(e) => format!("Could not reset bindings.ini ({e})."),
                });
            }
            _ => s.menu.edit = Some(control_current_idx(row)),
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }

    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

fn act_on(s: &mut State, act: u32) {
    let page = s.menu.page;
    if page == CONTROLS_PAGE {
        act_on_controls(s, act);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let Some(&o) = list.get(at) else { return };
    s.menu.note = None;
    // 9yyv fork: Restart Game sits above the options (restart_cursor).
    // Any act other than a lone Confirm on that row disarms a pending
    // restart; an expired arm is dropped first, so a late Confirm only
    // re-arms instead of restarting.
    if s.menu.restart_armed.is_some() && !(s.menu.restart_cursor && act != 0 && act & !CONFIRM == 0)
    {
        s.menu.restart_armed = None;
    }
    if s.menu
        .restart_armed
        .is_some_and(|until| Instant::now() >= until)
    {
        s.menu.restart_armed = None;
    }
    if let Some(e) = s.menu.edit {
        let def = s.opts[o].def;
        if def.target == Target::FirstPersonFov {
            fov::adjust(s, o, e, act);
            return;
        }
        let n = def.choices.len() + 1;
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some(step_choice(def, e, n - 1, n));
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some(step_choice(def, e, 1, n));
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            if !hidden(def, e) {
                change(s, o, pick(e));
            }
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }
    if act & UP != 0 {
        if s.menu.restart_cursor {
            // 9yyv fork: one more Up past Restart Game focuses the
            // side tab column (keyboard path; see act_on_tabs).
            s.menu.restart_cursor = false;
            s.menu.tabs_focus = true;
            s.menu.tabs_cursor = page;
        } else if at == 0 {
            s.menu.restart_cursor = true;
        } else {
            s.menu.cursor[page] = at - 1;
        }
    } else if act & DOWN != 0 {
        if s.menu.restart_cursor {
            s.menu.restart_cursor = false;
            s.menu.cursor[page] = 0;
        } else if at + 1 >= list.len() {
            s.menu.restart_cursor = true;
        } else {
            s.menu.cursor[page] = at + 1;
        }
    } else if act & (LEFT | PREV_PAGE) != 0 {
        // 9yyv fork: Left/Right move the tab indicator; Enter switches.
        s.menu.restart_cursor = false;
        s.menu.tabs_focus = true;
        s.menu.tabs_cursor = (page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.restart_cursor = false;
        s.menu.tabs_focus = true;
        s.menu.tabs_cursor = (page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        if s.menu.restart_cursor {
            // 9yyv fork: first Enter arms for RESTART_CONFIRM_WINDOW,
            // a second Enter within it restarts. execute_restart exits
            // this process on success and never returns then.
            if s.menu.restart_armed.take().is_some() {
                s.menu.note = Some("Restarting game...".to_owned());
                show(s);
                execute_restart(s);
            } else {
                s.menu.restart_armed = Some(Instant::now() + RESTART_CONFIRM_WINDOW);
                s.menu.note =
                    Some("Press Enter again within 3 seconds to restart the game.".to_owned());
            }
        } else {
            match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
                Some(var) => {
                    s.menu.note = Some(format!(
                        "Fixed by {var} in the environment: not changed here."
                    ))
                }
                None => {
                    let opt = &s.opts[o];
                    let current = index(opt.wanted);
                    // A saved Native may have come from a different profile.
                    // Open on the effective choice without overwriting the file.
                    s.menu.edit = Some(if hidden(opt.def, current) {
                        index(opt.def.choices.iter().position(|c| c.text == "quality"))
                    } else {
                        current
                    });
                }
            }
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }
    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

/// The file's value of option `o` becomes `to`: written to the file at
/// once, and given to the title at once or at the next start.
fn change(s: &mut State, o: usize, to: Pick) {
    let opt = &mut s.opts[o];
    if opt.wanted == to {
        return;
    }
    let (was, def) = (opt.text(opt.wanted), opt.def);
    let text = to.map_or("default", |i| def.choices[i].text);
    if let Err(e) = save_choice(&s.path, &mut s.file, def, text) {
        // The FOV slider previews before confirmation. All other choices
        // remain unapplied until the save succeeds, so retry stays possible.
        if def.target == Target::FirstPersonFov {
            super::ours(def.target, opt.written());
        }
        s.menu.note = Some("Could not save settings.ini. Check file access and try again.".into());
        tracing::warn!(path = %s.path.display(), %e, "settings: menu choice not saved");
        return;
    }
    opt.wanted = to;
    let saved = format!("written to {}", s.path.display());
    let when = match opt.when(s.live) {
        w @ (When::Now | When::Reset) if !def.target.in_block() => {
            opt.running = to;
            super::ours(def.target, to.map(|i| def.choices[i].value));
            if w == When::Now {
                "at once, by the layer"
            } else {
                "at the title's frame reset, which the layer asks for"
            }
            .to_owned()
        }
        w @ (When::Now | When::Reset) => {
            opt.queued = Some(to);
            QUEUED.store(true, std::sync::atomic::Ordering::Release);
            if w == When::Now {
                "at once"
            } else {
                "at once, by the title's frame reset"
            }
            .to_owned()
        }
        When::Start(why) => format!("at the next start ({why})"),
    };
    println!(
        "settings       menu: {} {} -> {}, {when}; {saved}",
        def.key,
        was,
        opt.text(to)
    );
}

/// 9yyv fork: whether an armed restart just timed out (and was disarmed).
fn restart_expired(s: &mut State) -> bool {
    if s.menu
        .restart_armed
        .is_some_and(|until| Instant::now() >= until)
    {
        s.menu.restart_armed = None;
        true
    } else {
        false
    }
}

/// The settings file's raw value for `key` (its last line), exactly as
/// written: the launcher's own choices (up to 6x) survive even where
/// this menu's choices stop at 4x.
fn raw_value(s: &State, key: &str) -> Option<String> {
    s.file
        .entries()
        .filter(|e| e.key == key)
        .last()
        .map(|e| e.value.to_owned())
}

/// Absolut fork: refresh OptiScaler.ini from the settings file's current
/// frame-generation choices (the silent installer's `--settings-only`,
/// as the launcher runs it on Play, when `absolut-silent.exe` sits beside
/// this engine), then re-launch this same engine with the same
/// arguments and environment and exit. The child inherits stdio, so a
/// launcher that spawned us keeps reading the restarted game's output.
/// Never returns on success; on failure the menu stays open with the
/// reason.
fn execute_restart(s: &mut State) {
    use std::io::Write as _;

    let exe = std::env::current_exe().unwrap_or_default();
    if exe.as_os_str().is_empty() {
        s.menu.note = Some("Restart failed: engine path unknown.".to_owned());
        show(s);
        return;
    }
    let sides = [
        ("--fg", "frame_generation"),
        ("--generator", "frame_generator"),
        ("--upscaler", "upscaler"),
    ];
    let mut shown: Vec<String> = Vec::new();
    if let Some(dir) = exe.parent() {
        // Absolut fork: the shipped silent installer name, with the
        // previous 9yyv name still honored for folders mid-migration.
        let silent = dir.join("absolut-silent.exe");
        let silent = if silent.is_file() {
            silent
        } else {
            dir.join("9yyv-silent.exe")
        };
        if silent.is_file() {
            let mut cmd = std::process::Command::new(&silent);
            cmd.arg("--silent-install-whiskey")
                .arg(&exe)
                .arg("--settings-only");
            for (flag, key) in sides {
                if let Some(v) = raw_value(s, key).filter(|v| !v.is_empty()) {
                    shown.push(format!("{key}={v}"));
                    cmd.arg(flag).arg(v);
                }
            }
            match cmd.output() {
                Ok(out) => {
                    println!(
                        "settings       menu: restart: Absolut settings-only exit={} ({})",
                        out.status,
                        shown.join(" ")
                    );
                    for line in String::from_utf8_lossy(&out.stdout).lines() {
                        println!("settings       menu: restart: Absolut: {line}");
                    }
                }
                Err(e) => {
                    println!(
                        "settings       menu: restart: could not run {} ({e}); restarting anyway",
                        silent.display()
                    );
                }
            }
        } else {
            println!(
                "settings       menu: restart: no absolut-silent.exe beside {}; skipping settings update",
                exe.display()
            );
        }
    }
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    match std::process::Command::new(&exe).args(&args).spawn() {
        Ok(child) => {
            println!(
                "settings       menu: restart: spawned pid={} args={args:?}; exiting",
                child.id()
            );
            let _ = std::io::stdout().flush();
            std::process::exit(0);
        }
        Err(e) => {
            tracing::warn!(%e, "settings: menu restart could not re-launch");
            s.menu.note = Some("Restart failed: could not re-launch the game.".to_owned());
            show(s);
        }
    }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("one line at least");
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines
}

fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
    Span {
        column,
        text: text.into(),
        tone,
    }
}

fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}

fn rule() -> Row {
    row(Band::Rule, Vec::new())
}

/// 9yyv fork: the Frame generation row applies only through Restart
/// Game, so its status column reads "restart" (same tone as the
/// Restart Game row) instead of the engine's live "now". Display only;
/// the apply path in `change` is unchanged.
fn when_for(opt: &super::Opt, live: bool) -> (&'static str, Tone) {
    if opt.def.target == Target::FrameGeneration {
        ("restart", Tone::Later)
    } else {
        when_text(opt.when(live))
    }
}

fn when_text(when: When) -> (&'static str, Tone) {
    match when {
        When::Now => ("now", Tone::Now),
        When::Reset => ("now, resets", Tone::Now),
        When::Start(_) => ("next start", Tone::Later),
    }
}

/// Absolut fork: the Gimzzy-style title row — ABSOLUT with the version at
/// the left, the Restart Game pill centred (same double-Enter action
/// as the old row; the raster fills it while focused/armed), Settings
/// quiet at the right. ASCII-only (the overlay font).
fn title_bar(s: &State) -> Row {
    let restart_text = match s.menu.restart_armed {
        Some(until) => {
            let secs = until.saturating_duration_since(Instant::now()).as_secs() + 1;
            format!("< PRESS AGAIN ({secs}s) >")
        }
        None => "Restart Game".to_owned(),
    };
    let restart_col = (COLUMNS / 2).saturating_sub(restart_text.chars().count() as u16 / 2);
    row(
        Band::Title {
            restart_focused: s.menu.restart_cursor,
            restart_armed: s.menu.restart_armed.is_some(),
        },
        vec![
            span(1, "ABSOLUT", Tone::Heading),
            span(9, format!("v{}", env!("CARGO_PKG_VERSION")), Tone::Dim),
            span(restart_col, restart_text, Tone::Value),
            span(COLUMNS - 9, "Settings", Tone::Dim),
        ],
    )
}

const TAB_NAMES: [&str; PAGE_COUNT] = ["Picture", "Untested", "Controls", "Absolut"];
/// The tabs' columns: a left-aligned group with wide spacing.
const TAB_COLS: [u16; PAGE_COUNT] = [4, 20, 36, 54];

/// Absolut fork: the page tabs as one horizontal pill row under the
/// title (GimzzyLarp shape): the active page is a filled blue pill
/// with black text, the keyboard-focused tab is raised, the rest
/// stay quiet on the panel black.
fn tabs_row(s: &State) -> Row {
    let focused = s
        .menu
        .tabs_focus
        .then_some(s.menu.tabs_cursor.min(PAGE_COUNT - 1));
    row(
        Band::TabRow {
            active: s.menu.page,
            focused,
        },
        (0..PAGE_COUNT)
            .map(|i| {
                let tone = if i == s.menu.page {
                    Tone::Rgb([255, 255, 255])
                } else if focused == Some(i) {
                    Tone::Heading
                } else {
                    Tone::Dim
                };
                span(TAB_COLS[i], TAB_NAMES[i], tone)
            })
            .collect(),
    )
}

/// 9yyv fork: input while the tab row has focus. Left/Right (and
/// shoulders/page keys) move the indicator, Enter switches to the
/// focused page and returns focus to the options, Esc/Down only
/// returns focus (a second Esc closes the menu as before).
fn act_on_tabs(s: &mut State, act: u32) {
    s.menu.restart_armed = None;
    s.menu.restart_cursor = false;
    s.menu.note = None;
    let cur = s.menu.tabs_cursor.min(PAGE_COUNT - 1);
    if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.tabs_cursor = (cur + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.tabs_cursor = (cur + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        s.menu.page = cur;
        s.menu.tabs_focus = false;
    } else if act & (BACK | DOWN) != 0 {
        s.menu.tabs_focus = false;
    }
}

/// 9yyv fork: a fresh left-button press on a tab pill switches page.
/// Only the press edge counts, and never while editing, rebinding or
/// hovering the keyboard tab focus, so it cannot fight the FOV slider
/// drag (which needs its own press on the slider row).
fn tabs_mouse(s: &mut State) -> bool {
    // SAFETY: read the held bit of the left button, never the press latch.
    let down = unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) } < 0;
    let was = std::mem::replace(&mut s.menu.tab_mouse_held, down);
    if !down || was || s.menu.tabs_focus || s.menu.edit.is_some() || s.menu.rebind.is_some() {
        return false;
    }
    let output = crate::settings::RUN_OUTPUT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .size;
    let Some(tab) = fov::cursor().and_then(|p| overlay::menu_tab_at(output, p)) else {
        return false;
    };
    s.menu.page = tab;
    s.menu.restart_cursor = false;
    s.menu.restart_armed = None;
    s.menu.note = None;
    true
}

fn control_row_view(r: ControlRow) -> (&'static str, String, &'static str, &'static str) {
    match r {
        ControlRow::AimSensitivity => (
            "Aim sensitivity",
            format!("{:.4}", mnk::aim_sensitivity()),
            "now",
            "1:1 native mouse sensitivity (rad/count). Hotkeys: [ / ] adjust live.",
        ),
        ControlRow::StickSensitivity => (
            "Stick sensitivity",
            format!("{:.3}", mnk::stick_sensitivity()),
            "now",
            "Mouse-to-right-stick speed (used on weapon wheel and Alt RightStickMouse).",
        ),
        ControlRow::InvertY => (
            "Invert Y",
            if mnk::invert_y() { "on" } else { "off" }.to_owned(),
            "now",
            "Invert vertical 1:1 mouse aiming.",
        ),
        ControlRow::SprintMode => (
            "Sprint mode",
            mnk::sprint_mode().as_str().to_owned(),
            "now",
            "Optional Auto-Sprint mode: tap (auto-tap A), holda (hold A), click/hold (LS for Standard FPS).",
        ),
        ControlRow::KeyboardDriving => (
            "Keyboard driving",
            if mnk::keyboard_driving_setting() {
                "on"
            } else {
                "off"
            }
            .to_owned(),
            "now",
            "W/S gas/brake or throttle, Shift/Ctrl lean or pitch, Space handbrake/boat jump, Q/E yaw, G gear. F5 toggles.",
        ),
        ControlRow::VehicleAutoCenter => (
            "Vehicle auto-center",
            match mnk::vehicle_auto_center_mode() {
                AutoCenterMode::Off => "off",
                AutoCenterMode::Auto => "auto (1.5s)",
                AutoCenterMode::On => "on",
            }
            .to_owned(),
            if crate::vehicle::auto_center_hook_active() {
                "now"
            } else {
                "next start"
            },
            "Vehicle follow camera: auto (1.5s mouse hold), off (never), or on (stock). F8 cycles live.",
        ),
        ControlRow::NativeActions => (
            "Native PC actions",
            if mnk::native_actions_enabled() {
                "on"
            } else {
                "off"
            }
            .to_owned(),
            "now",
            "Surgical GTA VI native controls: wheel weapon switch, H headlights, G quick-throw, X shoulder, Ctrl dive, RMB car aim.",
        ),
        ControlRow::WheelWeaponSwitch => (
            "Wheel weapon switch",
            if mnk::wheel_weapon_switch_enabled() {
                "on"
            } else {
                "off"
            }
            .to_owned(),
            "now",
            "Scroll wheel cycles weapons on foot and items inside Weapon Wheel (Map zoom and Menus unaffected).",
        ),
        ControlRow::PromptStyle => (
            "Button prompts",
            mnk::prompt_mode().as_str().to_owned(),
            "next start",
            "On-screen icon style: auto (PC key caps with bindings.ini), keys, xbox, or playstation.",
        ),
        ControlRow::Bind(i) => {
            let m = mnk::CONTROLS[i];
            (m.label, mnk::format_binding(m.key), "rebind", m.about)
        }
        ControlRow::ResetDefaults => (
            "Reset controls to defaults",
            "press Enter".to_owned(),
            "now",
            "Restore all default Mouse & Keyboard settings and bindings in bindings.ini.",
        ),
    }
}

fn show_controls(s: &State) {
    let list = control_rows();
    let at = s.menu.cursor[CONTROLS_PAGE].min(list.len().saturating_sub(1));
    let top = s.menu.top[CONTROLS_PAGE];
    let mut rows = Vec::new();
    rows.push(title_bar(s));
    rows.push(tabs_row(s));
    rows.push(row(
        Band::Plain,
        vec![
            span(
                1,
                "Live Mouse & Keyboard (set in-game Controls preset to Classic).",
                Tone::Dim,
            ),
            span(COLUMNS - 9, format!("{}/{}", at + 1, list.len()), Tone::Dim),
        ],
    ));
    rows.push(rule());

    for slot in 0..VISIBLE {
        let Some(&item) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let selected = !s.menu.tabs_focus && top + slot == at;
        let (label, value, when, _) = control_row_view(item);
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let when_tone = match when {
            "next start" => Tone::Later,
            "rebind" => Tone::Dim,
            _ => Tone::Now,
        };
        let mut spans = vec![span(LABEL_AT, label, label_tone)];
        if selected && s.menu.rebind.is_some() {
            spans.push(span(VALUE_AT, "[ Press key... ]", Tone::Later));
            spans.push(span(WHEN_AT, "listening", Tone::Later));
        } else if let Some(e) = s.menu.edit.filter(|_| selected) {
            spans.push(span(
                VALUE_AT,
                format!("< {} >", control_choice_text(item, e)),
                Tone::Value,
            ));
            spans.push(span(WHEN_AT, when, when_tone));
        } else {
            spans.push(span(VALUE_AT, value, Tone::Value));
            spans.push(span(WHEN_AT, when, when_tone));
        }
        rows.push(row(
            if selected {
                Band::Selected
            } else {
                Band::Plain
            },
            spans,
        ));
    }

    rows.push(rule());
    let about_text = list.get(at).map_or("", |&item| control_row_view(item).3);
    let mut about = wrap(about_text, (COLUMNS - 2) as usize);
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }

    let effect_text = if s.menu.rebind.is_some() {
        "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears.".to_owned()
    } else if let Some(ControlRow::Bind(i)) = list.get(at).copied() {
        format!(
            "Default: {}. Applies immediately and saves to bindings.ini.",
            mnk::CONTROLS[i].default_text
        )
    } else {
        "Applies immediately and saves to bindings.ini. Hotkeys: F5 on-foot, F6 cursor, F8 auto-center, [/] sens.".to_owned()
    };
    let mut effect = wrap(&effect_text, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(
            Band::Plain,
            vec![span(
                1,
                line,
                if s.menu.rebind.is_some() {
                    Tone::Later
                } else {
                    Tone::Now
                },
            )],
        ));
    }

    let status = s.menu.note.clone().unwrap_or_else(|| match mnk::bindings_path() {
        Some(p) => format!("File: {}", p.display()),
        None => "Inactive: Mouse & Keyboard disabled (LARP_MNK=0, Enabled=0, or invalid bindings.ini).".to_owned(),
    });
    let max_status = (COLUMNS - 2) as usize;
    let status = if status.chars().count() > max_status {
        let tail: String = status
            .chars()
            .rev()
            .take(max_status - 3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("...{tail}")
    } else {
        status
    };
    rows.push(row(Band::Plain, vec![span(1, status, Tone::Later)]));
    rows.push(rule());
    let hints = if s.menu.tabs_focus {
        "Left/Right tab   Enter switch   Esc back"
    } else if s.menu.rebind.is_some() {
        "Press key or Mouse1-5   Esc cancel   Delete clear"
    } else if s.menu.edit.is_some() {
        "Left/Right choose   A/Enter set   B/Esc cancel"
    } else {
        "Up/Down move  Left/Right tab  Enter edit/rebind  Esc close  F10 hide"
    };
    rows.push(row(Band::Plain, vec![span(1, hints, Tone::Dim)]));
    overlay::show(Panel {
        columns: COLUMNS,
        rows,
    });
}

/// Absolut fork: open the menu on the Absolut quick page (F7, from the
/// launcher's opt-in). Same input/apply machinery as F10's pages.
pub fn open_absolut() {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return;
    };
    s.menu.open = true;
    s.menu.page = ABSOLUT_PAGE;
    s.menu.tabs_focus = false;
    s.menu.restart_cursor = false;
    s.menu.restart_armed = None;
    s.menu.absolut_cat = None;
    s.menu.absolut_cat_cursor = 0;
    s.menu.cursor[ABSOLUT_PAGE] = 0;
    show(s);
}

/// Absolut fork: close the quick menu if it is the one showing (F7 while open).
pub fn close_absolut() {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return;
    };
    if s.menu.open && s.menu.page == ABSOLUT_PAGE {
        close(s);
    }
}

/// Absolut fork: the F7 quick panel — a narrow left-corner panel in our
/// black/blue identity (like the F9 corner panel's place), listing the
/// curated rows of [`ABSOLUT_KEYS`]. Input/apply reuse the F10 machinery.
fn show_absolut(s: &mut State) {
    const COLS: u16 = 46;
    let mut rows = Vec::new();
    rows.push(row(
        Band::Title {
            restart_focused: false,
            restart_armed: false,
        },
        vec![
            span(1, "ABSOLUT", Tone::Heading),
            span(9, format!("v{}", env!("CARGO_PKG_VERSION")), Tone::Dim),
            span(COLS - 9, "F7", Tone::Dim),
        ],
    ));
    match s.menu.absolut_cat {
        None => {
            rows.push(row(
                Band::Plain,
                vec![span(1, "Categories - Esc closes.", Tone::Dim)],
            ));
            rows.push(rule());
            for (i, (name, _)) in ABSOLUT_CATS.iter().enumerate() {
                let selected = i == s.menu.absolut_cat_cursor;
                let tone = if selected { Tone::Heading } else { Tone::Text };
                let mark = if selected { ">" } else { " " };
                rows.push(row(
                    if selected {
                        Band::Selected
                    } else {
                        Band::Plain
                    },
                    vec![span(1, format!("{mark} {name}"), tone)],
                ));
            }
            rows.push(rule());
            rows.push(row(
                Band::Plain,
                vec![span(1, "Up/Dn move  Enter open  Esc close  F7 hide", Tone::Dim)],
            ));
        }
        Some(cat) => {
            let list = absolut_rows(s, cat);
            let at = s.menu.cursor[ABSOLUT_PAGE].min(list.len().saturating_sub(1));
            let top = s.menu.top[ABSOLUT_PAGE];
            rows.push(row(
                Band::Plain,
                vec![span(1, ABSOLUT_CATS[cat].0, Tone::Heading)],
            ));
            rows.push(rule());
            for slot in 0..VISIBLE {
                let Some(&o) = list.get(top + slot) else {
                    rows.push(row(Band::Plain, Vec::new()));
                    continue;
                };
                let opt = &s.opts[o];
                let selected = !s.menu.restart_cursor && top + slot == at;
                let label_tone = if selected { Tone::Heading } else { Tone::Text };
                let mut spans = vec![span(1, opt.def.label, label_tone)];
                match &opt.env {
                    Some((text, _)) => {
                        spans.push(span(28, text.clone(), Tone::Fixed));
                    }
                    None => {
                        spans.push(span(28, opt.text(opt.wanted), Tone::Value));
                    }
                }
                rows.push(row(
                    if selected {
                        Band::Selected
                    } else {
                        Band::Plain
                    },
                    spans,
                ));
            }
            rows.push(rule());
            let selected = list.get(at).map(|&o| &s.opts[o]);
            let mut about = selected.map_or_else(Vec::new, |o| wrap(o.def.about, (COLS - 2) as usize));
            about.resize(ABOUT_ROWS, String::new());
            for line in about.into_iter().take(ABOUT_ROWS) {
                rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
            }
            rows.push(row(
                Band::Plain,
                vec![span(1, "Up/Dn move  Enter/L/R change  Esc back  F7 hide", Tone::Dim)],
            ));
        }
    }
    overlay::show_in_corner(Panel {
        columns: COLS,
        rows,
    });
}

/// The panel for the menu as it stands, shown from the next present.
fn show(s: &mut State) {
    let page = s.menu.page;
    let mut previous = s.menu.slider.take();
    if page == CONTROLS_PAGE {
        show_controls(s);
        return;
    }
    if page == ABSOLUT_PAGE {
        show_absolut(s);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let top = s.menu.top[page];
    let mut rows = Vec::new();
    rows.push(title_bar(s));
    rows.push(tabs_row(s));
    let about_page = match PAGES[page] {
        Page::Picture => "Read in the title's code.",
        Page::Untested => "Read by the title; their effect on this host is not known.",
    };
    rows.push(row(
        Band::Plain,
        vec![
            span(1, about_page, Tone::Dim),
            span(COLUMNS - 9, format!("{}/{}", at + 1, list.len()), Tone::Dim),
        ],
    ));
    rows.push(rule());
    for slot in 0..VISIBLE {
        let Some(&o) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let opt = &s.opts[o];
        let selected = !s.menu.restart_cursor && top + slot == at;
        if opt.def.target == Target::FirstPersonFov {
            let edit = s.menu.edit.filter(|_| selected);
            rows.push(fov::row(opt, selected, edit));
            if selected || s.menu.edit.is_none() {
                s.menu.slider = Some(
                    previous
                        .take()
                        .unwrap_or_else(|| fov::Slider::new(top + slot, o)),
                );
            }
            continue;
        }
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let mut spans = vec![span(LABEL_AT, opt.def.label, label_tone)];
        match (&opt.env, s.menu.edit.filter(|_| selected)) {
            (Some((text, _)), _) => {
                spans.push(span(VALUE_AT, text.clone(), Tone::Fixed));
                spans.push(span(WHEN_AT, "environment", Tone::Fixed));
            }
            (None, Some(e)) => {
                spans.push(span(
                    VALUE_AT,
                    format!("< {} >", opt.text(pick(e))),
                    Tone::Value,
                ));
                let (w, t) = when_for(opt, s.live);
                spans.push(span(WHEN_AT, w, t));
            }
            (None, None) => {
                spans.push(span(VALUE_AT, opt.text(opt.wanted), Tone::Value));
                let (w, t) = when_for(opt, s.live);
                spans.push(span(WHEN_AT, w, t));
            }
        }
        rows.push(row(
            if selected {
                Band::Selected
            } else {
                Band::Plain
            },
            spans,
        ));
    }
    rows.push(rule());
    let selected = list.get(at).map(|&o| &s.opts[o]);
    let mut about = if s.menu.restart_cursor {
        wrap(
            "Restart the game with the same arguments. Absolut frame-generation settings are updated first when absolut-silent.exe is beside absolut.exe.",
            (COLUMNS - 2) as usize,
        )
    } else if selected.is_some_and(|o| o.def.target == Target::FrameGeneration) {
        // 9yyv fork: say plainly how this row takes effect (manual, via
        // Restart Game; there is no auto-restart). ASCII hyphen only.
        wrap(
            "Applies after Restart Game - press Restart Game twice.",
            (COLUMNS - 2) as usize,
        )
    } else {
        selected.map_or_else(Vec::new, |o| wrap(o.def.about, (COLUMNS - 2) as usize))
    };
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }
    let (effect, effect_tone, state_line) = if s.menu.restart_cursor {
        (
            if s.menu.restart_armed.is_some() {
                "Press Enter again to restart. Any other key cancels.".to_owned()
            } else {
                "Enter arms the restart; Enter again within 3 seconds runs it. Esc cancels."
                    .to_owned()
            },
            Tone::Later,
            String::new(),
        )
    } else {
        match selected {
            Some(o) => match (&o.env, o.def.env) {
                (Some((text, _)), Some(var)) => (
                    format!(
                        "Fixed by {var}={text} in the environment; the file's value is not used."
                    ),
                    Tone::Fixed,
                    if o.def.target == Target::UpscalerScale {
                        super::ours_status(o.def.target)
                    } else {
                        String::new()
                    },
                ),
                _ => {
                    let when = o.when(s.live);
                    let tone = if matches!(when, When::Now | When::Reset) {
                        Tone::Now
                    } else {
                        Tone::Later
                    };
                    let running =
                        if o.wanted != o.running && !matches!(when, When::Now | When::Reset) {
                            format!("This run: {}.", o.text(o.running))
                        } else {
                            super::ours_status(o.def.target)
                        };
                    (file::when(when), tone, running)
                }
            },
            None => (String::new(), Tone::Dim, String::new()),
        }
    };
    let mut effect = wrap(&effect, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, effect_tone)]));
    }
    let line = s.menu.note.clone().unwrap_or(state_line);
    rows.push(row(Band::Plain, vec![span(1, line, Tone::Later)]));
    if s.menu.note.is_none()
        && !s.menu.restart_cursor
        && s.manager.is_none()
        && selected.is_some_and(|o| o.def.target.in_block())
    {
        let last = rows.len() - 1;
        rows[last] = row(
            Band::Plain,
            vec![span(
                1,
                "No hooks for this build: the title's settings are not changed.",
                Tone::Fixed,
            )],
        );
    }
    rows.push(rule());
    let hints = if s.menu.tabs_focus {
        "Left/Right tab   Enter switch   Esc back"
    } else if s.menu.edit.is_some()
        && selected.is_some_and(|o| o.def.target == Target::FirstPersonFov)
    {
        "Left/Right adjust   Down reset   A/Enter save   B/Esc cancel"
    } else if s.menu.edit.is_some() {
        "Left/Right choose   A/Enter set   B/Esc cancel"
    } else {
        "Up/Down move   Left/Right tabs   A/Enter change   B/Esc close   F10 hide"
    };
    rows.push(row(Band::Plain, vec![span(1, hints, Tone::Dim)]));
    overlay::show(Panel {
        columns: COLUMNS,
        rows,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflection_quality_waits_for_restart_in_both_directions() {
        use crate::settings::{BLOCK_SIZE, applying, load};
        use std::sync::atomic::Ordering;

        // load and applying touch process-wide settings shared with other tests.
        const CHILD: &str = "LARP_TEST_REFLECTION_RESTART";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    std::thread::current().name().unwrap(),
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed;"),
                "{stdout}{}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }

        let root = std::env::temp_dir().join(format!("larp-reflections-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "[untested]\nreflection_quality = default\n").unwrap();
        let apply = |title: i32| {
            let mut block = [0u8; BLOCK_SIZE];
            block[0x4c4..0x4c8].copy_from_slice(&title.to_le_bytes());
            // SAFETY: this test owns a complete, writable settings block.
            unsafe { applying(block.as_mut_ptr()) };
            i32::from_le_bytes(block[0x4c4..0x4c8].try_into().unwrap())
        };
        load(path.clone());
        assert_eq!(apply(0), 0);
        for (actions, saved, title, current, next) in [
            (&[LEFT][..], "ultra", 0, 0, 3),
            (&[RIGHT, RIGHT][..], "low", 1, 3, 0),
            (&[LEFT][..], "default", 1, 0, 1),
        ] {
            {
                let mut guard = state();
                let s = guard.as_mut().unwrap();
                s.live = true;
                s.menu.page = 1;
                let rows = on_page(s, 1);
                let row = rows
                    .iter()
                    .position(|&i| s.opts[i].def.key == "reflection_quality")
                    .unwrap();
                s.menu.cursor[1] = row;
                act_on(s, CONFIRM);
                for &action in actions {
                    act_on(s, action);
                }
                act_on(s, CONFIRM);
                let opt = &s.opts[rows[row]];
                assert_eq!(when_text(opt.when(s.live)).0, "next start");
                assert_ne!(opt.wanted, opt.running);
                assert_eq!(opt.queued, None);
                assert!(!QUEUED.load(Ordering::Acquire));
            }
            assert_eq!(apply(title), current);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                format!("[untested]\nreflection_quality = {saved}\n")
            );
            load(path.clone());
            assert_eq!(apply(1), next);
        }

        let mut guard = state();
        let s = guard.as_mut().unwrap();
        s.live = true;
        for (key, when) in [
            ("mirror_quality", When::Reset),
            ("particle_quality", When::Now),
        ] {
            let i = s.opts.iter().position(|o| o.def.key == key).unwrap();
            assert_eq!(s.opts[i].when(s.live), when);
            change(s, i, Some(1));
            assert_eq!(s.opts[i].queued, Some(Some(1)));
            assert!(QUEUED.swap(false, Ordering::AcqRel));
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    /// 9yyv fork: Restart Game arm/cancel/expiry, without ever pressing
    /// the second confirming Enter (that would re-launch and exit).
    #[test]
    fn restart_row_arms_cancels_and_expires() {
        use crate::settings::Opt;
        use larp_game::settings::SETTINGS;

        let def = SETTINGS.iter().find(|d| d.key == "frame_rate").unwrap();
        let text = "[picture]\nframe_rate = default\nframe_generation = 6x\nframe_generator = dlss\nupscaler = dlss\n";
        let mut s = State {
            path: std::env::temp_dir()
                .join(format!("larp-restart-menu-{}.ini", std::process::id())),
            file: file::File::parse(text),
            opts: vec![Opt {
                def,
                wanted: None,
                running: None,
                queued: None,
                title: None,
                env: None,
            }],
            menu: Menu {
                open: true,
                ..Menu::default()
            },
            manager: None,
            live: false,
            applied: false,
        };
        // Raw values pass through untouched (6x has no menu choice here).
        assert_eq!(raw_value(&s, "frame_generation").as_deref(), Some("6x"));
        assert_eq!(raw_value(&s, "upscaler").as_deref(), Some("dlss"));
        assert_eq!(raw_value(&s, "missing_key"), None);

        // Up from the first row lands on Restart Game; Enter arms it.
        act_on(&mut s, UP);
        assert!(s.menu.restart_cursor);
        act_on(&mut s, CONFIRM);
        assert!(s.menu.restart_armed.is_some());
        assert!(s.menu.note.as_deref().unwrap().contains("again"));
        // Any navigation cancels the arm.
        act_on(&mut s, DOWN);
        assert!(s.menu.restart_armed.is_none());
        assert!(!s.menu.restart_cursor);
        assert_eq!(s.menu.cursor[0], 0);
        // Re-arm, let it expire, and a late Enter only re-arms.
        act_on(&mut s, UP);
        act_on(&mut s, CONFIRM);
        assert!(s.menu.restart_armed.is_some());
        s.menu.restart_armed = Some(Instant::now());
        act_on(&mut s, CONFIRM);
        assert!(s.menu.restart_armed.is_some());
        // Expiry with no input disarms and reports.
        s.menu.restart_armed = Some(Instant::now());
        assert!(restart_expired(&mut s));
        assert!(s.menu.restart_armed.is_none());
        assert!(!restart_expired(&mut s));
        // Esc closes and clears both.
        act_on(&mut s, CONFIRM);
        assert!(s.menu.restart_armed.is_some());
        act_on(&mut s, BACK);
        assert!(!s.menu.open);
        assert!(s.menu.restart_armed.is_none());
        assert!(!s.menu.restart_cursor);
    }

    /// The screen effects' help texts carry their warnings: each is shown whole in the
    /// panel's rows for it, and each label fits before the value's column.
    #[test]
    fn the_screen_effects_help_fits_the_panel() {
        for key in [
            "depth_of_field",
            "vignette",
            "aim_vignette",
            "dark_edges",
            "heat_haze",
        ] {
            let def = larp_game::settings::SETTINGS
                .iter()
                .find(|s| s.key == key)
                .expect(key);
            let about = wrap(def.about, (COLUMNS - 2) as usize);
            assert!(about.len() <= ABOUT_ROWS, "{key}: {about:?}");
            assert!(def.about.starts_with("Experimental"), "{key}");
            assert!(
                def.label.chars().count() < usize::from(VALUE_AT - LABEL_AT),
                "{key}"
            );
        }
    }
}

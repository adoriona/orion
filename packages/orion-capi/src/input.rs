use orion_core::Action;

use crate::{OrionRuntime, OrionStatus, with};

pub const ORION_ACTION_UP: u32 = 0;
pub const ORION_ACTION_DOWN: u32 = 1;
pub const ORION_ACTION_LEFT: u32 = 2;
pub const ORION_ACTION_RIGHT: u32 = 3;
pub const ORION_ACTION_NEXT: u32 = 4;
pub const ORION_ACTION_PREVIOUS: u32 = 5;
pub const ORION_ACTION_ACTIVATE: u32 = 6;
pub const ORION_ACTION_CANCEL: u32 = 7;

const ACTIONS: &[(u32, Action)] = &[
    (ORION_ACTION_UP, Action::Up),
    (ORION_ACTION_DOWN, Action::Down),
    (ORION_ACTION_LEFT, Action::Left),
    (ORION_ACTION_RIGHT, Action::Right),
    (ORION_ACTION_NEXT, Action::Next),
    (ORION_ACTION_PREVIOUS, Action::Previous),
    (ORION_ACTION_ACTIVATE, Action::Activate),
    (ORION_ACTION_CANCEL, Action::Cancel),
];

/// Feeds one gamepad or keyboard action (`ORION_ACTION_*`): the arrows move focus to the nearest
/// focusable element in that direction, next/previous follow document order, activate clicks the
/// focused element and cancel sends a `cancel` event from it. The first action focuses the
/// `autofocus` element, or the first focusable one.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_action(runtime: *mut OrionRuntime, action: u32) -> OrionStatus {
    let Some(action) = ACTIONS
        .iter()
        .find(|(code, _)| *code == action)
        .map(|e| e.1)
    else {
        return OrionStatus::InvalidArgument;
    };
    unsafe {
        with(runtime, |r| {
            r.runtime.action(action).map_err(|e| e.to_string())
        })
    }
}

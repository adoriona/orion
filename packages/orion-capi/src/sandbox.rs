use orion_js::Permissions;

use crate::{OrionRuntime, OrionStatus};

const ALL_PERMISSIONS: u32 = u32::MAX;

/// The permissions the bundle asks for in its `orion.json` (`ORION_PERMISSION_*` bits). Show the
/// ones that need consent (`ORION_PERMISSION_COMMAND_GAMEPLAY`) to the player before granting them.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_requested_permissions(runtime: *const OrionRuntime) -> u32 {
    unsafe { runtime.as_ref() }.map_or(0, |r| r.requested.0)
}

/// The permissions the UI has now; a trusted (non-community) runtime has them all.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_granted_permissions(runtime: *const OrionRuntime) -> u32 {
    unsafe { runtime.as_ref() }.map_or(0, |r| {
        r.runtime.permissions().map_or(ALL_PERMISSIONS, |p| p.0)
    })
}

/// Sets what the UI may do, limited to what it requested; call it after the player accepts.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_grant_permissions(
    runtime: *mut OrionRuntime,
    granted: u32,
) -> OrionStatus {
    let Some(r) = (unsafe { runtime.as_mut() }) else {
        return OrionStatus::InvalidArgument;
    };
    let granted = Permissions(granted).intersect(r.requested);
    r.runtime.set_permissions(granted);
    OrionStatus::Ok
}

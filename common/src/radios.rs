//! Switching Windows radios (Windows.Devices.Radios), shared by the Quick Settings tiles and WinRust Settings.
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioState};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl};

const RADIO_MANAGEMENT: GUID = GUID::from_u128(0x581333f6_28db_41be_bc7a_ff201f12f3f6); // "Radio Management API"

/// What the airplane mode button of Windows itself uses. Not documented: every caller has a way to go on without it.
#[windows::core::interface("db3afbfb-08e6-46c6-aa70-bf9a34c30ab7")]
unsafe trait IRadioManager: IUnknown {
    fn is_supported(&self, state: *mut u32) -> HRESULT;
    fn instances(&self, list: *mut *mut std::ffi::c_void) -> HRESULT;
    fn state(&self, enabled: *mut i32, param: *mut i32, reason: *mut i32) -> HRESULT;
    fn set_state(&self, enabled: i32) -> HRESULT;
}

/// Waits for another process: not on a window's thread.
fn manager() -> Option<IRadioManager> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&RADIO_MANAGEMENT, None, CLSCTX_ALL).ok()
    }
}

/// Windows' airplane mode: a state of its own, not "every radio is off" (turning Wi-Fi off alone does not turn it on).
/// None: Windows does not say.
pub fn airplane() -> Option<bool> {
    let (mut enabled, mut param, mut reason) = (0, 0, 0);
    unsafe { manager()?.state(&mut enabled, &mut param, &mut reason) }.ok().ok()?;
    Some(enabled == 0)
}

/// Switches it as Windows does, which remembers what was on for the way back. False: Windows did not take it.
pub fn set_airplane(on: bool) -> bool {
    manager().is_some_and(|m| unsafe { m.set_state(!on as i32) }.is_ok())
}

/// Asks every radio to switch to `state`. Some(true): all of them allowed it; Some(false): at least one refused or failed;
/// None: there was no radio to ask. Every radio is asked even after a refusal, so airplane mode does not half-apply.
///
/// `SetStateAsync` answers Ok(DeniedByUser) and leaves the radio alone when Windows' "let apps control device radios" privacy
/// setting is off, so the status has to be read: a plain `is_ok()` would call that a switch (#933).
pub fn switch<'a>(radios: impl IntoIterator<Item = &'a Radio>, state: RadioState) -> Option<bool> {
    all_allowed(radios.into_iter().map(|r| r.SetStateAsync(state).and_then(|a| a.join())))
}

fn all_allowed(results: impl IntoIterator<Item = windows::core::Result<RadioAccessStatus>>) -> Option<bool> {
    results.into_iter().fold(None, |all, r| Some(all.unwrap_or(true) & r.is_ok_and(|s| s == RadioAccessStatus::Allowed)))
}

#[cfg(test)]
mod tests {
    use super::{RadioAccessStatus, airplane, all_allowed, set_airplane};

    #[test]
    #[ignore = "asks this PC's radio manager; sets the state it already has"]
    fn windows_tells_and_takes_its_airplane_mode() {
        let now = airplane().expect("the radio manager answers");
        println!("airplane mode: {now}");
        assert!(set_airplane(now));
        assert_eq!(airplane(), Some(now));
    }

    #[test]
    fn a_refused_radio_is_not_a_switch() {
        let ok = || Ok(RadioAccessStatus::Allowed);
        assert_eq!(all_allowed([]), None);
        assert_eq!(all_allowed([ok()]), Some(true));
        assert_eq!(all_allowed([ok(), ok()]), Some(true));
        // "let apps control device radios" off: the call succeeds, the radio does not move
        assert_eq!(all_allowed([Ok(RadioAccessStatus::DeniedByUser)]), Some(false));
        assert_eq!(all_allowed([Ok(RadioAccessStatus::DeniedBySystem)]), Some(false));
        assert_eq!(all_allowed([Ok(RadioAccessStatus::Unspecified)]), Some(false));
        assert_eq!(all_allowed([ok(), Ok(RadioAccessStatus::DeniedByUser)]), Some(false));
        assert_eq!(all_allowed([Err(windows::core::Error::empty())]), Some(false));
        // every radio is still asked, so one refusal does not stop the rest
        let mut asked = 0;
        assert_eq!(all_allowed([Ok(RadioAccessStatus::DeniedByUser), ok()].into_iter().inspect(|_| asked += 1)), Some(false));
        assert_eq!(asked, 2);
    }
}

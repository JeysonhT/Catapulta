//! Opens files and apps through the Windows desktop shell (Explorer).
//!
//! The desktop shell starts the process, so it gets the shell's own token and
//! process policies. This matters when Catapulta itself runs with
//! RedirectionGuard enforced (for example, right after the MSI installer's
//! "Launch" checkbox): child processes would inherit it and then fail to
//! follow pnpm junctions (ERROR_UNTRUSTED_MOUNT_POINT, reported by Node as
//! "unknown error" reading node_modules files).

use windows::core::{BSTR, Interface};
use windows::Win32::Foundation::S_FALSE;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_LOCAL_SERVER,
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    IShellDispatch2, IShellFolderViewDual, IShellWindows, IWebBrowserApp, ShellWindows,
    SWC_DESKTOP, SWFO_NEEDDISPATCH,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

struct CoUninitGuard(bool);

impl Drop for CoUninitGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// Opens `path` (an .exe, .lnk or any file) with the user's default handler,
/// the same way a double click in Explorer does.
pub fn launch(path: &str) -> Result<(), String> {
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    if !hr.is_ok() && hr != S_FALSE {
        return Err(format!("CoInitializeEx failed: {hr:?}"));
    }
    let _co_guard = CoUninitGuard(true);

    let shell_windows: IShellWindows =
        unsafe { CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER) }
            .map_err(|e| format!("CoCreateInstance(ShellWindows) failed: {e}"))?;

    let location = VARIANT::from(0i32);
    let empty = VARIANT::default();
    let mut hwnd = 0i32;
    let desktop = unsafe {
        shell_windows.FindWindowSW(
            &location as *const _,
            &empty as *const _,
            SWC_DESKTOP,
            &mut hwnd,
            SWFO_NEEDDISPATCH,
        )
    }
    .map_err(|e| format!("FindWindowSW(SWC_DESKTOP) failed: {e}"))?;

    let browser: IWebBrowserApp = desktop
        .cast()
        .map_err(|e| format!("cast to IWebBrowserApp failed: {e}"))?;
    let document = unsafe { browser.Document() }
        .map_err(|e| format!("IWebBrowserApp::Document failed: {e}"))?;
    let view: IShellFolderViewDual = document
        .cast()
        .map_err(|e| format!("cast to IShellFolderViewDual failed: {e}"))?;
    let app = unsafe { view.Application() }
        .map_err(|e| format!("IShellFolderViewDual::Application failed: {e}"))?;
    let dispatch: IShellDispatch2 = app
        .cast()
        .map_err(|e| format!("cast to IShellDispatch2 failed: {e}"))?;

    let file = BSTR::from(path);
    let args = VARIANT::from(BSTR::from(""));
    let dir = VARIANT::from(BSTR::from(""));
    let op = VARIANT::from(BSTR::from("open"));
    let show = VARIANT::from(SW_SHOWNORMAL.0);

    unsafe { dispatch.ShellExecute(&file, &args, &dir, &op, &show) }
        .map_err(|e| format!("IShellDispatch2::ShellExecute failed: {e}"))?;

    Ok(())
}

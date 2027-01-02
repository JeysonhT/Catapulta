//! Opens files and apps through the Windows desktop shell (Explorer).
//!
//! The desktop shell starts the process, so it gets the shell's own token and
//! process policies. This matters when Catapulta itself runs with
//! RedirectionGuard enforced (for example, right after the MSI installer's
//! "Launch" checkbox): child processes would inherit it and then fail to
//! follow pnpm junctions (ERROR_UNTRUSTED_MOUNT_POINT, reported by Node as
//! "unknown error" reading node_modules files).
//!
//! Microsoft Store (MSIX) apps are also handled here. Windows does not put a
//! shortcut for them in the Start Menu Programs folders; they live in the
//! shell "AppsFolder" and are identified by an AppUserModelID (AUMID).

use std::mem::size_of;

use windows::core::{BSTR, HSTRING, Interface};
use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, SIZE};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
};
use windows::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
    CoInitializeEx, CoTaskMemFree, CoUninitialize, IBindCtx,
};
use windows::Win32::System::SystemServices::SFGAO_FOLDER;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    AO_NONE, ApplicationActivationManager, BHID_EnumItems, FOLDERID_AppsFolder,
    IApplicationActivationManager, IEnumShellItems, IShellDispatch2, IShellFolderViewDual,
    IShellItem, IShellItemImageFactory, IShellWindows, IWebBrowserApp, KF_FLAG_DEFAULT,
    SHCreateItemFromParsingName, SHGetKnownFolderItem, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SIGDN,
    SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::encode_png_data_url;
use crate::start_menu::StartMenuApp;

/// Prefix that identifies a shell AppsFolder app (a Store or packaged app).
const APPS_FOLDER_PREFIX: &str = "shell:AppsFolder\\";

struct CoUninitGuard(bool);

impl Drop for CoUninitGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}

/// Initializes COM as an STA on this thread. Calls CoUninitialize only when
/// this call actually initialized COM.
fn init_com() -> Result<CoUninitGuard, String> {
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    if hr.is_ok() {
        return Ok(CoUninitGuard(true));
    }
    // Another apartment model is already active on this thread: COM is usable.
    if hr == RPC_E_CHANGED_MODE {
        return Ok(CoUninitGuard(false));
    }
    Err(format!("CoInitializeEx failed: {hr:?}"))
}

/// Opens `path` (an .exe, .lnk or any file) with the user's default handler,
/// the same way a double click in Explorer does.
pub fn launch(path: &str) -> Result<(), String> {
    let _co_guard = init_com()?;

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

/// Returns the AppUserModelID when `path` identifies a shell AppsFolder app.
pub fn aumid_from_path(path: &str) -> Option<&str> {
    let trimmed = path.trim();
    let head = trimmed.get(..APPS_FOLDER_PREFIX.len())?;
    if !head.eq_ignore_ascii_case(APPS_FOLDER_PREFIX) {
        return None;
    }
    let aumid = trimmed[APPS_FOLDER_PREFIX.len()..].trim();
    if aumid.is_empty() { None } else { Some(aumid) }
}

/// Opens a Microsoft Store or packaged app by its AppUserModelID.
pub fn launch_app_id(aumid: &str) -> Result<(), String> {
    let _co_guard = init_com()?;

    let manager: IApplicationActivationManager = unsafe {
        CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
    }
    .map_err(|e| format!("CoCreateInstance(ApplicationActivationManager) failed: {e}"))?;

    let id = HSTRING::from(aumid);
    let arguments = HSTRING::from("");
    unsafe { manager.ActivateApplication(&id, &arguments, AO_NONE) }
        .map(|_| ())
        .map_err(|e| format!("No se pudo abrir {aumid}: {e}"))
}

/// Lists the apps in the shell AppsFolder: the Start menu "All apps" list.
/// This includes Store apps such as WhatsApp, which have no shortcut in the
/// Start Menu Programs folders.
pub fn apps_folder_apps() -> Vec<StartMenuApp> {
    let mut apps = Vec::new();
    let Ok(_co_guard) = init_com() else {
        return apps;
    };
    let folder: IShellItem =
        match unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) } {
            Ok(folder) => folder,
            Err(_) => return apps,
        };
    collect_folder(&folder, &mut apps, 0);
    apps
}

/// Walks an AppsFolder folder. Subfolders are flattened into the list.
fn collect_folder(dir: &IShellItem, apps: &mut Vec<StartMenuApp>, depth: u8) {
    let Ok(items) = (unsafe {
        dir.BindToHandler::<_, IEnumShellItems>(None::<&IBindCtx>, &BHID_EnumItems)
    }) else {
        return;
    };

    let mut buf: [Option<IShellItem>; 1] = [None];
    let mut fetched = 0u32;
    loop {
        if unsafe { items.Next(&mut buf, Some(&mut fetched)) }.is_err() || fetched == 0 {
            break;
        }
        let Some(item) = buf[0].take() else {
            break;
        };

        let is_folder = unsafe { item.GetAttributes(SFGAO_FOLDER) }
            .map(|flags| flags.contains(SFGAO_FOLDER))
            .unwrap_or(false);
        if is_folder {
            if depth < 3 {
                collect_folder(&item, apps, depth + 1);
            }
            continue;
        }

        let (Some(name), Some(aumid)) = (
            display_name(&item, SIGDN_NORMALDISPLAY),
            display_name(&item, SIGDN_PARENTRELATIVEPARSING),
        ) else {
            continue;
        };
        let name = name.trim();
        let aumid = aumid.trim();
        if name.is_empty() || !is_app_user_model_id(aumid) {
            continue;
        }

        apps.push(StartMenuApp {
            name: name.to_string(),
            path: format!("{APPS_FOLDER_PREFIX}{aumid}"),
        });
    }
}

/// Packaged apps have an AUMID like "<PackageFamilyName>!<AppId>". Items that
/// resolve to a file path (for example "{GUID}\tool.exe" from the
/// administrative tools folder) are not AUMIDs and cannot be activated.
fn is_app_user_model_id(aumid: &str) -> bool {
    aumid.contains('!') && !aumid.contains('\\') && !aumid.contains('/')
}

/// Reads one of the display names of a shell item.
fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    let text = unsafe { item.GetDisplayName(kind) }.ok()?;
    let value = unsafe { text.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(text.0 as *const core::ffi::c_void)) };
    value
}

/// Returns the icon of a shell AppsFolder app as a PNG data URL, or None on
/// failure. `parsing_name` is the "shell:AppsFolder\<AUMID>" path.
pub fn app_icon(parsing_name: &str) -> Option<String> {
    let _co_guard = init_com().ok()?;
    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(&HSTRING::from(parsing_name), None::<&IBindCtx>) }
            .ok()?;
    let hbm = unsafe {
        factory.GetImage(
            SIZE { cx: 48, cy: 48 },
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
        )
    }
    .ok()?;
    let result = hbitmap_to_png(hbm);
    unsafe {
        let _ = DeleteObject(HGDIOBJ::from(hbm));
    }
    result
}

/// Converts a 32-bit HBITMAP into a PNG data URL.
fn hbitmap_to_png(hbm: HBITMAP) -> Option<String> {
    let object = HGDIOBJ::from(hbm);
    let mut bitmap = BITMAP::default();
    let copied = unsafe {
        GetObjectW(
            object,
            size_of::<BITMAP>() as i32,
            Some(&mut bitmap as *mut BITMAP as *mut core::ffi::c_void),
        )
    };
    if copied == 0 || bitmap.bmWidth <= 0 || bitmap.bmHeight <= 0 {
        return None;
    }
    let width = bitmap.bmWidth;
    let height = bitmap.bmHeight;

    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    // Negative height asks for top-down rows.
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB.0;

    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    let hdc = unsafe { CreateCompatibleDC(None) };
    let lines = unsafe {
        GetDIBits(
            hdc,
            hbm,
            0,
            height as u32,
            Some(pixels.as_mut_ptr() as *mut core::ffi::c_void),
            &mut info,
            DIB_RGB_COLORS,
        )
    };
    unsafe {
        let _ = DeleteDC(hdc);
    }
    if lines == 0 {
        return None;
    }

    // GDI stores pixels as BGRA; PNG expects RGBA.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }

    encode_png_data_url(width as u32, height as u32, &pixels)
}

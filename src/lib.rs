#![allow(non_snake_case, non_camel_case_types)]

mod config;
mod demosaic;
mod dwmapi_proxy;
mod logger;
mod pe_scan;
mod ue_core;

use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use config::Config;
use demosaic::DemosaicEngine;
use pe_scan::ScanResults;
use ue_core::UeContext;

type HINSTANCE = *mut c_void;
type HMODULE = *mut c_void;
type HWND = *mut c_void;
type BOOL = i32;
type DWORD = u32;
type UINT = u32;
type LPVOID = *mut c_void;
type LPWSTR = *mut u16;
type LPCWSTR = *const u16;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

const DLL_PROCESS_ATTACH: DWORD = 1;
const GWLP_WNDPROC: i32 = -4;
const WM_TIMER: UINT = 0x0113;
const WM_KEYDOWN: UINT = 0x0100;
const WM_DESTROY: UINT = 0x0002;
const TIMER_ID: usize = 0x5545_444D; // 'UEDM'

#[link(name = "kernel32")]
unsafe extern "system" {
    fn DisableThreadLibraryCalls(hLibModule: HMODULE) -> BOOL;
    fn GetModuleHandleW(lpModuleName: LPCWSTR) -> HMODULE;
    fn GetModuleFileNameW(hModule: HMODULE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD;
    fn GetCurrentProcessId() -> DWORD;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(lpEnumFunc: unsafe extern "system" fn(HWND, LPARAM) -> BOOL, lParam: LPARAM) -> BOOL;
    fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut DWORD) -> DWORD;
    fn IsWindowVisible(hWnd: HWND) -> BOOL;
    fn GetClassNameW(hWnd: HWND, lpClassName: LPWSTR, nMaxCount: i32) -> i32;
    fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    fn CallWindowProcW(lpPrevWndFunc: isize, hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: LPVOID) -> usize;
    fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
}

struct RuntimeState {
    dll_dir: PathBuf,
    cfg: Config,
    scan: Option<ScanResults>,
    patched_cvars: Vec<String>,
    ue: Option<UeContext>,
    engine: DemosaicEngine,
    orig_wndproc: isize,
    init_attempts: u32,
}

static STATE: OnceLock<Mutex<RuntimeState>> = OnceLock::new();

unsafe fn get_dll_dir(hinst: HMODULE) -> PathBuf {
    let mut buf = [0u16; 520];
    let len = unsafe { GetModuleFileNameW(hinst, buf.as_mut_ptr(), 500) } as usize;
    if len == 0 {
        return PathBuf::from(".");
    }
    let s = String::from_utf16_lossy(&buf[..len]);
    PathBuf::from(s)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

struct FindWinCtx {
    pid: DWORD,
    found: HWND,
}

unsafe extern "system" fn enum_win_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = unsafe { &mut *(lparam as *mut FindWinCtx) };
    let mut win_pid: DWORD = 0;
    unsafe { GetWindowThreadProcessId(hwnd, &mut win_pid) };
    if win_pid != ctx.pid || unsafe { IsWindowVisible(hwnd) } == 0 {
        return 1;
    }
    let mut cls = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, cls.as_mut_ptr(), 64) };
    if len > 0 {
        let name = String::from_utf16_lossy(&cls[..len as usize]);
        if name == "UnrealWindow" {
            ctx.found = hwnd;
            return 0;
        }
    }
    if ctx.found.is_null() {
        ctx.found = hwnd;
    }
    1
}

unsafe fn find_game_window() -> HWND {
    let mut ctx = FindWinCtx {
        pid: unsafe { GetCurrentProcessId() },
        found: ptr::null_mut(),
    };
    unsafe { EnumWindows(enum_win_cb, &mut ctx as *mut _ as LPARAM) };
    ctx.found
}

// Runs strictly on UE's GameThread (Windows message pump thread)
unsafe extern "system" fn hook_wndproc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let orig = {
        let Some(lock) = STATE.get() else {
            return 0;
        };
        if let Ok(mut st) = lock.try_lock() {
            let orig = st.orig_wndproc;
            match msg {
                WM_TIMER if wparam == TIMER_ID => {
                    if st.ue.is_none() && st.init_attempts < 40 {
                        st.init_attempts += 1;
                        if let Some(ref scan) = st.scan {
                            if let Some(ctx) = unsafe { UeContext::try_init(scan) } {
                                st.ue = Some(ctx);
                            }
                        }
                    }
                    let cfg = st.cfg.clone();
                    let RuntimeState { ue, engine, .. } = &mut *st;
                    if let Some(ref ue) = *ue {
                        unsafe { engine.tick(ue, &cfg, false) };
                    }
                }
                WM_KEYDOWN => {
                    // Ignore auto-repeat (bit 30 of lParam)
                    let is_repeat = (lparam & (1isize << 30)) != 0;
                    if !is_repeat {
                        let vk = wparam as u32;
                        let dir = st.dll_dir.clone();
                        let cvars = st.patched_cvars.clone();
                        if vk == st.cfg.reload_config_vk {
                            let new_cfg = Config::load_from_dir(&dir);
                            logger::log(&format!(
                                "[HOTKEY F9] Reloaded UEDemosaic.ini | Keywords={}",
                                new_cfg.keywords.join(",")
                            ));
                            st.cfg = new_cfg.clone();
                            let RuntimeState { ue, engine, .. } = &mut *st;
                            if let Some(ref ue) = *ue {
                                unsafe { engine.force_rescan(ue, &new_cfg) };
                            }
                        } else {
                            let cfg = st.cfg.clone();
                            let RuntimeState { ue, engine, .. } = &mut *st;
                            if let Some(ref ue) = *ue {
                                if vk == cfg.toggle_vk {
                                    unsafe { engine.toggle(ue, &cfg) };
                                } else if vk == cfg.dump_report_vk {
                                    unsafe { engine.dump_diagnostic_report(ue, &cfg, &dir, &cvars) };
                                } else if vk == cfg.rescan_vk {
                                    unsafe { engine.force_rescan(ue, &cfg) };
                                }
                            }
                        }
                    }
                }
                WM_DESTROY => {
                    unsafe {
                        KillTimer(hwnd, TIMER_ID);
                        if orig != 0 {
                            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, orig);
                        }
                    }
                    st.orig_wndproc = 0;
                }
                _ => {}
            }
            orig
        } else {
            0
        }
    };

    if orig != 0 {
        unsafe { CallWindowProcW(orig, hwnd, msg, wparam, lparam) }
    } else {
        0
    }
}

fn bootstrap_thread() {
    let (initial_delay, scan_interval) = {
        let Some(lock) = STATE.get() else { return };
        let Ok(st) = lock.lock() else { return };
        (st.cfg.initial_delay_ms, st.cfg.scan_interval_ms)
    };

    // Perform PE AOB scan on background thread so startup is non-blocking
    let main_base = unsafe { GetModuleHandleW(ptr::null()) } as usize;
    let scan_res = unsafe { pe_scan::scan_ue_anchors(main_base) };
    if let Some(ref sr) = scan_res {
        logger::log(&format!(
            "[SCAN] UE={} | GNames candidates={} | GObjects={:?} | ProcessEvent={:?}",
            sr.ue_version,
            sr.gnames_candidates.len(),
            sr.gobjects_addr.map(|v| format!("0x{v:016X}")),
            sr.process_event_addr.map(|v| format!("0x{v:016X}"))
        ));
    } else {
        logger::log("[SCAN] Failed to parse main PE sections");
    }

    if let Some(lock) = STATE.get() {
        if let Ok(mut st) = lock.lock() {
            st.scan = scan_res;
        }
    }

    thread::sleep(Duration::from_millis(initial_delay as u64));

    // Wait for UnrealWindow to appear, then attach GameThread timer + hotkey WndProc
    for _ in 0..120 {
        let hwnd = unsafe { find_game_window() };
        if !hwnd.is_null() {
            if let Some(lock) = STATE.get() {
                if let Ok(mut st) = lock.lock() {
                    let prev = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, hook_wndproc as *const () as isize) };
                    if prev != 0 {
                        st.orig_wndproc = prev;
                        unsafe { SetTimer(hwnd, TIMER_ID, scan_interval, ptr::null_mut()) };
                        logger::log(&format!(
                            "[HOOK] Subclassed UnrealWindow {:p} (fast={}ms, full={}ms, F7=Toggle, F8=Report, F9=ReloadINI, F10=Rescan)",
                            hwnd, scan_interval, st.cfg.full_scan_interval_ms
                        ));
                        return;
                    }
                }
            }
        }
        thread::sleep(Duration::from_millis(250));
    }
    logger::log("[WARN] Timed out waiting for UnrealWindow");
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, _reserved: LPVOID) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        unsafe {
            DisableThreadLibraryCalls(hinst);
            dwmapi_proxy::init();
        }
        let dll_dir = unsafe { get_dll_dir(hinst) };
        let cfg = Config::load_from_dir(&dll_dir);
        logger::init(&dll_dir, cfg.enable_log);
        logger::log(&format!(
            "[INIT] Loaded from {} | Enabled={} | Keywords={}",
            dll_dir.display(),
            cfg.enabled,
            cfg.keywords.join(",")
        ));

        let mut patched_cvars = Vec::new();
        if cfg.enabled && cfg.auto_disable_mosaic_cvars {
            let main_base = unsafe { GetModuleHandleW(ptr::null()) } as usize;
            patched_cvars = unsafe { pe_scan::auto_patch_mosaic_cvars(main_base) };
            for c in &patched_cvars {
                logger::log(&format!("[CVAR] Auto-disabled: {c}"));
            }
        }

        let _ = STATE.set(Mutex::new(RuntimeState {
            dll_dir,
            engine: DemosaicEngine::new(cfg.enabled),
            cfg,
            scan: None,
            patched_cvars,
            ue: None,
            orig_wndproc: 0,
            init_attempts: 0,
        }));

        let _ = thread::spawn(bootstrap_thread);
    }
    1
}

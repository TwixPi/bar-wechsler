//! Das Fenster: eine Liste von Namen, die laufende Bar ist markiert. Mehr nicht.
use crate::kern;
use std::{cell::RefCell, path::PathBuf};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};
const ZEILE: i32 = 40;
#[derive(Default)]
struct Lage {
    bars: Vec<(String, String)>,
    an: String,
    obs: bool,
    meldung: String,
    bis: u64,
    unter: Option<usize>,
    rollen: i32,
}
thread_local!(static L: RefCell<Lage> = RefCell::default());
fn farbe(r: u32, g: u32, b: u32) -> COLORREF {
    COLORREF(r | g << 8 | b << 16)
}
fn px(h: HWND, x: i32) -> i32 {
    x * unsafe { GetDpiForWindow(h) }.max(96) as i32 / 96
}
fn flaeche(h: HWND) -> RECT {
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(h, &mut r) };
    r
}
fn melde(h: HWND, t: String, ms: u64) {
    L.with_borrow_mut(|l| (l.meldung, l.bis) = (t, kern::jetzt() + ms));
    let _ = unsafe { InvalidateRect(Some(h), None, false) };
}
fn schau(h: HWND) {
    let (bars, an, obs) = (kern::liste(), kern::an()["bar"].as_str().unwrap_or("").to_string(), kern::obs_offen());
    L.with_borrow_mut(|l| {
        let ab = !l.meldung.is_empty() && kern::jetzt() > l.bis;
        if ab {
            l.meldung.clear();
        }
        if ab || (&l.bars, &l.an, l.obs) != (&bars, &an, obs) {
            (l.bars, l.an, l.obs) = (bars, an, obs);
            let _ = unsafe { InvalidateRect(Some(h), None, false) };
        }
    });
}
fn treffer(h: HWND, y: i32) -> Option<usize> {
    L.with_borrow(|l| Some(((y + l.rollen) / px(h, ZEILE)) as usize).filter(|i| *i < l.bars.len() && y < flaeche(h).bottom - px(h, 24)))
}
fn male(h: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let ziel = BeginPaint(h, &mut ps);
        let r = flaeche(h);
        let dc = CreateCompatibleDC(Some(ziel)); // erst daneben malen, sonst flackert es
        let bm = CreateCompatibleBitmap(ziel, r.right.max(1), r.bottom.max(1));
        let alt = SelectObject(dc, bm.into());
        let fuelle = |r: &RECT, f: COLORREF| {
            let b = CreateSolidBrush(f);
            FillRect(dc, r, b);
            let _ = DeleteObject(b.into());
        };
        fuelle(&r, farbe(22, 23, 28));
        SetBkMode(dc, TRANSPARENT);
        let schrift = |g: i32, w: i32| CreateFontW(-px(h, g), 0, 0, 0, w, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI"));
        let (gross, fett, klein) = (schrift(15, 400), schrift(15, 600), schrift(12, 400));
        let vorher = SelectObject(dc, gross.into());
        let text = |t: &str, mut r: RECT, f: COLORREF| {
            SetTextColor(dc, f);
            DrawTextW(dc, &mut t.encode_utf16().collect::<Vec<_>>(), &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX);
        };
        L.with_borrow(|l| {
            let z = px(h, ZEILE);
            for (i, (id, name)) in l.bars.iter().enumerate() {
                let y = i as i32 * z - l.rollen;
                let an = *id == l.an;
                if an || l.unter == Some(i) {
                    fuelle(&RECT { left: 0, top: y, right: r.right, bottom: y + z }, if an { farbe(46, 40, 28) } else { farbe(34, 36, 43) });
                }
                if an {
                    fuelle(&RECT { left: 0, top: y, right: px(h, 4), bottom: y + z }, farbe(255, 170, 60));
                }
                SelectObject(dc, if an { fett } else { gross }.into());
                text(name, RECT { left: px(h, 16), top: y, right: r.right - px(h, 10), bottom: y + z }, if an { farbe(255, 214, 150) } else { farbe(222, 224, 230) });
            }
            let u = r.bottom - px(h, 24);
            fuelle(&RECT { left: 0, top: u, right: r.right, bottom: r.bottom }, farbe(16, 17, 21));
            SelectObject(dc, klein.into());
            let (t, f) = if !l.meldung.is_empty() {
                (l.meldung.as_str(), farbe(255, 200, 120))
            } else if l.bars.is_empty() {
                ("Zieh eine Bar hier hinein", farbe(150, 154, 165))
            } else if l.obs {
                ("OBS verbunden", farbe(110, 190, 130))
            } else {
                ("OBS ist zu", farbe(150, 154, 165))
            };
            text(t, RECT { left: px(h, 16), top: u, right: r.right - px(h, 10), bottom: r.bottom }, f);
        });
        let _ = BitBlt(ziel, 0, 0, r.right, r.bottom, Some(dc), 0, 0, SRCCOPY);
        SelectObject(dc, vorher);
        SelectObject(dc, alt);
        for o in [gross.into(), fett.into(), klein.into(), bm.into()] {
            let _ = DeleteObject(o);
        }
        let _ = DeleteDC(dc);
        let _ = EndPaint(h, &ps);
    }
}
fn hinein(h: HWND, d: HDROP) {
    let mut t = String::new();
    for i in 0..unsafe { DragQueryFileW(d, u32::MAX, None) } {
        let mut p = vec![0u16; unsafe { DragQueryFileW(d, i, None) } as usize + 1];
        let n = unsafe { DragQueryFileW(d, i, Some(&mut p)) } as usize;
        let e = kern::von_platte(&PathBuf::from(String::from_utf16_lossy(&p[..n]))).and_then(|(d, name)| Ok((kern::einbauen(&name, &d, &serde_json::Value::Null, false, false)?, name)));
        t = match e {
            Ok((_, n)) => format!("{n} ist drin"),
            Err(f) => f,
        };
    }
    unsafe { DragFinish(d) };
    melde(h, t, 6000);
    schau(h);
}
extern "system" fn ablauf(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let y = (l.0 >> 16) as i16 as i32;
    match m {
        WM_PAINT => male(h),
        WM_ERASEBKGND => return LRESULT(1),
        WM_TIMER => schau(h),
        WM_DROPFILES => hinein(h, HDROP(w.0 as _)),
        WM_LBUTTONUP => {
            if let Some(id) = treffer(h, y).and_then(|i| L.with_borrow(|l| l.bars.get(i).map(|b| b.0.clone()))) {
                if let Err(f) = kern::wechsle(&id) {
                    melde(h, f, 6000);
                }
                schau(h);
            }
        }
        WM_MOUSEMOVE | WM_MOUSELEAVE => {
            let u = if m == WM_MOUSEMOVE { treffer(h, y) } else { None };
            if L.with_borrow_mut(|l| std::mem::replace(&mut l.unter, u)) != u {
                let _ = unsafe { InvalidateRect(Some(h), None, false) };
            }
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = unsafe { TrackMouseEvent(&mut t) };
        }
        WM_MOUSEWHEEL => {
            let ganz = L.with_borrow(|l| l.bars.len() as i32) * px(h, ZEILE) + px(h, 24) - flaeche(h).bottom;
            L.with_borrow_mut(|l| l.rollen = (l.rollen - (w.0 >> 16) as i16 as i32 * px(h, ZEILE) / 120).clamp(0, ganz.max(0)));
            let _ = unsafe { InvalidateRect(Some(h), None, false) };
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
pub fn zeige(fehler: Option<String>) {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // Läuft es schon, kommt das vorhandene Fenster nach vorn
        let klasse = HSTRING::from(format!("BarWechsler{}", crate::api::port()));
        let _sperre = CreateMutexW(None, true, &klasse);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(h) = FindWindowW(&klasse, None) {
                let _ = ShowWindow(h, SW_RESTORE);
                let _ = SetForegroundWindow(h);
            }
            return;
        }
        let i: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let k = WNDCLASSW { lpfnWndProc: Some(ablauf), hInstance: i, lpszClassName: PCWSTR(klasse.as_ptr()), hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(), hIcon: LoadIconW(Some(i), PCWSTR(1 as _)).unwrap_or_default(), ..Default::default() };
        RegisterClassW(&k);
        let n = kern::liste().len().clamp(3, 14) as i32;
        let Ok(h) = CreateWindowExW(WS_EX_ACCEPTFILES, &klasse, w!("Bars"), WS_OVERLAPPEDWINDOW & !WS_MAXIMIZEBOX, CW_USEDEFAULT, CW_USEDEFAULT, 260, 300, None, None, Some(i), None) else { return };
        let mut r = RECT { left: 0, top: 0, right: px(h, 240), bottom: px(h, n * ZEILE + 24) };
        let _ = AdjustWindowRectExForDpi(&mut r, WS_OVERLAPPEDWINDOW, false, WS_EX_ACCEPTFILES, GetDpiForWindow(h));
        let _ = SetWindowPos(h, None, 0, 0, r.right - r.left, r.bottom - r.top, SWP_NOMOVE | SWP_NOZORDER);
        let dunkel = BOOL(1);
        let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &dunkel as *const _ as _, 4);
        schau(h);
        if let Some(f) = fehler {
            melde(h, f, 60000);
        }
        let _ = ShowWindow(h, SW_SHOWNORMAL);
        SetTimer(Some(h), 1, 400, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
}

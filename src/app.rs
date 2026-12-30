//! Notas adhesivas con la API nativa de Windows (Win32 + GDI).

use std::cell::{Cell, RefCell};
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::Controls::{EM_LINESCROLL, EM_SETLIMITTEXT, EM_SETSEL};
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::storage::{self, NoteData};

const MAIN_CLASS: &str = "PostItRustMain";
const NOTE_CLASS: &str = "PostItRustNote";

const WM_APP_NEW: u32 = WM_APP + 1;
const WM_APP_TRAY: u32 = WM_APP + 2;
const TIMER_SAVE: usize = 1;

const CMD_NEW: usize = 1;
const CMD_SHOW: usize = 2;
const CMD_EXIT: usize = 3;
const CMD_CUSTOM: usize = 4;
const CMD_COLOR: usize = 100;

/// Los seis colores de las notas (R, G, B).
const COLORS: [(&str, u8, u8, u8); 6] = [
    ("Amarillo", 248, 222, 58),
    ("Rosa", 242, 106, 153),
    ("Naranja", 255, 129, 56),
    ("Verde", 94, 208, 123),
    ("Azul", 85, 192, 223),
    ("Morado", 184, 95, 222),
];

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

#[derive(Clone, Copy, PartialEq)]
enum Button {
    New,
    Font,
    Color,
    Pin,
    Delete,
}

struct Note {
    hwnd: HWND,
    edit: HWND,
    font: HFONT,
    brush: HBRUSH,
    data: NoteData,
}

// Todo corre en un solo hilo. Regla: nunca llamar a Win32 mientras NOTES está
// prestado, porque muchas funciones vuelven a entrar en el procedimiento de ventana.
thread_local! {
    static NOTES: RefCell<Vec<Note>> = const { RefCell::new(Vec::new()) };
    static MAIN: Cell<HWND> = const { Cell::new(null_mut()) };
    static WHEEL: Cell<i32> = const { Cell::new(0) };
    static TASKBAR_MSG: Cell<u32> = const { Cell::new(0) };
    static CUSTOM_COLORS: RefCell<[u32; 16]> = const { RefCell::new([0x00FF_FFFF; 16]) };
}

fn with_note<R>(hwnd: HWND, f: impl FnOnce(&mut Note) -> R) -> Option<R> {
    NOTES.with(|n| n.borrow_mut().iter_mut().find(|x| x.hwnd == hwnd).map(f))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(null()) }
}

fn scale(px: i32, hwnd: HWND) -> i32 {
    px * unsafe { GetDpiForWindow(hwnd) }.max(96) as i32 / 96
}

fn text_color(bg: u32) -> u32 {
    let (r, g, b) = (bg & 255, (bg >> 8) & 255, (bg >> 16) & 255);
    if (r * 299 + g * 587 + b * 114) / 1000 < 110 {
        rgb(255, 255, 255)
    } else {
        rgb(30, 30, 30)
    }
}

// ---------------------------------------------------------------- guardado

fn data_path() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    base.join("PostIt").join("notas.txt")
}

fn save_now() {
    let data: Vec<NoteData> = NOTES.with(|n| n.borrow().iter().map(|x| x.data.clone()).collect());
    let path = data_path();
    let tmp = path.with_extension("tmp");
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Escribir aparte y renombrar: un corte de luz no deja el archivo a medias.
    if std::fs::write(&tmp, storage::serialize(&data)).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

fn save_later() {
    unsafe { SetTimer(MAIN.get(), TIMER_SAVE, 700, None) };
}

fn load() -> Vec<NoteData> {
    let path = data_path();
    match std::fs::read_to_string(&path) {
        Ok(s) => storage::parse(&s),
        Err(e) => {
            // Si existe pero no se puede leer, se aparta para no sobrescribirlo.
            if e.kind() != std::io::ErrorKind::NotFound {
                let _ = std::fs::rename(&path, path.with_extension("danado"));
            }
            Vec::new()
        }
    }
}

// ---------------------------------------------------------------- notas

unsafe fn make_font(d: &NoteData, hwnd: HWND) -> HFONT {
    let mut lf: LOGFONTW = zeroed();
    fill_logfont(&mut lf, d, GetDpiForWindow(hwnd) as i32);
    CreateFontIndirectW(&lf)
}

fn fill_logfont(lf: &mut LOGFONTW, d: &NoteData, dpi: i32) {
    lf.lfHeight = -(d.size * dpi / 72);
    lf.lfWeight = d.weight;
    lf.lfItalic = d.italic as u8;
    lf.lfCharSet = DEFAULT_CHARSET;
    lf.lfQuality = CLEARTYPE_QUALITY;
    for (dst, src) in lf.lfFaceName.iter_mut().take(31).zip(d.font.encode_utf16()) {
        *dst = src;
    }
}

/// Aplica fuente y color actuales a la ventana.
unsafe fn restyle(hwnd: HWND) {
    let Some((data, edit)) = with_note(hwnd, |n| (n.data.clone(), n.edit)) else {
        return;
    };
    let font = make_font(&data, hwnd);
    let brush = CreateSolidBrush(data.color);
    let Some((old_font, old_brush)) = with_note(hwnd, |n| {
        (std::mem::replace(&mut n.font, font), std::mem::replace(&mut n.brush, brush))
    }) else {
        return;
    };
    SendMessageW(edit, WM_SETFONT, font as WPARAM, 1);
    DeleteObject(old_font);
    DeleteObject(old_brush);
    RedrawWindow(hwnd, null(), null_mut(), RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN);
}

unsafe fn set_pinned(hwnd: HWND, pinned: bool) {
    let after = if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST };
    SetWindowPos(hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
}

unsafe fn create_note(mut data: NoteData) {
    // Si el monitor donde estaba ya no existe, traerla a la pantalla principal.
    let rc = RECT { left: data.x, top: data.y, right: data.x + data.w, bottom: data.y + 30 };
    if MonitorFromRect(&rc, MONITOR_DEFAULTTONULL).is_null() {
        data.x = 120;
        data.y = 120;
    }
    let ex = WS_EX_TOOLWINDOW | if data.pinned { WS_EX_TOPMOST } else { 0 };
    let hwnd = CreateWindowExW(
        ex,
        wide(NOTE_CLASS).as_ptr(),
        wide("Post-it").as_ptr(),
        WS_POPUP | WS_THICKFRAME | WS_CLIPCHILDREN,
        data.x, data.y, data.w, data.h,
        null_mut(), null_mut(), instance(), null(),
    );
    if hwnd.is_null() {
        return;
    }
    let edit = CreateWindowExW(
        0,
        wide("EDIT").as_ptr(),
        null(),
        WS_CHILD | WS_VISIBLE | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
        0, 0, 0, 0,
        hwnd, null_mut(), instance(), null(),
    );
    SendMessageW(edit, EM_SETLIMITTEXT, 1_000_000, 0);
    // El texto se pone antes de registrar la nota para no disparar un guardado.
    SetWindowTextW(edit, wide(&data.text).as_ptr());
    NOTES.with(|n| {
        n.borrow_mut().push(Note { hwnd, edit, font: null_mut(), brush: null_mut(), data })
    });

    let round: u32 = 2; // DWMWCP_ROUND (Windows 11)
    DwmSetWindowAttribute(hwnd, 33, &round as *const u32 as _, 4);
    SetWindowPos(hwnd, null_mut(), 0, 0, 0, 0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    layout(hwnd);
    restyle(hwnd);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetFocus(edit);
}

/// Nota nueva; hereda color y letra de `from` (o de la última).
unsafe fn new_note(from: HWND) {
    let template = NOTES.with(|n| {
        let n = n.borrow();
        n.iter().find(|x| x.hwnd == from).or(n.last()).map(|x| x.data.clone())
    });
    let mut data = template.clone().unwrap_or_default();
    data.text.clear();
    if template.is_some() {
        data.x += 32;
        data.y += 32;
    } else {
        let dpi = GetDpiForSystem() as i32;
        data.w = data.w * dpi / 96;
        data.h = data.h * dpi / 96;
    }
    create_note(data);
    save_later();
}

unsafe fn delete_note(hwnd: HWND) {
    let Some(empty) = with_note(hwnd, |n| n.data.text.trim().is_empty()) else {
        return;
    };
    if !empty {
        let answer = MessageBoxW(
            hwnd,
            wide("¿Borrar esta nota? No se puede deshacer.").as_ptr(),
            wide("Post-it").as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_TOPMOST,
        );
        if answer != IDYES {
            return;
        }
    }
    DestroyWindow(hwnd);
    save_now();
}

// ---------------------------------------------------------------- diálogos

unsafe fn choose_font(hwnd: HWND) {
    let Some(data) = with_note(hwnd, |n| n.data.clone()) else {
        return;
    };
    let dpi = GetDpiForWindow(hwnd) as i32;
    let mut lf: LOGFONTW = zeroed();
    fill_logfont(&mut lf, &data, dpi);
    let screen = GetDC(null_mut());
    // El diálogo calcula el tamaño con el DPI de la pantalla principal.
    lf.lfHeight = -(data.size * GetDeviceCaps(screen, LOGPIXELSY as i32) / 72);
    ReleaseDC(null_mut(), screen);

    let mut cf: CHOOSEFONTW = zeroed();
    cf.lStructSize = size_of::<CHOOSEFONTW>() as u32;
    cf.hwndOwner = hwnd;
    cf.lpLogFont = &mut lf;
    cf.Flags = CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT | CF_FORCEFONTEXIST | CF_NOVERTFONTS;
    if ChooseFontW(&mut cf) == 0 {
        return;
    }
    let len = lf.lfFaceName.iter().position(|&c| c == 0).unwrap_or(32);
    with_note(hwnd, |n| {
        n.data.font = String::from_utf16_lossy(&lf.lfFaceName[..len]);
        n.data.size = (cf.iPointSize / 10).clamp(6, 200);
        n.data.weight = lf.lfWeight;
        n.data.italic = lf.lfItalic != 0;
    });
    restyle(hwnd);
    save_later();
}

unsafe fn set_color(hwnd: HWND, color: u32) {
    with_note(hwnd, |n| n.data.color = color);
    restyle(hwnd);
    save_later();
}

unsafe fn color_menu(hwnd: HWND) {
    let Some(current) = with_note(hwnd, |n| n.data.color) else {
        return;
    };
    let menu = CreatePopupMenu();
    let mut bitmaps = Vec::new();
    let size = scale(16, hwnd);
    let screen = GetDC(null_mut());
    for (i, &(name, r, g, b)) in COLORS.iter().enumerate() {
        let color = rgb(r, g, b);
        let flags = MF_STRING | if color == current { MF_CHECKED } else { 0 };
        AppendMenuW(menu, flags, CMD_COLOR + i, wide(name).as_ptr());
        // Muestra de color junto al nombre.
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, size, size);
        let old = SelectObject(dc, bmp);
        let brush = CreateSolidBrush(color);
        FillRect(dc, &RECT { left: 0, top: 0, right: size, bottom: size }, brush);
        DeleteObject(brush);
        SelectObject(dc, old);
        DeleteDC(dc);
        SetMenuItemBitmaps(menu, (CMD_COLOR + i) as u32, MF_BYCOMMAND, bmp, bmp);
        bitmaps.push(bmp);
    }
    ReleaseDC(null_mut(), screen);
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_STRING, CMD_CUSTOM, wide("Otro color…").as_ptr());

    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null()) as usize;
    DestroyMenu(menu);
    for bmp in bitmaps {
        DeleteObject(bmp);
    }

    if let Some(&(_, r, g, b)) = cmd.checked_sub(CMD_COLOR).and_then(|i| COLORS.get(i)) {
        set_color(hwnd, rgb(r, g, b));
    } else if cmd == CMD_CUSTOM {
        let mut custom = CUSTOM_COLORS.with(|c| *c.borrow());
        let mut cc: CHOOSECOLORW = zeroed();
        cc.lStructSize = size_of::<CHOOSECOLORW>() as u32;
        cc.hwndOwner = hwnd;
        cc.rgbResult = current;
        cc.lpCustColors = custom.as_mut_ptr();
        cc.Flags = CC_RGBINIT | CC_FULLOPEN;
        if ChooseColorW(&mut cc) != 0 {
            set_color(hwnd, cc.rgbResult);
        }
        CUSTOM_COLORS.with(|c| *c.borrow_mut() = custom);
    }
}

// ---------------------------------------------------------------- barra superior

unsafe fn button_rect(hwnd: HWND, b: Button) -> RECT {
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let (s, m) = (scale(28, hwnd), scale(4, hwnd));
    let left = match b {
        Button::New => m,
        Button::Delete => rc.right - m - s,
        Button::Pin => rc.right - m - 2 * s,
        Button::Color => rc.right - m - 3 * s,
        Button::Font => rc.right - m - 4 * s,
    };
    RECT { left, top: m, right: left + s, bottom: m + s }
}

unsafe fn button_at(hwnd: HWND, x: i32, y: i32) -> Option<Button> {
    [Button::New, Button::Delete, Button::Pin, Button::Color, Button::Font]
        .into_iter()
        .find(|&b| {
            let r = button_rect(hwnd, b);
            x >= r.left && x < r.right && y >= r.top && y < r.bottom
        })
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let Some((color, pinned, brush)) =
        with_note(hwnd, |n| (n.data.color, n.data.pinned, n.brush))
    else {
        EndPaint(hwnd, &ps);
        return;
    };
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    FillRect(dc, &rc, brush);

    let ink = text_color(color);
    let pen = CreatePen(PS_SOLID, scale(2, hwnd), ink);
    let ink_brush = CreateSolidBrush(ink);
    let old_pen = SelectObject(dc, pen);
    let old_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
    let u = |v: i32| scale(v, hwnd);
    let center = |b: Button| {
        let r = button_rect(hwnd, b);
        ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
    };
    let line = |x1, y1, x2, y2| {
        MoveToEx(dc, x1, y1, null_mut());
        LineTo(dc, x2, y2);
    };

    let (x, y) = center(Button::New);
    line(x - u(6), y, x + u(7), y);
    line(x, y - u(6), x, y + u(7));

    let (x, y) = center(Button::Delete);
    line(x - u(5), y - u(5), x + u(6), y + u(6));
    line(x + u(5), y - u(5), x - u(6), y + u(6));

    // Chincheta: rellena = siempre encima.
    let (x, y) = center(Button::Pin);
    line(x, y, x, y + u(8));
    if pinned {
        SelectObject(dc, ink_brush);
    }
    Ellipse(dc, x - u(5), y - u(8), x + u(6), y + u(3));
    SelectObject(dc, GetStockObject(NULL_BRUSH));

    // Selector de color: círculo de tres tonos.
    let (x, y) = center(Button::Color);
    Ellipse(dc, x - u(7), y - u(7), x + u(8), y + u(8));
    for (dx, dy, c) in [(-3, -2, rgb(230, 50, 90)), (3, -2, rgb(40, 110, 230)), (0, 3, rgb(40, 170, 80))] {
        let dot = CreateSolidBrush(c);
        let area = RECT { left: x + u(dx) - u(2), top: y + u(dy) - u(2), right: x + u(dx) + u(2), bottom: y + u(dy) + u(2) };
        FillRect(dc, &area, dot);
        DeleteObject(dot);
    }

    let mut r = button_rect(hwnd, Button::Font);
    let ui = NoteData { size: 11, weight: 700, ..NoteData::default() };
    let font = make_font(&ui, hwnd);
    let old_font = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, ink);
    DrawTextW(dc, wide("Aa").as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(dc, old_font);
    DeleteObject(font);

    SelectObject(dc, old_pen);
    SelectObject(dc, old_brush);
    DeleteObject(pen);
    DeleteObject(ink_brush);
    EndPaint(hwnd, &ps);
}

unsafe fn layout(hwnd: HWND) {
    let Some(edit) = with_note(hwnd, |n| n.edit) else {
        return;
    };
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let (pad, top) = (scale(10, hwnd), scale(36, hwnd));
    MoveWindow(edit, pad, top, (rc.right - 2 * pad).max(0), (rc.bottom - top - pad).max(0), 1);
    InvalidateRect(hwnd, null(), 1);
}

/// Recuerda posición y tamaño.
unsafe fn store_rect(hwnd: HWND) {
    if IsIconic(hwnd) != 0 {
        return;
    }
    let mut r: RECT = zeroed();
    GetWindowRect(hwnd, &mut r);
    let changed = with_note(hwnd, |n| {
        let new = (r.left, r.top, r.right - r.left, r.bottom - r.top);
        let old = (n.data.x, n.data.y, n.data.w, n.data.h);
        (n.data.x, n.data.y, n.data.w, n.data.h) = new;
        new != old
    });
    if changed == Some(true) {
        save_later();
    }
}

unsafe fn hit_test(hwnd: HWND, lp: LPARAM) -> LRESULT {
    let mut p = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
    ScreenToClient(hwnd, &mut p);
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let e = scale(7, hwnd);
    let (l, r) = (p.x < e, p.x >= rc.right - e);
    let (t, b) = (p.y < scale(4, hwnd), p.y >= rc.bottom - e);
    let code = match (l, r, t, b) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, ..) => HTLEFT,
        (_, true, ..) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ if button_at(hwnd, p.x, p.y).is_some() => HTCLIENT,
        _ if p.y < scale(36, hwnd) => HTCAPTION, // arrastrar
        _ => HTCLIENT,
    };
    code as LRESULT
}

unsafe fn change_size(hwnd: HWND, delta: i32) {
    with_note(hwnd, |n| n.data.size = (n.data.size + delta).clamp(6, 200));
    restyle(hwnd);
    save_later();
}

unsafe extern "system" fn note_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE if wp != 0 => 0, // sin marco ni barra de título de Windows
        WM_NCACTIVATE => DefWindowProcW(hwnd, msg, wp, -1),
        WM_NCHITTEST => hit_test(hwnd, lp),
        WM_NCLBUTTONDBLCLK => 0,
        WM_GETMINMAXINFO => {
            let info = &mut *(lp as *mut MINMAXINFO);
            info.ptMinTrackSize = POINT { x: scale(170, hwnd), y: scale(100, hwnd) };
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_SIZE => {
            layout(hwnd);
            store_rect(hwnd);
            0
        }
        WM_MOVE => {
            store_rect(hwnd);
            0
        }
        WM_DPICHANGED => {
            let r = &*(lp as *const RECT);
            SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE);
            restyle(hwnd);
            layout(hwnd);
            0
        }
        WM_LBUTTONUP => {
            match button_at(hwnd, lp as i16 as i32, (lp >> 16) as i16 as i32) {
                Some(Button::New) => new_note(hwnd),
                Some(Button::Font) => choose_font(hwnd),
                Some(Button::Color) => color_menu(hwnd),
                Some(Button::Delete) => delete_note(hwnd),
                Some(Button::Pin) => {
                    if let Some(p) = with_note(hwnd, |n| {
                        n.data.pinned = !n.data.pinned;
                        n.data.pinned
                    }) {
                        set_pinned(hwnd, p);
                        InvalidateRect(hwnd, null(), 1);
                        save_later();
                    }
                }
                None => {}
            }
            0
        }
        WM_CTLCOLOREDIT => match with_note(hwnd, |n| (n.data.color, n.brush)) {
            Some((color, brush)) => {
                SetBkColor(wp as HDC, color);
                SetTextColor(wp as HDC, text_color(color));
                brush as LRESULT
            }
            None => DefWindowProcW(hwnd, msg, wp, lp),
        },
        WM_COMMAND if (wp >> 16) as u32 == EN_CHANGE => {
            let edit = lp as HWND;
            let len = GetWindowTextLengthW(edit).max(0) as usize;
            let mut buf = vec![0u16; len + 1];
            let got = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
            let text = String::from_utf16_lossy(&buf[..got]);
            if with_note(hwnd, |n| n.data.text = text).is_some() {
                save_later();
            }
            0
        }
        WM_SETFOCUS => {
            if let Some(edit) = with_note(hwnd, |n| n.edit) {
                SetFocus(edit);
            }
            0
        }
        WM_CLOSE => {
            delete_note(hwnd);
            0
        }
        WM_DESTROY => {
            let gone = NOTES.with(|n| {
                let mut n = n.borrow_mut();
                n.iter().position(|x| x.hwnd == hwnd).map(|i| n.remove(i))
            });
            if let Some(note) = gone {
                DeleteObject(note.font);
                DeleteObject(note.brush);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ---------------------------------------------------------------- bandeja

unsafe fn tray(hwnd: HWND, action: u32) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_APP_TRAY;
    nid.hIcon = LoadIconW(instance(), 1 as PCWSTR);
    for (dst, src) in nid.szTip.iter_mut().zip("Post-it".encode_utf16()) {
        *dst = src;
    }
    Shell_NotifyIconW(action, &nid);
}

unsafe fn show_all() {
    let list: Vec<(HWND, bool)> =
        NOTES.with(|n| n.borrow().iter().map(|x| (x.hwnd, x.data.pinned)).collect());
    for (h, pinned) in list {
        ShowWindow(h, SW_RESTORE);
        SetWindowPos(h, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        set_pinned(h, pinned);
        SetForegroundWindow(h);
    }
}

unsafe fn tray_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, CMD_NEW, wide("Nueva nota").as_ptr());
    AppendMenuW(menu, MF_STRING, CMD_SHOW, wide("Mostrar todas").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_STRING, CMD_EXIT, wide("Salir").as_ptr());
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null());
    DestroyMenu(menu);
    match cmd as usize {
        CMD_NEW => new_note(null_mut()),
        CMD_SHOW => show_all(),
        CMD_EXIT => {
            save_now();
            tray(hwnd, NIM_DELETE);
            PostQuitMessage(0);
        }
        _ => {}
    }
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_APP_TRAY => {
            match lp as u32 {
                WM_LBUTTONUP => {
                    if NOTES.with(|n| n.borrow().is_empty()) {
                        new_note(null_mut());
                    } else {
                        show_all();
                    }
                }
                WM_RBUTTONUP => tray_menu(hwnd),
                _ => {}
            }
            0
        }
        WM_APP_NEW => {
            new_note(null_mut());
            0
        }
        WM_TIMER if wp == TIMER_SAVE => {
            KillTimer(hwnd, TIMER_SAVE);
            save_now();
            0
        }
        // Lo usa el instalador para cerrar el programa antes de actualizar.
        WM_CLOSE => {
            save_now();
            tray(hwnd, NIM_DELETE);
            PostQuitMessage(0);
            0
        }
        WM_ENDSESSION => {
            save_now();
            0
        }
        // Si el Explorador se reinicia, volver a poner el icono.
        _ if msg != 0 && msg == TASKBAR_MSG.get() => {
            tray(hwnd, NIM_ADD);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ---------------------------------------------------------------- arranque

/// Rueda del ratón: sola desplaza el texto, con Ctrl cambia el tamaño de letra.
unsafe fn wheel(msg: &MSG, note: HWND, edit: HWND) {
    // Los paneles táctiles envían pasos pequeños: se acumulan hasta 120.
    let total = WHEEL.get() + (msg.wParam >> 16) as i16 as i32;
    let steps = total / 120;
    WHEEL.set(total % 120);
    if steps == 0 {
        return;
    }
    if msg.wParam & 0x0008 != 0 {
        change_size(note, steps);
    } else {
        SendMessageW(edit, EM_LINESCROLL, 0, (-3 * steps) as LPARAM);
    }
}

/// Atajos de teclado y rueda. Devuelve true si el mensaje ya se usó.
unsafe fn shortcut(msg: &MSG) -> bool {
    let down = |k: u16| GetKeyState(k as i32) < 0;
    let is_wheel = msg.message == WM_MOUSEWHEEL;
    // Alt descarta AltGr (que Windows envía como Ctrl+Alt).
    if !is_wheel && (msg.message != WM_KEYDOWN || !down(VK_CONTROL) || down(VK_MENU)) {
        return false;
    }
    let found = NOTES.with(|n| {
        n.borrow().iter().find(|x| x.edit == msg.hwnd || x.hwnd == msg.hwnd).map(|x| (x.hwnd, x.edit))
    });
    let Some((note, edit)) = found else {
        return false;
    };
    if is_wheel {
        wheel(msg, note, edit);
        return true;
    }
    match msg.wParam as u8 {
        b'N' => new_note(note),
        b'T' => choose_font(note),
        b'A' => {
            SendMessageW(edit, EM_SETSEL, 0, -1);
        }
        _ => return false,
    }
    true
}

pub fn run() {
    unsafe {
        // Una sola instancia: abrir de nuevo el .exe crea otra nota.
        CreateMutexW(null(), 0, wide("PostItRustInstancia").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let other = FindWindowW(wide(MAIN_CLASS).as_ptr(), null());
            if !other.is_null() {
                let mut pid = 0;
                GetWindowThreadProcessId(other, &mut pid);
                AllowSetForegroundWindow(pid);
                PostMessageW(other, WM_APP_NEW, 0, 0);
            }
            return;
        }

        let register = |name: &str, proc_: WNDPROC| {
            let class_name = wide(name);
            let mut wc: WNDCLASSEXW = zeroed();
            wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
            wc.style = CS_DROPSHADOW;
            wc.lpfnWndProc = proc_;
            wc.hInstance = instance();
            wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            wc.hIcon = LoadIconW(instance(), 1 as PCWSTR);
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassExW(&wc);
        };
        register(MAIN_CLASS, Some(main_proc));
        register(NOTE_CLASS, Some(note_proc));

        TASKBAR_MSG.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        let main = CreateWindowExW(
            0, wide(MAIN_CLASS).as_ptr(), wide("Post-it").as_ptr(), WS_OVERLAPPED,
            0, 0, 0, 0, null_mut(), null_mut(), instance(), null(),
        );
        MAIN.set(main);
        tray(main, NIM_ADD);

        let saved = load();
        if saved.is_empty() {
            new_note(null_mut());
        }
        for data in saved {
            create_note(data);
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if !shortcut(&msg) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

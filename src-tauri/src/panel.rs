//! Panel sobre el juego dibujado con GDI, sin WebView: una ventana Win32 que pesa unos pocos MB.
//! Vive en su propio hilo con su bucle de mensajes; el resto de la app deja lo que hay que mostrar y avisa.
//! No toma el foco y deja pasar los clics: LoL sigue en primer plano. En modo «mover» sí se puede arrastrar.

use std::{
    path::Path,
    ptr::{null, null_mut},
    sync::{mpsc, Mutex, OnceLock},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
        Graphics::{
            Gdi::*,
            GdiPlus::{
                GdipCreateBitmapFromFile, GdipCreateFromHDC, GdipDeleteGraphics, GdipDisposeImage, GdipDrawImageRectI,
                GdipSetInterpolationMode, GdiplusStartup, GdiplusStartupInput, GpImage, InterpolationModeHighQualityBicubic,
            },
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

/// Una fila: íconos, nombre y motivo.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Row {
    /// URL de Data Dragon; antes de mostrarlo, la app la cambia por la ruta del archivo guardado.
    pub icons: Vec<String>,
    /// Más grande: la primera recomendación de la selección.
    pub big: bool,
    pub title: String,
    pub sub: Option<String>,
}

/// Bloque de texto bajo las filas: «Win condition», «Tips». Sin título, solo las líneas.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Section {
    pub head: String,
    pub lines: Vec<String>,
    pub kind: Kind,
}

/// De qué color va un bloque de texto.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Kind {
    #[default]
    Plain,
    /// Avisos: en celeste, para que se noten.
    Tip,
    /// Vale solo en este momento: en naranja y más grande.
    Now,
}

/// Cómo se pinta la línea de abajo.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Tone {
    /// Texto dorado (avisos).
    #[default]
    Plain,
    /// Texto gris: todavía no alcanza para nada.
    Muted,
    /// Banda dorada oscura: alcanza para un componente.
    Near,
    /// Banda dorada brillante: alcanza para el ítem completo.
    Ready,
}

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Card {
    pub head: String,
    pub rows: Vec<Row>,
    pub sections: Vec<Section>,
    /// Línea de abajo: el oro, o un aviso.
    pub foot: Option<String>,
    pub tone: Tone,
    /// Ejemplo para arrastrar: borde punteado y recibe el mouse.
    pub moving: bool,
}

#[derive(Clone, PartialEq)]
struct Wanted {
    card: Card,
    /// Esquina superior izquierda en píxeles físicos.
    x: i32,
    y: i32,
    scale: f64,
    opacity: f64,
}

/// Lo que se pidió mostrar (None: oculto). Lo escribe cualquier hilo; lo lee el del panel.
static WANTED: Mutex<Option<Wanted>> = Mutex::new(None);
/// Lo que está en pantalla. Solo lo usa el hilo del panel.
static SHOWN: Mutex<Option<Wanted>> = Mutex::new(None);
const WM_UPDATE: u32 = WM_APP + 1;

const WIDTH: f64 = 300.0;
const RADIUS: f64 = 12.0;
const BG: COLORREF = rgb(17, 15, 11);
const BORDER: COLORREF = rgb(96, 75, 35);
const LINE: COLORREF = rgb(54, 50, 44);
const TEXT: COLORREF = rgb(241, 238, 233);
const MUTED: COLORREF = rgb(175, 170, 161);
const ACCENT: COLORREF = rgb(255, 199, 90);
const TIP: COLORREF = rgb(112, 224, 232);
const NOW: COLORREF = rgb(255, 154, 92);
/// Fondo de la línea de oro cuando alcanza para un componente.
const NEAR: COLORREF = rgb(70, 55, 25);

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

pub fn show(card: Card, x: i32, y: i32, scale: f64, opacity: f64) {
    set(Some(Wanted { card, x, y, scale, opacity }));
}

pub fn hide() {
    set(None);
}

fn set(w: Option<Wanted>) {
    let mut cur = WANTED.lock().unwrap();
    if *cur == w {
        return;
    }
    *cur = w;
    drop(cur);
    unsafe { PostMessageW(hwnd(), WM_UPDATE, 0, 0) };
}

/// Dónde quedó el panel (esquina superior izquierda, en píxeles físicos), si está a la vista.
pub fn origin() -> Option<(i32, i32)> {
    SHOWN.lock().unwrap().as_ref()?;
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    (unsafe { GetWindowRect(hwnd(), &mut r) } != 0).then_some((r.left, r.top))
}

/// Pantallas en píxeles lógicos (los físicos divididos por su escala, como los guarda Tauri):
/// [x, y, ancho, alto, escala], la principal primero. Va por Win32 porque, sin ninguna ventana de Tauri
/// abierta (en partida, con «Abrir» cerrada), las consultas de pantallas de Tauri vuelven vacías.
pub fn screens() -> Vec<[f64; 5]> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> windows_sys::core::BOOL {
        let out = unsafe { &mut *(out as *mut Vec<(bool, [f64; 5])>) };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..unsafe { std::mem::zeroed() } };
        let (mut dx, mut dy) = (96, 96);
        unsafe {
            if GetMonitorInfoW(m, &mut info) != 0 {
                GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
                let (s, r) = (dx as f64 / 96.0, info.rcMonitor);
                let rect = [r.left as f64 / s, r.top as f64 / s, (r.right - r.left) as f64 / s, (r.bottom - r.top) as f64 / s, s];
                out.push((info.dwFlags & MONITORINFOF_PRIMARY != 0, rect));
            }
        }
        1
    }
    let mut out: Vec<(bool, [f64; 5])> = vec![];
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(each), &mut out as *mut _ as LPARAM) };
    out.sort_by_key(|(primary, _)| !primary);
    out.into_iter().map(|(_, s)| s).collect()
}

/// La ventana se crea la primera vez que se usa, en su propio hilo.
fn hwnd() -> HWND {
    static H: OnceLock<usize> = OnceLock::new();
    *H.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || unsafe {
            let mut token = 0;
            let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
            GdiplusStartup(&mut token, &input, null_mut());
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: instance, lpszClassName: w!("CoachPanel"), ..std::mem::zeroed() };
            RegisterClassW(&class);
            let h = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("CoachPanel"),
                w!("Coach"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            let _ = tx.send(h as usize);
            let mut msg = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
        rx.recv().unwrap_or(0)
    }) as HWND
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let moving = || SHOWN.lock().unwrap().as_ref().is_some_and(|w| w.card.moving);
    unsafe {
        match msg {
            WM_UPDATE => {
                apply(h);
                0
            }
            WM_PAINT => {
                paint(h);
                0
            }
            // Para arrastrarlo, todo el panel hace de barra de título.
            WM_NCHITTEST if moving() => HTCAPTION as LRESULT,
            WM_SETCURSOR if moving() => {
                SetCursor(LoadCursorW(null_mut(), IDC_SIZEALL));
                1
            }
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

unsafe fn apply(h: HWND) {
    let wanted = WANTED.lock().unwrap().clone();
    let mut shown = SHOWN.lock().unwrap();
    let Some(w) = wanted else {
        *shown = None;
        unsafe { ShowWindow(h, SW_HIDE) };
        return;
    };
    unsafe {
        // Mientras se arrastra, se queda donde lo dejaron aunque llegue otro consejo.
        let mut at = (w.x, w.y);
        if w.card.moving && shown.as_ref().is_some_and(|s| s.card.moving) {
            let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(h, &mut r);
            at = (r.left, r.top);
        }
        let dc = GetDC(h);
        let width = px(WIDTH, w.scale);
        let (height, _) = layout(dc, &w, width, false);
        ReleaseDC(h, dc);

        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let through = WS_EX_TRANSPARENT as isize;
        SetWindowLongPtrW(h, GWL_EXSTYLE, if w.card.moving { ex & !through } else { ex | through });
        SetLayeredWindowAttributes(h, 0, (w.opacity.clamp(0.3, 1.0) * 0.92 * 255.0) as u8, LWA_ALPHA);
        let r = px(RADIUS * 2.0, w.scale);
        SetWindowRgn(h, CreateRoundRectRgn(0, 0, width + 1, height + 1, r, r), 1);
        SetWindowPos(h, HWND_TOPMOST, at.0, at.1, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED);
        *shown = Some(Wanted { x: at.0, y: at.1, ..w });
        InvalidateRect(h, null(), 0);
    }
}

fn px(v: f64, scale: f64) -> i32 {
    (v * scale).round() as i32
}

struct Fonts {
    head: HFONT,
    title: HFONT,
    sub: HFONT,
}

impl Fonts {
    fn new(scale: f64) -> Self {
        let font = |size: f64, weight: u32| unsafe {
            CreateFontW(-px(size, scale), 0, 0, 0, weight as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, w!("Segoe UI"))
        };
        Self { head: font(11.0, FW_SEMIBOLD), title: font(13.0, FW_SEMIBOLD), sub: font(12.0, FW_NORMAL) }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.head);
            DeleteObject(self.title);
            DeleteObject(self.sub);
        }
    }
}

/// Alto del texto con saltos de línea en `width`; si `draw`, también lo pinta.
unsafe fn text(dc: HDC, font: HFONT, color: COLORREF, s: &str, x: i32, y: i32, width: i32, draw: bool) -> i32 {
    let wide: Vec<u16> = s.encode_utf16().collect();
    let flags = DT_WORDBREAK | DT_NOPREFIX;
    unsafe {
        SelectObject(dc, font);
        let mut r = RECT { left: x, top: y, right: x + width, bottom: y + 10_000 };
        DrawTextW(dc, wide.as_ptr(), wide.len() as i32, &mut r, flags | DT_CALCRECT);
        let height = r.bottom - r.top;
        if draw {
            SetTextColor(dc, color);
            let mut r = RECT { left: x, top: y, right: x + width, bottom: y + height };
            DrawTextW(dc, wide.as_ptr(), wide.len() as i32, &mut r, flags);
        }
        height
    }
}

unsafe fn fill(dc: HDC, color: COLORREF, r: RECT) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    }
}

/// Recorre la tarjeta midiendo (y pintando si `draw`). Devuelve el alto total y dónde van los íconos,
/// que se pintan aparte con GDI+ (`icons`).
unsafe fn layout(dc: HDC, w: &Wanted, width: i32, draw: bool) -> (i32, Vec<(String, RECT)>) {
    let mut placed = vec![];
    let s = w.scale;
    let fonts = Fonts::new(s);
    let card = &w.card;
    let (pad_x, pad_y) = (px(12.0, s), px(10.0, s));
    let x0 = 1 + pad_x;
    let inner = width - 2 * x0;
    let mut y = 1 + pad_y;
    unsafe {
        // Sin ítems, el título es el de la primera sección: va de su color.
        let first = card.sections.first().filter(|_| card.rows.is_empty()).map_or(Kind::Plain, |s| s.kind);
        let head = match first {
            Kind::Plain => ACCENT,
            Kind::Tip => TIP,
            Kind::Now => NOW,
        };
        y += text(dc, fonts.head, head, &card.head.to_uppercase(), x0, y, inner, draw);
        if !card.rows.is_empty() || !card.sections.is_empty() || card.foot.is_some() {
            y += px(6.0, s);
        }
        for row in &card.rows {
            y += px(4.0, s);
            let size = px(if row.big { 48.0 } else { 32.0 }, s);
            let gap = px(2.0, s);
            let n = row.icons.len().max(1) as i32;
            let icons_w = n * size + (n - 1) * gap;
            let tx = x0 + icons_w + px(9.0, s);
            let tw = inner - icons_w - px(9.0, s);
            let title_h = text(dc, fonts.title, TEXT, &row.title, tx, 0, tw, false);
            let sub_h = row.sub.as_deref().map_or(0, |t| text(dc, fonts.sub, MUTED, t, tx, 0, tw, false));
            let row_h = size.max(title_h + sub_h);
            if draw {
                let ty = y + (row_h - title_h - sub_h) / 2;
                text(dc, fonts.title, TEXT, &row.title, tx, ty, tw, true);
                if let Some(t) = &row.sub {
                    text(dc, fonts.sub, MUTED, t, tx, ty + title_h, tw, true);
                }
                let iy = y + (row_h - size) / 2;
                for (i, icon) in row.icons.iter().enumerate() {
                    let ix = x0 + i as i32 * (size + gap);
                    let r = RECT { left: ix, top: iy, right: ix + size, bottom: iy + size };
                    fill(dc, LINE, r);
                    placed.push((icon.clone(), r));
                }
            }
            y += row_h + px(4.0, s);
        }
        for (i, sec) in card.sections.iter().enumerate() {
            let (head, line, font) = match sec.kind {
                Kind::Plain => (ACCENT, TEXT, fonts.sub),
                Kind::Tip => (TIP, TIP, fonts.sub),
                Kind::Now => (NOW, NOW, fonts.title),
            };
            if !sec.head.is_empty() {
                y += px(if i == 0 && card.rows.is_empty() { 0.0 } else { 8.0 }, s);
                y += text(dc, fonts.head, head, &sec.head.to_uppercase(), x0, y, inner, draw) + px(3.0, s);
            }
            for l in &sec.lines {
                y += text(dc, font, line, l, x0, y, inner, draw) + px(2.0, s);
            }
        }
        if let Some(foot) = &card.foot {
            y += px(6.0, s);
            match card.tone {
                Tone::Near | Tone::Ready => {
                    let (bg, fg, font) = if card.tone == Tone::Ready { (ACCENT, BG, fonts.title) } else { (NEAR, ACCENT, fonts.sub) };
                    let (pad_x, pad_y) = (px(8.0, s), px(5.0, s));
                    let h = text(dc, font, fg, foot, x0 + pad_x, 0, inner - 2 * pad_x, false);
                    if draw {
                        fill(dc, bg, RECT { left: x0, top: y, right: x0 + inner, bottom: y + h + 2 * pad_y });
                        text(dc, font, fg, foot, x0 + pad_x, y + pad_y, inner - 2 * pad_x, true);
                    }
                    y += h + 2 * pad_y;
                }
                _ => {
                    if draw {
                        fill(dc, LINE, RECT { left: x0, top: y, right: x0 + inner, bottom: y + 1 });
                    }
                    y += 1 + px(6.0, s);
                    y += text(dc, fonts.sub, if card.tone == Tone::Muted { MUTED } else { ACCENT }, foot, x0, y, inner, draw);
                }
            }
        }
    }
    (y + pad_y + 1, placed)
}

/// Los íconos guardados en disco, sobre los recuadros que dejó `layout` (quedan como borde de 1 px).
unsafe fn icons(dc: HDC, placed: &[(String, RECT)]) {
    let mut g = null_mut();
    unsafe {
        if GdipCreateFromHDC(dc, &mut g) != 0 {
            return;
        }
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
        for (path, r) in placed.iter().filter(|(p, _)| Path::new(p).is_file()) {
            let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
            let mut bmp = null_mut();
            if GdipCreateBitmapFromFile(wide.as_ptr(), &mut bmp) == 0 {
                GdipDrawImageRectI(g, bmp as *mut GpImage, r.left + 1, r.top + 1, r.right - r.left - 2, r.bottom - r.top - 2);
                GdipDisposeImage(bmp as *mut GpImage);
            }
        }
        GdipDeleteGraphics(g);
    }
}

unsafe fn paint(h: HWND) {
    let Some(w) = SHOWN.lock().unwrap().clone() else { return };
    unsafe {
        let mut ps = std::mem::zeroed();
        let dc = BeginPaint(h, &mut ps);
        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetClientRect(h, &mut rc);
        let (width, height) = (rc.right, rc.bottom);
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, width, height);
        let old = SelectObject(mem, bmp);

        fill(mem, BG, rc);
        let pen = CreatePen(if w.card.moving { PS_DASH } else { PS_SOLID }, 1, if w.card.moving { ACCENT } else { BORDER });
        let old_pen = SelectObject(mem, pen);
        let old_brush = SelectObject(mem, GetStockObject(NULL_BRUSH));
        SetBkMode(mem, TRANSPARENT as i32);
        let r = px(RADIUS * 2.0, w.scale);
        RoundRect(mem, 0, 0, width, height, r, r);
        SelectObject(mem, old_pen);
        SelectObject(mem, old_brush);
        DeleteObject(pen);

        let (_, placed) = layout(mem, &w, width, true);
        icons(mem, &placed);
        BitBlt(dc, 0, 0, width, height, mem, 0, 0, SRCCOPY);

        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
        EndPaint(h, &ps);
    }
}

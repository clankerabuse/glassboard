use std::{
    cell::RefCell,
    io::{Error, Result},
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::*,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
#[path = "canvas.rs"]
mod canvas;
#[path = "cursor.rs"]
mod cursor;
#[path = "editor.rs"]
mod editor;
#[path = "library.rs"]
mod library;
#[path = "toolbar.rs"]
mod toolbar;
use canvas::Canvas;
use toolbar::COLORS;

thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
struct App {
    glass: HWND,
    bar: HWND,
    tip: cursor::Tip,
    popup: HWND,
    editor: editor::Editor,
    hover: usize,
    swatch_clicked: bool,
    grip: toolbar::Grip,
    size_hot: usize,
    preview: usize,
    last_board: usize,
    showing: usize,
    since: std::time::Instant,
    library: library::Library,
    canvas: Canvas,
    draw: bool,
    erase: bool,
    color: usize,
    colors: [u32; 4],
    picker: toolbar::Picker,
    sizes: [i32; 2],
}
impl App {
    fn size(&self) -> i32 {
        self.sizes[self.erase as usize]
    }
    unsafe fn show_tip(&mut self) {
        self.tip.show(
            self.size(),
            (!self.erase).then_some(self.colors[self.color]),
        );
    }
    unsafe fn command(&mut self, id: usize) {
        if id == 16 {
            if self.showing == library::PANEL {
                self.dismiss()
            } else {
                self.open_library(false)
            }
            return;
        }
        // A command inside the active hover group updates its existing popup.
        if matches!((self.showing, id), (9, 8..=10) | (13, 13 | 20 | 21)) {
            InvalidateRect(self.popup, null(), 0);
        } else if !matches!((self.hover, id), (9, 8..=10) | (13, 13)) {
            self.dismiss();
        }
        let was = self.draw;
        match id {
            1 => self.draw = false,
            2 | 3 => {
                self.draw = true;
                self.erase = id == 3;
            }
            4..=7 => {
                self.draw = true;
                self.erase = false;
                self.color = id - 4;
            }
            8 | 10 => {
                let step = if self.erase { 4 } else { 1 };
                self.sizes[self.erase as usize] = (self.size()
                    + if id == 8 { -step } else { step })
                .clamp(1, if self.erase { 128 } else { 24 });
            }
            11 | 12 => self.canvas.undo(id == 12),
            13 | 20 | 21 => {
                if id != 13 {
                    self.last_board = id - 19;
                }
                let old_board = self.canvas.board;
                self.canvas.board = if id == 13 && self.canvas.board != 0 {
                    0
                } else {
                    self.last_board
                };
                self.canvas.dirty |= self.canvas.board != old_board;
                self.draw = true;
                self.canvas.replay()
            }
            14 => {
                self.canvas.hidden = !self.canvas.hidden;
                self.canvas.replay()
            }
            15 => self.canvas.clear(),
            17 => {
                PostQuitMessage(0);
                return;
            }
            _ => return,
        }
        if !self.draw && self.canvas.board != 0 {
            self.canvas.dirty = true;
            self.canvas.board = 0;
            self.canvas.replay()
        }
        if was != self.draw {
            let style = GetWindowLongW(self.glass, GWL_EXSTYLE) as u32;
            SetWindowLongW(
                self.glass,
                GWL_EXSTYLE,
                if self.draw {
                    style & !WS_EX_TRANSPARENT
                } else {
                    style | WS_EX_TRANSPARENT
                } as i32,
            );
        }
        if self.draw {
            SetForegroundWindow(self.glass);
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        if self.draw && (WindowFromPoint(pt) == self.glass || GetCapture() == self.glass) {
            self.show_tip();
        } else if !self.draw {
            SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
        }
        self.canvas.present(self.glass);
        InvalidateRect(self.bar, null(), 0);
    }
    unsafe fn event(&mut self, h: HWND, msg: u32, w: usize, l: isize) -> Option<isize> {
        let p = (l as i16 as i32, (l >> 16) as i16 as i32);
        if self.editor.field == library::PANEL
            && matches!(
                msg,
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MOUSEWHEEL | WM_ENTERSIZEMOVE
            )
        {
            if h == self.popup && msg == WM_LBUTTONDOWN && (316..352).contains(&p.1) {
                if (312..406).contains(&p.0) {
                    self.edit_key(13)
                } else if (240..312).contains(&p.0) {
                    self.edit_key(27)
                }
            } else if h != self.popup {
                self.edit_key(27)
            }
            return Some(0);
        }
        if self.editor.field != 0
            && matches!(
                msg,
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MOUSEWHEEL | WM_ENTERSIZEMOVE
            )
        {
            self.finish_edit(false);
        }
        match msg {
            WM_CTLCOLOREDIT if h == self.editor.host => return Some(self.editor.style(w as HDC)),
            WM_COMMAND
                if h == self.editor.host
                    && (w >> 16) == EN_CHANGE as usize
                    && self.editor.field != 0 =>
            {
                self.edit_changed()
            }
            WM_SETCURSOR if h == self.glass && self.draw && (l as u16) == HTCLIENT as u16 => {
                self.show_tip();
                return Some(1);
            }
            WM_PAINT if h == self.bar || h == self.popup => toolbar::paint(self, h),
            WM_MOUSEMOVE if h == self.bar && self.grip.press.is_some() => self.move_grip(),
            WM_LBUTTONUP if h == self.bar && self.grip.press.is_some() => self.release_grip(),
            WM_CAPTURECHANGED if h == self.bar => self.grip.press = None,
            WM_MOUSEMOVE if h == self.popup && self.picker.drag != 0 => self.adjust(p),
            WM_LBUTTONUP if h == self.popup && self.picker.drag != 0 => {
                self.adjust(p);
                self.picker.drag = 0;
                ReleaseCapture();
                self.track();
            }
            WM_CAPTURECHANGED if h == self.popup => self.picker.drag = 0,
            WM_MOUSEMOVE if h == self.bar || h == self.popup => {
                SetTimer(self.bar, 1, 32, None);
                self.track();
            }
            WM_TIMER if h == self.bar => self.track(),
            WM_ENTERSIZEMOVE if h == self.bar => {
                self.dismiss();
                return None;
            }
            WM_LBUTTONDOWN if h == self.popup => self.popup_down(p),
            WM_NCHITTEST if h == self.bar => {
                let mut pt = POINT { x: p.0, y: p.1 };
                ScreenToClient(h, &mut pt);
                return Some(if !self.on_grip(pt.x) && toolbar::hit(pt.x) == 0 {
                    HTCAPTION
                } else {
                    HTCLIENT
                } as isize);
            }
            WM_LBUTTONDOWN if h == self.bar && self.on_grip(p.0) => self.press_grip(),
            WM_LBUTTONDOWN if h == self.bar => {
                self.track();
                let id = toolbar::hit(p.0);
                if (4..=7).contains(&id) {
                    self.command(id);
                    self.hover = id;
                    self.swatch_clicked = true;
                    self.since = std::time::Instant::now();
                    SetTimer(self.bar, 1, 32, None);
                } else if id == 9 {
                    if self.showing != 9 {
                        self.open_popup(9);
                    }
                    self.begin_edit(9)
                } else {
                    self.command(id)
                }
            }
            WM_LBUTTONDOWN if self.draw => {
                if self.showing == library::PANEL {
                    self.dismiss();
                    return Some(0);
                }
                SetCapture(h);
                self.canvas.start(
                    p,
                    (!self.erase).then_some(self.colors[self.color]),
                    self.size(),
                );
                self.canvas.present(h);
                InvalidateRect(self.bar, null(), 0);
            }
            WM_MOUSEMOVE if self.draw && h == self.glass && w & 1 != 0 => {
                if self.canvas.extend(p) {
                    self.canvas.present(h);
                }
            }
            WM_LBUTTONUP if h == self.glass => {
                self.canvas.end();
                ReleaseCapture();
            }
            WM_CAPTURECHANGED => self.canvas.end(),
            WM_MOUSEWHEEL if self.showing == library::PANEL => {}
            WM_MOUSEWHEEL => self.command(if (w >> 16) as i16 > 0 { 10 } else { 8 }),
            WM_RBUTTONDOWN => self.command(if self.erase { 2 } else { 3 }),
            WM_KEYDOWN => {
                let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
                let id = match w {
                    27 if self.showing != 0 => {
                        self.dismiss();
                        return Some(0);
                    }
                    27 if self.canvas.board != 0 => 13,
                    27 if self.draw => 1,
                    27 => 17,
                    79 if ctrl => 16,
                    83 if ctrl => {
                        if GetKeyState(VK_SHIFT as i32) < 0 {
                            self.save_as()
                        } else {
                            self.open_library(true);
                        }
                        return Some(0);
                    }
                    68 if self.draw => 1,
                    68 | 80 => 2,
                    69 => 3,
                    66 => 13,
                    90 if ctrl => 11,
                    89 if ctrl => 12,
                    8 if ctrl => 15,
                    49..=52 => w - 45,
                    _ => return None,
                };
                self.command(id);
            }
            WM_ENDSESSION if w != 0 => {
                let _ = self.save_settings();
            }
            WM_CLOSE => PostQuitMessage(0),
            _ => return None,
        }
        Some(0)
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    // Windows can dispatch nested messages during focus or capture changes.
    APP.with(|cell| cell.try_borrow_mut().ok()?.as_mut()?.event(h, msg, w, l))
        .unwrap_or_else(|| DefWindowProcW(h, msg, w, l))
}
pub fn run() -> Result<()> {
    unsafe {
        SetProcessDpiAwareness(PROCESS_SYSTEM_DPI_AWARE);
        let instance = GetModuleHandleW(null());
        let class = w!("GlassboardPalette");
        let existing = FindWindowW(class, w!("Glassboard"));
        if !existing.is_null() {
            SetForegroundWindow(existing);
            return Ok(());
        }
        for (name, cursor) in [(class, IDC_ARROW), (w!("GlassboardInk"), IDC_CROSS)] {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                hIcon: LoadIconW(instance, 1usize as *const u16),
                hCursor: LoadCursorW(null_mut(), cursor),
                lpszClassName: name,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                return Err(Error::last_os_error());
            }
        }
        let flags = WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let glass = CreateWindowExW(
            flags | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            w!("GlassboardInk"),
            w!("Glassboard Ink"),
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
        if glass.is_null() {
            return Err(Error::last_os_error());
        }
        let mut canvas = Canvas::new()?;
        canvas.replay();
        if !canvas.present(glass) {
            return Err(Error::last_os_error());
        }
        let width = toolbar::width();
        let settings = library::Settings::load(width);
        let bar = CreateWindowExW(
            flags | WS_EX_LAYERED,
            class,
            w!("Glassboard"),
            WS_POPUP,
            settings.position.0,
            settings.position.1,
            width,
            toolbar::HEIGHT,
            glass,
            null_mut(),
            instance,
            null(),
        );
        if bar.is_null() {
            return Err(Error::last_os_error());
        }
        let popup = CreateWindowExW(
            flags | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            class,
            w!("Tool options"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            bar,
            null_mut(),
            instance,
            null(),
        );
        if popup.is_null() {
            return Err(Error::last_os_error());
        }
        let editor = editor::Editor::new(instance, bar, class)?;
        let input = editor.input;
        // The layered bitmap alone defines the capsule, including its transparent ends.
        APP.with(|cell| {
            cell.replace(Some(App {
                glass,
                bar,
                tip: Default::default(),
                popup,
                editor,
                hover: 0,
                swatch_clicked: false,
                grip: Default::default(),
                size_hot: 0,
                preview: 0,
                showing: 0,
                last_board: settings.last_board,
                library: Default::default(),
                since: std::time::Instant::now(),
                canvas,
                draw: false,
                erase: false,
                color: settings.color,
                colors: settings.colors,
                picker: Default::default(),
                sizes: settings.sizes,
            }))
        });
        ShowWindow(glass, SW_SHOWNOACTIVATE);
        ShowWindow(bar, SW_SHOW);
        InvalidateRect(bar, null(), 0);
        UpdateWindow(bar);
        let mut msg = MSG::default();
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => return Err(Error::last_os_error()),
                0 => break,
                _ => {
                    if msg.hwnd == input
                        && msg.message == WM_KEYDOWN
                        && matches!(msg.wParam, 13 | 27 | 9)
                    {
                        APP.with(|cell| {
                            if let Some(app) = cell.borrow_mut().as_mut() {
                                app.edit_key(msg.wParam)
                            }
                        });
                        continue;
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        APP.with(|cell| {
            if let Some(app) = cell.borrow().as_ref() {
                if app.save_settings().is_err() {
                    MessageBoxW(
                        bar,
                        w!("Could not save Glassboard preferences in Local AppData."),
                        w!("Glassboard"),
                        MB_OK | MB_ICONWARNING,
                    );
                }
            }
        });
        DestroyWindow(glass);
        Ok(())
    }
}

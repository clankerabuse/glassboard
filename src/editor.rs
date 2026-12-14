use super::*;
use windows_sys::Win32::UI::Controls::{EM_LIMITTEXT, EM_SETSEL};

// Layered windows are painted as bitmaps. Use a small owned window over the
// field so Windows handles the caret, selection, paste and keyboard layout.
pub(super) struct Editor {
    pub host: HWND,
    pub input: HWND,
    pub field: usize,
    original: u32,
    valid: bool,
}
impl Editor {
    pub unsafe fn new(instance: HINSTANCE, bar: HWND, class: *const u16) -> Result<Self> {
        let host = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            w!("Edit value"),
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
        if host.is_null() {
            return Err(Error::last_os_error());
        }
        let input = CreateWindowExW(
            0,
            w!("EDIT"),
            null(),
            WS_CHILD | WS_VISIBLE | (ES_CENTER | ES_AUTOHSCROLL) as u32,
            0,
            0,
            1,
            1,
            host,
            null_mut(),
            instance,
            null(),
        );
        if input.is_null() {
            return Err(Error::last_os_error());
        }
        SendMessageW(
            input,
            WM_SETFONT,
            GetStockObject(DEFAULT_GUI_FONT) as usize,
            0,
        );
        SendMessageW(input, EM_LIMITTEXT, 64, 0);
        Ok(Self {
            host,
            input,
            field: 0,
            original: 0,
            valid: true,
        })
    }
    pub unsafe fn style(&self, dc: HDC) -> isize {
        let bg = if self.valid { 0x493d34 } else { 0x362f88 };
        SetBkColor(dc, bg);
        SetTextColor(dc, 0xffffff);
        SetDCBrushColor(dc, bg);
        GetStockObject(DC_BRUSH) as isize
    }
}
fn parse_hex(s: &str) -> Option<u32> {
    let code = s.strip_prefix('#').unwrap_or(s);
    if !code.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(code, 16).ok()?;
    let rgb = match code.len() {
        6 => value,
        3 => (((value & 0xf00) << 8) | ((value & 0xf0) << 4) | (value & 15)) * 17,
        _ => return None,
    };
    Some(0xff000000 | rgb)
}
impl App {
    pub(super) unsafe fn begin_edit(&mut self, field: usize) {
        let size = field == 9;
        let (owner, x, y, w, value, label) = if field == library::PANEL {
            (self.popup, 18, 324, 214, 0, self.initial_name())
        } else if size {
            (
                self.bar,
                toolbar::left(9) - 3,
                19,
                38,
                self.size() as u32,
                self.size().to_string(),
            )
        } else {
            let c = self.picker.color();
            (
                self.popup,
                50,
                198,
                106,
                c,
                format!("#{:06X}", c & 0xffffff),
            )
        };
        let mut point = POINT { x, y };
        ClientToScreen(owner, &mut point);
        let e = &mut self.editor;
        e.field = field;
        e.original = value;
        e.valid = true;
        let wide: Vec<u16> = label.encode_utf16().chain([0]).collect();
        SetWindowTextW(e.input, wide.as_ptr());
        MoveWindow(e.input, 0, 0, w, 20, 1);
        SetWindowPos(
            e.host,
            HWND_TOPMOST,
            point.x,
            point.y,
            w,
            20,
            SWP_SHOWWINDOW,
        );
        SetForegroundWindow(e.host);
        SetFocus(e.input);
        SendMessageW(e.input, EM_SETSEL, 0, -1);
        SetTimer(self.bar, 1, 32, None);
    }
    pub(super) unsafe fn edit_changed(&mut self) {
        let mut buf = [0u16; 65];
        let n = GetWindowTextW(self.editor.input, buf.as_mut_ptr(), buf.len() as _);
        let raw = String::from_utf16_lossy(&buf[..n as usize]);
        if self.editor.field == library::PANEL {
            self.editor.valid = !raw.trim().is_empty();
            InvalidateRect(self.editor.input, null(), 1);
            return;
        }
        let value = if self.editor.field == 9 {
            raw.trim()
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=self.max_size() as u32).contains(n))
        } else {
            parse_hex(raw.trim())
        };
        self.editor.valid = value.is_some();
        if let Some(v) = value {
            self.preview_value(v)
        }
        InvalidateRect(self.editor.input, null(), 1);
    }
    unsafe fn preview_value(&mut self, v: u32) {
        if self.editor.field == 9 {
            self.sizes[self.erase as usize] = v as i32;
            InvalidateRect(self.bar, null(), 0);
        } else {
            self.picker = toolbar::Picker::from_color(v);
        }
        InvalidateRect(self.popup, null(), 0);
    }
    pub(super) unsafe fn finish_edit(&mut self, cancel: bool) {
        if self.editor.field == 0 {
            return;
        }
        if self.editor.field == library::PANEL {
            let mut buf = [0u16; 65];
            let n = GetWindowTextW(self.editor.input, buf.as_mut_ptr(), 65);
            let name = String::from_utf16_lossy(&buf[..n as usize])
                .trim()
                .to_owned();
            self.editor.field = 0;
            ShowWindow(self.editor.host, SW_HIDE);
            self.submit_name((!cancel && !name.is_empty()).then_some(name));
            return;
        }
        if cancel || !self.editor.valid {
            self.preview_value(self.editor.original)
        }
        self.editor.field = 0;
        ShowWindow(self.editor.host, SW_HIDE);
    }
    pub(super) unsafe fn edit_key(&mut self, key: usize) {
        let field = self.editor.field;
        if key != 27 && !self.editor.valid {
            SendMessageW(self.editor.input, EM_SETSEL, 0, -1);
            return;
        }
        if field == library::PANEL && key == 9 {
            return;
        }
        self.finish_edit(key == 27);
        if key == 13 && (4..=7).contains(&field) {
            self.colors[field - 4] = self.picker.color();
            self.command(field);
        }
    }
}

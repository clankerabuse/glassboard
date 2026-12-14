use super::*;
use std::time::Instant;

pub const COLORS: [u32; 4] = [0xffff656a, 0xff55abff, 0xffffcf49, 0xff40d9a2];
const TIPS: [&str; 18] = [
    "",
    "Click through  ·  D",
    "Pen  ·  P",
    "Eraser  ·  E",
    "Coral  ·  1",
    "Blue  ·  2",
    "Gold  ·  3",
    "Mint  ·  4",
    "Thinner",
    "Brush size",
    "Thicker",
    "Undo  ·  Ctrl+Z",
    "Redo  ·  Ctrl+Y",
    "Board",
    "Hide ink",
    "Clear ink",
    "Saved boards  ·  Ctrl+O",
    "Quit Glassboard",
];
// Segoe MDL2 Assets
const ICONS: [u16; 18] = [
    0, 0xe962, 0xe70f, 0xe75c, 0, 0, 0, 0, 0xe738, 0, 0xe710, 0xe7a7, 0xe7a6, 0xe7f4, 0xe7b3,
    0xe74d, 0xe8b7, 0xe711,
];
const WIDTHS: [i32; 18] = [
    50, 40, 40, 40, 32, 32, 32, 32, 32, 32, 32, 40, 40, 40, 40, 40, 40, 36,
];
pub const HEIGHT: i32 = 58;
#[derive(Default)]
pub(super) struct Grip {
    collapsed: bool,
    hot: bool,
    pub(super) press: Option<POINT>,
    moved: bool,
}
impl App {
    pub(super) fn on_grip(&self, x: i32) -> bool {
        (0..if self.grip.collapsed { HEIGHT } else { left(1) }).contains(&x)
    }
    pub(super) unsafe fn press_grip(&mut self) {
        self.dismiss();
        let mut point = POINT::default();
        GetCursorPos(&mut point);
        ScreenToClient(self.bar, &mut point);
        self.grip.press = Some(point);
        self.grip.moved = false;
        SetCapture(self.bar);
    }
    pub(super) unsafe fn move_grip(&mut self) {
        let Some(origin) = self.grip.press else {
            return;
        };
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        let mut bar = RECT::default();
        GetWindowRect(self.bar, &mut bar);
        let (x, y) = (pt.x - origin.x, pt.y - origin.y);
        if (x - bar.left).abs().max((y - bar.top).abs()) >= 5 {
            self.grip.moved = true
        }
        if self.grip.moved {
            SetWindowPos(
                self.bar,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE,
            );
        }
    }
    pub(super) unsafe fn release_grip(&mut self) {
        self.grip.press = None;
        ReleaseCapture();
        if !self.grip.moved {
            self.grip.collapsed = !self.grip.collapsed;
            let w = if self.grip.collapsed { HEIGHT } else { width() };
            let mut rect = RECT::default();
            GetWindowRect(self.bar, &mut rect);
            let mut monitor = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as _,
                ..Default::default()
            };
            if GetMonitorInfoW(
                MonitorFromWindow(self.bar, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            ) != 0
            {
                let work = monitor.rcWork;
                rect.left = rect.left.min(work.right - w).max(work.left);
                rect.top = rect.top.min(work.bottom - HEIGHT).max(work.top);
            }
            SetWindowPos(
                self.bar,
                null_mut(),
                rect.left,
                rect.top,
                w,
                HEIGHT,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
            InvalidateRect(self.bar, null(), 0);
        }
        SetTimer(self.bar, 1, 32, None);
        self.track();
    }
}
fn group(item: usize) -> usize {
    if (8..=10).contains(&item) {
        9
    } else {
        item
    }
}
unsafe fn draw_grip(dc: HDC, grip: &Grip) {
    let x = if grip.collapsed && !grip.hot { 29 } else { 20 };
    for dx in [-4, 2] {
        for y in [21, 28, 35] {
            pill(
                dc,
                x + dx,
                y,
                3,
                3,
                3,
                if grip.hot { WHITE } else { 0xaaaeb9 },
            );
        }
    }
    if grip.hot {
        // Clip a disk to its right half, leaving the grip itself unobstructed.
        let state = SaveDC(dc);
        IntersectClipRect(dc, 32, 9, 53, 49);
        pill(dc, 13, 10, 38, 38, 38, 0x596578);
        RestoreDC(dc, state);
        text(
            dc,
            40,
            29,
            if grip.collapsed {
                "\u{e76c}"
            } else {
                "\u{e76b}"
            },
            12,
            WHITE,
            true,
        );
    }
}

const PW: i32 = 204;
const PH: i32 = 104;
pub(super) fn left(i: usize) -> i32 {
    8 + WIDTHS[..i].iter().sum::<i32>()
        + [4, 8, 11, 13, 16].iter().filter(|&&v| v <= i).count() as i32 * 12
}
pub fn width() -> i32 {
    left(18) + 8
}
pub fn hit(x: i32) -> usize {
    (0..18)
        .find(|&i| (left(i)..left(i) + WIDTHS[i]).contains(&x))
        .unwrap_or(0)
}
pub fn preview_hit(x: i32, y: i32) -> usize {
    if !(10..94).contains(&y) {
        return 0;
    }
    match x {
        10..=97 => 21,
        106..=193 => 20,
        _ => 0,
    }
}
const PRESETS: [u32; 8] = [
    0xffffffff, 0xff121216, 0xffff656a, 0xffff9c38, 0xffffcf49, 0xff40d9a2, 0xff55abff, 0xffae83ff,
];
#[derive(Default)]
pub(super) struct Picker {
    pub(super) drag: u8,
    hue: f32,
    sat: f32,
    value: f32,
}
impl Picker {
    pub(super) fn from_color(c: u32) -> Self {
        let [_, r, g, b] = c.to_be_bytes().map(|v| v as f32 / 255.);
        let value = r.max(g).max(b);
        let d = value - r.min(g).min(b);
        let hue = if d == 0. {
            0.
        } else if value == r {
            ((g - b) / d).rem_euclid(6.)
        } else if value == g {
            2. + (b - r) / d
        } else {
            4. + (r - g) / d
        };
        Self {
            drag: 0,
            hue: hue / 6.,
            sat: if value == 0. { 0. } else { d / value },
            value,
        }
    }
    pub(super) fn color(&self) -> u32 {
        hsv(self.hue, self.sat, self.value)
    }
}
fn hsv(h: f32, s: f32, v: f32) -> u32 {
    let channel = |offset: f32| {
        let k = (offset + h * 6.) % 6.;
        (255. * v * (1. - s * k.min(4. - k).clamp(0., 1.))).round() as u8
    };
    u32::from_be_bytes([255, channel(5.), channel(3.), channel(1.)])
}
fn interactive(id: usize) -> bool {
    matches!(id, 4..=10 | 13)
}
fn preset_hit(x: i32, y: i32) -> Option<usize> {
    ((12..268).contains(&x) && (8..40).contains(&y)).then(|| ((x - 12) / 32) as usize)
}
impl App {
    pub(super) fn max_size(&self) -> i32 {
        if self.erase {
            128
        } else {
            24
        }
    }
    pub(super) unsafe fn popup_down(&mut self, p: (i32, i32)) {
        let (x, y) = p;
        match self.showing {
            library::PANEL => self.library_click(p),
            13 => {
                let id = preview_hit(x, y);
                if id != 0 {
                    self.command(id)
                }
            }
            9 => self.picker.drag = 1,
            4..=7 => {
                let slot = self.showing - 4;
                if (46..160).contains(&x) && (192..224).contains(&y) {
                    self.begin_edit(self.showing);
                    return;
                }
                if let Some(i) = preset_hit(x, y) {
                    self.colors[slot] = PRESETS[i];
                    self.command(slot + 4);
                } else if (10..=270).contains(&x) && (44..=155).contains(&y) {
                    self.picker.drag = 2
                } else if (8..=272).contains(&x) && (158..=187).contains(&y) {
                    self.picker.drag = 3
                } else if (172..=266).contains(&x) && (192..=224).contains(&y) {
                    self.colors[slot] = self.picker.color();
                    self.command(slot + 4);
                }
            }
            _ => {}
        }
        if self.picker.drag != 0 {
            SetCapture(self.popup);
            self.adjust(p);
        }
    }
    pub(super) unsafe fn adjust(&mut self, (x, y): (i32, i32)) {
        let t = |n: i32, len: i32| n.clamp(0, len) as f32 / len as f32;
        match self.picker.drag {
            1 => {
                self.sizes[self.erase as usize] =
                    1 + (t(x - 20, 200) * (self.max_size() - 1) as f32).round() as i32;
                InvalidateRect(self.bar, null(), 0);
            }
            2 => {
                self.picker.sat = t(x - 16, 248);
                self.picker.value = 1. - t(y - 48, 104);
            }
            3 => self.picker.hue = t(x - 16, 248),
            _ => return,
        }
        InvalidateRect(self.popup, null(), 0);
    }
}
unsafe fn controls(app: &App, dc: HDC) {
    if matches!(app.showing, 8..=10) {
        let pos = 200 * (app.size() - 1) / (app.max_size() - 1);
        pill(dc, 20, 17, 200, 5, 5, 0x858999);
        if pos > 0 {
            pill(dc, 20, 17, pos, 5, 5, BLUE)
        }
        pill(dc, 10 + pos, 10, 20, 20, 20, 0x303542);
        pill(dc, 11 + pos, 11, 18, 18, 18, WHITE);
        return;
    }
    let picker = &app.picker;
    for (i, c) in PRESETS.iter().enumerate() {
        let x = 28 + i as i32 * 32;
        if *c == picker.color() || app.preview == i + 1 {
            pill(dc, x - 14, 10, 28, 28, 28, WHITE);
            pill(dc, x - 12, 12, 24, 24, 24, 0x21242a);
        }
        pill(dc, x - 10, 14, 20, 20, 20, *c);
    }
    // Draw the SV plane and hue strip in a single DIB transfer.
    let mut plane = Vec::with_capacity(249 * 131);
    for y in 0..131 {
        for x in 0..249 {
            let t = x as f32 / 248.;
            let c = match y {
                0..=104 => hsv(picker.hue, t, 1. - y as f32 / 104.),
                118..=130 => hsv(t, 1., 1.),
                _ => 0,
            };
            plane.push(if c == 0xff000000 {
                0x010101
            } else {
                c & 0xffffff
            });
        }
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as _,
            biWidth: 249,
            biHeight: -131,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    StretchDIBits(
        dc,
        16,
        48,
        249,
        131,
        0,
        0,
        249,
        131,
        plane.as_ptr().cast(),
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
    for (x, y, color) in [
        (
            16 + (248. * picker.sat) as i32,
            48 + (104. * (1. - picker.value)) as i32,
            picker.color(),
        ),
        (
            16 + (248. * picker.hue) as i32,
            172,
            hsv(picker.hue, 1., 1.),
        ),
    ] {
        pill(dc, x - 8, y - 8, 16, 16, 16, 0x333333);
        pill(dc, x - 7, y - 7, 14, 14, 14, WHITE);
        pill(
            dc,
            x - 5,
            y - 5,
            10,
            10,
            10,
            if color == 0xff000000 { 0x010101 } else { color },
        );
    }
    pill(
        dc,
        16,
        196,
        24,
        24,
        24,
        if picker.color() == 0xff000000 {
            0x010101
        } else {
            picker.color()
        },
    );
    pill(dc, 46, 193, 114, 30, 16, 0x393e4a);
    text(
        dc,
        103,
        208,
        &format!("#{:06X}", picker.color() & 0xffffff),
        14,
        WHITE,
        false,
    );
    pill(dc, 172, 192, 94, 32, 32, BLUE);
    text(dc, 219, 208, "Use color", 14, WHITE, false);
}

fn radius(height: i32) -> i32 {
    if height == HEIGHT {
        height / 2
    } else {
        16
    }
}

impl App {
    pub(super) unsafe fn dismiss(&mut self) {
        if self.picker.drag != 0 {
            self.picker.drag = 0;
            ReleaseCapture();
        }
        KillTimer(self.bar, 1);
        ShowWindow(self.popup, SW_HIDE);
        self.showing = 0;
        self.hover = 0;
        self.swatch_clicked = false;
        self.preview = 0;
        InvalidateRect(self.bar, null(), 0);
    }
    pub(super) unsafe fn track(&mut self) {
        if self.showing == library::PANEL {
            return;
        }
        if self.editor.field != 0 {
            if GetFocus() != self.editor.input {
                self.finish_edit(false);
            }
            return;
        }
        if self.picker.drag != 0 || self.grip.press.is_some() {
            return;
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        let mut bar = RECT::default();
        GetWindowRect(self.bar, &mut bar);
        let mut pop = RECT::default();
        GetWindowRect(self.popup, &mut pop);
        let in_bar = (bar.top..bar.bottom).contains(&pt.y) && (bar.left..bar.right).contains(&pt.x);
        let grip = in_bar && self.on_grip(pt.x - bar.left);
        if grip != self.grip.hot {
            self.grip.hot = grip;
            InvalidateRect(self.bar, null(), 0);
        }
        if grip {
            if self.hover != 0 {
                self.dismiss();
                SetTimer(self.bar, 1, 32, None);
            }
            return;
        }
        let raw = if in_bar { hit(pt.x - bar.left) } else { 0 };
        let item = group(raw);
        if item == 9 && self.size_hot != raw {
            self.size_hot = raw;
            InvalidateRect(self.bar, null(), 0);
        }
        // Include the gap so a diagonal movement to either card keeps it open.
        if interactive(self.showing)
            && (pop.left..pop.right).contains(&pt.x)
            && (pop.top.min(bar.top)..pop.bottom.max(bar.bottom)).contains(&pt.y)
        {
            if (bar.top..bar.bottom).contains(&pt.y) {
                if item == self.showing {
                    self.since = Instant::now();
                }
                if self.since.elapsed().as_millis() < 220 {
                    return;
                }
            } else {
                let (x, y) = (pt.x - pop.left, pt.y - pop.top);
                let id = if self.showing == 13 {
                    preview_hit(x, y)
                } else {
                    preset_hit(x, y).map_or(0, |i| i + 1)
                };
                if id != self.preview {
                    self.preview = id;
                    InvalidateRect(self.popup, null(), 0);
                }
                return;
            }
        }
        if item == 0 {
            self.dismiss();
            return;
        }
        if item != self.hover {
            self.swatch_clicked = false;
            self.hover = item;
            self.since = Instant::now();
            self.showing = 0;
            self.preview = 0;
            ShowWindow(self.popup, SW_HIDE);
            InvalidateRect(self.bar, null(), 0);
        }
        let delay = match item {
            4..=7 if !self.swatch_clicked => return,
            4..=7 => 400,
            _ if interactive(item) => 160,
            _ => 470,
        };
        if self.showing != 0 || self.since.elapsed().as_millis() < delay {
            return;
        }
        self.open_popup(item);
    }
    pub(super) unsafe fn open_popup(&mut self, item: usize) {
        let mut bar = RECT::default();
        GetWindowRect(self.bar, &mut bar);
        self.showing = item;
        let item = if item == library::PANEL { 16 } else { item };
        self.hover = item;
        let (w, h) = match self.showing {
            library::PANEL => (library::WIDTH, library::HEIGHT),
            13 => (PW, PH),
            9 => (240, 40),
            4..=7 => {
                self.picker = Picker::from_color(self.colors[item - 4]);
                (280, 234)
            }
            _ => (154, 34),
        };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as _,
            ..Default::default()
        };
        let anchor = POINT {
            x: bar.left + left(item) + WIDTHS[item] / 2,
            y: bar.top + HEIGHT / 2,
        };
        GetMonitorInfoW(
            MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST),
            &mut info,
        );
        let work = info.rcWork;
        let x = (anchor.x - w / 2)
            .min(work.right - w - 4)
            .max(work.left + 4);
        let above = bar.top - h - 8;
        let y = if above >= work.top {
            above
        } else {
            (bar.bottom + 8).min(work.bottom - h).max(work.top)
        };
        // Only the per-pixel alpha mask defines the rounded popup edges.
        SetWindowPos(
            self.popup,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(self.popup, null(), 0);
    }
}
fn rgb(c: u32) -> u32 {
    (c & 0xff00) | ((c >> 16) & 255) | ((c & 255) << 16)
}
pub(super) unsafe fn pill(dc: HDC, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
    let brush = CreateSolidBrush(rgb(c));
    let old = SelectObject(dc, brush);
    if w == h && r >= w {
        Ellipse(dc, x, y, x + w, y + h);
    } else {
        RoundRect(dc, x, y, x + w, y + h, r, r);
    }
    SelectObject(dc, old);
    DeleteObject(brush);
}
pub(super) unsafe fn text(dc: HDC, x: i32, y: i32, s: &str, size: i32, c: u32, icon: bool) {
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        if icon { 400 } else { 600 },
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        if icon {
            w!("Segoe MDL2 Assets")
        } else {
            w!("Segoe UI")
        },
    );
    let prev = SelectObject(dc, font);
    SetTextColor(dc, rgb(c));
    let mut chars: Vec<u16> = s.encode_utf16().collect();
    let mut rect = RECT {
        left: x - 90,
        right: x + 90,
        top: y - 16,
        bottom: y + 16,
    };
    DrawTextW(
        dc,
        chars.as_mut_ptr(),
        chars.len() as _,
        &mut rect,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
    SelectObject(dc, prev);
    DeleteObject(font);
}

const WHITE: u32 = 0xf7f8ff;
const BLUE: u32 = 0x2085fa;
unsafe fn tools(app: &App, dc: HDC) {
    draw_grip(dc, &app.grip);
    if app.grip.collapsed {
        return;
    }
    for i in [4, 8, 11, 13, 16] {
        pill(dc, left(i) - 6, 17, 1, 24, 1, 0x696b73)
    }
    for i in 1..18 {
        let x = left(i) + WIDTHS[i] / 2;
        let selected = match i {
            1 => !app.draw,
            2 => app.draw && !app.erase,
            3 => app.draw && app.erase,
            13 => app.canvas.board != 0,
            14 => app.canvas.hidden,
            _ => false,
        };
        let hot = if app.hover == 9 {
            app.size_hot == i
        } else {
            app.hover == i
        };
        if (4..8).contains(&i) {
            if i == 4 + app.color && !app.erase || hot {
                pill(
                    dc,
                    x - 14,
                    15,
                    28,
                    28,
                    28,
                    if hot { 0xbfcaff } else { WHITE },
                );
                pill(dc, x - 12, 17, 24, 24, 24, 0x262932);
            }
            pill(
                dc,
                x - 10,
                19,
                20,
                20,
                20,
                if app.colors[i - 4] == 0xff000000 {
                    0x010101
                } else {
                    app.colors[i - 4]
                },
            );
        } else if i == 9 {
            pill(
                dc,
                x - 16,
                15,
                32,
                28,
                14,
                if hot { 0x596578 } else { 0x383d48 },
            );
            text(dc, x, 28, &app.size().to_string(), 15, WHITE, false);
        } else {
            if selected || hot {
                let d = WIDTHS[i].min(38) - 4;
                pill(
                    dc,
                    x - d / 2,
                    29 - d / 2,
                    d,
                    d,
                    d,
                    if hot && i == 17 {
                        0xe9524e
                    } else if selected {
                        if hot {
                            0x419bff
                        } else {
                            BLUE
                        }
                    } else {
                        0x565963
                    },
                );
            }
            let code = if i == 14 && app.canvas.hidden {
                0xed1a
            } else {
                ICONS[i]
            };
            text(
                dc,
                x,
                29,
                &String::from_utf16_lossy(&[code]),
                if matches!(i, 8 | 10 | 17) { 14 } else { 18 },
                if i == 15 && !hot { 0xff9893 } else { WHITE },
                true,
            );
        }
    }
}
unsafe fn options(app: &App, dc: HDC) {
    if app.showing == library::PANEL {
        library::paint(app, dc);
        return;
    }
    if matches!(app.showing, 4..=10) {
        controls(app, dc);
        return;
    }
    if app.showing != 13 {
        let tip = if app.showing == 14 && app.canvas.hidden {
            "Show ink"
        } else {
            TIPS[app.showing]
        };
        text(dc, 77, 16, tip, 14, WHITE, false);
        return;
    }
    for (id, x, label, bg, fg) in [
        (21, 10, "Light", 0xfaf9f5, 0x242732),
        (20, 106, "Dark", 0x191c26, WHITE),
    ] {
        let current = app.canvas.board == id - 19;
        pill(
            dc,
            x,
            10,
            88,
            84,
            20,
            if app.preview == id {
                0x83bfff
            } else if current {
                BLUE
            } else {
                0x656872
            },
        );
        pill(dc, x + 2, 12, 84, 80, 17, bg);
        for row in 0..4 {
            for col in 0..7 {
                pill(
                    dc,
                    x + 13 + col * 10,
                    21 + row * 10,
                    2,
                    2,
                    2,
                    if id == 21 { 0xd6d5d1 } else { 0x494d58 },
                )
            }
        }
        if current {
            pill(dc, x + 32, 25, 24, 24, 24, BLUE);
            text(dc, x + 44, 37, "\u{e73e}", 13, WHITE, true);
        }
        text(dc, x + 44, 72, label, 14, fg, false);
    }
}
pub unsafe fn paint(app: &App, h: HWND) {
    let mut ps = PAINTSTRUCT::default();
    BeginPaint(h, &mut ps);
    let mut rect = RECT::default();
    GetClientRect(h, &mut rect);
    let (w, height) = (rect.right, rect.bottom);
    let dc = CreateCompatibleDC(null_mut());
    let scale = SCALE;
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as _,
        biWidth: w * scale,
        biHeight: -height * scale,
        biPlanes: 1,
        biBitCount: 32,
        ..Default::default()
    };
    let mut data = null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
    if bitmap.is_null() {
        DeleteDC(dc);
        EndPaint(h, &ps);
        return;
    }
    let old = SelectObject(dc, bitmap);
    SelectObject(dc, GetStockObject(NULL_PEN));
    SetBkMode(dc, TRANSPARENT as _);
    SetMapMode(dc, MM_ANISOTROPIC as _);
    SetWindowExtEx(dc, 1, 1, null_mut());
    SetViewportExtEx(dc, SCALE, SCALE, null_mut());
    PatBlt(dc, 0, 0, w, height, BLACKNESS);
    if h == app.bar {
        tools(app, dc)
    } else {
        options(app, dc)
    }
    SetMapMode(dc, MM_TEXT as _);
    GdiFlush();
    let pixels =
        std::slice::from_raw_parts_mut(data.cast::<u32>(), (w * height * SCALE * SCALE) as usize);
    finish_glass(pixels, w, height);
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as _,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as _,
    };
    UpdateLayeredWindow(
        h,
        null_mut(),
        null(),
        &SIZE { cx: w, cy: height },
        dc,
        &POINT::default(),
        0,
        &blend,
        ULW_ALPHA,
    );
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
    EndPaint(h, &ps);
}

// Render controls at 4x resolution and average premultiplied samples into the
// top-left of the same DIB. The source rows always lie ahead of the output.
const SCALE: i32 = 4;
fn finish_glass(pixels: &mut [u32], w: i32, h: i32) {
    let stride = w * SCALE;
    let r = radius(h) as f32;
    for y in 0..h {
        let t = (y as f32 + 0.5) / h as f32;
        let light = (1. - t).powi(3);
        let tone = 22. + light * 55.;
        let alpha = if h == HEIGHT {
            0.64 + 0.14 * t * t
        } else {
            0.83
        };
        let bg = [
            (tone + 14.) * alpha,
            (tone + 5.) * alpha,
            tone * alpha,
            255. * alpha,
        ];
        for x in 0..w {
            let dx = (r - x.min(w - 1 - x) as f32 - 0.5).max(0.);
            let dy = (r - y.min(h - 1 - y) as f32 - 0.5).max(0.);
            let depth = r - dx.hypot(dy);
            let cover = (depth + 0.5).clamp(0., 1.);
            if cover == 0. {
                pixels[(y * stride + x) as usize] = 0;
                continue;
            }
            let mut sums = [0u32; 4];
            for j in 0..SCALE {
                let start = ((y * SCALE + j) * stride + x * SCALE) as usize;
                for &p in &pixels[start..start + SCALE as usize] {
                    if p & 0xffffff != 0 {
                        sums[0] += p & 255;
                        sums[1] += (p >> 8) & 255;
                        sums[2] += (p >> 16) & 255;
                        sums[3] += 1;
                    }
                }
            }
            let count = (SCALE * SCALE) as f32;
            let empty = count - sums[3] as f32;
            sums[3] *= 255;
            let mut out = 0;
            for k in 0..4 {
                let channel = (sums[k] as f32 + empty * bg[k]) * cover / count;
                out |= (channel.round() as u32) << (8 * k);
            }
            pixels[(y * stride + x) as usize] = out;
        }
    }
}

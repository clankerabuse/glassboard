use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

type Point = (i32, i32);
#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct Stroke {
    color: Option<u32>,
    width: i32,
    points: Vec<Point>,
}

pub struct Canvas {
    size: SIZE,
    origin: POINT,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    history: Vec<Stroke>,
    redo: Vec<Stroke>,
    active: bool,
    pub dirty: bool,
    pub board: usize,
    pub hidden: bool,
}

impl Canvas {
    pub unsafe fn new() -> std::io::Result<Self> {
        let size = SIZE {
            cx: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            cy: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        };
        let origin = POINT {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
        };
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as _,
            biWidth: size.cx,
            biHeight: -size.cy,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let dc = CreateCompatibleDC(null_mut());
        let mut data = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
        if dc.is_null() || bitmap.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let old = SelectObject(dc, bitmap);
        Ok(Self {
            size,
            origin,
            dc,
            bitmap,
            old,
            bits: data.cast(),
            history: vec![],
            redo: vec![],
            active: false,
            dirty: false,
            board: 0,
            hidden: false,
        })
    }
    pub unsafe fn present(&self, h: HWND) -> bool {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as _,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as _,
        };
        UpdateLayeredWindow(
            h,
            null_mut(),
            &self.origin,
            &self.size,
            self.dc,
            &POINT::default(),
            0,
            &blend,
            ULW_ALPHA,
        ) != 0
    }
    // Alpha one keeps empty pixels hit-testable in drawing mode.
    fn background(&self) -> u32 {
        [0x01000000, 0xff191c26, 0xfffaf9f5][self.board]
    }
    pub fn replay(&mut self) {
        let bg = self.background();
        let size = self.size;
        let pixels = unsafe {
            std::slice::from_raw_parts_mut(self.bits, size.cx as usize * size.cy as usize)
        };
        pixels.fill(bg);
        if !self.hidden {
            for stroke in &self.history {
                let mut prev = stroke.points[0];
                for &p in &stroke.points {
                    segment(
                        pixels,
                        size,
                        prev,
                        p,
                        stroke.width,
                        stroke.color.unwrap_or(bg),
                    );
                    prev = p;
                }
            }
        }
    }
    pub fn start(&mut self, p: Point, color: Option<u32>, width: i32) {
        if self.hidden {
            self.hidden = false;
            self.replay()
        }
        self.redo.clear();
        self.history.push(Stroke {
            color,
            width,
            points: vec![],
        });
        self.dirty = true;
        self.active = true;
        self.extend(p);
    }
    pub fn extend(&mut self, p: Point) -> bool {
        if !self.active {
            return false;
        }
        let bg = self.background();
        let s = self.history.last_mut().unwrap();
        let a = s.points.last().copied().unwrap_or(p);
        s.points.push(p);
        let pixels = unsafe {
            std::slice::from_raw_parts_mut(self.bits, self.size.cx as usize * self.size.cy as usize)
        };
        segment(pixels, self.size, a, p, s.width, s.color.unwrap_or(bg));
        true
    }
    pub fn end(&mut self) {
        self.active = false
    }
    pub fn undo(&mut self, redo: bool) {
        self.end();
        let (from, to) = if redo {
            (&mut self.redo, &mut self.history)
        } else {
            (&mut self.history, &mut self.redo)
        };
        if let Some(s) = from.pop() {
            self.dirty = true;
            to.push(s);
            self.replay()
        }
    }
    pub fn clear(&mut self) {
        self.end();
        self.redo.clear();
        self.dirty = true;
        self.redo.extend(self.history.drain(..).rev());
        self.replay()
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

// Distance to the nearest point on a line gives round caps and a soft one-pixel edge.
fn segment(px: &mut [u32], size: SIZE, (x, y): Point, (u, v): Point, width: i32, color: u32) {
    let pad = width / 2 + 2;
    let dx = (u - x) as f32;
    let dy = (v - y) as f32;
    let denom = (dx * dx + dy * dy).max(1.);
    for j in (y.min(v) - pad).max(0)..(y.max(v) + pad).min(size.cy) {
        for i in (x.min(u) - pad).max(0)..(x.max(u) + pad).min(size.cx) {
            let a = (i - x) as f32;
            let b = (j - y) as f32;
            let t = ((a * dx + b * dy) / denom).clamp(0., 1.);
            let d = ((a - t * dx).powi(2) + (b - t * dy).powi(2)).sqrt();
            let coverage = (width as f32 * 0.5 + 0.5 - d).clamp(0., 1.);
            if coverage == 0. {
                continue;
            }
            let dest = &mut px[(j * size.cx + i) as usize];
            if coverage == 1. {
                *dest = color;
                continue;
            }
            let mut out = 0;
            for shift in [0, 8, 16, 24] {
                let src = ((color >> shift) & 255) as f32;
                let old = ((*dest >> shift) & 255) as f32;
                out |= ((old + (src - old) * coverage).round() as u32) << shift;
            }
            *dest = out;
        }
    }
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Board {
    version: u8,
    pub label: String,
    size: (i32, i32),
    pub background: usize,
    strokes: Vec<Stroke>,
}
impl Canvas {
    pub fn snapshot(&self, label: String) -> Board {
        Board {
            version: 1,
            label,
            size: (self.size.cx, self.size.cy),
            background: self.board,
            strokes: self.history.clone(),
        }
    }
    pub fn restore(&mut self, board: Board) {
        self.end();
        self.redo.clear();
        self.hidden = false;
        self.board = board.background;
        self.history = board.fit(self.size);
        self.replay();
        self.dirty = false;
    }
}
impl Board {
    pub fn validate(&self) -> std::io::Result<()> {
        if self.version != 1
            || self.background > 2
            || !(1..=100000).contains(&self.size.0)
            || !(1..=100000).contains(&self.size.1)
            || self.strokes.iter().any(|s| {
                s.points.is_empty()
                    || !(1..=128).contains(&s.width)
                    || s.points
                        .iter()
                        .any(|&(x, y)| x.unsigned_abs() > 100000 || y.unsigned_abs() > 100000)
            })
        {
            return Err(std::io::Error::other("Invalid board"));
        }
        Ok(())
    }
    fn fit(mut self, size: SIZE) -> Vec<Stroke> {
        let scale = (size.cx as f64 / self.size.0 as f64)
            .min(size.cy as f64 / self.size.1 as f64)
            .min(1.);
        let dx = (size.cx as f64 - self.size.0 as f64 * scale) * 0.5;
        let dy = (size.cy as f64 - self.size.1 as f64 * scale) * 0.5;
        for s in &mut self.strokes {
            s.width = ((s.width as f64 * scale).round() as i32).max(1);
            for (x, y) in &mut s.points {
                *x = (*x as f64 * scale + dx).round() as i32;
                *y = (*y as f64 * scale + dy).round() as i32;
            }
        }
        self.strokes
    }
    pub fn thumbnail(self, w: i32, h: i32) -> Vec<u32> {
        let bg = [0xff596172, 0xff191c26, 0xfffaf9f5][self.background];
        let mut pixels = vec![bg; (w * h) as usize];
        let size = SIZE { cx: w, cy: h };
        for s in self.fit(size) {
            let mut prev = s.points[0];
            for p in s.points {
                segment(&mut pixels, size, prev, p, s.width, s.color.unwrap_or(bg));
                prev = p;
            }
        }
        // Toolbar compositing reserves RGB zero for empty pixels.
        for p in &mut pixels {
            if *p & 0xffffff == 0 {
                *p = 0x010101
            }
        }
        pixels
    }
}

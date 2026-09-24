use crate::font8x8::FONT8X8;
use boot_info::FrameBufferInfo;

const FONT_SCALE: u32 = 2;
const FONT_RAW_SIZE: u32 = 8;
pub const FONT_SIZE: u32 = FONT_RAW_SIZE * FONT_SCALE;

pub struct FrameBuffer {
    pub base: u64,
    pub width: u32,
    pub height: u32,
}

impl FrameBuffer {
    pub fn new(info: &FrameBufferInfo) -> FrameBuffer {
        FrameBuffer {
            base: info.base,
            width: info.width,
            height: info.height,
        }
    }

    #[inline]
    fn xy2addr(&self, x: u32, y: u32) -> *mut u32 {
        (self.base + (y * self.width + x) as u64 * core::mem::size_of::<u32>() as u64) as *mut u32
    }

    pub fn clear(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                unsafe {
                    *self.xy2addr(x, y) = 0;
                }
            }
        }
    }

    pub fn _write_pixel(&self, x: u32, y: u32, val: u32) {
        unsafe {
            *self.xy2addr(x, y) = val;
        }
    }

    pub fn write_rect(&self, left: u32, right: u32, top: u32, bottom: u32, val: u32) {
        for x in left..=right {
            for y in top..=bottom {
                unsafe {
                    *self.xy2addr(x, y) = val;
                }
            }
        }
    }

    pub fn write_char(&self, x: u32, y: u32, c: char) {
        let code = c as usize;
        let glyph = if code < 128 {
            FONT8X8[code]
        } else {
            FONT8X8[0]
        };

        for (yi, byte) in glyph.iter().enumerate() {
            for xi in 0..FONT_RAW_SIZE {
                self.write_rect(
                    x + FONT_SCALE * xi,
                    x + FONT_SCALE * xi + FONT_SCALE - 1,
                    y + FONT_SCALE * yi as u32,
                    y + FONT_SCALE * yi as u32 + FONT_SCALE - 1,
                    if (byte >> xi) & 1 == 1 { 0xcccccccc } else { 0 },
                );
            }
        }
    }

    pub fn write_str(&self, x: u32, y: u32, s: &str) {
        for (i, c) in s.chars().enumerate() {
            self.write_char(x + i as u32 * FONT_SIZE, y, c);
        }
    }
}

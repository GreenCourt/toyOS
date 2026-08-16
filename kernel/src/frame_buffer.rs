use boot_info::FrameBufferInfo;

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

    pub fn write_pixel(&self, x: u32, y: u32, val: u32) {
        unsafe {
            *self.xy2addr(x, y) = val;
        }
    }
}

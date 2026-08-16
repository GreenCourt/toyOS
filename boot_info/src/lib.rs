#![no_std]

#[repr(C)]
pub struct BootInfo {
    pub frame_buffer: FrameBufferInfo,
    pub frame_buffer_checksum: u64,
    pub memory_map: MemoryMap,
    pub memory_map_checksum: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameBufferInfo {
    pub base: u64,
    pub size: usize,
    pub width: u32,
    pub height: u32,
    pub pixels_per_scan_line: u32,
    pub pixel_format: PixelFormat,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PixelFormat {
    RgbReserved8BitPerColor = 0,
    BgrReserved8BitPerColor = 1,
    BitMask = 2,
    BltOnly = 3,
}

#[repr(C)]
pub struct MemoryMap {
    pub buffer: *const u8,
    pub buffer_size: usize,
    pub descriptor_size: usize,
    pub descriptor_count: usize,
}


#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryDescriptor {
    pub ty: u32,
    pub physical_start: u64,
    pub virtual_start: u64,
    pub number_of_pages: u64,
    pub attribute: u64,
}

impl MemoryMap {
    pub fn iter(&self) -> MemoryDescriptorIter {
        MemoryDescriptorIter {
            buffer: self.buffer,
            descriptor_size: self.descriptor_size,
            index: 0,
            count: self.descriptor_count,
        }
    }
    pub fn compute_checksum(&self) -> u64 {
        let slice = unsafe { core::slice::from_raw_parts(self.buffer, self.buffer_size) };
        fnv1a_hash(slice)
    }
}

pub struct MemoryDescriptorIter {
    buffer: *const u8,
    descriptor_size: usize,
    index: usize,
    count: usize,
}

impl Iterator for MemoryDescriptorIter {
    type Item = MemoryDescriptor;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.count {
            return None;
        }
        let ptr = unsafe {
            self.buffer.add(self.index * self.descriptor_size) as *const MemoryDescriptor
        };
        let desc = unsafe { core::ptr::read_unaligned(ptr) };
        self.index += 1;
        Some(desc)
    }
}

impl FrameBufferInfo {
    pub fn compute_checksum(&self) -> u64 {
        let bytes = unsafe {
            core::slice::from_raw_parts(
                self as *const FrameBufferInfo as *const u8,
                core::mem::size_of::<FrameBufferInfo>(),
            )
        };
        fnv1a_hash(bytes)
    }
}

pub fn fnv1a_hash(bytes: &[u8]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut hash = FNV_OFFSET;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

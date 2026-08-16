#![no_std]
#![no_main]
use boot_info::{BootInfo, FrameBufferInfo, MemoryMap};
use core::arch::asm;
use core::panic::PanicInfo;
use core::slice;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

fn outb(port: u16, val: u8) {
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") val);
    }
}

fn serial_print(s: &[u8]) {
    const COM1: u16 = 0x3F8;
    for &b in s {
        outb(COM1, b);
    }
}

fn serial_print_u64_dec(mut val: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    if val == 0 {
        i -= 1;
        buf[i] = b'0';
    } else {
        while val > 0 {
            i -= 1;
            buf[i] = b'0' + (val % 10) as u8;
            val /= 10;
        }
    }
    serial_print(&buf[i..]);
}

fn serial_print_u64_hex(mut val: u64) {
    let mut buf = [0u8; 16];
    let mut i = buf.len();
    if val == 0 {
        i -= 1;
        buf[i] = b'0';
    } else {
        while val > 0 {
            i -= 1;
            let digit = (val % 16) as u8;
            buf[i] = if digit < 10 {
                b'0' + digit
            } else {
                b'a' + (digit - 10)
            };
            val /= 16;
        }
    }
    serial_print(&buf[i..]);
}

fn serial_print_frame_buffer_info(frame_buffer: &FrameBufferInfo) {
    serial_print(b"--- Frame Buffer ---\n");

    serial_print(b"base=0x");
    serial_print_u64_hex(frame_buffer.base);
    serial_print(b" size=");
    serial_print_u64_dec(frame_buffer.size as u64);
    serial_print(b"\n");

    serial_print(b"width=");
    serial_print_u64_dec(frame_buffer.width as u64);
    serial_print(b" height=");
    serial_print_u64_dec(frame_buffer.height as u64);
    serial_print(b" pixels_per_scan_line=");
    serial_print_u64_dec(frame_buffer.pixels_per_scan_line as u64);
    serial_print(b"\n");

    serial_print(b"pixel_format=");
    serial_print_u64_dec(frame_buffer.pixel_format as u64);
    serial_print(b"\n");
    serial_print(b"--------------------\n");
}

fn _serial_print_memory_map(memory_map: &MemoryMap) {
    serial_print(b"--- Memory Map ---\n");
    serial_print(b"descriptor_count=");
    serial_print_u64_dec(memory_map.descriptor_count as u64);
    serial_print(b"\n");

    for desc in memory_map.iter() {
        serial_print(b"  type=");
        serial_print_u64_dec(desc.ty as u64);
        serial_print(b" phys=0x");
        serial_print_u64_hex(desc.physical_start);
        serial_print(b" pages=");
        serial_print_u64_dec(desc.number_of_pages);
        serial_print(b"\n");
    }
}

fn verify_boot_info(boot_info: &BootInfo) {
    let fb_ok = boot_info.frame_buffer.compute_checksum() == boot_info.frame_buffer_checksum;
    let mm_ok = boot_info.memory_map.compute_checksum() == boot_info.memory_map_checksum;

    if !fb_ok {
        serial_print(b"FATAL: frame buffer checksum mismatch\n");
    }
    if !mm_ok {
        serial_print(b"FATAL: memory map checksum mismatch\n");
    }

    if !fb_ok || !mm_ok {
        loop {
            unsafe {
                asm!("hlt");
            }
        }
    }
    serial_print(b"boot_info checksum matched\n");
}

#[unsafe(no_mangle)]
extern "sysv64" fn _start(boot_info: *const BootInfo) -> ! {
    serial_print(b"kernel started\n");

    let boot_info = unsafe { &*boot_info };
    verify_boot_info(boot_info);
    serial_print_frame_buffer_info(&boot_info.frame_buffer);

    // fill frame buffer
    let vram = unsafe {
        slice::from_raw_parts_mut(
            boot_info.frame_buffer.base as *mut u32,
            boot_info.frame_buffer.size / size_of::<u32>(),
        )
    };
    for (i, e) in vram.iter_mut().enumerate() {
        *e = if (i as u32 % boot_info.frame_buffer.width) > boot_info.frame_buffer.width / 2 {
            0x00aa00
        } else {
            0x0000aa
        };
    }

    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

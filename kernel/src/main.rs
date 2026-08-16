#![no_std]
#![no_main]
use boot_info::{BootInfo, FrameBufferInfo, MemoryMap};
use core::arch::asm;
use core::fmt::Write;
use core::panic::PanicInfo;
use core::writeln;

mod frame_buffer;
use frame_buffer::FrameBuffer;

mod serial_port;
use serial_port::SerialPort;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

fn write_frame_buffer_info(w: &mut impl Write, frame_buffer: &FrameBufferInfo) {
    writeln!(w, "--- Frame Buffer ---").unwrap();
    writeln!(w, "base=0x{:x}", frame_buffer.base).unwrap();
    writeln!(w, "size={}", frame_buffer.size).unwrap();
    writeln!(w, "width={}", frame_buffer.width).unwrap();
    writeln!(w, "height={}", frame_buffer.height).unwrap();
    writeln!(
        w,
        "pixels_per_scan_line={}",
        frame_buffer.pixels_per_scan_line
    )
    .unwrap();
    writeln!(w, "pixel_format={}", frame_buffer.pixel_format as u64).unwrap();
    writeln!(w, "--------------------").unwrap();
}

fn _write_memory_map(w: &mut impl Write, memory_map: &MemoryMap) {
    writeln!(w, "--- Memory Map ---").unwrap();
    writeln!(w, "descriptor_count={}", memory_map.descriptor_count as u64).unwrap();

    for desc in memory_map.iter() {
        writeln!(w, "  type={}", desc.ty as u64).unwrap();
        writeln!(w, "  phys=0x{:x}", desc.physical_start).unwrap();
        writeln!(w, "  pages={}", desc.number_of_pages).unwrap();
    }
}

fn verify_boot_info(boot_info: &BootInfo) -> Result<(), &str> {
    if boot_info.frame_buffer.compute_checksum() != boot_info.frame_buffer_checksum {
        return Err("frame buffer checksum mismatch");
    }
    if boot_info.memory_map.compute_checksum() != boot_info.memory_map_checksum {
        return Err("memory map checksum mismatch");
    }
    Ok(())
}

#[unsafe(no_mangle)]
extern "sysv64" fn _start(boot_info: *const BootInfo) -> ! {
    let mut serial = SerialPort;
    writeln!(serial, "kernel started").unwrap();

    let boot_info = unsafe { &*boot_info };
    verify_boot_info(boot_info).unwrap_or_else(|e| {
        writeln!(serial, "Fatal: {}", e).unwrap();
        loop {
            unsafe {
                core::arch::asm!("hlt");
            }
        }
    });

    write_frame_buffer_info(&mut serial, &boot_info.frame_buffer);

    // fill frame buffer
    let frame_buffer = FrameBuffer::new(&boot_info.frame_buffer);
    for y in 0..frame_buffer.height {
        for x in 0..frame_buffer.width {
            frame_buffer.write_pixel(
                x,
                y,
                if x < frame_buffer.width / 2 {
                    0x00aa00
                } else {
                    0x000aa
                },
            );
        }
    }

    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

#![no_std]
#![no_main]
use core::arch::asm;
use core::panic::PanicInfo;
use utf16_literal::utf16;

mod uefi;
use uefi::Status;
mod elf;

use boot_info::{BootInfo, FrameBufferInfo, MemoryMap};

const PAGE_SIZE: usize = 4096;

#[unsafe(no_mangle)]
extern "efiapi" fn efi_main(image: uefi::Handle, system_table: uefi::SystemTable) -> Status {
    let text_output = system_table.text_output();
    text_output.reset(false);
    text_output.output_string(utf16!("Bootloader started.\r\n\0").as_ptr());

    // get kernel size
    let kernel =
        unsafe { &*uefi::open_file(image, &system_table, utf16!("kernel.elf\0")).unwrap() };
    let kernel_size = uefi::get_file_size(kernel).unwrap();
    print_decimal(text_output, utf16!("Kernel Size: \0"), kernel_size);

    // read kernel from disk
    let file_num_pages = (kernel_size as usize).div_ceil(PAGE_SIZE);

    let mut file_buffer_addr: u64 = 0;
    let status = system_table.boot_services().allocate_pages(
        uefi::EFI_ALLOCATE_ANY_PAGES,
        uefi::EFI_LOADER_DATA,
        file_num_pages,
        &mut file_buffer_addr,
    );

    check_status(text_output, utf16!("allocate_pages\0"), status);
    print_hex(text_output, utf16!("Allocated addr: \0"), file_buffer_addr);

    let mut buffer_size = kernel_size as usize;
    let status = kernel.read(&mut buffer_size, file_buffer_addr as *mut core::ffi::c_void);
    check_status(text_output, utf16!("kernel.read\0"), status);

    let status = kernel.close();
    check_status(text_output, utf16!("kernel.close\0"), status);

    text_output.output_string(utf16!("Loading kernel.elf\r\n\0").as_ptr());

    // parse and load elf into RAM
    let elf_header = unsafe { &*(file_buffer_addr as *const elf::Elf64Ehdr) };
    let phdr_base = file_buffer_addr + elf_header.e_phoff;

    // Caluculate size to allocate_pages
    let mut load_start = u64::MAX;
    let mut load_end = 0u64;
    for i in 0..elf_header.e_phnum {
        let phdr_ptr =
            (phdr_base + (i as u64 * elf_header.e_phentsize as u64)) as *const elf::Elf64Phdr;
        let phdr = unsafe { &*phdr_ptr };
        if phdr.p_type != elf::PT_LOAD {
            continue;
        }
        let seg_start = phdr.p_paddr;
        let seg_end = phdr.p_paddr + phdr.p_memsz;
        if seg_start < load_start {
            load_start = seg_start;
        }
        if seg_end > load_end {
            load_end = seg_end;
        }
    }

    // align to page boundary
    let aligned_start = load_start & !(PAGE_SIZE as u64 - 1);
    let aligned_end = (load_end + PAGE_SIZE as u64 - 1) & !(PAGE_SIZE as u64 - 1);
    let total_pages = ((aligned_end - aligned_start) as usize) / PAGE_SIZE;

    // allocate pages
    let mut kernel_base = aligned_start;
    let status = system_table.boot_services().allocate_pages(
        uefi::EFI_ALLOCATE_ADDRESS,
        uefi::EFI_LOADER_DATA,
        total_pages,
        &mut kernel_base,
    );

    check_status(text_output, utf16!("allocate_pages\0"), status);
    print_hex(text_output, utf16!("Allocated addr: \0"), kernel_base);

    // copy segments
    for i in 0..elf_header.e_phnum {
        let phdr_ptr =
            (phdr_base + (i as u64 * elf_header.e_phentsize as u64)) as *const elf::Elf64Phdr;
        let phdr = unsafe { &*phdr_ptr };
        if phdr.p_type != elf::PT_LOAD {
            continue;
        }
        let src = (file_buffer_addr + phdr.p_offset) as *const u8;
        let dst = phdr.p_paddr as *mut u8;
        unsafe {
            core::ptr::copy_nonoverlapping(src, dst, phdr.p_filesz as usize);
            core::ptr::write_bytes(
                dst.add(phdr.p_filesz as usize),
                0,
                (phdr.p_memsz - phdr.p_filesz) as usize,
            );
        }
    }

    // get frame buffer info from GOP
    let gop = uefi::get_graphics_output_protocol(&system_table).unwrap();
    let mode = unsafe { &*gop.mode };
    let mode_info = unsafe { &*mode.info };

    let frame_buffer = FrameBufferInfo {
        base: mode.frame_buffer_base,
        size: mode.frame_buffer_size,
        width: mode_info.horizontal_resolution,
        height: mode_info.vertical_resolution,
        pixels_per_scan_line: mode_info.pixels_per_scan_line,
        pixel_format: mode_info.pixel_format,
    };

    text_output.output_string(utf16!("Frame buffer info acquired.\r\n\0").as_ptr());

    // get memory map and exit boot_services
    let mut map_key: usize = 0;
    let mut descriptor_size: usize = 0;
    let mut descriptor_version: u32 = 0;
    let mut final_memory_map_size: usize = 0;
    let mut exit_status = Status::InvalidParameter;

    const MEMORY_MAP_BUFFER_SIZE: usize = 4096 * 4;
    let mut memory_map_buffer: [u8; MEMORY_MAP_BUFFER_SIZE] = [0u8; MEMORY_MAP_BUFFER_SIZE];
    let mut memory_map_size = core::mem::size_of_val(&memory_map_buffer);

    const MAX_RETRIES: u32 = 3;

    for _ in 1..=MAX_RETRIES {
        text_output
            .output_string(utf16!("Try to get_memory_map and exit_boot_services.\r\n\0").as_ptr());

        let status = system_table.boot_services().get_memory_map(
            &mut memory_map_size,
            &mut memory_map_buffer as *mut u8,
            &mut map_key,
            &mut descriptor_size,
            &mut descriptor_version,
        );

        if status != Status::Success {
            continue;
        }

        final_memory_map_size = memory_map_size;

        // Do not call text_output here to keep the MemoryMap.

        exit_status = system_table
            .boot_services()
            .exit_boot_services(image, map_key);

        if exit_status == Status::Success {
            break;
        }
    }

    // If boot_services exited, text_output cannot be used.
    // check_status uses text_output only when exit_status is not Success.
    check_status(
        text_output,
        utf16!("exit_boot_services failed after retries\0"),
        exit_status,
    );

    // build BootInfo and jump to kernel entry point
    let memory_map = MemoryMap {
        buffer: &memory_map_buffer as *const u8,
        buffer_size: final_memory_map_size,
        descriptor_size,
        descriptor_count: final_memory_map_size / descriptor_size,
    };

    let frame_buffer_checksum = frame_buffer.compute_checksum();
    let memory_map_checksum = memory_map.compute_checksum();

    let boot_info = BootInfo {
        frame_buffer,
        frame_buffer_checksum,
        memory_map,
        memory_map_checksum,
    };

    let kernel_entry: extern "sysv64" fn(*const BootInfo) -> ! =
        unsafe { core::mem::transmute(elf_header.e_entry as usize) };

    kernel_entry(&boot_info);
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

fn u64_to_decimal_utf16(mut val: u64, buf: &mut [u16; 32]) -> &[u16] {
    let mut i = buf.len() - 1;
    buf[i] = 0; // null-terminated
    if val == 0 {
        i -= 1;
        buf[i] = '0' as u16;
    } else {
        while val > 0 && i > 0 {
            i -= 1;
            buf[i] = ('0' as u64 + (val % 10)) as u16;
            val /= 10;
        }
    }
    &buf[i..]
}

fn u64_to_hex_utf16(mut val: u64, buf: &mut [u16; 32]) -> &[u16] {
    let mut i = buf.len() - 1;
    buf[i] = 0; // null-terminated
    if val == 0 {
        i -= 1;
        buf[i] = '0' as u16;
    } else {
        while val > 0 && i > 0 {
            i -= 1;
            let digit = (val % 16) as u32;
            let c = if digit < 10 {
                '0' as u32 + digit
            } else {
                'a' as u32 + (digit - 10)
            };
            buf[i] = c as u16;
            val /= 16;
        }
    }
    &buf[i..]
}

fn check_status(text_output: &uefi::SimpleTextOutputProtocol, message: &[u16], status: Status) {
    if status != Status::Success {
        text_output.output_string(utf16!("BootService failed: \0").as_ptr());
        text_output.output_string(message.as_ptr());
        text_output.output_string(utf16!("\r\n\0").as_ptr());
        print_decimal(text_output, utf16!("ErrorStatus: \0"), status as u64);
        loop {
            unsafe {
                asm!("hlt");
            }
        }
    }
}

fn print_decimal(text_output: &uefi::SimpleTextOutputProtocol, prefix: &[u16], val: u64) {
    let mut buf = [0u16; 32];
    text_output.output_string(prefix.as_ptr());
    text_output.output_string(u64_to_decimal_utf16(val, &mut buf).as_ptr());
    text_output.output_string(utf16!("\r\n\0").as_ptr());
}

fn print_hex(text_output: &uefi::SimpleTextOutputProtocol, prefix: &[u16], val: u64) {
    let mut buf = [0u16; 32];
    text_output.output_string(prefix.as_ptr());
    text_output.output_string(utf16!("0x\0").as_ptr());
    text_output.output_string(u64_to_hex_utf16(val, &mut buf).as_ptr());
    text_output.output_string(utf16!("\r\n\0").as_ptr());
}

fn _print_memory_map(text_output: &uefi::SimpleTextOutputProtocol, memory_map: &MemoryMap) {
    let mut buf = [0u16; 32];

    text_output.output_string(utf16!("--- Memory Map ---\r\n\0").as_ptr());
    text_output.output_string(utf16!("descriptor_count=\0").as_ptr());
    text_output
        .output_string(u64_to_decimal_utf16(memory_map.descriptor_count as u64, &mut buf).as_ptr());
    text_output.output_string(utf16!("\r\n\0").as_ptr());

    for desc in memory_map.iter() {
        text_output.output_string(utf16!("  type=\0").as_ptr());
        text_output.output_string(u64_to_decimal_utf16(desc.ty as u64, &mut buf).as_ptr());

        text_output.output_string(utf16!(" phys=0x\0").as_ptr());
        text_output.output_string(u64_to_hex_utf16(desc.physical_start, &mut buf).as_ptr());

        text_output.output_string(utf16!(" pages=\0").as_ptr());
        text_output.output_string(u64_to_decimal_utf16(desc.number_of_pages, &mut buf).as_ptr());

        text_output.output_string(utf16!("\r\n\0").as_ptr());
    }
}

use core::ffi::c_void;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct EfiGuid {
    pub data0: u32,
    pub data1: u16,
    pub data2: u16,
    pub data3: [u8; 8],
}

const EFI_OPEN_PROTOCOL_GET_PROTOCOL: u32 = 0x00000002;
const EFI_FILE_MODE_READ: u64 = 0x0000000000000001;

pub const EFI_ALLOCATE_ANY_PAGES: u32 = 0;
pub const EFI_ALLOCATE_ADDRESS: u32 = 2;
pub const EFI_LOADER_DATA: u32 = 6;

pub const EFI_LOADED_IMAGE_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data0: 0x5B1B31A1,
    data1: 0x9562,
    data2: 0x11d2,
    data3: [0x8E, 0x3F, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

const EFI_SIMPLE_FILE_SYSTEM_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data0: 0x964e5b22,
    data1: 0x6459,
    data2: 0x11d2,
    data3: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

const EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data0: 0x9042a9de,
    data1: 0x23dc,
    data2: 0x4a38,
    data3: [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
};

const EFI_FILE_INFO_ID: EfiGuid = EfiGuid {
    data0: 0x9576e92,
    data1: 0x6d3f,
    data2: 0x11d2,
    data3: [0x8e, 0x39, 0x0, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Handle(*mut c_void);

#[repr(usize)]
#[allow(dead_code)]
#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Status {
    Success = 0,
    LoadError = 1,
    InvalidParameter = 2,
    UNsupported = 3,
    BadBufferSize = 4,
    BufferTooSmall = 5,
    NotReady = 6,
    DeviceError = 7,
    WriteProtected = 8,
    OutOfResources = 9,
    VolumeCorrupted = 10,
    VolumeFull = 11,
    NoMedia = 12,
    MediaChanged = 13,
    NotFound = 14,
    AccessDenied = 15,
    NoResponse = 16,
    NoMapping = 17,
    Timeout = 18,
    NotStarted = 19,
    AlreadyStarted = 20,
    Aborted = 21,
    IcmpError = 22,
    TftpError = 23,
    ProtocolError = 24,
    IncompatibleVersion = 25,
    SecurityViolation = 26,
    CrcEror = 27,
    EndOfMedia = 28,
    EndOfFile = 31,
    InvalidLanguage = 32,
    CompromisedData = 33,
    IpAddressConflict = 34,
    HttpError = 35,
}

#[repr(C)]
pub struct TableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    _reserved: u32,
}

#[repr(C)]
pub struct SystemTable {
    pub hdr: TableHeader,
    pub firmware_vendor: *const u16,
    pub firmware_revision: u32,
    pub console_handle: Handle,
    pub _con_in: usize,
    pub console_out_handle: Handle,
    pub con_out: *mut SimpleTextOutputProtocol,
    pub standard_error_handle: Handle,
    pub std_err: *mut SimpleTextOutputProtocol,
    pub runtime_services: *mut u8,
    pub boot_services: *mut BootServices,
    pub number_of_table_entries: usize,
    pub configuration_table: *mut u8,
}

#[repr(C)]
pub struct SimpleTextOutputProtocol {
    reset: unsafe extern "efiapi" fn(this: &SimpleTextOutputProtocol, extended: bool) -> Status,
    output_string:
        unsafe extern "efiapi" fn(this: &SimpleTextOutputProtocol, string: *const u16) -> Status,
    _resb2: u128,
}

impl SystemTable {
    pub fn text_output(&self) -> &SimpleTextOutputProtocol {
        unsafe { &mut *self.con_out }
    }
    pub fn boot_services(&self) -> &BootServices {
        unsafe { &mut *self.boot_services }
    }
}

impl SimpleTextOutputProtocol {
    pub fn reset(&self, extended: bool) -> Status {
        unsafe { (self.reset)(self, extended) }
    }

    pub fn output_string(&self, string: *const u16) -> Status {
        unsafe { (self.output_string)(self, string) }
    }
}

#[repr(C)]
pub struct BootServices {
    pub hdr: TableHeader,

    pub raise_tpl: *mut u8,
    pub restore_tpl: *mut u8,

    pub allocate_pages: unsafe extern "efiapi" fn(
        alloc_type: u32,
        memory_type: u32,
        pages: usize,
        memory: *mut u64,
    ) -> Status,
    pub free_pages: *mut u8,
    pub get_memory_map: unsafe extern "efiapi" fn(
        memory_map_size: *mut usize,
        memory_map: *mut u8,
        map_key: *mut usize,
        descriptor_size: *mut usize,
        descriptor_version: *mut u32,
    ) -> Status,
    pub allocate_pool: *mut u8,
    pub free_pool: *mut u8,

    pub create_event: *mut u8,
    pub set_timer: *mut u8,
    pub wait_for_event: *mut u8,
    pub signal_event: *mut u8,
    pub close_event: *mut u8,
    pub check_event: *mut u8,

    pub install_protocol_interface: *mut u8,
    pub reinstall_protocol_interface: *mut u8,
    pub uninstall_protocol_interface: *mut u8,
    pub handle_protocol: *mut u8,
    pub reserved: *mut c_void,
    pub register_protocol_notify: *mut u8,
    pub locate_handle: *mut u8,
    pub locate_device_path: *mut u8,

    pub install_configuration_table: *mut u8,

    pub load_image: *mut u8,
    pub start_image: *mut u8,
    pub exit: *mut u8,
    pub unload_image: *mut u8,
    pub exit_boot_services:
        unsafe extern "efiapi" fn(image_handle: Handle, map_key: usize) -> Status,

    pub get_next_monotonic_count: *mut u8,
    pub stall: *mut u8,
    pub set_watchdog_timer: *mut u8,

    pub connect_controller: *mut u8,
    pub disconnect_controller: *mut u8,
    pub open_protocol: unsafe extern "efiapi" fn(
        handle: Handle,
        protocol: *const EfiGuid,
        interface: *mut *mut c_void,
        agent_handle: Handle,
        controller_handle: Handle,
        attributes: u32,
    ) -> Status,
    pub close_protocol: unsafe extern "efiapi" fn(
        handle: Handle,
        protocol: *const EfiGuid,
        agent_handle: Handle,
        controller_handle: Handle,
    ) -> Status,
    pub open_protocol_information: *mut u8,

    pub protocols_per_handle: *mut u8,
    pub locate_handle_buffer: *mut u8,
    pub locate_protocol: unsafe extern "efiapi" fn(
        protocol: *const EfiGuid,
        registration: *mut c_void,
        interface: *mut *mut c_void,
    ) -> Status,
    pub install_multiple_protocol_interfaces: *mut u8,
    pub uninstall_multiple_protocol_interfaces: *mut u8,

    pub calculate_crc32: *mut u8,

    pub copy_mem: *mut u8,
    pub set_mem: *mut u8,

    pub create_event_ex: *mut u8,
}

impl BootServices {
    pub fn open_protocol(
        &self,
        handle: Handle,
        protocol: &EfiGuid,
        interface: *mut *mut c_void,
        agent_handle: Handle,
        controller_handle: Handle,
        attributes: u32,
    ) -> Status {
        unsafe {
            (self.open_protocol)(
                handle,
                protocol,
                interface,
                agent_handle,
                controller_handle,
                attributes,
            )
        }
    }
    pub fn close_protocol(
        &self,
        handle: Handle,
        protocol: &EfiGuid,
        agent_handle: Handle,
        controller_handle: Handle,
    ) -> Status {
        unsafe { (self.close_protocol)(handle, protocol, agent_handle, controller_handle) }
    }

    pub fn allocate_pages(
        &self,
        alloc_type: u32,
        memory_type: u32,
        pages: usize,
        memory: *mut u64,
    ) -> Status {
        unsafe { (self.allocate_pages)(alloc_type, memory_type, pages, memory) }
    }
    pub fn locate_protocol(&self, protocol: &EfiGuid, interface: *mut *mut c_void) -> Status {
        unsafe { (self.locate_protocol)(protocol, core::ptr::null_mut(), interface) }
    }
    pub fn get_memory_map(
        &self,
        memory_map_size: &mut usize,
        memory_map: *mut u8,
        map_key: &mut usize,
        descriptor_size: &mut usize,
        descriptor_version: &mut u32,
    ) -> Status {
        unsafe {
            (self.get_memory_map)(
                memory_map_size,
                memory_map,
                map_key,
                descriptor_size,
                descriptor_version,
            )
        }
    }
    pub fn exit_boot_services(&self, image_handle: Handle, map_key: usize) -> Status {
        unsafe { (self.exit_boot_services)(image_handle, map_key) }
    }
}

#[repr(C)]
pub struct LoadedImageProtocol {
    pub revision: u32,
    pub parent_handle: Handle,
    pub system_table: *mut SystemTable,

    pub device_handle: Handle,
    pub file_path: *mut c_void,
    pub reserved: *mut c_void,

    pub load_options_size: u32,
    pub load_options: *mut c_void,

    pub image_base: *mut c_void,
    pub image_size: u64,
    pub image_code_type: u32,
    pub image_data_type: u32,

    pub unload: unsafe extern "efiapi" fn(image_handle: Handle) -> Status,
}

#[repr(C)]
pub struct SimpleFileSystemProtocol {
    pub revision: u64,
    pub open_volume: unsafe extern "efiapi" fn(
        this: &SimpleFileSystemProtocol,
        root: *mut *mut FileProtocol,
    ) -> Status,
}

impl SimpleFileSystemProtocol {
    pub fn open_volume(&self, root: *mut *mut FileProtocol) -> Status {
        unsafe { (self.open_volume)(self, root) }
    }
}

#[repr(C)]
pub struct FileProtocol {
    pub revision: u64,
    pub open: unsafe extern "efiapi" fn(
        this: &FileProtocol,
        new_handle: *mut *mut FileProtocol,
        file_name: *const u16,
        open_mode: u64,
        attributes: u64,
    ) -> Status,
    pub close: unsafe extern "efiapi" fn(this: &FileProtocol) -> Status,
    pub delete: unsafe extern "efiapi" fn(this: &FileProtocol) -> Status,
    pub read: unsafe extern "efiapi" fn(
        this: &FileProtocol,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write: unsafe extern "efiapi" fn(
        this: &FileProtocol,
        buffer_size: *mut usize,
        buffer: *const c_void,
    ) -> Status,
    pub get_position: unsafe extern "efiapi" fn(this: &FileProtocol, position: *mut u64) -> Status,
    pub set_position: unsafe extern "efiapi" fn(this: &FileProtocol, position: u64) -> Status,
    pub get_info: unsafe extern "efiapi" fn(
        this: &FileProtocol,
        information_type: *const EfiGuid,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
    pub set_info: unsafe extern "efiapi" fn(
        this: &FileProtocol,
        information_type: *const EfiGuid,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub flush: unsafe extern "efiapi" fn(this: &FileProtocol) -> Status,
}

impl FileProtocol {
    pub fn open(
        &self,
        new_handle: *mut *mut FileProtocol,
        file_name: *const u16,
        open_mode: u64,
        attributes: u64,
    ) -> Status {
        unsafe { (self.open)(self, new_handle, file_name, open_mode, attributes) }
    }

    pub fn close(&self) -> Status {
        unsafe { (self.close)(self) }
    }

    pub fn read(&self, buffer_size: *mut usize, buffer: *mut c_void) -> Status {
        unsafe { (self.read)(self, buffer_size, buffer) }
    }

    pub fn get_info(
        &self,
        information_type: *const EfiGuid,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status {
        unsafe { (self.get_info)(self, information_type, buffer_size, buffer) }
    }
}

pub fn get_simple_file_system(
    image_handle: Handle,
    device_handle: Handle,
    system_table: &SystemTable,
) -> Result<&SimpleFileSystemProtocol, Status> {
    let boot_services = system_table.boot_services();

    let mut interface: *mut c_void = core::ptr::null_mut();

    let status = boot_services.open_protocol(
        device_handle,
        &EFI_SIMPLE_FILE_SYSTEM_PROTOCOL_GUID,
        &mut interface,
        image_handle,
        Handle(core::ptr::null_mut()),
        EFI_OPEN_PROTOCOL_GET_PROTOCOL,
    );

    if status != Status::Success {
        return Err(status);
    }

    Ok(unsafe { &mut *(interface as *mut SimpleFileSystemProtocol) })
}

#[repr(C)]
pub struct FileInfo {
    pub size: u64,
    pub file_size: u64,
    pub physical_size: u64,
    pub create_time: u64,
    pub last_access_time: u64,
    pub modification_time: u64,
    pub attribute: u64,
    pub file_name: [u16; 1], // placeholder for variable length array
}

pub fn open_file(
    image_handle: Handle,
    system_table: &SystemTable,
    file_name: &[u16],
) -> Result<*mut FileProtocol, Status> {
    let boot_services = system_table.boot_services();

    let mut interface: *mut c_void = core::ptr::null_mut();

    let status = boot_services.open_protocol(
        image_handle,
        &EFI_LOADED_IMAGE_PROTOCOL_GUID,
        &mut interface,
        image_handle,
        Handle(core::ptr::null_mut()),
        EFI_OPEN_PROTOCOL_GET_PROTOCOL,
    );

    if status != Status::Success {
        return Err(status);
    }

    let loaded_image = unsafe { &mut *(interface as *mut LoadedImageProtocol) };
    let device_handle = loaded_image.device_handle;

    let sfs = get_simple_file_system(image_handle, device_handle, system_table)?;

    let mut root_dir: *mut FileProtocol = core::ptr::null_mut();
    let status = sfs.open_volume(&mut root_dir);
    if status != Status::Success {
        return Err(status);
    }

    let root = unsafe { &mut *root_dir };

    let mut file_ptr: *mut FileProtocol = core::ptr::null_mut();
    let status = root.open(&mut file_ptr, file_name.as_ptr(), EFI_FILE_MODE_READ, 0);

    if status != Status::Success {
        return Err(status);
    }

    root.close();

    let status = system_table.boot_services().close_protocol(
        image_handle,
        &EFI_LOADED_IMAGE_PROTOCOL_GUID,
        image_handle,
        Handle(core::ptr::null_mut()),
    );
    if status != Status::Success {
        return Err(status);
    }

    Ok(file_ptr)
}

pub fn get_file_size(file: &FileProtocol) -> Result<u64, Status> {
    let mut info_buffer = [0u8; 256];
    let mut actual_info_size = info_buffer.len();

    let status = file.get_info(
        &EFI_FILE_INFO_ID,
        &mut actual_info_size,
        info_buffer.as_mut_ptr() as *mut c_void,
    );

    if status != Status::Success {
        return Err(status);
    }

    let file_info = unsafe { &*(info_buffer.as_ptr() as *const FileInfo) };
    Ok(file_info.file_size)
}

#[repr(C)]
pub struct PixelBitmask {
    pub red_mask: u32,
    pub green_mask: u32,
    pub blue_mask: u32,
    pub reserved_mask: u32,
}

#[repr(C)]
pub struct GraphicsOutputModeInformation {
    pub version: u32,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub pixel_format: boot_info::PixelFormat,
    pub pixel_information: PixelBitmask,
    pub pixels_per_scan_line: u32,
}

#[repr(C)]
pub struct GraphicsOutputProtocolMode {
    pub max_mode: u32,
    pub mode: u32,
    pub info: *mut GraphicsOutputModeInformation,
    pub size_of_info: usize,
    pub frame_buffer_base: u64,
    pub frame_buffer_size: usize,
}

#[repr(C)]
pub struct GraphicsOutputProtocol {
    pub query_mode: unsafe extern "efiapi" fn(
        this: &GraphicsOutputProtocol,
        mode_number: u32,
        size_of_info: *mut usize,
        info: *mut *mut GraphicsOutputModeInformation,
    ) -> Status,
    pub set_mode:
        unsafe extern "efiapi" fn(this: &GraphicsOutputProtocol, mode_number: u32) -> Status,
    pub blt: *mut u8,
    pub mode: *mut GraphicsOutputProtocolMode,
}

pub fn get_graphics_output_protocol(
    system_table: &SystemTable,
) -> Result<&GraphicsOutputProtocol, Status> {
    let boot_services = system_table.boot_services();

    let mut interface: *mut c_void = core::ptr::null_mut();

    let status = boot_services.locate_protocol(&EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID, &mut interface);

    if status != Status::Success {
        return Err(status);
    }

    Ok(unsafe { &mut *(interface as *mut GraphicsOutputProtocol) })
}

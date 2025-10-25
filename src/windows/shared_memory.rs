use std::ptr;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Memory::{MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS,};

use crate::tunnel::connection_stats::WorkingLoopData;

pub struct SharedMemoryReader {
    pub mapping: HANDLE,
    pub view: MEMORY_MAPPED_VIEW_ADDRESS,
}

impl SharedMemoryReader {
    #[allow(dead_code)]
    pub fn as_ptr(&self) -> *const WorkingLoopData {
        self.view.Value as *const WorkingLoopData
    }
}

impl Drop for SharedMemoryReader {
    fn drop(&mut self) {
        unsafe {
            if self.view.Value != ptr::null_mut() {
                let _ = UnmapViewOfFile(self.view);
            }
            if self.mapping != HANDLE(std::ptr::null_mut()) {
                let _ = CloseHandle(self.mapping);
            }
        }
    }
}

#[allow(dead_code)]
fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

#[allow(dead_code)]
pub fn open_shared_memory(name: &str) -> windows::core::Result<SharedMemoryReader> {
    let wide_name = to_wide(name);

    // Open the existing mapping
    let mapping: HANDLE = unsafe { OpenFileMappingW(FILE_MAP_READ.0, false.into(), PCWSTR(wide_name.as_ptr())).unwrap() };
    if mapping == HANDLE(std::ptr::null_mut()) {
        return Err(windows::core::Error::from_thread());
    }

    // Map a read-only view
    let view = unsafe {
        MapViewOfFile(
            mapping,
            FILE_MAP_READ,
            0,
            0,
            std::mem::size_of::<WorkingLoopData>(),
        )
    };

    if view.Value.is_null() {
        unsafe { let _ = CloseHandle(mapping); };
        return Err(windows::core::Error::from_thread());
    }

    Ok(SharedMemoryReader { mapping, view })
}


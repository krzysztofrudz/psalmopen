use super::Staged;
use std::{
    ffi::c_void,
    fs::File,
    hash::{BuildHasher, RandomState},
    io,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle},
    },
    path::Path,
    ptr,
};

#[repr(C)]
struct SecurityAttributes {
    length: u32,
    descriptor: *mut c_void,
    inherit: i32,
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
        text: *const u16,
        revision: u32,
        descriptor: *mut *mut c_void,
        size: *mut u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        path: *const u16,
        access: u32,
        share: u32,
        attributes: *const SecurityAttributes,
        creation: u32,
        flags: u32,
        template: *mut c_void,
    ) -> *mut c_void;
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
    fn SetFileInformationByHandle(
        handle: *mut c_void,
        class: i32,
        info: *const c_void,
        len: u32,
    ) -> i32;
}

pub(in crate::library::export) fn create(path: &Path) -> io::Result<Staged> {
    const CREATE_NEW: u32 = 1;
    const READ_WRITE_DELETE: u32 = 0xc0010000;
    let name = path.with_file_name(format!(
        ".psalmopen-{:016x}",
        RandomState::new().hash_one(path)
    ));
    if name == path {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let wide: Vec<_> = name.as_os_str().encode_wide().chain([0]).collect();
    let policy: Vec<_> = "D:P(A;;FA;;;OW)\0".encode_utf16().collect();
    let mut descriptor = ptr::null_mut();
    // SAFETY: strings are terminated, the owner-only descriptor stays live
    // through exclusive creation, and only the returned file owns the handle.
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            policy.as_ptr(),
            1,
            &mut descriptor,
            ptr::null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let attributes = SecurityAttributes {
            length: size_of::<SecurityAttributes>() as u32,
            descriptor,
            inherit: 0,
        };
        let handle = CreateFileW(
            wide.as_ptr(),
            READ_WRITE_DELETE,
            0,
            &attributes,
            CREATE_NEW,
            0,
            ptr::null_mut(),
        );
        let result = if handle as isize == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(Staged {
                file: File::from_raw_handle(handle),
                published: false,
            })
        };
        LocalFree(descriptor);
        result
    }
}

#[repr(C)]
struct RenameInfo {
    replace: u32,
    root: *mut c_void,
    length: u32,
    name: [u16; 1],
}

pub(in crate::library::export) fn publish(staged: &mut Staged, path: &Path) -> io::Result<()> {
    const FILE_RENAME_INFO: i32 = 3;
    let name: Vec<_> = std::path::absolute(path)?
        .as_os_str()
        .encode_wide()
        .collect();
    if name.len() > 32767 || name.contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let bytes = name.len() * 2;
    let size = size_of::<RenameInfo>() + bytes;
    let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<RenameInfo>();
    // SAFETY: the aligned, zeroed variable-length FILE_RENAME_INFO has space
    // for the full UTF-16 path. ReplaceIfExists remains false.
    unsafe {
        (*info).length = bytes as u32;
        ptr::copy_nonoverlapping(
            name.as_ptr(),
            (&raw mut (*info).name).cast::<u16>(),
            name.len(),
        );
        if SetFileInformationByHandle(
            staged.file.as_raw_handle(),
            FILE_RENAME_INFO,
            info.cast(),
            size as u32,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    staged.published = true;
    Ok(())
}

impl Drop for Staged {
    fn drop(&mut self) {
        if !self.published {
            const FILE_DISPOSITION_INFO: i32 = 4;
            let delete = 1u8;
            // SAFETY: FILE_DISPOSITION_INFO holds one BOOLEAN. The exclusive
            // handle stays open through the call and closes immediately after.
            unsafe {
                SetFileInformationByHandle(
                    self.file.as_raw_handle(),
                    FILE_DISPOSITION_INFO,
                    (&raw const delete).cast(),
                    1,
                );
            }
        }
    }
}

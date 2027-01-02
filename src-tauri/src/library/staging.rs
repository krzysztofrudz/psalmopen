use std::{fs::File, io, path::Path};

pub(super) struct Staged {
    pub file: File,
    #[cfg(windows)]
    published: bool,
}

#[cfg(windows)]
#[path = "staging_windows.rs"]
mod windows;
#[cfg(windows)]
pub(super) use windows::{create, publish};

#[cfg(target_os = "macos")]
pub(super) fn create(_: &Path) -> io::Result<Staged> {
    use std::{
        ffi::c_void,
        os::{fd::BorrowedFd, unix::fs::MetadataExt},
    };
    unsafe extern "C" {
        fn tmpfile() -> *mut c_void;
        fn fileno(stream: *mut c_void) -> i32;
        fn fclose(stream: *mut c_void) -> i32;
    }
    // Darwin tmpfile returns an already unlinked stream. Keep a duplicate of
    // its descriptor and release the C stream before any data is written.
    // SAFETY: the stream stays live until the duplicate has been obtained.
    let file = unsafe {
        let stream = tmpfile();
        if stream.is_null() {
            return Err(io::Error::last_os_error());
        }
        let fd = fileno(stream);
        let owned = if fd < 0 {
            Err(io::Error::last_os_error())
        } else {
            BorrowedFd::borrow_raw(fd).try_clone_to_owned()
        };
        fclose(stream);
        File::from(owned?)
    };
    if file.metadata()?.nlink() != 0 {
        return Err(io::Error::other("Anonymous staging unavailable"));
    }
    Ok(Staged { file })
}

#[cfg(target_os = "macos")]
pub(super) fn publish(staged: &mut Staged, path: &Path) -> io::Result<()> {
    use std::{
        ffi::{CString, c_char},
        os::{fd::AsRawFd, unix::ffi::OsStrExt},
    };
    unsafe extern "C" {
        fn fclonefileat(source: i32, parent: i32, name: *const c_char, flags: u32) -> i32;
    }
    let parent = File::open(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let name = CString::new(
        path.file_name()
            .ok_or(io::ErrorKind::InvalidInput)?
            .as_bytes(),
    )?;
    // SAFETY: both descriptors and the terminated basename outlive the call.
    // Atomic no-replace clone. Cross-volume or unsupported clones fail closed.
    if unsafe {
        fclonefileat(
            staged.file.as_raw_fd(),
            parent.as_raw_fd(),
            name.as_ptr(),
            0,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn create(path: &Path) -> io::Result<Staged> {
    use std::os::unix::fs::OpenOptionsExt;
    // Linux UAPI __O_TMPFILE | O_DIRECTORY for the supported desktop targets.
    #[cfg(target_arch = "aarch64")]
    const O_TMPFILE: i32 = 0o20000000 | 0o40000;
    #[cfg(not(target_arch = "aarch64"))]
    const O_TMPFILE: i32 = 0o20000000 | 0o200000;
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let file = File::options()
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(O_TMPFILE)
        .open(parent)?;
    Ok(Staged { file })
}

#[cfg(target_os = "linux")]
pub(super) fn publish(staged: &mut Staged, path: &Path) -> io::Result<()> {
    use std::{
        ffi::{CString, c_char},
        os::{fd::AsRawFd, unix::ffi::OsStrExt},
    };
    unsafe extern "C" {
        fn linkat(
            from: i32,
            source: *const c_char,
            to: i32,
            dest: *const c_char,
            flags: i32,
        ) -> i32;
    }
    const AT_FDCWD: i32 = -100;
    const AT_SYMLINK_FOLLOW: i32 = 0x400;
    let source = CString::new(format!("/proc/self/fd/{}", staged.file.as_raw_fd()))?;
    let dest = CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: /proc resolves the still-open anonymous descriptor. Both C strings
    // live through linkat; the destination is never followed or replaced.
    if unsafe {
        linkat(
            AT_FDCWD,
            source.as_ptr(),
            AT_FDCWD,
            dest.as_ptr(),
            AT_SYMLINK_FOLLOW,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

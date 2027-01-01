//! Checks who created the pipe, so a raw event never goes to another Windows user.

use std::io;
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LocalFree};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{
    EqualSid, GetTokenInformation, OWNER_SECURITY_INFORMATION, PSID, TOKEN_OWNER, TOKEN_QUERY,
    TOKEN_USER, TokenOwner, TokenUser,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Whether the object belongs to the user running this process. The token's default owner counts
/// too: an elevated process creates objects owned by Administrators.
pub fn is_current_user(object: &impl AsHandle) -> io::Result<bool> {
    let mut owner: PSID = ptr::null_mut();
    let mut descriptor = ptr::null_mut();
    // SAFETY: the handle is open for the whole call and the out pointers are valid.
    let status = unsafe {
        GetSecurityInfo(
            object.as_handle().as_raw_handle(),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut owner,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let result = matches_token(owner);
    // SAFETY: GetSecurityInfo allocated the descriptor; `owner` points into it and is not used again.
    unsafe { LocalFree(descriptor) };
    result
}

fn matches_token(owner: PSID) -> io::Result<bool> {
    let mut token = ptr::null_mut();
    // SAFETY: the out pointer is valid; on success the new handle is owned by `token`.
    let token = unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        OwnedHandle::from_raw_handle(token)
    };
    for class in [TokenUser, TokenOwner] {
        // Holds the structure and the SID behind it (at most 68 bytes); u64 keeps it aligned.
        let mut buffer = [0u64; 16];
        let mut length = 0;
        // SAFETY: the buffer is writable for the given size, and each class fills the structure
        // it is read as. The SID pointer inside points into the buffer, which is still alive.
        let equal = unsafe {
            if GetTokenInformation(
                token.as_raw_handle(),
                class,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                &mut length,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let sid = if class == TokenUser {
                (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid
            } else {
                (*buffer.as_ptr().cast::<TOKEN_OWNER>()).Owner
            };
            EqualSid(owner, sid) != 0
        };
        if equal {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn pipe_of_another_user_is_refused() {
        // Windows itself owns this pipe and lets every user open it.
        let pipe = File::open(r"\\.\pipe\lsass").unwrap();
        assert!(!is_current_user(&pipe).unwrap());
    }

    #[test]
    fn own_object_is_accepted() {
        let (reader, _writer) = io::pipe().unwrap();
        assert!(is_current_user(&reader).unwrap());
    }
}

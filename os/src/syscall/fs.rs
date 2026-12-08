//! File and filesystem-related syscalls

use crate::batch::is_user_buffer;
use crate::sbi::console_getchar;
use crate::sbi::console_putchar;

const MAX_IO_SIZE: usize = 4096;
const FD_STDIN: usize = 0;
const FD_STDOUT: usize = 1;

/// write buf of length `len`  to a file with `fd`
pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    if fd != FD_STDOUT
        || len > MAX_IO_SIZE
        || (len != 0 && buf.is_null())
        || !is_user_buffer(buf as usize, len)
    {
        return -1;
    }
    if len == 0 {
        return 0;
    }

    let slice = unsafe { core::slice::from_raw_parts(buf, len) };
    for byte in slice {
        console_putchar(*byte as usize);
    }
    len as isize
}

/// Read at most one byte from standard input.
///
/// Returning `0` means that no byte is currently available. The shell can
/// retry without requiring timer interrupts or a second user process.
pub fn sys_read(fd: usize, buf: *mut u8, len: usize) -> isize {
    if fd != FD_STDIN
        || len == 0
        || len > MAX_IO_SIZE
        || buf.is_null()
        || !is_user_buffer(buf as usize, len)
    {
        return -1;
    }

    let ch = console_getchar();
    if ch == usize::MAX {
        return 0;
    }
    unsafe {
        buf.write((ch & 0xff) as u8);
    }
    1
}

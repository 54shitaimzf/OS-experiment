// os/src/syscall/fs.rs
use crate::mm::{translated_byte_buffer, translated_refmut};
use crate::task::current_user_token;
use crate::sbi::console_getchar;

const FD_STDOUT: usize = 1;
const FD_STDIN: usize = 0;

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDOUT => {
            let buffers = translated_byte_buffer(current_user_token(), buf, len);
            for buffer in buffers {
                print!("{}", core::str::from_utf8(buffer).unwrap());
            }
            len as isize
        },
        _ => {
            panic!("Unsupported fd in sys_write!");
        }
    }
}

pub fn sys_read(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDIN => {
            let buffer = translated_refmut(current_user_token(), buf as *mut u8);
            let ch = console_getchar() as isize;
            if ch <= 0 {
                -1
            } else {
                *buffer = ch as u8;
                1
            }
        },
        _ => {
            panic!("Unsupported fd in sys_read!");
        }
    }
}

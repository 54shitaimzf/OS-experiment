#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const LF: u8 = 0x0a;
const CR: u8 = 0x0d;
const DL: u8 = 0x7f;
const BS: u8 = 0x08;

use user_lib::{fork, exec, waitpid, getchar, println, yield_};

#[unsafe(no_mangle)]
pub fn main() -> i32 {
    println!("Rust user shell");
    let mut line: [u8; 256] = [0; 256];
    loop {
        print!(">> ");
        let mut idx = 0usize;
        loop {
            let c = getchar();
            match c {
                LF | CR => {
                    println!();
                    break;
                }
                BS | DL => {
                    if idx > 0 {
                        idx -= 1;
                        print!("{}", BS as char);
                        print!(" ");
                        print!("{}", BS as char);
                    }
                }
                _ if c == 0 => { yield_(); }
                _ => {
                    if idx < 255 {
                        print!("{}", c as char);
                        line[idx] = c;
                        idx += 1;
                    }
                }
            }
        }
        if idx == 0 { continue; }
        line[idx] = 0; // null terminator
        if &line[..idx] == b"exit" { break; }
        let pid = fork();
        if pid == 0 {
            // child process
            if exec(core::str::from_utf8(&line[..idx]).unwrap()) == -1 {
                println!("Error when executing!");
                return -4;
            }
            unreachable!();
        } else {
            let mut exit_code: i32 = 0;
            waitpid(pid as usize, &mut exit_code);
            println!();
        }
    }
    0
}

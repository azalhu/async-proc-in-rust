use std::arch::asm;
use std::io;
use std::thread::{self, sleep};

pub fn ch01() {
    let t = 100;
    let t_ptr: *const usize = &t;
    //let t_ptr = 99999999999999 as *const usize;
    let x = dereference(t_ptr);
    println!("{}", x);
}

fn dereference(ptr: *const usize) -> usize {
    let res0: usize = 4;
    let res1: usize;
    let res2: usize;
    unsafe {
        // [{ptr}] derefs pointer
        asm!(
            "ldr {2}, [{0}]",
            "mul {3}, {2}, {1}",
            in(reg) ptr,
            in(reg) res0,
            lateout(reg) res1,
            out(reg) res2,
        );
    };
    assert_eq!(res1, 100);
    assert_eq!(res2, 400);
    res2
}

pub fn ch02() {
    println!("So, we start the program here!");
    let t1 = thread::spawn(|| {
        sleep(std::time::Duration::from_millis(200));
        println!("The long running tasks finish last");
    });

    let t2 = thread::spawn(|| {
        sleep(std::time::Duration::from_millis(100));
        println!("We can chain callbacks...");
        let t3 = thread::spawn(|| {
            sleep(std::time::Duration::from_millis(95));
            println!("...like this!");
        });
        t3.join().unwrap();
    });
    println!("The tasks run concurrently!");

    t1.join().unwrap();
    t2.join().unwrap();
}

pub fn ch03() {
    syscall_a(String::from("Hello world from raw syscall!\n"));
    syscall_b(String::from("Hello world from syscall!\n")).unwrap();
    stdcall(String::from("Hello world from the standard library")).unwrap();
}

#[inline(never)]
fn syscall_a(message: String) {
    let msg_ptr = message.as_ptr();
    let len = message.len();

    #[cfg(target_os = "linux")]
    unsafe {
        asm!(
            "mov rax, 1",
            "mov rdi, 1",
            "syscall",
            in("rsi") msg_ptr,
            in("rdx") len,
            out("rax") _,
            out("rdi") _,
            lateout("rsi") _,
            lateout("rdx") _
        );
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        asm!(
            "mov x16, 4",
            "mov x0, 1",
            "svc 0",
            in("x1") msg_ptr,
            in("x2") len,
            out("x16") _,
            out("x0") _,
            lateout("x1") _,
            lateout("x2") _
        );
    }
}

#[cfg(target_family = "unix")]
#[link(name = "c")]
unsafe extern "C" {
    fn write(fd: u32, buf: *const u8, count: usize) -> i32;
}

#[cfg(target_family = "unix")]
fn syscall_b(message: String) -> io::Result<()> {
    let msg_ptr = message.as_ptr();
    let len = message.len();
    let res = unsafe { write(1, msg_ptr, len) };

    if res == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(target_family = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetStdHandle(nStdHandle: i32) -> i32;
    fn WriteConsoleW(
        hConsoleOutput: i32,
        lpBuffer: *const u16,
        numberOfCharsToWrite: u32,
        lpNumberOfCharsWritten: *mut u32,
        lpReserved: *const std::ffi::c_void,
    ) -> i32;
}

#[cfg(target_family = "windows")]
fn syscall_b_losedows(message: String) -> io::Result<()> {
    let msg: Vec<u16> = message.encode_utf16().collect();
    let msg_ptr = msg.as_ptr();
    let len = msg.len() as u32;

    let mut output: u32 = 0;
    let handle = unsafe { GetStdHandle(-11) };
    if handle == -1 {
        return Err(io::Error::last_os_error());
    }
    let res = unsafe { WriteConsoleW(handle, msg_ptr, len, &mut output, std::ptr::null()) };

    if res == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn stdcall(message: String) -> io::Result<()> {
    println!("{message}");
    Ok(())
}

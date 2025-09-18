use std::arch::asm;
use std::thread::{self, sleep};

fn main() {
    ch("01");
    ch01();
    ch("02");
    ch02();
}

fn ch(number: &str) {
    println!("\nStarting chapter {}.....\n", number)
}

fn ch01() {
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
        asm!("ldr {0}, [{1}]", out(reg) res1, in(reg) ptr);
    }
    unsafe {
        asm!("mul {0}, {0}, {1}", inout(reg) res1 => res2, in(reg) res0);
    };
    assert_eq!(res1, 100);
    assert_eq!(res2, 400);
    res2
}

fn ch02() {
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

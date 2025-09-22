use parts::part_1;

mod parts;

fn main() {
    pt("1");
    ch("01");
    part_1::ch01();
    ch("02");
    part_1::ch02();
    ch("03");
    part_1::ch03();
}

pub fn pt(number: &str) {
    println!("\nStarting part {}.........", number)
}

pub fn ch(number: &str) {
    println!("\nStarting chapter {}.....\n", number)
}

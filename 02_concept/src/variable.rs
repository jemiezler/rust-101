pub fn variable() {
    println!("\n{}\nVariable\n{}\n", "=".repeat(10), "=".repeat(10));
    immutable();
    mutable();
}

fn immutable() {
    let x = 5;
    println!("The value of x is: {}", x);
}

fn mutable() {
    let mut y = 10;
    println!("ค่าเริ่มต้นของ y: {}", y);
    y = 15;
    println!("ค่าใหม่ของ y: {}", y);
}
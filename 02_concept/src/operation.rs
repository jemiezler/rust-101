pub fn operation() {
    println!("\n{}\nOperation\n{}\n", "=".repeat(10), "=".repeat(10));
    arithmetic();
    comparison();
    logical();
    bitwise();
    assignment();
    range();
}

fn arithmetic() {
    println!("{}\nArithmetic\n{}", "-".repeat(10), "-".repeat(10));
    let sum = 5 + 10;
    let difference = 10 - 5;
    let product = 5 * 10;
    let quotient = 10 / 5;
    let remainder = 10 % 5;
    println!("sum: {}", sum);
    println!("difference: {}", difference);
    println!("product: {}", product);
    println!("quotient: {}", quotient);
    println!("remainder: {}", remainder);
}

fn comparison() {
    println!("{}\nComparison\n{}", "-".repeat(10), "-".repeat(10));
    let a = 5;
    let b = 10;
    println!("{}", a < b);
    println!("{}", a > b);
    println!("{}", a <= b);
    println!("{}", a >= b);
    println!("{}", a == b);
    println!("{}", a != b);
}

fn logical() {
    println!("{}\nLogical\n{}", "-".repeat(10), "-".repeat(10));
    let a = true;
    let b = false;
    println!("{}", a && b);
    println!("{}", a || b);
    println!("{}", !a);
}

fn bitwise() {
    println!("{}\nBitwise\n{}", "-".repeat(10), "-".repeat(10));
    let a = 5;
    let b = 10;
    println!("{}", a & b);
    println!("{}", a | b);
    println!("{}", a ^ b);
}

fn assignment() {
    println!("{}\nAssignment\n{}", "-".repeat(10), "-".repeat(10));
    let mut a = 10;
    println!("a: {}", a);
    a += 1;
    println!("a+1: {}", a);
    a -= 1;
    println!("a-1: {}", a);
    a *= 2;
    println!("a*2: {}", a);
    a /= 2;
    println!("a/2: {}", a);
    a %= 2;
    println!("a%2: {}", a);
}

fn range() {
    println!(".. : ไม่รวมค่าปลายทาง");
    for i in 1..5 {
        println!("{}", i);
    }
    println!("..= : รวมค่าปลายทาง");
    for i in 1..=5 {
        println!("{}", i);
    }
}

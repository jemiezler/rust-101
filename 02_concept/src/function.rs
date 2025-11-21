pub fn function() {
    println!("\n{}\nFunction\n{}\n", "=".repeat(10), "=".repeat(10));
    print_sum(5 as f32, 10 as f32);
}

fn print_sum(a: f32, b: f32) {
    println!("ผลรวมของ {} และ {} คือ {}", a, b, a + b);
}

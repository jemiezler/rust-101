pub fn loop_results(count: i32) {
    println!("\n{}\nLoop\n{}\n", "=".repeat(10), "=".repeat(10));
    loop_statement(count);
    while_statement(count);
}

fn loop_statement(count: i32) {
    let mut i = 0;
    loop {
        i += 1;
        println!("Count is: {}", i);

        if i == count {
            break;
        }
    }
}

fn while_statement(count: i32) {
    let mut i = count;
    while i != 0 {
        println!("{}!", i);
        i -= 1;
    }
    println!("Done!");
}

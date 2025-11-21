pub fn control_flow(x: f32) {
    println!("\n{}\nControl Flow\n{}\n", "=".repeat(10), "=".repeat(10));
    if_statement(x);
    match_result(x);
}

fn if_statement(x: f32) {
    if x < 5.0 {
        println!("The number is less than 5");
    } else if x == 5.0 {
        println!("The number is equal to 5");
    } else {
        println!("The number is greater than 5");
    }
}

fn match_result(x: f32) {
    let result = match x {
        1.0 => "one",
        2.0 => "two",
        3.0 => "three",
        _ => "other",
    };
    println!("The result is: {}", result)
}

pub fn data_type() {
    println!("\n{}\nData Type\n{}\n", "=".repeat(10), "=".repeat(10));
    integer();
    floating_point();
    boolean();
    character();    
    tuple();
    array();
    string();
    string_slice();
    slice();
    vector();
}

// Scalar Types (ประเภทข้อมูลเดี่ยว) 
// เป็นประเภทข้อมูลที่แทนค่าหนึ่งค่า Rust มี 4 ชนิด 
// คือ Integers, Floating-Point Numbers, Booleans, และ Characters
fn integer() {
    let a: i32 = 10;
    let b: u8 = 20;
    println!("a: {} b: {}", a, b);
}

fn floating_point() {
    let a: f64 = 10.5;
    let b: f32 = 20.5;
    println!("a: {} b: {}", a, b);
}

fn boolean() {
    let a: bool = true;
    let b: bool = false;
    println!("a: {} b: {}", a, b);
}

fn character() {
    let a: char = 'a';
    let b: char = 'b';
    println!("a: {} b: {}", a, b);
}

fn tuple() {
    let a: (i32, f64, u8) = (500, 6.4, 1);
    println!("a: {:?}", a);
}

fn array() {
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    println!("a: {:?}", a);
}

// String (ประเภทข้อมูลข้อความ)
// เป็นประเภทข้อความที่ Growable (สามารถเพิ่มความยาวได้) Mutable (เปลี่ยนแปลงได้) 
// และรองรับการเข้ารหัสแบบ UTF-8 ซึ่งเหมาะสำหรับการจัดเก็บข้อความที่ไม่สามารถทราบความยาวได้
// ในขณะ Compile Time
fn string() {
    let a: String = String::from("Hello");
    println!("a: {}", a);
}

// String Slice (ประเภทข้อมูลข้อความส่วนตัว)
// เป็นประเภทข้อความที่ไม่มี ownership (ไม่มีการจัดการความจัดเก็บข้อมูลเอง)
// แต่ใช้ข้อมูลจาก String ที่มีอยู่แล้ว
// ใช้กับ String Literal (ข้อความที่กำหนดใน code) 
fn string_slice() {
    let a: &str = "Hello";
    println!("a: {}", a);
}

// Slice (การอ้างอิงบางส่วนของ array) 
// เป็นการอ้างอิงบางส่วนของข้อมูล เช่นการอ้างอิงช่วงของ array
fn slice() {
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let b: &[i32] = &a[1..3];
    println!("b: {:?}", b);
}

fn vector() {
    let mut a: Vec<i32> = vec![1, 2, 3, 4, 5];
    println!("a: {:?}", a);
    a.push(6);
    println!("push 6 a: {:?}", a);
    a.pop();
    println!("pop a: {:?}", a);
}
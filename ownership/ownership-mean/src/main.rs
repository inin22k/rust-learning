// #![allow(non_snake_case)]   // 全局关闭警告

fn main() {
    string_type();

    // scope_and_assignment();

    variales_and_data_interacting_with_clone();

    stack_only_data_copy();

    ownership_and_functions();

    // return_values_and_scope();

    use_tuple_to_return_multiple_values();
}

// #[allow(non_snake_case)]    // 局部关闭警告
// rust 官方推荐使用蛇形命名法：string_type
// 字符串类型
fn string_type() {
    let mut s = String::from("hello");

    s.push_str(", world!");

    println!("{s}");
}

// 内存与分配
// fn memory_and_allocation() {
//     // 字符串复制安全漏洞
//     // 复制过程中出发两侧释放同一个内存
//     let s1 = String::from("hello");
//     let s2 = s1;

//     println!("{s1}, world!");
// }

// 当你为现有变量赋值一个全新的值时，Rust 会立即调用 drop，并释放原始值的内存。
// 范围与分配
// fn scope_and_assignment() {
//     let mut s = String::from("hello");
//     s = String::from("ahoy");

//     println!("{s}, world!");
// }

// 如果我们确实想深度复制字符串的堆数据，而不仅仅是堆栈数据，可以使用一种通用的方法，叫做克隆 。
// 与克隆交互的变量和数据
fn variales_and_data_interacting_with_clone() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}

// 仅堆栈数据：复制
fn stack_only_data_copy() {
    let x = 5;
    let y = x;

    println!("x = {x}, y = {y}");
}

// 所有权与职能
fn ownership_and_functions() {
    let s = String::from("hello");

    takes_ownership(s);

    // println!("{s}"); // 不允许，内存已经指向some_string，旧的变量s已经失效

    let x = 5;

    makes_copy(x);
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

// 返回值与作用域
// fn return_values_and_scope() {
//     let s1 = gives_ownership();

//     let s2 = String::from("hello");

//     let s3 = takes_and_gives_back(s2);
// }

// fn gives_ownership() -> String {
//     let some_string = String::from("yours");

//     some_string
// }

// fn takes_and_gives_back(a_string: String) -> String {
//     a_string
// }


// 使用元组返回多个值
fn use_tuple_to_return_multiple_values() {
    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
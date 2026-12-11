fn main() {
    println!("Hello, world!");

    another_function();
    let x = five();
    println!("The value if x is: {x}")
}


// 无返回值函数
fn another_function() {
    println!("Anothrer function");
}

// 有返回值函数
fn five() -> i32 {
    5
}


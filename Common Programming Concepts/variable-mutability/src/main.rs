// Variables and Mutability
// 变量与可变性

fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}

// Declaring Constants  声明常量
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    // 计算矩形面积-方法一
    let width1 = 30;
    let height1 = 50;

    println!(
        "The area of the rectangle is {} square pixels.",
        area1(width1, height1)
    );

    println!("---------------------------------");

    // 计算矩形面积-方法二-使用元组重构
    let rect1 = (30, 50);

    println!(
        "The area of the rectangle is {} square pixels.",
        area2(rect1)
    );

    println!("---------------------------------");

    // 计算矩形面积-方法三-使用结构重构
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    /*打印完整结构体 */
    // println!("rect1 is {rect1}");    // 不可用
    // println!("rect1 is {rect1:?}");     // 需要在结构体上加上 #[derive（Debug）]
    println!("rect1 is {rect1:#?}");     // 格式化输出


    println!("---------------------------------");
    // 使用 dbg! 打印，dbg! 返回表示所有权
    let scale = 2;
    let rect2 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };

    dbg!(&rect2);


    println!("---------------------------------");

    println!{
        "The area of the rectangle is {} square pixels.",
        area3(&rect1)
    };
}

// 方法一
fn area1(width: u32, height: u32) -> u32 {
    width * height
}

// 方法二
fn area2(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

// 方法三
fn area3(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
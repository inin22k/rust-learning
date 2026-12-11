#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// 方法
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // 可以将某个方法命名为结构体中的某个字段
    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    // Associated Functions  相关功能
    // 关联函数
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

/*多个 impl 模块，每个结构体可以拥有多个impl块 */
impl Rectangle {
}

fn main() {
    // Method Syntax  方法语法
    // let rect1 = Rectangle {
    //     width: 30,
    //     height: 50,
    // };

    // println!(
    //     "The area of the ractangle is {} square pixels.",
    //     rect1.area()
    // );

    // 方法命名为结构体中的字段
    // let rect2 = Rectangle {
    //     width: 30,
    //     height: 50,
    // };

    // if rect2.width() {
    //     println!("The rectangle has a nonzero width; it is {}", rect2.width);
    // }

    

    // 参数更多的方法
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10, 
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    // 调用关联函数
    let sq = Rectangle::square(3);

    dbg!(sq);
}

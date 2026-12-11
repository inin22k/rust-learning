// 使用 use 关键字将路径纳入范围
// mod front_of_house {
//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//     }
// }

// use crate::front_of_house::hosting;

// pub fn eat_at_restaurant() {
//     hosting::add_to_waitlist();
// }

// use 语句仅在其作用域内有效。
// mod front_of_house {
//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//     }
// }

// use crate::front_of_house::hosting; // use在这里使用则无效

// mod customer {
//     // use crate::front_of_house::hosting; // 正确做法
//     pub fn eat_at_restaurant() {
//         hosting::add_to_waitlist();
//     }
// }

// 创建惯用路径 use - 不能将函数付模块纳入作用域，虽然这样能够编译成功，但是不推荐这样做
// 使用 use 将 add_to_waitlist 函数引入作用域，而该用法并不规范
// mod front_of_house {
//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//     }
// }

// use crate::front_of_house::hosting::add_to_waitlist;

// pub fn eat_at_restaurant() {
//     add_to_waitlist();
// }

// 当使用 use 引入结构体、枚举以及其他项时，指定完整路径是惯用做法。
// 以惯用方式将 HashMap 纳入范围: 见use-keyword-ex -> src -> main.rs

// 将两个同名类型纳入同一作用域，需要使用它们的父模块。
// use std::fmt;
// use std::io;

// fn function1() -> fmt::Result {}

// fn function2() -> io::Result<()> {}
// 如果我们改为指定 use std::fmt::Result 和 use std::io::Result ，那么在同一个作用域中就会有两个 Result 类型，而当我们使用 Result 时，Rust 便无法分辨我们指的是哪一个。

// 使用 as 关键字提供新名称
// 对于两个同名类型纳入同一作用域，可以指定 as 以及该类型的新的局部名称或别名
// use std::fmt::Result;
// use std::io::Result as IoResult;

// fn function1() -> Result {}

// fn function2() -> IoResult<()> {}

// 使用 pub use 重新出口名称
// 使用 pub use 使某个代码可从新的作用域中可供使用
// 将某个项纳入作用域，同时也使其可供其他方将其纳入自己的作用域
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
// 在此变更之前，外部代码必须使用路径 restaurant::front_of_house::hosting::add_to_waitlist() 
// 来调用 add_to_waitlist 函数，而这同样需要 front_of_house 模块被标记为 pub 。
// 现在，既然这个 pub use 已经从根模块中重新导出了 hosting 模块，外部代码就可以改用路径 restaurant::hosting::add_to_waitlist() 了。

// 使用嵌套路径来清理 use 列表
use std::cmp::Ordering;
use std::io;
// 改用嵌套路径的方式，减少占用垂直空间
use std::{cmp::Ordering, io};
// --snip--
use std::io;
use std::io::Write;
// 改用嵌套路径的方式
use std::io::{self, Write};

// 使用全局操作符导入项目
use std::collections::*;
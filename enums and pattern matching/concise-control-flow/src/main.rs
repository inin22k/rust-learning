// 如果值为 Some ，我们通过将值绑定到模式中的变量 max ，从而在 Some 变体中输出该值。
// 我们不希望对 None 值做任何操作。为了满足 match 表达式，在处理仅一个变体之后必须添加 _ => () ，这会产生需要添加的烦人样板代码。
// let config_max = some(3u8);
// match config_max {
//     Some(max) => println!("The maximum is configured to be {max}"),
//     _ => (),
// }

// 使用 if let 简化
let config_max = Some(3u8);
if let Some(max) = config_max {
    println!("The maximum is configured to be {max}");
}

// match 表达式等同于 if let 和 else 
// match 表达式写法
let mut count = 0;
match coin {
    Coin::Quarter(state) => println!("State quarter from {state:?}!"),
    _ => count += 1,
}
// 使用if let 和 else改造
let mut count = 0;
if let Coin::Quarter(state) = coin {
    println!("State quarter from {state:?}!");
}else{
    count += 1;
}

// 常见的模式是在某个值存在时进行一些计算，否则则返回默认值。
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}

// 使用嵌套在 if let 中的条件语句来检验 1900 年是否存在该状态
fn describe_state_quarter(coin: Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} is pretty old, for America!"))
        }else {
            Some(format!("{state:?} is relatively new."))
        }
    }else {
        None
    }
}

// 使用 if let 生成值或提前返回
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

// 使用 let...else 以阐明通过该函数的流动
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

fn main() {
    
}

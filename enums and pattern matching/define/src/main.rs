// 定义一个枚举
enum IpAddrkind {
    V4,
    V6,
}

// 使用结构体存储 IP 地址的数据及其 IpAddrKind 变体
struct IpAddr {
    kind: IpAddrKind,
    address: String,
}

let home = IpAddr {
    kind: IpAddrKind::V4,
    address: String::from("127.0.0.1"),
};

let loopback = IpAddr {
    kind: IpAddrKind::V6,
    address: String::from("::1"),
};

// 使用枚举存储 IP 地址的数据
// enum IpAddr {
//     V4(String),
//     V6(String),
// }

// let home IpAddr::V4(String::from("127.0.0.1"));

// let loopback = IpAddr::V6(String::from("::1"));

// 使用枚举每个变体可以拥有不同的类型和关联的数据量，这是结构体做不到的。
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

let home = IpAddr::V4(127, 0, 0, 1);

let loopback = IpAddr::V6(String::from("::1");)

// 枚举类型中可以嵌入其他各种类型
enum Message {
    Quit,
    Move {x: i32, y: i32},
    Write(String),
    ChangeColor(i32, i32, i32),
}
    // Quit: Has no data associated with it at all
    // 退出 ：完全没有与之相关的任何数据
    // Move: Has named fields, like a struct does
    // 移动 ：具有命名字段，类似于结构体
    // Write: Includes a single String
    // 写入 ：包含单个字符串
    // ChangeColor: Includes three i32 values
    // ChangeColor：包含三个 i32 值
// 对应的结构体定义方法
struct QuitMessage;
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String);
struct ChangeColorMessage(i32, i32, i32);

// 定义枚举类型的方法
impl Message {
    fn call(&self) {
        // method body would be defined here
    }
}

let m = Message::Write(String::from("hello"));
m.call();
// 方法的主体会使用 self 来获取我们调用该方法的值。
// 在这个示例中，我们创建了一个变量 m，其值为 Message：：Write（String：：from（“hello”）），而当 m.call（） 运行时， 调用方法的正文中将是 self。

// The Option Enum   Option 枚举
// Option 类型编码了非常常见的情形：一个值可以是某种东西，或者它也可以为空。
enum Option<T> {
    None,
    Some(T),
}

let some_number = Some(5);
let some_char = Some('e);

let absent_number: Option<i32> = None;
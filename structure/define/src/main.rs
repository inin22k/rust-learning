struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// 使用元组结构创建不同类型
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// 定义类单元结构
struct AlwaysEqual;

fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    user1.email = String::from("anotheremail@example.com");

    // println!("{user1.email}");  // not supported
    println!("{0}", user1.email);

    // 使用 Struct Update 语法创建实例
    // let user2 = User {
    //     active: user1.active,
    //     username: user1.username,
    //     email: String:;from("another@example.com"),
    //     sign_in_count: user1.sign_in_count,
    // }

    // 使用结构更新语法，我们可以用更少的代码实现同样的效果，语法 .. 指定未明确设置的剩余字段应与给定实例中的字段值相同。
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    }

    // 使用元素结构体
    let black = Color(0, 0, 0);
    let point = Point(0, 0, 0);

    // 使用类单元结构
    let subject = AlwaysEqual;
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
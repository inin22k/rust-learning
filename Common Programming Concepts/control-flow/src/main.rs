/*if expressions
if 表达式 */

// fn main() {
//     // 单分支
//     // let number = 3;

//     // if number < 5 {
//     //     println!("condition was true");
//     // }else {
//     //     println!("condition was false");
//     // }

//     // 多分支
//     // let number = 6;

//     // if number % 4 == 0 {
//     //     println!("number is divisible by 4");
//     // } else if number % 3 == 0 {
//     //     println!("number is divisible by 3");
//     // } else if number % 2 == 0 {
//     //     println!("number is divisible by 2");
//     // } else {
//     //     println!("number is not divisible by 4, 3, or 2");
//     // }
// }

/*repetition with loop
带循环的重复 */
fn main() {
    // 重复代码
    // loop {
    //     println!("again!");
    // }

    // 返回循环中的数值
    // let mut counter = 0;

    // let result = loop {
    //     counter += 1;

    //     if counter == 10 {
    //         break counter * 2;
    //     }
    // };

    // println!("The result is {result}");

    // 使用循环标签进行消歧
    // let mut count = 0;
    // 'counting_up: loop {
    //     println!("count = {count}");
    //     let mut remaining = 10;

    //     loop {
    //         println!("remaining = {remaining}");
    //         if remaining == 9 {
    //             break;
    //         }
    //         if count == 2 {
    //             break 'counting_up;
    //         }
    //         remaining -= 1;
    //     }

    //     count += 1;
    // }
    // println!("End count = {count}");

    // while 循环
    // let mut number = 3;

    // while number != 0 {
    //     println!("{number}!");

    //     number -= 1;
    // }
    // println!("LIFTOFF!!!");

    // while循环浏览数组
    // let a = [10, 20, 30, 40, 50];
    // let mut index = 0;

    // while index < 5 {
    //     println!("the value is: {}", a[index]);

    //     index += 1;
    // }

    //for循环浏览数组
    // let a = [10, 20, 30, 40, 50];

    // for element in a {
    //     println!("the value is: {element}");
    // }

    // 倒着遍历
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}

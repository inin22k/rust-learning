/*
 Integer Types 整数类型*/


// fn main() {
//     /*Numeric Operations  数值运算 */

//     // addition
//     let sum = 5 + 10;

//     // subtraction
//     let difference = 95.5-4.3;

//     // multiplication
//     let product = 4 * 30;

//     // division
//     let quotient = 56.7 / 32.2;
//     let truncated = -5 / 3; // Results in -1

//     // remainder
//     let remainder = 43 % 5;

//     /*The Boolean Type  布尔类型 */
//     let t = true;

//     let f: bool = false;


//     /*The Character Type  字符类型 */
//     let c = 'z';
//     let z: char = 'Z';  
//     let heart_eyed_cat = '😻';

//     println!("The fox is: {heart_eyed_cat}");
// }

/*
Compound Types  复合材料类型 */
fn main() {
    /*The Tuple Type  元组类型 */
    // let tup: (i32, f64, u8) = (500, 6.4, 1);

    let tup = (500, 6.4, 1);

    let(x, y, z) = tup;

    println!("The value of y is: {y}");

    // 使用句点（.）后跟我们想要访问的值的索引
    let x: (i32, f64, u8) = (500, 6.4, 1);
    
    let five_hundred = x.0;

    let six_point_four = x.1;

    let one = x.2;

    println!("The value of five_hundred is: {five_hundred}");

    println!("The value of six_point_four is: {six_point_four}");

    println!("The calue of one is: {one}");


    /*The Array Type  数组类型 */
    
}

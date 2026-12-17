mod parser_combinator;
use parser_combinator::*;
//use std::fmt::Debug;

// fn run_and_print<'a, T, V>(parser: Parser<'a, T>, test_data: V) 
//     where T: Debug, V: Iterator<Item = &'a str>
// {
//     for item in test_data {
//         let result = parser(item);
//         println!("item: {:_>10}; parsed: {:?}", item, result);
//     }
// }

fn main() {
    let p = make_parser_floating_point_number();
    let result = p("");
    println!("input: {}, {:?}", "", result);
    let result = p("a");
    println!("input: a, {:?}", result);
    let result = p("0");
    println!("input: 0, {:?}", result);
    let result = p("-0");
    println!("input -0, {:?}", result);
    let result = p("-0034");
    println!("input -0034, {:?}", result);
    let result = p("-3.4");
    println!("input -3.4 {:?}", result);
    let result = p("0.3.4");
    println!("input 0.3.4 {:?}", result);
}


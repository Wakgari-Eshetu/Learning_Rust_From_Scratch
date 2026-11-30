mod var_mut;
mod data_types;
mod handling_overflow_intergers;
mod operation;
mod function;
mod condition;
mod ownership;
mod reference;
mod problems_solved;
#[path = "struct.rs"]
mod shapes;


fn main() {
    /*let s = String::from("hel lo");
    problems_solved::problem_1::first_word(&s);

    
    println!("Variable Mutability, Data Types, Handling Overflow Integers and Operations in Rust");
    var_mut::variable();
    println!("----------------------------------------");
    println!("Data Types in Rust");
    println!("----------------------------------------");
    data_types::data_types();
    println!("----------------------------------------");
    println!("Handling Overflow Integers in Rust");
    println!("----------------------------------------");
    handling_overflow_intergers::handling_overflow_intergers();
    println!("----------------------------------------");
    println!("Operations in Rust");
    println!("----------------------------------------");
    operation::operation();
    let result = function::function();
    println!("The value of result is: {}", result);
    println!("----------------------------------------");
    println!("Conditionals in Rust");
    println!("----------------------------------------");
    condition::condition();
    println!("----------------------------------------");
    condition::match_expression();
    ownership::ownership();
    reference::refrence();*/

    use shapes::{Rectangle, Circle};
    let rect = Rectangle { width: 5.0, height: 3.0 };
    let circle = Circle { radius: 2.0 };

    println!("Rectangle area: {}", rect.area());
    println!("Rectangle perimeter: {}", rect.perimeter());
    println!("Circle area: {}", circle.area());
    println!("Circle circumference: {}", circle.circumference());

    let rect2 = Rectangle { width: 6.0, height: 2.0 };
    println!("Can rect hold rect2? {}", rect.can_hold(&rect2));
}



use std::io;

fn main() {
    loop {
        println!("\n=== Rust Fundamentals Menu ===");
        println!("1. Variables and Data Types");
        println!("2. Control Flow (if/else, loops)");
        println!("3. Functions");
        println!("4. Ownership and Borrowing");
        println!("5. Structs and Enums");
        println!("6. Exit");
        println!("Choose an option (1-6): ");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");

        match input.trim() {
            "1" => variables_and_data_types(),
            "2" => control_flow(),
            "3" => functions_example(),
            "4" => ownership_and_borrowing(),
            "5" => structs_and_enums(),
            "6" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option! Please choose 1-6."),
        }
    }
}

fn variables_and_data_types() {
    println!("\n--- Variables and Data Types ---");
    
    let x = 5;
    let mut y = 10;
    let name = "Rust";
    let pi = 3.14159;
    let is_learning = true;
    
    println!("Immutable variable x: {}", x);
    println!("Mutable variable y before: {}", y);
    y += 5;
    println!("Mutable variable y after: {}", y);
    println!("String: {}", name);
    println!("Float: {}", pi);
    println!("Boolean: {}", is_learning);
    
    let tuple: (i32, f64, char) = (42, 6.28, 'R');
    println!("Tuple: {:?}", tuple);
    
    let array = [1, 2, 3, 4, 5];
    println!("Array: {:?}", array);
}

fn control_flow() {
    println!("\n--- Control Flow ---");
    
    let number = 7;
    
    if number < 5 {
        println!("{} is less than 5", number);
    } else if number == 5 {
        println!("{} is equal to 5", number);
    } else {
        println!("{} is greater than 5", number);
    }
    
    println!("Counting with for loop:");
    for i in 1..=5 {
        println!("  {}", i);
    }
    
    println!("While loop countdown:");
    let mut countdown = 3;
    while countdown > 0 {
        println!("  {}", countdown);
        countdown -= 1;
    }
    println!("  Blast off!");
    
    match number {
        1..=3 => println!("Number is between 1 and 3"),
        4..=6 => println!("Number is between 4 and 6"),
        7..=9 => println!("Number is between 7 and 9"),
        _ => println!("Number is something else"),
    }
}

fn functions_example() {
    println!("\n--- Functions ---");
    
    let result = add_numbers(5, 3);
    println!("5 + 3 = {}", result);
    
    let (sum, product) = calculate(4, 6);
    println!("4 + 6 = {}, 4 * 6 = {}", sum, product);
    
    greet("Alice");
    
    let square = |x: i32| x * x;
    println!("Square of 4: {}", square(4));
}

fn add_numbers(a: i32, b: i32) -> i32 {
    a + b
}

fn calculate(x: i32, y: i32) -> (i32, i32) {
    (x + y, x * y)
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn ownership_and_borrowing() {
    println!("\n--- Ownership and Borrowing ---");
    
    let s1 = String::from("Hello");
    let s2 = s1.clone();
    
    println!("s1: {}", s1);
    println!("s2: {}", s2);
    
    let s3 = String::from("World");
    let len = calculate_length(&s3);
    println!("The length of '{}' is {}", s3, len);
    
    let mut s4 = String::from("Rust");
    change_string(&mut s4);
    println!("Modified string: {}", s4);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change_string(s: &mut String) {
    s.push_str(" is awesome!");
}

fn structs_and_enums() {
    println!("\n--- Structs and Enums ---");
    
    let person = Person {
        name: String::from("Bob"),
        age: 25,
        email: String::from("bob@example.com"),
    };
    
    println!("Person: {} (age: {})", person.name, person.age);
    println!("Email: {}", person.email);
    
    let colors = vec![Color::Red, Color::Green, Color::Blue];
    
    for color in colors {
        match color {
            Color::Red => println!("The color is red!"),
            Color::Green => println!("The color is green!"),
            Color::Blue => println!("The color is blue!"),
        }
    }
    
    let maybe_number = Some(42);
    match maybe_number {
        Some(n) => println!("Got a number: {}", n),
        None => println!("Got nothing"),
    }
}

struct Person {
    name: String,
    age: u32,
    email: String,
}

enum Color {
    Red,
    Green,
    Blue,
}

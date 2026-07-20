// Summary of the "Tutorial Rust Dasar" video, with unit tests.
// This line tells Cargo to compile src/rust_basics_summary.rs as part of the crate,
// which is what makes `cargo test` discover the tests inside it.
mod rust_basics_summary;

fn main() {
    println!("Hello, rust!");
}


#[test]
fn test_main() {
    println!("Test main function");
}

#[test]
fn test_variable() {
    let name= "Alice";
    println!("Hello, {}", name);
}

#[test]
fn test_mutable_variable() {
    let mut count = 0;
    count += 1;
    println!("Count is {}", count);
}

#[test]
fn test_shadowing() {
    let name: &str = "Bob";
    println!("Original name is {}", name);

    let name: &str = "Charlie";
    println!("Shadowed name is {}", name);
}   

#[test]
fn test_number() {
    let num: i8 = 42;
    println!("The number is {}", num);

    let num_float: f64 = 3.14;
    println!("The float number is {}", num_float);
}

#[test]
fn test_number_conversion() {
    let int_num: i32 = 100;
    let float_num: f64 = int_num as f64;
    println!("Converted number is {}", float_num);

    let float_num2: f32 = 2.5;
    let int_num2: i16 = float_num2 as i16;
    println!("Converted number is {}", int_num2);

    let large_num: u64 = 1_000_000;
    let small_num: u8 = large_num as u8;
    println!("Converted number is {}", small_num);
}

#[test]
fn test_boolean() {
    let is_active: bool = true;
    println!("Is active: {}", is_active);

    let is_greater: bool = 5 > 3;
    println!("Is 5 greater than 3: {}", is_greater);
}

#[test]
fn test_character() {
    let letter: char = 'A';
    println!("The letter is {}", letter);
    let emoji: char = '😊';
    println!("The emoji is {}", emoji);
}

#[test]
fn test_tuple() {
    let mut person: (&str, i32, bool) = ("Dave", 30, true);
    println!("Name: {}, Age: {}, Active: {}", person.0, person.1, person.2);

    let data : (&str, f64, char) = ("Pi", 3.14, 'π');
    println!("{:?}", data);

    let (name , age, active) = person;
    println!("Name: {}, Age: {}, Active: {}", name, age, active);

    person.1 += 1;
    println!("Updated Age: {}", person.1);
}

fn unit() {
    println!("This function returns the unit type");
}

#[test]
fn test_unit() {
    let result: () = unit();
    println!("The result of unit function is {:?}", result);
}

#[test]
fn test_array() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", numbers);

    println!("First element: {}", numbers[0]);

    for number in &numbers {
        println!("Number: {}", number);
    }
}



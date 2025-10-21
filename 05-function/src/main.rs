fn main() {
    example_function();
    let value = another_function(5);
    println!("The value returned from another_function is: {}", value);

    _private_function();

    let area = calculate_area(5.0, 10.0);
    println!("The area is: {}", area);
}

fn example_function() {
    println!("This is an example function.");
}

fn another_function(x: i32) -> i32 {
    x + 1
}

fn _private_function() {
    println!("This is a private function and cannot be accessed outside this module.");
}

fn calculate_area(width: f64, height: f64) -> f64 {
    width * height
}
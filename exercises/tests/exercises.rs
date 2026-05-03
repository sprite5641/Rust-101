use exercises::*;

#[test]
fn test_ex01_double() {
    assert_eq!(ex01_double(), 10);
}

#[test]
fn test_ex02_max_of() {
    assert_eq!(ex02_max_of(3, 7), 7);
    assert_eq!(ex02_max_of(10, 4), 10);
    assert_eq!(ex02_max_of(-1, -5), -1);
}

#[test]
fn test_ex03_sum() {
    assert_eq!(ex03_sum(&[1, 2, 3, 4, 5]), 15);
    assert_eq!(ex03_sum(&[]), 0);
    assert_eq!(ex03_sum(&[-1, 1]), 0);
}

#[test]
fn test_ex04_area() {
    let r = Rectangle::new(3.0, 4.0);
    assert!((r.area() - 12.0).abs() < 1e-9);
}

#[test]
fn test_ex05_circle_area() {
    let circle = Shape::Circle { radius: 1.0 };
    assert!((ex05_area(&circle) - std::f64::consts::PI).abs() < 1e-9);
}

#[test]
fn test_ex05_square_area() {
    let sq = Shape::Square { side: 5.0 };
    assert!((ex05_area(&sq) - 25.0).abs() < 1e-9);
}

#[test]
fn test_ex05_triangle_area() {
    let tri = Shape::Triangle {
        base: 4.0,
        height: 6.0,
    };
    assert!((ex05_area(&tri) - 12.0).abs() < 1e-9);
}

#[test]
fn test_ex06_safe_divide_ok() {
    assert_eq!(ex06_safe_divide(10, 2), Some(5));
    assert_eq!(ex06_safe_divide(7, 3), Some(2));
}

#[test]
fn test_ex06_safe_divide_zero() {
    assert_eq!(ex06_safe_divide(10, 0), None);
}

#[test]
fn test_ex07_add_strings_ok() {
    assert_eq!(ex07_add_strings("3", "5"), Ok(8));
    assert_eq!(ex07_add_strings("100", "200"), Ok(300));
}

#[test]
fn test_ex07_add_strings_err() {
    assert!(ex07_add_strings("abc", "5").is_err());
    assert!(ex07_add_strings("3", "xyz").is_err());
}

#[test]
fn test_ex08_sum_even_squares() {
    assert_eq!(ex08_sum_even_squares(&[1, 2, 3, 4]), 4 + 16); // 2² + 4² = 20
    assert_eq!(ex08_sum_even_squares(&[1, 3, 5]), 0);
    assert_eq!(ex08_sum_even_squares(&[]), 0);
}

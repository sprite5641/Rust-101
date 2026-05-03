pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn divide_ok() {
        assert_eq!(divide(10, 2), Ok(5));
    }

    #[test]
    fn divide_by_zero_returns_error() {
        let result = divide(10, 0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "cannot divide by zero");
    }

    #[test]
    fn is_even_check() {
        assert!(is_even(4));
        assert!(!is_even(3));
    }

    #[test]
    #[should_panic(expected = "boom")]
    fn panic_test_example() {
        panic!("boom");
    }

    #[test]
    #[ignore]
    fn slow_test() {
        assert_eq!(add(100, 200), 300);
    }
}

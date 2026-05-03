use testing::{add, divide};

#[test]
fn add_then_divide() {
    let sum = add(8, 2);
    let half = divide(sum, 2).unwrap();
    assert_eq!(half, 5);
}

#[test]
fn chain_of_operations() {
    let result = divide(add(20, 4), 6).unwrap();
    assert_eq!(result, 4);
}

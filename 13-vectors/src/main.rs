fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.pop();
    println!("Vector: {:?}", v);

    let mut s = String::new();
    s.push_str("Hello, ");
    s.push_str("world!");
    println!("String: {}", s);

    use std::collections::HashMap;
    let mut map = HashMap::new();
    map.insert("key1", "value1");
    map.insert("key2", "value2");
    println!("HashMap: {:?}", map);

}

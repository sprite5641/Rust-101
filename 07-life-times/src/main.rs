fn main() {
    let treasure_map1 = String::from("X marks the spot!");
    let treasure_map2 = String::from("Follow the river to find the treasure.");

    let longest_map = longest_map(&treasure_map1, &treasure_map2);
    println!("The longest treasure map is: {}", longest_map);
}

fn longest_map<'a>(map1: &'a str, map2: &'a str) -> &'a str {
    if map1.len() > map2.len() {
        map1
    } else {
        map2
    }
}
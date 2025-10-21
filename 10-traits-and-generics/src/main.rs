fn main() {
    let mut int_inventory = Inventory::new();
    int_inventory.add_item(10);
    int_inventory.add_item(20);

    let mut string_inventory = Inventory::new();
    string_inventory.add_item(String::from("Sword"));
    string_inventory.add_item(String::from("Shield"));

    println!("Integer Inventory: {:?}", int_inventory.items);
    println!("String Inventory: {:?}", string_inventory.items);

    describe_inventory(&int_inventory);  
    describe_inventory(&string_inventory);
}

struct Inventory<T> {
    items: Vec<T>,
}

impl<T> Inventory<T> {
    fn new() -> Self {
        Inventory { items: Vec::new() }
    }

    fn add_item(&mut self, item: T) {
        self.items.push(item);
    }
}

fn describe_inventory<T: std::fmt::Debug>(inventory: &Inventory<T>) {
    println!("Inventory contains: {:?}", inventory.items);
}


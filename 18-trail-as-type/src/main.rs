trait Weapon {
    fn damage(&self) -> u32;
}

struct Sword;
struct Bow;

impl Weapon for Sword {
    fn damage(&self) -> u32 {
        50
    }
}

impl Weapon for Bow {
    fn damage(&self) -> u32 {
        30
    }
}

fn get_weapon_damage(weapon: &dyn Weapon) -> u32 {
    weapon.damage()
}

fn main() {
    let my_sword = Sword;
    let my_bow = Bow;

    println!("Sword damage: {}", get_weapon_damage(&my_sword));
    println!("Bow damage: {}", get_weapon_damage(&my_bow));
}

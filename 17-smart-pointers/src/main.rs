use std::{cell::RefCell, rc::Rc};

fn main() {
    let cheat = Rc::new(RefCell::new(0));

    {
        let cheat1 = Rc::clone(&cheat);
        let cheat2 = Rc::clone(&cheat);

        *cheat1.borrow_mut() += 10;
        *cheat2.borrow_mut() += 20;

        println!("Cheat after cheat1 and cheat2: {}", cheat.borrow());
    }
}

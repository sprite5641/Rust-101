macro_rules! say_hello {
    () => {
        println!("Hello, world!");
    };
}

macro_rules! say_something {
    ($msg:expr) => {
        println!("You said: {}", $msg);
    };
}

macro_rules! magic_spelling {
    (foo) => {
        println!("You spelled 'foo'!");
    };
    (bar) => {
        println!("You spelled 'bar'!");
    };
}

fn main() {
    say_hello!();
    say_something!("Hello, Rust!");
    magic_spelling!(foo);
    magic_spelling!(bar);
}
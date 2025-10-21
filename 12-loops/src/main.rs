fn main() {
    for i in 0..5 {
        println!("For loop iteration: {}", i);
    }

    let mut count = 0;
    while count < 5 {
        println!("While loop count: {}", count);
        count += 1;
    }

    let mut num = 0;
    loop {
        if num >= 5 {
            break;
        }
        println!("Loop iteration: {}", num);
        num += 1;
    }

    println!("Loop finished");
}

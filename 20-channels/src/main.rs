use std::thread;


fn main() {
    let loots = vec!["gold", "silver", "diamond"];
    let mut handles = vec![];
    let (tx, rx) = std::sync::mpsc::channel();

    for loot in loots {
        let thread_tx = tx.clone();
        let handle = thread::spawn(move || {
            thread_tx.send(format!("Collected: {}", loot)).unwrap();
        });
        handles.push(handle);
    }

    drop(tx);
    for received in rx {
        println!("{}", received);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("All threads have finished execution.");
}

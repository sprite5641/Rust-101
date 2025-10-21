use tokio;

#[tokio::main]
async fn main() {
    let handle1 = tokio::spawn(example_async_function());

    let handle2 = tokio::spawn(another_async_function());

    let _ = tokio::join!(handle1, handle2);
}

async fn example_async_function() {
    println!("This is an example async function.");
}

async fn another_async_function() {
    println!("This is another async function.");
}
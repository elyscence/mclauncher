#[tokio::main]
async fn main() {
    // hellooo
    println!("Hello, world!");

    tokio::signal::ctrl_c().await.unwrap();
}

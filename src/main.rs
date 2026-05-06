use tokio::net::{TcpListener, TcpStream};
use std::time::Duration;

#[tokio::main]
async fn main(){
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    println!("The control Tower is Online");

    loop{
        let(socket, _addr) = listener.accept().await.unwrap();

        tokio::spawn(async move{
           handle_connection(socket).await;
        });
    }
}

async fn handle_connection(mut _socket : TcpStream){
    println!("The plane is about to land");
    tokio::time::sleep(Duration::from_secs(3)).await;

    println!("The plane landed well and runway is clear");
}
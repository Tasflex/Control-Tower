use tokio::net::{TcpListener, TcpStream};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

type RunwayLog = Arc<Mutex<HashMap<String, String>>>;

#[tokio::main]
async fn main(){
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    
    let master_log :RunwayLog = Arc::new(Mutex::new(HashMap::new()));

    println!("The Tower is online, Master Log created successfully");

    loop{
        let (socket, _) = listener.accept().await.unwrap();
        let small_log = master_log.clone();

        tokio::spawn(async move{
              handle_plane(socket,small_log).await;
        });

    }
}

async fn handle_plane(mut _socket : TcpStream, log:RunwayLog){
    println!("Simulating plane landing");

    {
        let mut log_guard = log.lock().unwrap();
        log_guard.insert ("Runway".to_string(), "Occupied".to_string());
        println!("Log Updated: Runway A is now occupied")
        
    }

    tokio::time::sleep(Duration::from_secs(2)).await;
}



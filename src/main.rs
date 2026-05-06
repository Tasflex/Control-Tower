use tokio::net::{TcpListener, TcpStream};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// * Thread Alias - Thread safe, Shared Map.
type RunwayLog = Arc<Mutex<HashMap<String, String>>>;


#[tokio::main]
async fn main(){
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    // * Initialize The Master Log Once.
    let master_log: RunwayLog = Arc::new(Mutex::new(HashMap::new()));

    println!("Tower Online. Master Log Initialized");

    loop{
        let (socket, _) = listener.accept().await.unwrap();

        // * 2. Clone the handle. Both 'Master_Log' and 'log_handle'
        // * Point to the Exact Same Hashmap in Memory.

        let log_handle = master_log.clone();

        tokio::spawn(async move{
            handle_plane(socket, log_handle).await;
        });
    }
}


async fn handle_plane(mut _socket: TcpStream, log: RunwayLog){
    // * We use a small scope to "lock, write, and Unlock"
    {
        let mut log_guard = log.lock().unwrap();
        log_guard.insert("Runway_A".to_string(), "Occupied".to_string() );

        println!("Log Updated: Runway A is now occupied")
    }

    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
}
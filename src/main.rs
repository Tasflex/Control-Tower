use control_tower::{TowerCommand};
use tokio::sync::{mpsc, oneshot};
use std::time::Duration;




async fn run_manager(mut rx: mpsc::Receiver<TowerCommand>){
let mut airport_open = true;
let mut landed_planes = Vec::new();

while let Some(cmd) = rx.recv().await{
    match cmd{
        TowerCommand::RequestLanding{plane_id, resp} =>{
landed_planes.push(plane_id.clone());
println!("Tower Log: Plane {plane_id} has landed");

// * Send a reply back to a specific plane.

let _ = resp.send(format!("Confirmed, {}. Welcome home!", plane_id));
        }
        TowerCommand::CheckStatus {resp} =>{
            let _ = resp.send(airport_open);
        }
    }
}

}

#[tokio::main]
async fn main(){
    // * Create a channel with a capacity of 32 (Backpressure!)
    let (tx, rx) = mpsc::channel(32);


    // * Spawn The manager(Controller)
    tokio::spawn(async move{
        run_manager(rx).await;
    });

    // * Simulate a plane (Client);
    let tx_plane1 = tx.clone();
    tokio::spawn(async move{
        // * Create a One Shot for the Reply!

    let (resp_tx, resp_rx) = oneshot::channel();

    let msg = TowerCommand::RequestLanding{
        plane_id: "Flight-777".to_string(),
        resp : resp_tx,
    };

tx_plane1.send(msg).await.unwrap();

let reply = resp_rx.await.unwrap();
println!("Pilot 777 Radio: {}", reply);
    });

    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

}
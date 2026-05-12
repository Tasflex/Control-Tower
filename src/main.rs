use control_tower::Command;

use tokio::sync::{mpsc, oneshot};
use mini_redis::client;

#[tokio::main]
async fn main(){
    // * Create a new channel with a capacity 32.
    let(tx, mut rx) = mpsc::channel(32);
    let tx2 = tx.clone();



let manager = tokio::spawn(async move{
    let mut client = client::connect("127.0.0.1:6379").await.unwrap();

    // * Start Receiving Messages
while let Some(cmd) = rx.recv().await{
    match cmd{
       Command::Get{key, resp} =>{
        let res = client.get(&key).await;
        // *Ignore Errors.
        let _ = resp.send(res);
       }
       Command::Set{key, val, resp}=>{
        let res = client.set(&key, val).await;
        // * Ignore Errors.
        let _ = resp.send(res);
       }
    }
}
});

// * Spawn 2 tasks, one setting a value and the other querying for key that was set.

let t1 = tokio::spawn(async move{
    let (resp_tx, resp_rx) = oneshot::channel();
    let cmd = Command::Get{
        key : "foo".to_string(),
        resp : resp_tx,
    };

    // * Send the Get Request.
    if tx.send(cmd).await.is_err(){
        eprintln!("Connection task shutdown");
        return;
    }

    // * Await the Response
    let res = resp_rx.await;
    println!("Got (Get) = {:?}", res);

});

let t2 = tokio::spawn(async move{
let (resp_tx, resp_rx) = oneshot::channel();
let cmd = Command::Set{
    key: "foo".to_string(),
    val : "bar".into(),
    resp: resp_tx,
};
// * Send the SET request.
if tx2.send(cmd).await.is_err(){
    eprintln!("Connection task shutdown");
    return;
}

let res = resp_rx.await;
println!("GOT (Set) = {:?}", res);
});

t1.await.unwrap();
t2.await.unwrap();
manager.await.unwrap();
}
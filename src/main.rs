use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use control_tower::ShardedDb;

#[tokio::main]
async fn main(){
    // * We create 16 shards. Now 16 threads can work in parralel!
    let shared_db = Arc::new(ShardedDb::new(16));

    let key = "Runway_Alpha";
    let value = "Cleared";

    // * Usage : Find the right shard and lock only that one.
    let shard_index = shared_db.get_shard_index(key);
    let mut shard = shared_db.shards[shard_index].lock().unwrap();

    shard.insert(key.to_string(), value.to_string());
    println!("Key {} saved to shard #{}", key, shard_index)
}





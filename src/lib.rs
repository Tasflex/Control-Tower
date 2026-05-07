

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};


// * 1. Define our Sharded Database
pub struct ShardedDb{
    // * A vector of independent locks
   pub shards: Vec<Mutex<HashMap<String, String>>>,
}

impl ShardedDb{
    // * Initialize with N shards
   pub fn new(num_shards : usize) -> Self{
        let mut shards = Vec::with_capacity(num_shards);
        for _  in 0..num_shards{
            shards.push(Mutex::new(HashMap::new()));
        }
        ShardedDb {shards}
    }

//    * Routing Logic: Which shard does this key belong to.
pub fn get_shard_index(&self, key: &str) -> usize{
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    (hasher.finish() as usize)  % self.shards.len()
}

}


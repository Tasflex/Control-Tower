use bytes::Bytes;
use tokio::sync::{mpsc, oneshot};
use mini_redis::{client};

#[derive(Debug)]
pub enum Command{
    Get{
        key: String,
        resp: Responder<Option<Bytes>>,
    },
    Set{
        key: String,
        val: Bytes,
        resp: Responder<()>,
    }
}

type Responder<T> = oneshot::Sender<mini_redis::Result<T>>;
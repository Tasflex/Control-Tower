use tokio::sync::{mpsc, oneshot};

type Responder<T> = oneshot::Sender<T>;

#[derive(Debug)]
pub enum TowerCommand{
    // * Get Command
    RequestLanding{
       plane_id: String,
       resp: Responder<String>
    },

    CheckStatus{
        resp: Responder<bool>,
    }
}


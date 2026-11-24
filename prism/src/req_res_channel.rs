use std::sync::{
    Arc,
    mpsc::{Receiver, Sender, channel},
};

pub struct ReqResChannel<T, U> {
    pub req_sender: Arc<Sender<T>>,
    pub req_receiver: Receiver<T>,
    pub res_sender: Arc<Sender<U>>,
    pub res_receiver: Receiver<U>,
}

impl<T: Clone, U: Clone> ReqResChannel<T, U> {
    pub fn new() -> Self {
        let (req_sender, req_receiver): (Sender<T>, Receiver<T>) = channel();
        let (res_sender, res_receiver): (Sender<U>, Receiver<U>) = channel();
        ReqResChannel {
            req_sender: Arc::new(req_sender),
            req_receiver: (req_receiver),
            res_sender: Arc::new(res_sender),
            res_receiver: (res_receiver),
        }
    }
}

use crate::raft_types::{ClientRequest, ClientResponse};
use openraft::{Entry, EntryPayload};

#[derive(Default)]
pub struct StateMachine;

impl StateMachine {
    pub fn apply(&mut self, entry: &Entry<ClientRequest>) -> ClientResponse {
        match &entry.payload {
            EntryPayload::Normal(data) => {
                // In real systems: update state
                ClientResponse { success: true }
            }
            _ => ClientResponse { success: false },
        }
    }
}

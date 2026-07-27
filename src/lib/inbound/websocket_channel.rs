use crate::domain::channels::{
    models::channel::ChannelMessage,
    ports::{ChannelSocket, MessageStream},
};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};
use tokio::sync::broadcast;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

#[derive(Clone, Default, Debug)]
pub struct InMemoryChannelBroker {
    channels: Arc<RwLock<HashMap<String, broadcast::Sender<String>>>>,
}

impl InMemoryChannelBroker {
    pub fn new() -> Self {
        Self {
            channels: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    fn get_or_create(&self, channel_name: &str) -> broadcast::Sender<String> {
        if let Ok(guard) = self.channels.read() {
            if let Some(tx) = guard.get(channel_name) {
                return tx.clone();
            }
        }

        let mut guard = self.channels.write().unwrap();
        guard
            .entry(channel_name.to_string())
            .or_insert_with(|| {
                let (tx, _) = broadcast::channel(100);
                tx
            })
            .clone()
    }
}

impl ChannelSocket for InMemoryChannelBroker {
    fn publish(&self, message: &ChannelMessage) -> Result<(), String> {
        let tx = self.get_or_create(&message.channel);
        let _ = tx.send(message.content.clone());
        Ok(())
    }

    fn subscribe(&self, channel_name: &str) -> MessageStream {
        let tx = self.get_or_create(channel_name);
        let rx = tx.subscribe();
        let stream = BroadcastStream::new(rx).filter_map(|res| res.ok());

        Box::pin(stream)
    }
}

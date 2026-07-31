use std::{
    collections::HashMap,
    pin::Pin,
    sync::{Arc, RwLock},
};

use futures_util::Stream;
use tokio::sync::broadcast;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use crate::domain::channels::{
    models::{channel::ChannelMessage, user::Channel},
    ports::MemoryBrokerCatching,
};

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

    fn get_or_create(&self, channel: &str) -> broadcast::Sender<String> {
        if let Some(tx) = self.channels.read().unwrap().get(channel) {
            return tx.clone();
        }

        let mut channels = self.channels.write().unwrap();

        channels
            .entry(channel.to_owned())
            .or_insert_with(|| {
                let (tx, _) = broadcast::channel(100);
                tx
            })
            .clone()
    }

    pub fn publish(&self, message: &ChannelMessage) -> Result<(), String> {
        let tx = self.get_or_create(&message.channel);
        let message = &message.content;
        tx.send(message.clone())
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub fn subscribe(&self, channel: &str) -> Pin<Box<dyn Stream<Item = String> + Send + 'static>> {
        Box::pin(
            BroadcastStream::new(self.get_or_create(channel).subscribe()).filter_map(|r| r.ok()),
        )
    }
}

impl MemoryBrokerCatching for InMemoryChannelBroker {
    async fn init_broker_channels(&self, channels: &Vec<Channel>) -> () {
        for channel in channels {
            self.get_or_create(&channel.title().to_string());
        }
    }
}

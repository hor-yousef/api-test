use std::fmt::Display;

use thiserror::Error;

#[derive(Clone, Debug)]
pub struct ChannelMessage {
    pub channel: String,
    pub content: String,
}
#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Default)]
pub struct ChannelTitle(String);
impl ChannelTitle {
    pub fn new(raw: String) -> Result<ChannelTitle, ChannelTitleError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(ChannelTitleError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}
#[derive(Debug, Clone, Error)]
#[error("channel title cannot be empty")]
pub struct ChannelTitleError;
impl Display for ChannelTitle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Channel {
    id: i64,
    title: ChannelTitle,
    disabled: bool,
    user_id: i64,
    required_auth: bool,
}

pub struct CreateChannelRequest {
    pub title: ChannelTitle,
    pub disabled: bool,
    pub user_id: i64,
    pub required_auth: bool,
}

pub struct UpdateChannelRequest {
    pub title: Option<ChannelTitle>,
    pub disabled: Option<bool>,
    pub required_auth: Option<bool>,
    pub user_id: i64,
}

impl UpdateChannelRequest {
    pub fn new(
        title: Option<ChannelTitle>,
        disabled: Option<bool>,
        required_auth: Option<bool>,
        user_id: i64,
    ) -> Self {
        Self {
            title,
            disabled,
            required_auth,
            user_id,
        }
    }
}

#[derive(Debug, Error)]
pub enum ChannelErrorRequest {
    #[error("not allowed to access this resource")]
    NotAllowed,

    #[error("Channel title already use, Please choose anther one")]
    Duplicated,

    #[error("Channel not found")]
    NotFound,

    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}
impl CreateChannelRequest {
    pub fn new(title: ChannelTitle, disabled: bool, user_id: i64, required_auth: bool) -> Self {
        Self {
            title,
            disabled,
            user_id,
            required_auth,
        }
    }
}
impl Channel {
    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn title(&self) -> &ChannelTitle {
        &self.title
    }

    pub fn disabled(&self) -> bool {
        self.disabled
    }
    pub fn required_auth(&self) -> bool {
        self.required_auth
    }

    pub fn user_id(&self) -> i64 {
        self.user_id
    }
    pub fn new_from_request(request: &CreateChannelRequest, id: i64) -> Self {
        Self {
            disabled: request.disabled,
            title: request.title.clone(),
            user_id: request.user_id,
            required_auth: request.required_auth,
            id,
        }
    }
    pub fn new(
        title: ChannelTitle,
        disabled: bool,
        user_id: i64,
        id: i64,
        required_auth: bool,
    ) -> Self {
        Self {
            disabled: disabled,
            title: title.clone(),
            user_id: user_id,
            id,
            required_auth,
        }
    }
}

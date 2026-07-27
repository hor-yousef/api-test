use std::pin::Pin;

use futures_util::Stream;

use crate::domain::channels::models::{
    channel::ChannelMessage,
    user::{
        AuthenticationTokenError, Channel, ChannelErrorRequest, CreateChannelRequest,
        CreateUserError, CreateUserSessionError, GetUserError, GetUserRequest, GetUsersError,
        Password, PasswordHashingError, Session, SessionCreateRequest, Token, User,
        UserCreateRequest, ViewUserDate,
    },
};

pub trait UserPasswordHasher: Clone + Send + Sync + 'static {
    fn hash(
        &self,
        pass: &Password,
    ) -> impl Future<Output = Result<Password, PasswordHashingError>> + Send;
    fn verify(
        &self,
        pass: Password,
        hash: Password,
    ) -> impl Future<Output = Result<bool, PasswordHashingError>> + Send;
}

pub trait UserService: Clone + Send + Sync + 'static {
    fn create_user(
        &self,
        req: &UserCreateRequest,
    ) -> impl Future<Output = Result<User, CreateUserError>> + Send;
    fn get_all_user(&self)
    -> impl Future<Output = Result<Vec<ViewUserDate>, GetUsersError>> + Send;
    fn get_user(
        &self,
        req: &GetUserRequest,
    ) -> impl Future<Output = Result<(ViewUserDate, Token), GetUserError>> + Send;
    fn create_session(
        &self,
        session: &SessionCreateRequest,
    ) -> impl Future<Output = Result<Session, CreateUserSessionError>> + Send;
    fn create_channel(
        &self,
        channel_request: &CreateChannelRequest,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;
    fn verify_identity(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<bool, AuthenticationTokenError>> + Send;
}

pub trait UserRepository: Clone + Send + Sync + 'static {
    fn create_user(
        &self,
        user: &UserCreateRequest,
        encrypted_password: Password,
    ) -> impl Future<Output = Result<User, CreateUserError>> + Send;

    fn get_all_user(&self)
    -> impl Future<Output = Result<Vec<ViewUserDate>, GetUsersError>> + Send;
    fn create_session(
        &self,
        user_session: &SessionCreateRequest,
        refresh_token: &Token,
    ) -> impl Future<Output = Result<Session, CreateUserSessionError>> + Send;
    fn get_session(
        &self,
        refresh_toke: &Token,
    ) -> impl Future<Output = Result<Session, AuthenticationTokenError>> + Send;
    fn get_user_by_identifier(
        &self,
        login_request: &GetUserRequest,
    ) -> impl Future<Output = Result<ViewUserDate, GetUserError>> + Send;
    fn create_channel(
        &self,
        channel_request: &CreateChannelRequest,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;
}

pub trait UserMetrics: Clone + Send + Sync + 'static {
    fn recorded_user_creation_success(&self) -> impl Future<Output = ()> + Send;
    fn recorded_user_creation_failure(&self) -> impl Future<Output = ()> + Send;
}

pub trait AuthenticationToken: Clone + Send + Sync + 'static {
    fn generate_access_token(
        &self,
        user_id: &str,
    ) -> impl Future<Output = Result<Token, AuthenticationTokenError>> + Send;

    fn generate_refresh_token(
        &self,
    ) -> impl Future<Output = Result<Token, AuthenticationTokenError>> + Send;

    fn verify_access_token(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<bool, AuthenticationTokenError>> + Send;
}

pub type MessageStream = Pin<Box<dyn Stream<Item = String> + Send>>;

pub trait ChannelSocket: Send + Sync + Clone {
    fn publish(&self, message: &ChannelMessage) -> Result<(), String>;

    fn subscribe(&self, channel_name: &str) -> MessageStream;
}

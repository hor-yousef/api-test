use uuid::Uuid;

use crate::domain::channels::models::{
    channel::{Channel, ChannelErrorRequest, CreateChannelRequest, UpdateChannelRequest},
    user::{
        APIKey, APIKeyError, AuthenticationTokenError, CreateAPIKeyRequest, GetSessionError,
        GetUserError, GetUserRequest, GetUsersError, Password, PasswordHashingError, Session,
        SessionCreateOrGetRequest, SessionCreateRequest, Token, UpdateAPIKeyRequest, User,
        UserCreateRequest, UserError, UserSessionError, UserUpdateRequest, ViewUserDate,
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
    ) -> impl Future<Output = Result<User, UserError>> + Send;
    fn get_all_user(
        &self,
        page: i64,
    ) -> impl Future<Output = Result<(Vec<ViewUserDate>, i64), GetUsersError>> + Send;
    fn get_user(
        &self,
        req: &GetUserRequest,
    ) -> impl Future<Output = Result<ViewUserDate, GetUserError>> + Send;
    fn get_or_create_session(
        &self,
        session: &SessionCreateRequest,
    ) -> impl Future<Output = Result<Session, UserSessionError>> + Send;
    fn create_channel(
        &self,
        channel_request: &CreateChannelRequest,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;
    fn verify_identity(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<(i64, i32), AuthenticationTokenError>> + Send;
    fn get_all_channel(
        &self,
        page: i64,
        user_id: i64,
    ) -> impl Future<Output = Result<(Vec<Channel>, i64), ChannelErrorRequest>> + Send;
    fn create_api_key(
        &self,
        api_key_request: &CreateAPIKeyRequest,
    ) -> impl Future<Output = Result<APIKey, APIKeyError>> + Send;

    fn refresh_token(
        &self,
        refresh_token: &Token,
    ) -> impl Future<Output = Result<Token, GetSessionError>> + Send;
    fn get_all_user_session(
        &self,
        page: u32,
        user_id: i64,
    ) -> impl Future<Output = Result<(Vec<Session>, u32), GetSessionError>> + Send;

    fn get_user_details(
        &self,
        user_id: i64,
    ) -> impl Future<Output = Result<ViewUserDate, GetUserError>> + Send;

    fn get_channel_details(
        &self,
        channel_id: i64,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;

    fn get_all_api_keys(
        &self,
        page: u32,
        user_id: i64,
    ) -> impl Future<Output = Result<(Vec<APIKey>, i64), APIKeyError>> + Send;

    fn get_user_api_key_details(
        &self,
        id: String,
        user_id: i64,
    ) -> impl Future<Output = Result<APIKey, APIKeyError>> + Send;
    fn get_valid_api_key_details(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<APIKey, APIKeyError>> + Send;
    fn update_channel_by_id(
        &self,
        id: u32,
        request: UpdateChannelRequest,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;

    fn delete_channel_by_id(
        &self,
        id: u32,
        user_id: i64,
    ) -> impl Future<Output = Result<bool, ChannelErrorRequest>> + Send;

    fn update_api_key_by_id(
        &self,
        id: String,
        request: UpdateAPIKeyRequest,
    ) -> impl Future<Output = Result<String, APIKeyError>> + Send;

    fn update_user_by_id(
        &self,
        id: u32,
        request: UserUpdateRequest,
    ) -> impl Future<Output = Result<i64, UserError>> + Send;

    fn delete_user_by_id(&self, id: u32) -> impl Future<Output = Result<bool, UserError>> + Send;
    fn end_user_session(
        &self,
        user_id: i32,
        session_id: i32,
    ) -> impl Future<Output = Result<i32, UserSessionError>> + Send;
    fn login_user(
        &self,
        req: &GetUserRequest,
        session: SessionCreateOrGetRequest,
    ) -> impl Future<Output = Result<(ViewUserDate, Session, Token), GetUserError>> + Send;
}

pub trait UserRepository: Clone + Send + Sync + 'static {
    fn create_user(
        &self,
        user: &UserCreateRequest,
        encrypted_password: Password,
    ) -> impl Future<Output = Result<User, UserError>> + Send;

    fn get_all_user(
        &self,
        page: i64,
    ) -> impl Future<Output = Result<Vec<ViewUserDate>, GetUsersError>> + Send;
    fn create_session(
        &self,
        user_session: &SessionCreateRequest,
        refresh_token: &Token,
    ) -> impl Future<Output = Result<Session, UserSessionError>> + Send;
    fn get_active_session(
        &self,
        refresh_toke: &Token,
    ) -> impl Future<Output = Result<Session, GetSessionError>> + Send;
    fn get_user_by_identifier(
        &self,
        login_request: &GetUserRequest,
    ) -> impl Future<Output = Result<ViewUserDate, GetUserError>> + Send;
    fn create_channel(
        &self,
        channel_request: &CreateChannelRequest,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;
    fn get_all_channel(
        &self,
        page: i64,
        user_id: i64,
    ) -> impl Future<Output = Result<(Vec<Channel>, i64), ChannelErrorRequest>> + Send;
    fn get_all_no_pagination(
        &self,
    ) -> impl Future<Output = Result<Vec<Channel>, ChannelErrorRequest>> + Send;
    fn get_user_total(&self) -> impl Future<Output = Result<i64, GetUsersError>> + Send;
    fn get_channel_total(&self) -> impl Future<Output = Result<i64, ChannelErrorRequest>> + Send;
    fn create_api_key(
        &self,
        api_key_request: &CreateAPIKeyRequest,
    ) -> impl Future<Output = Result<APIKey, APIKeyError>> + Send;
    fn get_all_user_session(
        &self,
        page: i64,
        user_id: i32,
    ) -> impl Future<Output = Result<(Vec<Session>, u32), GetSessionError>> + Send;

    fn get_user_active_session(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<(Vec<Session>, u32), GetSessionError>> + Send;

    fn get_user_by_id(
        &self,
        user_id: i64,
    ) -> impl Future<Output = Result<ViewUserDate, GetUserError>> + Send;
    fn get_channel_by_id(
        &self,
        channel_id: i64,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;
    fn get_api_keys(
        &self,
        page: i64,
        user_id: i32,
    ) -> impl Future<Output = Result<(Vec<APIKey>, i64), APIKeyError>> + Send;

    fn get_valid_api_key_by_id(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<APIKey, APIKeyError>> + Send;
    fn get_user_api_key_by_id(
        &self,
        id: String,
        user_id: i32,
    ) -> impl Future<Output = Result<APIKey, APIKeyError>> + Send;

    fn update_channel_by_id(
        &self,
        id: i64,
        request: UpdateChannelRequest,
    ) -> impl Future<Output = Result<Channel, ChannelErrorRequest>> + Send;

    fn delete_channel_by_id(
        &self,
        id: i64,
        user_id: i64,
    ) -> impl Future<Output = Result<bool, ChannelErrorRequest>> + Send;
    fn update_api_key_by_id(
        &self,
        id: String,
        request: UpdateAPIKeyRequest,
    ) -> impl Future<Output = Result<String, APIKeyError>> + Send;
    fn update_user_by_id(
        &self,
        id: i64,
        request: UserUpdateRequest,
    ) -> impl Future<Output = Result<i64, UserError>> + Send;

    fn delete_user_by_id(&self, id: i64) -> impl Future<Output = Result<bool, UserError>> + Send;
    fn end_user_session(
        &self,
        user_id: i32,
        session_id: i32,
    ) -> impl Future<Output = Result<i32, UserSessionError>> + Send;
}

pub trait UserMetrics: Clone + Send + Sync + 'static {
    fn recorded_user_creation_success(&self) -> impl Future<Output = ()> + Send;
    fn recorded_user_creation_failure(&self) -> impl Future<Output = ()> + Send;
}

pub trait AuthenticationToken: Clone + Send + Sync + 'static {
    fn generate_access_token(
        &self,
        user_id: &i64,
        session_id: &i32,
    ) -> impl Future<Output = Result<Token, AuthenticationTokenError>> + Send;

    fn generate_refresh_token(
        &self,
    ) -> impl Future<Output = Result<Token, AuthenticationTokenError>> + Send;

    fn verify_access_token(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<(i64, i32), AuthenticationTokenError>> + Send;
}

pub trait MemoryBrokerCatching: Clone + Send + Sync + 'static {
    fn init_broker_channels(&self, channels: &Vec<Channel>);
    // fn get_broker_channel(&self, channel_id: &str) -> impl Future<Output = Option<Channel>> + Send;
    // fn remove_broker_channel(&self, channel_id: &str) -> impl Future<Output = ()> + Send;
    fn update_broker_channel(&self, channel: &Channel) -> impl Future<Output = ()> + Send;
}

pub trait Catching: Clone + Send + Sync + 'static {
    fn reset_catching_key(&self, key: &str) -> impl Future + Send;
    fn reset_single_catching_key(&self, key: &str) -> impl Future + Send;
    fn get_users(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Vec<ViewUserDate>, Box<dyn std::error::Error + Send + Sync>>> + Send;

    fn set_users(&self, key: &str, users: Vec<ViewUserDate>) -> impl Future + Send;

    fn get_channels(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<(Vec<Channel>, i64), Box<dyn std::error::Error + Send + Sync>>> + Send;

    fn set_channels(&self, key: &str, channels: Vec<Channel>, total: i64) -> impl Future + Send;

    fn get_api_keys(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Vec<APIKey>, Box<dyn std::error::Error + Send + Sync>>> + Send;

    fn set_api_keys(&self, key: &str, api_key: Vec<APIKey>) -> impl Future + Send;

    fn get_api_key(
        &self,
        key: &str,
    ) -> impl Future<
        Output = Result<(Option<APIKey>, bool), Box<dyn std::error::Error + Send + Sync>>,
    > + Send;

    fn set_api_key(&self, key: &str, api_key: Option<APIKey>) -> impl Future + Send;
}

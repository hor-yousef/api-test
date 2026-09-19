use uuid::Uuid;

use crate::domain::channels::{
    models::{
        channel::{Channel, ChannelErrorRequest, CreateChannelRequest, UpdateChannelRequest},
        user::{
            APIKey, APIKeyError, AuthenticationTokenError, CreateAPIKeyRequest, GetSessionError,
            GetUserError, GetUserRequest, GetUsersError, Password, Session,
            SessionCreateOrGetRequest, SessionCreateRequest, Token, UpdateAPIKeyRequest, User,
            UserCreateRequest, UserError, UserSessionError, UserUpdateRequest, ViewUserDate,
        },
    },
    ports::{
        AuthenticationToken, Catching, MemoryBrokerCatching, UserMetrics, UserPasswordHasher,
        UserRepository, UserService,
    },
};
use std::sync::Arc;

#[derive(Clone)]
pub struct Service<R, M, H, A, I, C>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
    A: AuthenticationToken,
    I: MemoryBrokerCatching,
    C: Catching,
{
    repo: R,
    metrics: M,
    hasher: H,
    auth_token: A,
    broker: Arc<I>,
    catching: C,
}

impl<R, M, H, A, I, C> Service<R, M, H, A, I, C>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
    A: AuthenticationToken,
    I: MemoryBrokerCatching,
    C: Catching,
{
    pub async fn new(
        rep: R,
        metrics: M,
        hasher: H,
        auth_token: A,
        broker: Arc<I>,
        catching: C,
    ) -> Self {
        let channel = rep.get_all_no_pagination().await.unwrap_or_else(|_| vec![]);
        broker.init_broker_channels(&channel);

        Self {
            repo: rep,
            metrics,
            hasher,
            auth_token,
            broker: Arc::clone(&broker),
            catching,
        }
    }
}

impl<R, M, H, A, I, C> UserService for Service<R, M, H, A, I, C>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
    A: AuthenticationToken,
    I: MemoryBrokerCatching,
    C: Catching,
{
    async fn create_user(&self, req: &UserCreateRequest) -> Result<User, UserError> {
        let pass_result = self.hasher.hash(req.password()).await;
        if let Err(err) = pass_result {
            self.metrics.recorded_user_creation_failure().await;
            return Err(UserError::Unknown(Box::new(err)));
        }

        let result = self.repo.create_user(&req, pass_result.unwrap()).await;
        if result.is_err() {
            self.metrics.recorded_user_creation_failure().await;
        } else {
            self.metrics.recorded_user_creation_success().await;
            self.catching.reset_catching_key("users:page:*").await;
        }
        result
    }
    async fn get_all_user(&self, page: i64) -> Result<(Vec<ViewUserDate>, i64), GetUsersError> {
        let key = format!("users:page:{}", page);
        match self.catching.get_users(&key).await {
            Err(_) => {
                let users = self.repo.get_all_user(page).await?;
                let total = self.repo.get_user_total().await?;
                Ok((users, total))
            }
            Ok(data) => {
                let l = data.len().try_into().unwrap();
                if l == 0 {
                    let users = self.repo.get_all_user(page).await?;
                    self.catching.set_users(&key, users.clone()).await;
                    let total = self.repo.get_user_total().await?;
                    Ok((users, total))
                } else {
                    Ok((data, l))
                }
            }
        }
        // let catch_users = ;
        // let users = self.repo.get_all_user(page).await?;
        // let total = self.repo.get_user_total().await?;
        // Ok((users, total))
    }
    async fn get_or_create_session(
        &self,
        session: &SessionCreateRequest,
    ) -> Result<Session, UserSessionError> {
        match self
            .repo
            .get_user_active_session(session.user_id.try_into().unwrap())
            .await
        {
            Ok(data) => {
                if let Some(val) = data.0.into_iter().next() {
                    return Ok(val);
                }

                let refresh_token = self
                    .auth_token
                    .generate_refresh_token()
                    .await
                    .map_err(|err| UserSessionError::Unknown(Box::new(err)))?;

                self.repo.create_session(session, &refresh_token).await
            }

            Err(_) => {
                let refresh_token = self
                    .auth_token
                    .generate_refresh_token()
                    .await
                    .map_err(|err| UserSessionError::Unknown(Box::new(err)))?;

                self.repo.create_session(session, &refresh_token).await
            }
        }
    }
    async fn get_user(&self, req: &GetUserRequest) -> Result<ViewUserDate, GetUserError> {
        let pass_result = self.hasher.hash(req.password()).await;
        if let Err(err) = pass_result {
            self.metrics.recorded_user_creation_failure().await;
            return Err(GetUserError::Unknown(Box::new(err)));
        }
        let hashed: Password = pass_result.unwrap();
        let n_request = req.set_hashing_password(hashed);
        let user = self.repo.get_user_by_identifier(&n_request).await?;
        Ok(user)
    }
    async fn create_channel(
        &self,
        channel_request: &CreateChannelRequest,
    ) -> Result<Channel, ChannelErrorRequest> {
        let result = self.repo.create_channel(&channel_request).await;
        if let Ok(ref channel) = result {
            self.broker.update_broker_channel(channel).await;
        }
        self.catching
            .reset_catching_key(&format!("channels:{}:page:*", channel_request.user_id))
            .await;
        result
    }
    async fn verify_identity(&self, token: &Token) -> Result<(i64, i32), AuthenticationTokenError> {
        self.auth_token.verify_access_token(token).await
    }
    async fn get_all_channel(
        &self,
        page: i64,
        user_id: i64,
    ) -> Result<(Vec<Channel>, i64), ChannelErrorRequest> {
        let key = format!("channels:{}:page:{}", user_id, page);
        match self.catching.get_channels(&key).await {
            Ok((channels, total)) => {
                let len = total;
                if len == 0 {
                    let (channel, total) = self.repo.get_all_channel(page, user_id.into()).await?;
                    self.catching
                        .set_channels(&key, channel.clone(), total)
                        .await;
                    Ok((channel, total))
                } else {
                    Ok((channels, len))
                }
            }
            Err(_) => {
                let (channel, total) = self.repo.get_all_channel(page, user_id.into()).await?;
                self.catching
                    .set_channels(&key, channel.clone(), total)
                    .await;
                Ok((channel, total))
            }
        }
    }
    async fn create_api_key(
        &self,
        api_key_request: &CreateAPIKeyRequest,
    ) -> Result<APIKey, APIKeyError> {
        let result = self.repo.create_api_key(api_key_request).await;
        if let Ok(_) = result {
            self.catching
                .reset_catching_key(&format!("api-keys:{}:page:*", api_key_request.user_id))
                .await;
        }
        result
    }
    async fn refresh_token(
        &self,
        refresh_token: &Token,
    ) -> Result<Token, super::models::user::GetSessionError> {
        match self.repo.get_active_session(refresh_token).await {
            Ok(data) => {
                let id = data.id().clone();
                self.auth_token
                    .generate_access_token(data.user_id(), &(id.try_into().unwrap()))
                    .await
                    .map_err(|_| GetSessionError::FailToGenerateToken)
            }
            Err(err) => Err(err.into()),
        }
    }
    async fn get_all_user_session(
        &self,
        page: u32,
        user_id: i64,
    ) -> Result<(Vec<Session>, u32), GetSessionError> {
        self.repo
            .get_all_user_session(page.into(), user_id.try_into().unwrap())
            .await
    }
    async fn get_user_details(&self, user_id: i64) -> Result<ViewUserDate, GetUserError> {
        self.repo.get_user_by_id(user_id).await
    }
    async fn get_channel_details(&self, channel_id: i64) -> Result<Channel, ChannelErrorRequest> {
        self.repo.get_channel_by_id(channel_id).await
    }
    async fn get_all_api_keys(
        &self,
        page: u32,
        user_id: i64,
    ) -> Result<(Vec<APIKey>, i64), APIKeyError> {
        let key = format!("api-keys:{}:page:{}", user_id, page);
        match self.catching.get_api_keys(&key).await {
            Ok(api_keys) => {
                let len = api_keys.len() as i64;
                if len == 0 {
                    let (api_keys, total) = self
                        .repo
                        .get_api_keys(page.into(), user_id.try_into().unwrap())
                        .await?;
                    self.catching.set_api_keys(&key, api_keys.clone()).await;
                    Ok((api_keys, total))
                } else {
                    Ok((api_keys, len))
                }
            }
            Err(_) => {
                let (api_keys, total) = self
                    .repo
                    .get_api_keys(page.into(), user_id.try_into().unwrap())
                    .await?;
                self.catching.set_api_keys(&key, api_keys.clone()).await;
                Ok((api_keys, total))
            }
        }
        // self.repo
        //     .get_api_keys(page.into(), user_id.try_into().unwrap())
        //     .await
    }
    async fn get_valid_api_key_details(&self, id: Uuid) -> Result<APIKey, APIKeyError> {
        let key = format!("api-key:{}", id);
        let cached = self.catching.get_api_key(&key).await;
        match cached {
            Ok((Some(data), _)) => Ok(data),
            Ok((None, true)) => Err(APIKeyError::NotFound),
            Ok((None, false)) | Err(_) => match self.repo.get_valid_api_key_by_id(id).await {
                Err(APIKeyError::NotFound) | Err(APIKeyError::InvalidAPIKey) => {
                    self.catching.set_api_key(&key, None).await;
                    return Err(APIKeyError::NotFound);
                }
                Err(err) => {
                    return Err(err.into());
                }
                Ok(data) => {
                    self.catching.set_api_key(&key, Some(data.clone())).await;
                    Ok(data)
                }
            },
        }
    }
    async fn get_user_api_key_details(
        &self,
        id: Uuid,
        user_id: i64,
    ) -> Result<APIKey, APIKeyError> {
        let key = format!("api-key:{id}");
        let user_id = user_id.try_into().unwrap();
        let cached = self.catching.get_api_key(&key).await;
        match cached {
            Ok((Some(data), _)) => Ok(data),
            Ok((None, true)) => Err(APIKeyError::NotFound),
            Ok((None, false)) | Err(_) => match self.repo.get_user_api_key_by_id(id, user_id).await
            {
                Err(APIKeyError::NotFound) | Err(APIKeyError::InvalidAPIKey) => {
                    self.catching.set_api_key(&key, None).await;
                    return Err(APIKeyError::NotFound);
                }
                Err(err) => {
                    return Err(err.into());
                }
                Ok(data) => {
                    self.catching.set_api_key(&key, Some(data.clone())).await;
                    Ok(data)
                }
            },
        }
    }
    async fn delete_channel_by_id(
        &self,
        id: u32,
        user_id: i64,
    ) -> Result<bool, ChannelErrorRequest> {
        match self.repo.delete_channel_by_id(id.into()).await {
            Err(err) => Err(err),
            Ok(data) => {
                self.catching
                    .reset_catching_key(&format!("channels:{}:page:*", user_id))
                    .await;
                Ok(data)
            }
        }
    }
    async fn update_channel_by_id(
        &self,
        id: u32,
        request: UpdateChannelRequest,
    ) -> Result<Channel, ChannelErrorRequest> {
        let user_id = request.user_id.clone();
        match self.repo.update_channel_by_id(id.into(), request).await {
            Err(err) => Err(err),
            Ok(data) => {
                self.catching
                    .reset_catching_key(&format!("channels:{}:page:*", user_id))
                    .await;
                Ok(data)
            }
        }
    }
    async fn update_api_key_by_id(
        &self,
        id: Uuid,
        request: UpdateAPIKeyRequest,
    ) -> Result<Uuid, APIKeyError> {
        match self.repo.update_api_key_by_id(id.into(), request).await {
            Err(err) => Err(err),
            Ok(data) => {
                let key = format!("api-key:{}", id.to_string());
                self.catching.reset_single_catching_key(&key).await;
                Ok(data)
            }
        }
    }
    async fn delete_user_by_id(&self, id: u32) -> Result<bool, UserError> {
        self.repo.delete_user_by_id(id.into()).await
    }
    async fn update_user_by_id(
        &self,
        id: u32,
        request: UserUpdateRequest,
    ) -> Result<i64, UserError> {
        self.repo.update_user_by_id(id.into(), request).await
    }
    async fn end_user_session(
        &self,
        user_id: i32,
        session_id: i32,
    ) -> Result<i32, UserSessionError> {
        self.repo.end_user_session(user_id, session_id).await
    }
    async fn login_user(
        &self,
        req: &GetUserRequest,
        session: SessionCreateOrGetRequest,
    ) -> Result<(ViewUserDate, Session, Token), GetUserError> {
        let pass_result = self.hasher.hash(req.password()).await;
        if let Err(err) = pass_result {
            self.metrics.recorded_user_creation_failure().await;
            return Err(GetUserError::Unknown(Box::new(err)));
        }
        let hashed: Password = pass_result.unwrap();
        let n_request = req.set_hashing_password(hashed);
        let user = self.repo.get_user_by_identifier(&n_request).await?;
        let session = self
            .get_or_create_session(&SessionCreateRequest::new(
                *user.id(),
                Token::new("session_token").unwrap(),
                session.created_at,
                session.expires_at,
            ))
            .await
            .map_err(|err| GetUserError::Unknown(Box::new(err)))?;
        let session_id = session.id().clone();
        let access_token = self
            .auth_token
            .generate_access_token(user.id(), &(session_id.try_into().unwrap()))
            .await
            .map_err(|err| GetUserError::Unknown(Box::new(err)))?;
        Ok((user, session, access_token))
    }
}

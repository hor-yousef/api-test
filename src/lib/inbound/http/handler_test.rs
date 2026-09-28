#[cfg(test)]
mod tests {
    use std::{
        mem,
        sync::{Arc, Mutex},
    };

    use axum::{Extension, http::StatusCode};
    use uuid::Uuid;

    use crate::{
        domain::channels::{
            models::{
                channel::{
                    Channel, ChannelErrorRequest, ChannelTitle, CreateChannelRequest,
                    UpdateChannelRequest,
                },
                user::{
                    APIKey, APIKeyError, AuthenticationTokenError, CreateAPIKeyRequest,
                    EmailAddress, FirstName, GetUserError, GetUserRequest, GetUsersError, LastName,
                    Password, Session, SessionCreateOrGetRequest, SessionCreateRequest, Token,
                    UpdateAPIKeyRequest, User, UserCreateRequest, UserError, UserSessionError,
                    UserUpdateRequest, Username, ViewUserDate,
                },
            },
            ports::UserService,
        },
        inbound::{
            http::{
                AppState, AuthUser,
                handler::json::{
                    channel::{ChannelResponseData, CreateChannelRequestBody, create_channel},
                    create_user::{CreateUserRequestBody, CreateUserResponseData, create_user},
                },
                response::{ApiError, ApiSuccess, AppJson},
            },
            websocket_channel::InMemoryChannelBroker,
        },
    };

    #[derive(Clone)]
    struct MokeUserService {
        create_user_result: Arc<std::sync::Mutex<Result<User, UserError>>>,
        create_channel_result: Arc<std::sync::Mutex<Result<Channel, ChannelErrorRequest>>>,
        // create_api_key_result: Arc<std::sync::Mutex<Result<APIKey, APIKeyError>>>,
        get_all_user_result: Arc<std::sync::Mutex<Vec<ViewUserDate>>>,
    }

    impl UserService for MokeUserService {
        async fn get_channel_details(&self, _: i64) -> Result<Channel, ChannelErrorRequest> {
            todo!()
        }
        async fn create_user(&self, _: &UserCreateRequest) -> Result<User, UserError> {
            let mut guard = self.create_user_result.lock().unwrap();
            let mut result = Err(UserError::Unknown("substitute error".into()));
            mem::swap(&mut *guard, &mut result);
            result
        }
        async fn get_all_user(&self, _: i64) -> Result<(Vec<ViewUserDate>, i64), GetUsersError> {
            let guard = self.get_all_user_result.lock().unwrap().clone();
            let total = guard.len() as i64;
            Ok((guard, total))
        }
        async fn get_user(&self, _: &GetUserRequest) -> Result<ViewUserDate, GetUserError> {
            todo!()
        }
        async fn get_or_create_session(
            &self,
            _: &SessionCreateRequest,
        ) -> Result<Session, UserSessionError> {
            todo!()
        }
        async fn create_channel(
            &self,
            _: &CreateChannelRequest,
        ) -> Result<Channel, ChannelErrorRequest> {
            let mut guard = self.create_channel_result.lock().unwrap();
            let mut result = Err(ChannelErrorRequest::Unknown("substitute error".into()));
            mem::swap(&mut *guard, &mut result);
            result
        }
        async fn verify_identity(&self, _: &Token) -> Result<(i64, i32), AuthenticationTokenError> {
            todo!()
        }
        async fn get_all_channel(
            &self,
            _: i64,
            _: i64,
        ) -> Result<(Vec<Channel>, i64), ChannelErrorRequest> {
            todo!()
        }
        async fn create_api_key(&self, _: &CreateAPIKeyRequest) -> Result<APIKey, APIKeyError> {
            // let mut guard = self.create_api_key_result.lock().unwrap();
            // let mut result = Err(APIKeyError::Unknown("substitute error".into()));
            // mem::swap(&mut *guard, &mut result);
            // result
            todo!()
        }
        async fn refresh_token(
            &self,
            _: &Token,
        ) -> Result<Token, crate::domain::channels::models::user::GetSessionError> {
            todo!()
        }
        async fn get_all_user_session(
            &self,
            _: u32,
            _: i64,
        ) -> Result<(Vec<Session>, u32), crate::domain::channels::models::user::GetSessionError>
        {
            todo!()
        }
        async fn get_user_details(&self, _: i64) -> Result<ViewUserDate, GetUserError> {
            todo!()
        }
        async fn get_all_api_keys(
            &self,
            _: u32,
            _: i64,
        ) -> Result<(Vec<APIKey>, i64), APIKeyError> {
            todo!()
        }
        async fn get_user_api_key_details(&self, _: Uuid, _: i64) -> Result<APIKey, APIKeyError> {
            todo!()
        }
        async fn get_valid_api_key_details(&self, _: Uuid) -> Result<APIKey, APIKeyError> {
            todo!()
        }
        async fn delete_channel_by_id(&self, _: u32, _: i64) -> Result<bool, ChannelErrorRequest> {
            todo!()
        }
        async fn update_channel_by_id(
            &self,
            _: u32,
            _: UpdateChannelRequest,
        ) -> Result<Channel, ChannelErrorRequest> {
            todo!()
        }
        async fn update_api_key_by_id(
            &self,
            _: Uuid,
            _: UpdateAPIKeyRequest,
        ) -> Result<Uuid, APIKeyError> {
            todo!()
        }
        async fn delete_user_by_id(&self, _: u32) -> Result<bool, UserError> {
            todo!()
        }
        async fn update_user_by_id(&self, _: u32, _: UserUpdateRequest) -> Result<i64, UserError> {
            todo!()
        }
        async fn end_user_session(&self, _: i32, _: i32) -> Result<i32, UserSessionError> {
            todo!()
        }
        async fn login_user(
            &self,
            _: &GetUserRequest,
            _: SessionCreateOrGetRequest,
        ) -> Result<(ViewUserDate, Session, Token), GetUserError> {
            todo!()
        }
    }
    fn user_data() -> (Username, Password, FirstName, LastName, EmailAddress) {
        let username = Username::new("Yousef").unwrap();
        let first_name = FirstName::new("Yousef").unwrap();
        let email = EmailAddress::new("yousif0180@gmail.com").unwrap();
        let last_name = LastName::new(None);
        let password = Password::new("A123123").unwrap();
        (username, password, first_name, last_name, email)
    }
    fn user_request(
        username: &Username,
        password: &Password,
        first_name: &FirstName,
        last_name: &LastName,
        email: &EmailAddress,
    ) -> UserCreateRequest {
        UserCreateRequest::new(
            email.clone(),
            password.clone(),
            first_name.clone(),
            last_name.clone(),
            username.clone(),
        )
    }
    fn channel_data() -> (ChannelTitle, bool, i64, bool) {
        let title = ChannelTitle::new("test".to_string()).unwrap();
        let disabled = false;
        let user_id = 1;
        let required_auth = false;
        (title, disabled, user_id, required_auth)
    }
    fn channel_request(
        id: i64,
        title: ChannelTitle,
        disabled: bool,
        user_id: i64,
        required_auth: bool,
    ) -> Channel {
        Channel::new(title, disabled, user_id, id, required_auth)
    }
    // fn api_key_data() -> (A, bool, i64, bool) {
    //     let title = ChannelTitle::new("test".to_string()).unwrap();
    //     let disabled = false;
    //     let user_id = 1;
    //     let required_auth = false;
    //     (title, disabled, user_id, required_auth)
    // }
    // fn api_key_request(
    //     id: i64,
    //     title: ChannelTitle,
    //     disabled: bool,
    //     user_id: i64,
    //     required_auth: bool,
    // ) -> Channel {
    //     Channel::new(title, disabled, user_id, id, required_auth)
    // }
    fn service_instance() -> MokeUserService {
        let (username, password, first_name, last_name, email) = user_data();
        let create_user_result = Arc::new(Mutex::new(Ok(User::new(
            &user_request(&username, &password, &first_name, &last_name, &email),
            1,
        ))));
        let get_all_user_result = Arc::new(Mutex::new(vec![ViewUserDate::new(
            email.to_string(),
            first_name.to_string(),
            last_name.to_string(),
            username.to_string(),
            1,
        )]));
        let (title, disabled, user_id, required_auth) = channel_data();
        let channel = Arc::new(Mutex::new(Ok(channel_request(
            0,
            title,
            disabled,
            user_id,
            required_auth,
        ))));
        MokeUserService {
            create_user_result,
            get_all_user_result,
            create_channel_result: channel,
        }
    }
    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_user_success() {
        let (username, password, first_name, _, email) = user_data();
        let service = service_instance();
        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });
        let body = AppJson(CreateUserRequestBody {
            email: email.to_string(),
            first_name: first_name.to_string(),
            last_name: None,
            password: password.to_string(),
            username: username.to_string(),
        });
        let expected = ApiSuccess::new(
            StatusCode::CREATED,
            CreateUserResponseData {
                id: 1,
                username: username.to_string(),
                first_name: first_name.to_string(),
                last_name: Some("".to_string()),
                email: email.to_string(),
                password: password.to_string(),
            },
        );
        let actual = create_user(state, body).await;
        assert!(
            actual.is_ok(),
            "expected create_user to succeed, but got {:?}",
            actual
        );

        let actual = actual.unwrap();
        assert_eq!(
            actual, expected,
            "expected ApiSuccess {:?}, but got {:?}",
            expected, actual
        );
    }
    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_channel_success() {
        let (title, disabled, user_id, required_auth) = channel_data();
        let service = service_instance();
        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });
        let body = AppJson(CreateChannelRequestBody {
            disabled: disabled.clone(),
            required_auth: Some(required_auth.clone()),
            title: title.clone().to_string(),
        });
        let ex: Extension<AuthUser> = Extension(AuthUser {
            session_id: 1,
            user_id: 1,
        });
        let actual = create_channel(state.clone(), ex.clone(), body).await;
        let expected = ApiSuccess::new(
            StatusCode::CREATED,
            ChannelResponseData {
                id: 0,
                title: title.to_string(),
                disabled,
                user_id,
                required_auth,
            },
        );
        assert!(
            actual.is_ok(),
            "expected create_user to succeed, but got {:?}",
            actual
        );

        let actual = actual.unwrap();

        assert_eq!(
            actual, expected,
            "expected ApiSuccess {:?}, but got {:?}",
            expected, actual
        );
        let body2 = AppJson(CreateChannelRequestBody {
            disabled: disabled.clone(),
            required_auth: None,
            title: title.clone().to_string(),
        });
        let expected2 = Some(ApiError::InternalServerError(
            "substitute error".to_string(),
        ));
        let actual = create_channel(state, ex, body2).await;
        assert!(
            actual.is_err(),
            "expected create_channel to error, but got {:?}",
            actual
        );

        let actual = actual.err();
        assert_eq!(
            actual, expected2,
            "expected ApiError {:?}, but got {:?}",
            expected2, actual
        );
    }
}

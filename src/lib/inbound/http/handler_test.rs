#[cfg(test)]
mod tests {
    use axum::Json;
    use axum::extract::{Extension, Path, Query};
    use axum::http::StatusCode;
    use chrono::Utc;
    use std::io;
    use std::mem;
    use std::sync::{Arc, Mutex};
    use uuid::Uuid;

    use crate::domain::channels::models::channel::{
        Channel, ChannelErrorRequest, ChannelTitle, CreateChannelRequest, UpdateChannelRequest,
    };
    use crate::domain::channels::models::user::{
        APIKey, APIKeyError, APIKeyTitle, AuthenticationTokenError, CreateAPIKeyRequest,
        EmailAddress, FirstName, GetSessionError, GetUserError, GetUserRequest, GetUsersError,
        LastName, Password, Session, SessionCreateOrGetRequest, SessionCreateRequest, Token,
        UpdateAPIKeyRequest, User, UserCreateRequest, UserError, UserSessionError,
        UserUpdateRequest, Username, ViewUserDate,
    };
    use crate::domain::channels::ports::UserService;
    use crate::inbound::http::handler::json::api_key::{
        APIKeyRequestBody, APIResponse, GetAPIKeysParam, create_api_key, get_api_keys,
    };
    use crate::inbound::http::handler::json::auth::{LoginUserRequestBody, login_user};
    use crate::inbound::http::handler::json::channel::{
        ChannelResponseData, CreateChannelRequestBody, SelectChannel, UpdateChannelRequestBody,
        create_channel, delete_channel, get_channel, update_channel,
    };
    use crate::inbound::http::handler::json::create_user::{
        CreateUserRequestBody, CreateUserResponseData, create_user,
    };
    use crate::inbound::http::response::{ApiError, ApiSuccess, AppJson};
    use crate::inbound::http::{AppState, AuthUser};
    use crate::inbound::websocket_channel::InMemoryChannelBroker;

    // =========================================================================
    // Mock UserService Implementation
    // =========================================================================

    #[derive(Clone)]
    struct MokeUserService {
        create_user_result: Arc<Mutex<Result<User, UserError>>>,
        create_channel_result: Arc<Mutex<Result<Channel, ChannelErrorRequest>>>,
        get_all_user_result: Arc<Mutex<Result<(Vec<ViewUserDate>, i64), GetUsersError>>>,
        create_api_key_result: Arc<Mutex<Result<APIKey, APIKeyError>>>,
        get_all_api_keys_result: Arc<Mutex<Result<(Vec<APIKey>, i64), APIKeyError>>>,
        login_user_result: Arc<Mutex<Result<(ViewUserDate, Session, Token), GetUserError>>>,
        delete_channel_result: Arc<Mutex<Result<bool, ChannelErrorRequest>>>,
        update_channel_result: Arc<Mutex<Result<Channel, ChannelErrorRequest>>>,
        get_channel_details_result: Arc<Mutex<Result<Channel, ChannelErrorRequest>>>,
    }

    impl MokeUserService {
        fn new() -> Self {
            let default_email = EmailAddress::new("default@example.com")
                .unwrap_or_else(|_| panic!("Invalid default email"));

            Self {
                create_user_result: Arc::new(Mutex::new(Err(UserError::DuplicatedEmail {
                    email: default_email,
                }))),
                create_channel_result: Arc::new(Mutex::new(Err(ChannelErrorRequest::NotFound))),
                get_all_user_result: Arc::new(Mutex::new(Ok((vec![], 0)))),
                create_api_key_result: Arc::new(Mutex::new(Err(APIKeyError::NotFound))),
                get_all_api_keys_result: Arc::new(Mutex::new(Err(APIKeyError::NotFound))),
                login_user_result: Arc::new(Mutex::new(Err(GetUserError::NotFound))),
                delete_channel_result: Arc::new(Mutex::new(Err(ChannelErrorRequest::NotFound))),
                update_channel_result: Arc::new(Mutex::new(Err(ChannelErrorRequest::NotFound))),
                get_channel_details_result: Arc::new(Mutex::new(Err(
                    ChannelErrorRequest::NotFound,
                ))),
            }
        }
    }

    impl UserService for MokeUserService {
        async fn create_user(&self, data: &UserCreateRequest) -> Result<User, UserError> {
            let mut guard = self.create_user_result.lock().unwrap();
            let mut result = Err(UserError::DuplicatedEmail {
                email: data.email().clone(),
            });
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn get_all_user(&self, _: i64) -> Result<(Vec<ViewUserDate>, i64), GetUsersError> {
            let mut guard = self.get_all_user_result.lock().unwrap();
            let mut result = Err(GetUsersError::Unknown(Box::new(io::Error::other(
                "Not Found",
            ))));
            std::mem::swap(&mut *guard, &mut result);
            result
        }

        async fn get_user(&self, _: &GetUserRequest) -> Result<ViewUserDate, GetUserError> {
            Err(GetUserError::NotFound)
        }

        async fn get_or_create_session(
            &self,
            _: &SessionCreateRequest,
        ) -> Result<Session, UserSessionError> {
            Err(UserSessionError::Unknown(Box::new(io::Error::other(
                "Not Found",
            ))))
        }

        async fn create_channel(
            &self,
            _: &CreateChannelRequest,
        ) -> Result<Channel, ChannelErrorRequest> {
            let mut guard = self.create_channel_result.lock().unwrap();
            let mut result = Err(ChannelErrorRequest::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn verify_identity(&self, _: &Token) -> Result<(i64, i32), AuthenticationTokenError> {
            Err(AuthenticationTokenError::InvalidIdentity)
        }

        async fn get_all_channel(
            &self,
            _: i64,
            _: i64,
        ) -> Result<(Vec<Channel>, i64), ChannelErrorRequest> {
            Err(ChannelErrorRequest::NotFound)
        }

        async fn create_api_key(&self, _: &CreateAPIKeyRequest) -> Result<APIKey, APIKeyError> {
            let mut guard = self.create_api_key_result.lock().unwrap();
            let mut result = Err(APIKeyError::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn refresh_token(&self, _: &Token) -> Result<Token, GetSessionError> {
            Err(GetSessionError::InvalidRefreshToken)
        }

        async fn get_all_user_session(
            &self,
            _: u32,
            _: i64,
        ) -> Result<(Vec<Session>, u32), GetSessionError> {
            Err(GetSessionError::Unknown(Box::new(io::Error::other(
                "value",
            ))))
        }

        async fn get_user_details(&self, _: i64) -> Result<ViewUserDate, GetUserError> {
            Err(GetUserError::NotFound)
        }

        async fn get_channel_details(&self, _: i64) -> Result<Channel, ChannelErrorRequest> {
            let mut guard = self.get_channel_details_result.lock().unwrap();
            let mut result = Err(ChannelErrorRequest::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn get_all_api_keys(
            &self,
            _: u32,
            _: i64,
        ) -> Result<(Vec<APIKey>, i64), APIKeyError> {
            let mut guard = self.get_all_api_keys_result.lock().unwrap();
            let mut result = Err(APIKeyError::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn get_user_api_key_details(&self, _: String, _: i64) -> Result<APIKey, APIKeyError> {
            Err(APIKeyError::NotFound)
        }

        async fn get_valid_api_key_details(&self, _: Uuid) -> Result<APIKey, APIKeyError> {
            Err(APIKeyError::NotFound)
        }

        async fn update_channel_by_id(
            &self,
            _: u32,
            _: UpdateChannelRequest,
        ) -> Result<Channel, ChannelErrorRequest> {
            let mut guard = self.update_channel_result.lock().unwrap();
            let mut result = Err(ChannelErrorRequest::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn delete_channel_by_id(&self, _: u32, _: i64) -> Result<bool, ChannelErrorRequest> {
            let mut guard = self.delete_channel_result.lock().unwrap();
            let mut result = Err(ChannelErrorRequest::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }

        async fn update_api_key_by_id(
            &self,
            _: String,
            _: UpdateAPIKeyRequest,
        ) -> Result<String, APIKeyError> {
            Err(APIKeyError::NotFound)
        }

        async fn update_user_by_id(&self, _: u32, _: UserUpdateRequest) -> Result<i64, UserError> {
            Err(UserError::Unknown(Box::new(io::Error::other("Not Found"))))
        }

        async fn delete_user_by_id(&self, _: u32) -> Result<bool, UserError> {
            Err(UserError::Unknown(Box::new(io::Error::other("Not Found"))))
        }

        async fn end_user_session(&self, _: i32, _: i32) -> Result<i32, UserSessionError> {
            Err(UserSessionError::Unknown(Box::new(io::Error::other(
                "Not Found",
            ))))
        }

        async fn login_user(
            &self,
            _: &GetUserRequest,
            _: SessionCreateOrGetRequest,
        ) -> Result<(ViewUserDate, Session, Token), GetUserError> {
            let mut guard = self.login_user_result.lock().unwrap();
            let mut result = Err(GetUserError::NotFound);
            mem::swap(&mut *guard, &mut result);
            result
        }
    }

    fn service_instance() -> MokeUserService {
        MokeUserService::new()
    }

    // =========================================================================
    // API Keys Unit Tests
    // =========================================================================

    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_api_key_success() {
        let service = service_instance();
        let now = Utc::now();
        let expires = now + chrono::Duration::days(30);
        let title = APIKeyTitle::new("Test API Key").unwrap();
        let expected_api_key =
            APIKey::new(1, title, now, expires, false, "key-uuid-1234".to_string());

        *service.create_api_key_result.lock().unwrap() = Ok(expected_api_key.clone());

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let auth_user = Extension(AuthUser {
            session_id: 10,
            user_id: 1,
        });

        let request_body = AppJson(APIKeyRequestBody {
            title: "Test API Key".to_string(),
            disabled: false,
            expires_at: expires,
        });

        let actual = create_api_key(state, auth_user, request_body).await;

        assert!(
            actual.is_ok(),
            "expected create_api_key to succeed, but got {:?}",
            actual
        );

        let expected_response =
            ApiSuccess::new(StatusCode::CREATED, APIResponse::from(&expected_api_key));
        assert_eq!(actual.unwrap(), expected_response);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_get_all_api_keys_success() {
        let service = service_instance();
        let now = Utc::now();
        let expires = now + chrono::Duration::days(30);
        let title = APIKeyTitle::new("Test API Key").unwrap();
        let api_key = APIKey::new(1, title, now, expires, false, "key-uuid-1234".to_string());

        *service.get_all_api_keys_result.lock().unwrap() = Ok((vec![api_key.clone()], 1));

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let auth_user = Extension(AuthUser {
            session_id: 10,
            user_id: 1,
        });
        let q: Query<GetAPIKeysParam> = Query(GetAPIKeysParam { page: None });
        let actual = get_api_keys(state, auth_user, q).await;

        assert!(actual.is_ok(), "expected get_all_api_keys to succeed");
    }

    // =========================================================================
    // User Registration Unit Tests
    // =========================================================================

    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_user_success() {
        let service = service_instance();
        let email = EmailAddress::new("yousif0180@gmail.com").unwrap();
        let password = Password::new("Tu89vv66mm").unwrap();
        let first_name = FirstName::new("Yousef").unwrap();
        let last_name = LastName::new(Some("Ahmed"));
        let username = Username::new("Yousef").unwrap();

        let user_request = UserCreateRequest::new(email, password, first_name, last_name, username);

        // 2. Instantiate User using the new constructor signature
        let created_user = User::new(&user_request, 1);

        *service.create_user_result.lock().unwrap() = Ok(created_user);

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let request_body = AppJson(CreateUserRequestBody {
            first_name: "Yousef".to_string(),
            last_name: Some("Ahmed".to_string()),
            email: "yousif0180@gmail.com".to_string(),
            password: "Tu89vv66mm".to_string(),
            username: "Yousef".to_string(),
        });

        let actual = create_user(state, request_body).await;
        let created_user = User::new(&user_request, 1);
        assert!(actual.is_ok(), "expected create_user to succeed");
        let expected_response = ApiSuccess::new(
            StatusCode::CREATED,
            CreateUserResponseData::from(&created_user),
        );
        assert_eq!(actual.unwrap(), expected_response);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_user_duplicate_email_failure() {
        let service = service_instance();
        let email = EmailAddress::new("yousif0180@gmail.com").unwrap();

        *service.create_user_result.lock().unwrap() = Err(UserError::DuplicatedEmail { email });

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let request_body = AppJson(CreateUserRequestBody {
            first_name: "Yousef".to_string(),
            last_name: Some("Ahmed".to_string()),
            email: "yousif0180@gmail.com".to_string(),
            password: "Tu89vv66mm".to_string(),
            username: "Yousef".to_string(),
        });

        let actual = create_user(state, request_body).await;

        assert!(actual.is_err(), "expected create_user to return error");
        let expected_error = ApiError::UnprocessableEntity(
            "this mail already register yousif0180@gmail.com".to_string(),
        );
        assert_eq!(actual.err().unwrap(), expected_error);
    }

    // =========================================================================
    // User Authentication Unit Tests
    // =========================================================================

    #[tokio::test(flavor = "multi_thread")]
    async fn test_login_user_success() {
        let service = service_instance();
        let user_view = ViewUserDate::default();
        let session = Session::default();
        let token = Token::default();

        *service.login_user_result.lock().unwrap() = Ok((user_view, session, token));

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let request_body = Json(LoginUserRequestBody {
            email: "yousif0180@gmail.com".to_string(),
            password: "CorrectPassword123".to_string(),
        });

        let actual = login_user(state, request_body).await;

        assert!(actual.is_ok(), "expected login_user to succeed");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_login_user_invalid_identity() {
        let service = service_instance();

        *service.login_user_result.lock().unwrap() = Err(GetUserError::InvalidIdentity);

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let request_body = Json(LoginUserRequestBody {
            email: "yousif0180@gmail.com".to_string(),
            password: "WrongPassword123".to_string(),
        });

        let actual = login_user(state, request_body).await;

        assert!(
            actual.is_err(),
            "expected login_user to fail, but succeeded"
        );

        let expected_error = ApiError::UnprocessableEntity("Invalid identity".to_string());
        assert_eq!(actual.err().unwrap(), expected_error);
    }

    // =========================================================================
    // Channel Management Unit Tests
    // =========================================================================

    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_channel_success() {
        let service = service_instance();
        let title = ChannelTitle::new("New Channel".to_string()).unwrap();
        let channel = Channel::new(title, false, 1, 100, true);

        *service.create_channel_result.lock().unwrap() = Ok(channel.clone());

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let auth_user = Extension(AuthUser {
            session_id: 1,
            user_id: 1,
        });

        let body = AppJson(CreateChannelRequestBody {
            title: "New Channel".to_string(),
            disabled: false,
            required_auth: Some(true),
        });

        let actual = create_channel(state, auth_user, body).await;

        assert!(actual.is_ok(), "expected create_channel to succeed");
        let expected_response =
            ApiSuccess::new(StatusCode::CREATED, ChannelResponseData::from(&channel));
        assert_eq!(actual.unwrap(), expected_response);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_get_channel_details_success() {
        let service = service_instance();
        let title = ChannelTitle::new("Sample Channel".to_string()).unwrap();
        let channel = Channel::new(title, false, 1, 42, true);

        *service.get_channel_details_result.lock().unwrap() = Ok(channel.clone());

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });
        //
        //         let auth_user = Extension(AuthUser {
        //             session_id: 1,
        //             user_id: 1,
        //         });

        let actual = get_channel(state, Path(SelectChannel { id: 42 })).await;

        assert!(actual.is_ok(), "expected get_channel to succeed");
        let expected_response =
            ApiSuccess::new(StatusCode::OK, ChannelResponseData::from(&channel));
        assert_eq!(actual.unwrap(), expected_response);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_delete_channel_not_found() {
        let service = service_instance();

        *service.delete_channel_result.lock().unwrap() = Err(ChannelErrorRequest::NotFound);

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let auth_user = Extension(AuthUser {
            session_id: 1,
            user_id: 1,
        });

        let actual = delete_channel(state, Path(SelectChannel { id: 2 }), auth_user).await;

        assert!(
            actual.is_err(),
            "expected delete channel to return NotFound error"
        );
        let expected_error = ApiError::NotFound("Channel not found".to_string());
        assert_eq!(actual.err().unwrap(), expected_error);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn test_update_channel_success() {
        let service = service_instance();
        let title = ChannelTitle::new("Updated Title".to_string()).unwrap();
        let updated_channel = Channel::new(title, true, 1, 42, true);

        *service.update_channel_result.lock().unwrap() = Ok(updated_channel.clone());

        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
            broker: Arc::new(InMemoryChannelBroker::new()),
        });

        let auth_user = Extension(AuthUser {
            session_id: 1,
            user_id: 1,
        });

        let body = AppJson(UpdateChannelRequestBody {
            title: Some("Updated Title".to_string()),
            disabled: Some(true),
            required_auth: Some(true),
        });

        let actual = update_channel(state, Path(SelectChannel { id: 42 }), auth_user, body).await;

        assert!(actual.is_ok(), "expected update_channel to succeed");
        let expected_response =
            ApiSuccess::new(StatusCode::OK, ChannelResponseData::from(&updated_channel));
        assert_eq!(actual.unwrap(), expected_response);
    }
}

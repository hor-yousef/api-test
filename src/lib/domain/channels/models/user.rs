use chrono::{DateTime, Utc};
use thiserror::Error;

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Default)]
pub struct EmailAddress(String);

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Password(String);

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Default)]
pub struct FirstName(String);

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Default)]
pub struct LastName(String);

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Default)]
pub struct APIKeyTitle(String);

#[derive(Debug, Clone, Error)]
#[error("First name cannot be empty")]
pub struct FirstNameError;

#[derive(Debug, Clone, Error)]
#[error("title cannot be empty")]
pub struct APIKeyTitleError;

#[derive(Debug, Clone, Error)]
#[error("Invalid date format")]
pub struct APIKeyExpiredError;

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Default)]
pub struct Username(String);

#[derive(Debug, Clone, Error)]
#[error("Username cannot be empty")]
pub struct UsernameError;

#[derive(Debug, Clone, Error)]
#[error("Email cannot be empty")]
pub struct EmailAddressError;

#[derive(Debug, Clone, Error)]
#[error("Password cannot be empty")]
pub struct PasswordError;

#[derive(Debug, Clone, Error)]
#[error("Password cannot be empty")]
pub struct PasswordHashingError;

#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Token(String);

#[derive(Debug, Clone, Error)]
#[error("Session Token cannot be empty")]
pub struct TokenError;

pub struct User {
    id: i64,
    email: EmailAddress,
    password: Password,
    first_name: FirstName,
    last_name: LastName,
    username: Username,
}
#[derive(Debug, Clone, Default)]
pub struct APIKey {
    id: String,
    user_id: i64,
    title: APIKeyTitle,
    disabled: bool,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

pub struct UpdateAPIKeyRequest {
    title: Option<APIKeyTitle>,
    disabled: Option<bool>,
    expires_at: Option<DateTime<Utc>>,
}

impl UpdateAPIKeyRequest {
    pub fn new(
        title: Option<APIKeyTitle>,
        disabled: Option<bool>,
        expires_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            title,
            disabled,
            expires_at,
        }
    }
    pub fn title(&self) -> &Option<APIKeyTitle> {
        return &self.title;
    }
    pub fn disabled(&self) -> &Option<bool> {
        return &self.disabled;
    }
    pub fn expires_at(&self) -> &Option<DateTime<Utc>> {
        return &self.expires_at;
    }
}
#[derive(Default)]
pub struct Session {
    id: i64,
    user_id: i64,
    session_token: Token,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

pub struct SessionCreateRequest {
    pub user_id: i64,
    pub session_token: Token,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

pub struct SessionCreateOrGetRequest {
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}
pub struct RefreshTokenRequest {
    pub refresh_token: Token,
}
pub struct CreateAPIKeyRequest {
    pub user_id: i64,
    pub title: APIKeyTitle,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub disabled: bool,
}

impl CreateAPIKeyRequest {
    pub fn new(
        user_id: i64,
        title: APIKeyTitle,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
        disabled: bool,
    ) -> Self {
        CreateAPIKeyRequest {
            user_id,
            title,
            created_at,
            expires_at,
            disabled,
        }
    }
}
impl SessionCreateRequest {
    pub fn new(
        user_id: i64,
        session_token: Token,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Self {
        SessionCreateRequest {
            user_id,
            session_token,
            created_at,
            expires_at,
        }
    }
}
impl SessionCreateOrGetRequest {
    pub fn new(created_at: DateTime<Utc>, expires_at: DateTime<Utc>) -> Self {
        SessionCreateOrGetRequest {
            created_at,
            expires_at,
        }
    }
}
impl Session {
    pub fn new(
        user_id: i64,
        session_token: Token,
        created_at: DateTime<Utc>,
        expired_at: DateTime<Utc>,
        id: i64,
    ) -> Session {
        Session {
            id,
            user_id: user_id,
            session_token: session_token.clone(),
            created_at: created_at,
            expires_at: expired_at,
        }
    }
    pub fn id(&self) -> &i64 {
        &self.id
    }
    pub fn user_id(&self) -> &i64 {
        &self.user_id
    }
    pub fn session_token(&self) -> &Token {
        &self.session_token
    }
    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }
    pub fn expires_at(&self) -> &DateTime<Utc> {
        &self.expires_at
    }
}

impl APIKey {
    pub fn new(
        user_id: i64,
        title: APIKeyTitle,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
        disabled: bool,
        id: String,
    ) -> Self {
        Self {
            id: id,
            user_id,
            title,
            disabled,
            created_at,
            expires_at,
        }
    }
    pub fn id(&self) -> &String {
        &self.id
    }
    pub fn user_id(&self) -> &i64 {
        &self.user_id
    }
    pub fn title(&self) -> &APIKeyTitle {
        &self.title
    }
    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }
    pub fn expires_at(&self) -> &DateTime<Utc> {
        &self.expires_at
    }
    pub fn disabled(&self) -> &bool {
        &self.disabled
    }
}
impl User {
    pub fn new(user: &UserCreateRequest, id: i64) -> User {
        User {
            id,
            email: user.email.clone(),
            password: user.password.clone(),
            first_name: user.first_name.clone(),
            last_name: user.last_name.clone(),
            username: user.username.clone(),
        }
    }
    pub fn ne(
        email: EmailAddress,
        password: Password,
        first_name: FirstName,
        last_name: LastName,
        username: Username,
        id: i64,
    ) -> User {
        User {
            id,
            email: email.clone(),
            password: password.clone(),
            first_name: first_name.clone(),
            last_name: last_name.clone(),
            username: username.clone(),
        }
    }
    pub fn first_name(&self) -> &FirstName {
        &self.first_name
    }
    pub fn email(&self) -> &EmailAddress {
        &self.email
    }
    pub fn password(&self) -> &Password {
        &self.password
    }
    pub fn last_name(&self) -> &LastName {
        &self.last_name
    }
    pub fn id(&self) -> i64 {
        self.id
    }
    pub fn username(&self) -> &Username {
        &self.username
    }
}
impl Token {
    pub fn as_token(&self) -> Token {
        Token(self.0.clone())
    }
}
impl APIKeyTitle {
    pub fn new(raw: &str) -> Result<Self, APIKeyTitleError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(APIKeyTitleError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}
pub struct UserCreateRequest {
    email: EmailAddress,
    password: Password,
    first_name: FirstName,
    last_name: LastName,
    username: Username,
}
pub struct UserUpdateRequest {
    first_name: FirstName,
    last_name: LastName,
}
#[derive(Debug)]
pub struct GetUserRequest {
    email_or_username: String,
    password: Password,
}
#[derive(Clone, Default)]
pub struct ViewUserDate {
    id: i64,
    email: EmailAddress,
    first_name: FirstName,
    last_name: LastName,
    username: Username,
}

impl ViewUserDate {
    pub fn from_entry(user: &User) -> ViewUserDate {
        ViewUserDate {
            id: user.id,
            email: user.email().clone(),
            first_name: user.first_name().clone(),
            last_name: user.last_name().clone(),
            username: user.username().clone(),
        }
    }
    pub fn new(
        email: String,
        first_name: String,
        last_name: String,
        username: String,
        id: i64,
    ) -> Self {
        ViewUserDate {
            id: id,
            email: EmailAddress(email),
            first_name: FirstName(first_name),
            last_name: LastName(last_name),
            username: Username(username),
        }
    }
    pub fn email(&self) -> &EmailAddress {
        &self.email
    }

    pub fn first_name(&self) -> &FirstName {
        &self.first_name
    }
    pub fn last_name(&self) -> &LastName {
        &self.last_name
    }

    pub fn username(&self) -> &Username {
        &self.username
    }
    pub fn id(&self) -> &i64 {
        &self.id
    }
}
impl UserCreateRequest {
    pub fn new(
        email: EmailAddress,
        password: Password,
        first_name: FirstName,
        last_name: LastName,
        username: Username,
    ) -> Self {
        UserCreateRequest {
            email,
            password,
            first_name,
            last_name,
            username,
        }
    }
    pub fn email(&self) -> &EmailAddress {
        &self.email
    }
    pub fn password(&self) -> &Password {
        &self.password
    }
    pub fn first_name(&self) -> &FirstName {
        &self.first_name
    }
    pub fn last_name(&self) -> &LastName {
        &self.last_name
    }

    pub fn username(&self) -> &Username {
        &self.username
    }
}
impl UserUpdateRequest {
    pub fn new(first_name: FirstName, last_name: LastName) -> Self {
        UserUpdateRequest {
            first_name,
            last_name,
        }
    }

    pub fn first_name(&self) -> &FirstName {
        &self.first_name
    }
    pub fn last_name(&self) -> &LastName {
        &self.last_name
    }
}

impl GetUserRequest {
    pub fn new(email_or_username: String, password: Password) -> Self {
        GetUserRequest {
            email_or_username,
            password,
        }
    }
    pub fn email_or_username(&self) -> &String {
        &self.email_or_username
    }

    pub fn password(&self) -> &Password {
        &self.password
    }
    pub fn set_hashing_password(&self, hash_password: Password) -> Self {
        Self {
            email_or_username: self.email_or_username.clone(),
            password: hash_password,
        }
    }
}
impl EmailAddress {
    pub fn new(raw: &str) -> Result<Self, EmailAddressError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(EmailAddressError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}

impl Password {
    pub fn new(raw: &str) -> Result<Self, PasswordError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(PasswordError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}

impl FirstName {
    pub fn new(raw: &str) -> Result<Self, FirstNameError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(FirstNameError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}

impl LastName {
    pub fn new(raw: Option<&str>) -> Self {
        match raw {
            Some(e) => Self(e.to_string()),
            None => Self(String::new()),
        }
    }
}

impl Username {
    pub fn new(raw: &str) -> Result<Self, UsernameError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(UsernameError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}

impl Token {
    pub fn new(raw: &str) -> Result<Self, TokenError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(TokenError)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FirstName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Display for LastName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Display for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for EmailAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Display for Username {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Display for APIKeyTitle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
#[derive(Debug, Error)]
pub enum UserError {
    #[error("duplicated user with email {email}")]
    DuplicatedEmail { email: EmailAddress },

    #[error("duplicated user with email {username}")]
    DuplicatedUsername { username: Username },

    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Debug, Error)]
pub enum APIKeyError {
    #[error("invalid api key")]
    InvalidAPIKey,

    #[error("expired api key")]
    ExpiredAPIKey,

    #[error("not found api key")]
    NotFound,

    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}
#[derive(Debug, Error)]
pub enum GetUserError {
    #[error("email or password invalid")]
    InvalidIdentity,

    #[error("user not found")]
    NotFound,
    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Debug, Error)]
pub enum AuthenticationTokenError {
    #[error("invalid identity, should pass authentication token")]
    InvalidIdentity,

    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Debug, Error)]
pub enum UserSessionError {
    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Debug, Error)]
pub enum GetSessionError {
    #[error("Invalid refresh token, Login again to get valid token")]
    InvalidRefreshToken,

    #[error("Fail to generate token, please try again")]
    FailToGenerateToken,
    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
    #[error("not allowed to access this resource")]
    NotAllowed,
}

#[derive(Debug, Error)]
pub enum GetUsersError {
    #[error("not allowed to access this resource")]
    NotAllowed,

    #[error(transparent)]
    Unknown(#[from] Box<dyn std::error::Error + Send + Sync>),
}

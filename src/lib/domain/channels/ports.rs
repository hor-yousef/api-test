use crate::domain::channels::models::user::{
    CreateUserError, GetUserError, Password, PasswordHashingError, User, UserCreateRequest,
    ViewUserDate,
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
    fn get_all_user(&self) -> impl Future<Output = Result<Vec<ViewUserDate>, GetUserError>> + Send;
}

pub trait UserRepository: Clone + Send + Sync + 'static {
    fn create_user(
        &self,
        user: &UserCreateRequest,
        encrypted_password: Password,
    ) -> impl Future<Output = Result<User, CreateUserError>> + Send;

    fn get_all_user(&self) -> impl Future<Output = Result<Vec<ViewUserDate>, GetUserError>> + Send;
}

pub trait UserMetrics: Clone + Send + Sync + 'static {
    fn recorded_user_creation_success(&self) -> impl Future<Output = ()> + Send;
    fn recorded_user_creation_failure(&self) -> impl Future<Output = ()> + Send;
}

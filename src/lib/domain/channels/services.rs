use crate::domain::channels::{
    models::user::{
        CreateUserError, GetUserError, LoginUserError, User, UserCreateRequest, UserLoginRequest,
        ViewUserDate,
    },
    ports::{UserMetrics, UserPasswordHasher, UserRepository, UserService},
};
#[derive(Clone)]
pub struct Service<R, M, H>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
{
    repo: R,
    metrics: M,
    hasher: H,
}

impl<R, M, H> Service<R, M, H>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
{
    pub fn new(rep: R, metrics: M, hasher: H) -> Self {
        Self {
            repo: rep,
            metrics,
            hasher,
        }
    }
}

impl<R, M, H> UserService for Service<R, M, H>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
{
    async fn create_user(&self, req: &UserCreateRequest) -> Result<User, CreateUserError> {
        let pass_result = self.hasher.hash(req.password()).await;
        if let Err(err) = pass_result {
            self.metrics.recorded_user_creation_failure().await;
            return Err(CreateUserError::Unknown(Box::new(err)));
        }

        let result = self.repo.create_user(&req, pass_result.unwrap()).await;
        if result.is_err() {
            self.metrics.recorded_user_creation_failure().await;
        } else {
            self.metrics.recorded_user_creation_success().await;
        }
        result
    }
    async fn get_all_user(&self) -> Result<Vec<ViewUserDate>, GetUserError> {
        let users = self.repo.get_all_user().await?;
        Ok(users)
    }
    async fn login(&self, req: &UserLoginRequest) -> Result<User, LoginUserError> {
        //TODO: Implement
        Err(LoginUserError::EmailOrPasswordNotValid)
    }
}

use crate::domain::channels::{
    models::user::{
        CreateUserError, GetUserError, LoginUserError, User, UserCreateRequest, UserLoginRequest,
        ViewUserDate,
    },
    ports::{AuthenticationToken, UserMetrics, UserPasswordHasher, UserRepository, UserService},
};
#[derive(Clone)]
pub struct Service<R, M, H, A>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
    A: AuthenticationToken,
{
    repo: R,
    metrics: M,
    hasher: H,
    auth_token: A,
}

impl<R, M, H, A> Service<R, M, H, A>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
    A: AuthenticationToken,
{
    pub fn new(rep: R, metrics: M, hasher: H, auth_token: A) -> Self {
        Self {
            repo: rep,
            metrics,
            hasher,
            auth_token,
        }
    }
}

impl<R, M, H, A> UserService for Service<R, M, H, A>
where
    R: UserRepository,
    M: UserMetrics,
    H: UserPasswordHasher,
    A: AuthenticationToken,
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
        todo!()
    }
}

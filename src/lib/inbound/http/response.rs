use aide::OperationIo;
use axum::{
    Error, Json,
    extract::{FromRequest, Request},
    http::StatusCode,
    response::IntoResponse,
};

use schemars::JsonSchema;
use serde::Serialize;
/// Generic response structure shared by all API responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ApiResponseBody<T: Serialize + PartialEq + JsonSchema> {
    #[schemars(example = "200")]
    status_code: u16,
    data: T,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ApiErrorData {
    #[schemars(example = "Internal Server Error")]
    pub message: String,
}
impl<T: Serialize + PartialEq + JsonSchema> ApiResponseBody<T> {
    pub fn new(status_code: StatusCode, data: T) -> Self {
        Self {
            status_code: status_code.as_u16(),
            data,
        }
    }
}

impl ApiResponseBody<ApiErrorData> {
    pub fn new_error(status_code: StatusCode, message: String) -> Self {
        ApiResponseBody {
            status_code: status_code.as_u16(),
            data: ApiErrorData { message },
        }
    }
}

#[derive(Clone, Debug, OperationIo)]
pub struct ApiSuccess<T: Serialize + JsonSchema + PartialEq>(StatusCode, Json<ApiResponseBody<T>>);

impl<T> PartialEq for ApiSuccess<T>
where
    T: Serialize + PartialEq + JsonSchema,
{
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1.0 == other.1.0
    }
}

impl<T: Serialize + PartialEq + JsonSchema> ApiSuccess<T> {
    pub fn new(status: StatusCode, data: T) -> Self {
        ApiSuccess(status, Json(ApiResponseBody::new(status, data)))
    }
}

impl<T: Serialize + PartialEq + JsonSchema> IntoResponse for ApiSuccess<T> {
    fn into_response(self) -> axum::response::Response {
        (self.0, self.1).into_response()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, OperationIo)]
pub enum ApiError {
    InternalServerError(String),
    UnprocessableEntity(String),
    Unauthorized(String),
    BadRequest(String),
    NotFound(String),
    CustomError(String, StatusCode),
}

impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        Self::InternalServerError(e.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        use ApiError::*;
        match self {
            InternalServerError(err) => {
                tracing::error!("{}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponseBody::new_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Internal Server Error".to_string(),
                    )),
                )
                    .into_response()
            }
            UnprocessableEntity(msg) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    msg,
                )),
            )
                .into_response(),
            BadRequest(msg) => (
                StatusCode::BAD_REQUEST,
                Json(ApiResponseBody::new_error(StatusCode::BAD_REQUEST, msg)),
            )
                .into_response(),
            NotFound(msg) => (
                StatusCode::NOT_FOUND,
                Json(ApiResponseBody::new_error(StatusCode::NOT_FOUND, msg)),
            )
                .into_response(),
            Self::Unauthorized(msg) => (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponseBody::new_error(StatusCode::UNAUTHORIZED, msg)),
            )
                .into_response(),
            CustomError(msg, status_code) => (
                status_code,
                Json(ApiResponseBody::new_error(status_code, msg)),
            )
                .into_response(),
        }
    }
}
#[derive(OperationIo)]
#[aide(input_with = "Json<T>", json_schema)]
pub struct AppJson<T>(pub T);

impl<S, T> FromRequest<S> for AppJson<T>
where
    S: Send + Sync,
    T: serde::de::DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(Self(value)),

            Err(rejection) => Err(ApiError::CustomError(
                rejection.body_text(),
                rejection.status(),
            )),
        }
    }
}

use serde::Serialize;

#[derive(Clone, PartialEq, Debug, Eq, Serialize)]
pub struct ResponseBody<T: Serialize> {
    status_code: u16,
    data: T,
}
#[derive(Clone, PartialEq, Debug, Eq, Serialize)]
pub struct ResponseError {
    message: String,
}

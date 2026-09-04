#[derive(PartialEq, Debug, Clone)]
pub enum ErrorType {
    Unauthorized,
    Server,
    NotFound,
}

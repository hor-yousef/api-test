#[cfg(feature = "redis-catch")]
use axum_session::SessionAnyPool;

#[cfg(feature = "moka-catch")]
use crate::outbound::moka_session::MokaSessionPool;

#[derive(PartialEq, Debug, Clone)]
pub enum ErrorType {
    Unauthorized,
    Server,
    NotFound,
}
// Feature: "redis-session"
#[cfg(feature = "redis-catch")]
pub type AppSessionPool = SessionAnyPool;

// Feature: "moka-session"
#[cfg(feature = "moka-catch")]
pub type AppSessionPool = MokaSessionPool;

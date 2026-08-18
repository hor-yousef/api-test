use serde::{Deserialize, Serialize};

use crate::domain::channels::models::user::{RefreshTokenRequest, Token};

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct RefreshTokenBody {
    refresh_token: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct RefreshTokenResponse {
    access_token: String,
}

// impl From<RefreshTokenBody> for RefreshTokenRequest {
//     fn from(value: RefreshTokenBody) -> Self {
//         let token = Token::new(&value.refresh_token)?;
//         Self {
//             refresh_token: token,
//         }
//     }
// }

#[cfg(feature = "actix")]
pub use actix_impl::ActixFromRequest;

use crate::errors::{NanoServiceError, NanoServiceErrorStatus};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct HeaderToken {
    pub unique_id: String,
}

impl HeaderToken {
    pub fn get_key() -> Result<String, NanoServiceError> {
        std::env::var("JWT_SECRET")
            .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unauthorized))
    }

    pub fn encode(self) -> Result<String, NanoServiceError> {
        let key_str = Self::get_key()?;
        let key = EncodingKey::from_secret(key_str.as_ref()).unwrap();
        match encode(&Header::default(), &self, &key) {
            Ok(token) => Ok(token),
            Err(e) => Err(NanoServiceError::new(
                e.to_string(),
                NanoServiceErrorStatus::Unauthorized,
            )),
        }
    }

    pub fn decode(token: &str) -> Result<Self, NanoServiceError> {
        let key_str = Self::get_key()?;
        let key = DecodingKey::from_secret(key_str.as_ref()).unwrap();
        let mut validation = Validation::new(Algorithm::HS256);
        validation.required_spec_claims.remove("exp");
        match decode::<Self>(token, &key, &validation) {
            Ok(token_data) => Ok(token_data.claims),
            Err(error) => Err(NanoServiceError::new(
                error.to_string(),
                NanoServiceErrorStatus::Unauthorized,
            )),
        }
    }
}

#[cfg(feature = "actix")]
mod actix_impl {
    use super::HeaderToken;
    use crate::errors::{NanoServiceError, NanoServiceErrorStatus};
    pub use actix_web::{FromRequest as ActixFromRequest, HttpRequest, dev::Payload};
    use futures::future::{Ready, err, ok};

    impl ActixFromRequest for HeaderToken {
        type Error = NanoServiceError;
        type Future = Ready<Result<Self, NanoServiceError>>;

        fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
            let raw_data = match req.headers().get("token") {
                Some(data) => data.to_str().expect("convert token to str"),
                None => {
                    return err(NanoServiceError {
                        message: "token not in header under key 'token'".to_string(),
                        status: NanoServiceErrorStatus::Unauthorized,
                    });
                }
            };

            let token = match HeaderToken::decode(raw_data) {
                Ok(token) => token,
                Err(_) => {
                    return err(NanoServiceError {
                        message: "token not a valid string".to_string(),
                        status: NanoServiceErrorStatus::Unauthorized,
                    });
                }
            };

            ok(token)
        }
    }
}

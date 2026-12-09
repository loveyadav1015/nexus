use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claims {
    pub id: i64,
    #[serde(default)]
    pub username: Option<String>,
    pub exp: usize,
}

pub fn verify_token(token: &str, secret: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{encode, EncodingKey, Header};

    #[test]
    fn verifies_valid_jwt() {
        let secret = "test_secret_123";
        let claims = Claims {
            id: 42,
            username: Some("alice".to_string()),
            exp: 4_102_444_800, // 2100-01-01
        };
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .expect("token encodes");

        let decoded = verify_token(&token, secret).expect("token verifies");
        assert_eq!(decoded, claims);
    }

    #[test]
    fn rejects_invalid_secret() {
        let claims = Claims {
            id: 7,
            username: None,
            exp: 4_102_444_800,
        };
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(b"right_secret"),
        )
        .expect("token encodes");

        assert!(verify_token(&token, "wrong_secret").is_err());
    }
}

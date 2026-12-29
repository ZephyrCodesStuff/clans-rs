//! This module contains utility functions that are used in the application,
//! scoped by their purpose.

pub mod date_format {
    //! Custom date formatting for serialization with ``jiff`` and ``serde``.
    
    use jiff::Timestamp;

    /// ISO 8601 format (yyyy-mm-ddThh:mm:ssZ).
    pub fn iso8601(dt: &Timestamp) -> String {
        dt.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
    }
}

pub mod xml_format {
    //! Custom XML formatting for serialization with ``serde``.

    /// Trait for serializing a type to an XML element.
    pub trait ToXML {
        /// Serialize the string to an XML element.
        fn to_xml(&self) -> String;
    }
}

#[cfg(feature = "admin")]
pub mod auth {
    //! Helpers for authenticating Admin requests.

    use actix_web::{body::MessageBody, dev::{ServiceRequest, ServiceResponse}, middleware::Next, Error};

    /// Header name for the Admin token.
    const ADMIN_TOKEN_HEADER: &str = "X-Admin-Token";

    /// Environment variable name for the Admin token.
    const ADMIN_TOKEN_ENV: &str = "ADMIN_TOKEN";
    
    /// Middleware that checks for the `X-Admin-Token` header.
    #[allow(clippy::future_not_send)]
    pub async fn admin(req: ServiceRequest,
        next: Next<impl MessageBody>,
    ) -> Result<ServiceResponse<impl MessageBody>, Error> {
        // Check if the request path starts with `/admin` and skip authentication if it doesn't.
        if !req.path().starts_with("/admin") {
            return next.call(req).await;
        }

        let token = req.headers().get(ADMIN_TOKEN_HEADER)
            .ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing authorization"))?;
        
        let env_token = std::env::var(ADMIN_TOKEN_ENV)
            .map_err(|_| {
                log::warn!("An Admin endpoint was called, but the server is missing an ADMIN_TOKEN environment variable.");
                
                actix_web::error::ErrorInternalServerError("Internal server error")
            })?;

        let Ok(token_str) = token.to_str() else {
            return Err(actix_web::error::ErrorBadRequest("Invalid token"));
        };

        if token_str != env_token {
            return Err(actix_web::error::ErrorUnauthorized("Invalid authorization"));
        }

        next.call(req).await
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use crate::{
        structs::entities::{announcement::Announcement, clan::Clan},
        utils::date_format,
    };

    #[test]
    fn iso8601_omits_fractional_seconds() {
        let ts = Timestamp::new(1_735_501_234, 987_654_321).expect("valid timestamp");
        assert_eq!(date_format::iso8601(&ts), "2024-12-29T19:40:34Z");
    }

    #[test]
    fn clan_timestamps_roundtrip_as_bson_int64() {
        let expected_secs = 1_735_501_234_i64;
        let mut clan = Clan::default();
        clan.date_created = Timestamp::from_second(expected_secs).expect("valid timestamp");

        let bson = mongodb::bson::to_bson(&clan).expect("serialize clan");
        let doc = bson.as_document().expect("clan serializes as document");
        assert_eq!(doc.get_i64("date_created").expect("i64 field"), expected_secs);

        let decoded: Clan = mongodb::bson::from_document(doc.clone()).expect("deserialize clan");
        assert_eq!(decoded.date_created.as_second(), expected_secs);
    }

    #[test]
    fn announcement_timestamps_roundtrip_as_bson_int64() {
        let created_secs = 1_735_501_234_i64;
        let expire_secs = 1_735_587_634_i64;
        let mut announcement = Announcement::default();
        announcement.date_created =
            Timestamp::from_second(created_secs).expect("valid timestamp");
        announcement.date_expire = Timestamp::from_second(expire_secs).expect("valid timestamp");

        let bson = mongodb::bson::to_bson(&announcement).expect("serialize announcement");
        let doc = bson.as_document().expect("announcement serializes as document");
        assert_eq!(doc.get_i64("date_created").expect("i64 field"), created_secs);
        assert_eq!(doc.get_i64("date_expire").expect("i64 field"), expire_secs);

        let decoded: Announcement =
            mongodb::bson::from_document(doc.clone()).expect("deserialize announcement");
        assert_eq!(decoded.date_created.as_second(), created_secs);
        assert_eq!(decoded.date_expire.as_second(), expire_secs);
    }
}
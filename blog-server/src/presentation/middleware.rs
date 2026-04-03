use actix_web::{HttpMessage, dev::ServiceRequest, web};
use actix_web_httpauth::extractors::bearer::BearerAuth;

use crate::{
    domain::error::BlogError, infrastructure::jwt::JwtService,
    presentation::auth::AuthenticatedUser,
};

pub async fn jwt_validator(
    req: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (actix_web::Error, ServiceRequest)> {
    let token = credentials.token();

    let jwt_service = match req.app_data::<web::Data<JwtService>>() {
        Some(svc) => svc,
        None => return Err((BlogError::Unauthorized.into(), req)),
    };

    let claims = match jwt_service.verify_token(token) {
        Ok(c) => c,
        Err(_) => return Err((BlogError::Unauthorized.into(), req)),
    };

    req.extensions_mut().insert(AuthenticatedUser {
        user_id: claims.user_id,
        username: claims.username,
    });

    Ok(req)
}

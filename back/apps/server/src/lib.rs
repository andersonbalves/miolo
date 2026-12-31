//! HTTP composition root shared by the server and the contract exporter.
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::router::OpenApiRouter;

/// Only safe, localizable details cross the HTTP boundary.
#[derive(serde::Serialize, ToSchema)]
pub struct ApiError {
    pub code: String,
    pub params: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(OpenApi)]
#[openapi(
    info(title = "Miolo", description = "Miolo HTTP API", license(name = "MIT")),
    components(schemas(ApiError))
)]
struct Api;

pub fn router() -> OpenApiRouter {
    OpenApiRouter::with_openapi(Api::openapi())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_payload_matches_required_contract_fields() {
        let error = ApiError {
            code: "invalid_input".into(),
            params: Default::default(),
        };
        let payload = serde_json::to_value(error).unwrap();
        let (_, schema) = router().split_for_parts();
        let contract = serde_json::to_value(schema).unwrap();
        let required = &contract["components"]["schemas"]["ApiError"]["required"];
        assert_eq!(required, &serde_json::json!(["code", "params"]));
        assert_eq!(
            payload,
            serde_json::json!({"code": "invalid_input", "params": {}})
        );
    }
}

use fundedcontracts::{
    config::Settings,
    modules::{contracts, analytics},
};
use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
    Json,
    response::IntoResponse,
};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use std::sync::Arc;

async fn setup_test_app() -> Router {
    // Load test configuration
    let settings = Settings::from_env().expect("Failed to load settings");
    
    // Create database pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&settings.database_url)
        .await
        .expect("Failed to connect to database");
    
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");
    
    // Create shared application state
    let app_state = Arc::new(contracts::controller::AppState {
        contract_repo: Arc::new(contracts::ContractRepository::new(pool.clone())),
        analytics_repo: Arc::new(analytics::AnalyticsRepository::new(pool)),
    });
    
    // Create router by merging module routes
    Router::new()
        .route("/health", get(health_check))
        .merge(contracts::routes::routes(app_state.clone()))
        .merge(analytics::routes::routes(app_state.clone()))
        .with_state(app_state)
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "funded-contracts-api"
    }))
}

#[tokio::test]
async fn test_health_check() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    
    assert!(body_str.contains("healthy"));
    assert!(body_str.contains("funded-contracts-api"));
}

#[tokio::test]
async fn test_list_contracts() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/contracts?limit=5")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    
    // Should return JSON with total and contracts array
    assert!(body_str.contains("total"));
    assert!(body_str.contains("contracts"));
}

#[tokio::test]
async fn test_list_contracts_with_filter() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/contracts?min_balance=1000&limit=10")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_get_contract_not_found() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/contracts/0x0000000000000000000000000000000000000000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_top_funded_contracts() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/analytics/top-funded?limit=10")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    
    // Should return JSON array
    assert!(body_str.starts_with('['));
    assert!(body_str.ends_with(']'));
}

#[tokio::test]
async fn test_most_active_contracts() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/analytics/most-active?min_transactions=0&limit=5")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_funding_trends() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/analytics/trends?days=30")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_recently_funded() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/analytics/recently-funded?min_balance=1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_funding_sources() {
    let app = setup_test_app().await;
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/analytics/funding-sources?min_balance=10")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

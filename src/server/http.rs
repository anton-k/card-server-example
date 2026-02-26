/// Route server handlers and run axum-server
use crate::server::types::api::{*};
use crate::server::logic::{ServerApi};

use std::time::{Duration, Instant};
use axum::middleware;
use tower::{BoxError, ServiceBuilder};
use tower_http::trace::TraceLayer;

use axum::{
    response::Response, extract::Request,
    error_handling::HandleErrorLayer,
    extract::State,
    http::StatusCode,
    routing::{post},
    Json, Router,
    middleware::Next,
};
use tokio::net::TcpListener;

#[tokio::main]
pub async fn run_server(api: ServerApi, port: usize) {
    let user_app = Router::new()
        .route("/register", post(register_user))
        .route("/init/game", post(init_game))
        .route("/join/game", post(join_game))
        .route("/start/game", post(start_game))
        .route("/get/game/proposals", post(get_game_proposals))
        .route("/view/game", post(view_game))
        .route("/game/move", post(make_move));

    let admin_app = Router::new()
        .route("/add/admin", post(add_admin))
        .route("/remove/admin", post(remove_admin))
        .route("/end/game", post(end_game))
        .route("/remove/user", post(remove_user));

    let app = Router::new()
        .nest("/user", user_app)
        .nest("/admin", admin_app)
        // Add middleware to all routes
        .layer(middleware::from_fn_with_state(api.clone(), logging_middleware))
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(|error: BoxError| async move {
                    if error.is::<tower::timeout::error::Elapsed>() {
                        Ok(StatusCode::REQUEST_TIMEOUT)
                    } else {
                        Err((
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("Unhandled internal error: {error}"),
                        ))
                    }
                }))
                .timeout(Duration::from_secs(10))
                .layer(TraceLayer::new_for_http())
                .into_inner(),
        )
        .with_state(api);

    let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    let failed_to_bind_port = format!("Failed to bind to port {}", port);

    axum::serve(listener, app)
        .await
        .expect(failed_to_bind_port.as_str());
}

// middlewares

/// Logging middleware - logs every request
async fn logging_middleware(State(_api): State<ServerApi>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = Instant::now();

    let response = next.run(request).await;

    tracing::info!(
        method = %method,
        uri = %uri,
        status = %response.status().as_u16(),
        duration_ms = %start.elapsed().as_millis(),
        "Request completed"
    );
    response
}

// user routes

async fn register_user(
    State(api): State<ServerApi>,
    Json(req): Json<RegisterUserReq>,
) -> Json<RegisterUserResp> {
    Json(api.register_user(&req))
}

async fn init_game(
    State(api): State<ServerApi>,
    Json(req): Json<InitGameReq>
) -> Json<InitGameResp> {
    Json(api.init_game(&req))
}

async fn join_game(
    State(api): State<ServerApi>,
    Json(req): Json<JoinGameReq>
) -> Result<Json<()>, String> {
    api.join_game_by_link(&req).map(Json)
}

async fn start_game(
    State(api): State<ServerApi>,
    Json(req): Json<StartGameReq>
) -> Result<Json<()>, String> {
    api.start_game(&req).map(Json)
}

async fn view_game(
    State(api): State<ServerApi>,
    Json(req): Json<ViewGameReq>
) -> Result<Json<GameView>, String> {
    api.view_game(&req).map(Json)
}

async fn make_move(
    State(api): State<ServerApi>,
    Json(req): Json<MakeMoveReq>
) -> Result<Json<MakeMoveResp>, String> {
    api.make_move(&req).map(Json)
}

async fn get_game_proposals(
    State(api): State<ServerApi>,
    Json(req): Json<GetGameProposalsReq>
) -> Result<Json<GetGameProposalsResp>, String> {
    api.get_game_proposals(&req).map(Json)
}

// admin routes

async fn add_admin(
    State(api): State<ServerApi>,
    Json(req): Json<AddAdminUserReq>
) -> Result<Json<()>, String> {
    api.add_admin_user(&req).map(Json)
}

async fn remove_admin(
    State(api): State<ServerApi>,
    Json(req): Json<RemoveAdminUserReq>
) -> Result<Json<()>, String> {
    api.remove_admin_user(&req).map(Json)
}

async fn remove_user(
    State(api): State<ServerApi>,
    Json(req): Json<RemoveUserReq>
) -> Result<Json<()>, String> {
    api.remove_user(&req).map(Json)
}
async fn end_game(
    State(api): State<ServerApi>,
    Json(req): Json<EndGameReq>
) -> Result<Json<()>, String> {
    api.end_game(&req).map(Json)
}

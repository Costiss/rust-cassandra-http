use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use axum::Router;

use crate::container::AppContainer;
use crate::models::user::User;

pub async fn get_users(
    State(container): State<AppContainer>,
) -> Result<Json<Vec<User>>, StatusCode> {
    match container.user_service.get_all_users().await {
        Ok(users) => Ok(Json(users)),
        Err(err) => {
            eprintln!("Error fetching users: {}", err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

// pub async fn get_user_by_id(
//     Query(params): Query<HashMap<String, String>>,
// ) -> Result<Json<User>, StatusCode> {
//     if let Some(id_str) = params.get("id") {
//         if let Ok(id) = id_str.parse::<u32>() {
//             match UserService::get_user_by_id(id).await {
//                 Some(user) => Ok(Json(user)),
//                 None => Err(StatusCode::NOT_FOUND),
//             }
//         } else {
//             Err(StatusCode::BAD_REQUEST)
//         }
//     } else {
//         Err(StatusCode::BAD_REQUEST)
//     }
// }

// pub async fn create_user(Json(payload): Json<CreateUserRequest>) -> Result<Json<User>, StatusCode> {
//     let user = UserService::create_user(payload).await;
//     Ok(Json(user))
// }

pub fn create_routes(container: &AppContainer) -> Router {
    Router::new()
        .route("/v1/users", get(get_users))
        .with_state(container.clone())
    // .route("/v1/user", get(get_user_by_id))
    // .route("/v1/users", post(create_user))
}

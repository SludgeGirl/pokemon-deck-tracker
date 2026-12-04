use std::sync::Arc;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;
use database_structs::{Session, User};
use welds::state::DbState;

use crate::AppState;

pub async fn user_middleware(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Response {
    if let Some(session_id) = jar.get("id") {
        let query = Session::where_col(|c| c.session_id.equal(session_id.value()))
            .map_query(|p| p.user)
            .limit(1);
        let user = query.run(&state.database).await;
        if let Ok(mut user) = user {
            if let Some(user) = user.pop() {
                let user = Some(Arc::new(user));
                request.extensions_mut().insert(user);
            }
        }
    }

    let user: Option<Arc<DbState<User>>> = None;
    request.extensions_mut().insert(user);

    let response = next.run(request).await;
    response
}

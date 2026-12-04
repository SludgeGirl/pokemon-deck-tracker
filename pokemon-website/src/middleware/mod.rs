use std::sync::Arc;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;
use chrono::Days;
use database_structs::{Session, User};
use sqlx::types::chrono::Utc;
use welds::state::DbState;

use crate::AppState;

pub async fn user_middleware(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Response {
    let mut matched_user: Option<Arc<DbState<User>>> = None;
    if let Some(session_id) = jar.get("id") {
        let session_query = Session::where_col(|c| c.session_id.equal(session_id.value()))
            .where_col(|c| c.expiry.gt(Utc::now()))
            .limit(1);
        let session = session_query.run(&state.database).await;
        if let Ok(mut session) = session {
            if let Some(mut session) = session.pop() {
                session.expiry = Utc::now().checked_add_days(Days::new(1)).unwrap();
                let _ = session.save(&state.database).await;
            }
        }

        let user_query = Session::where_col(|c| c.session_id.equal(session_id.value()))
            .where_col(|c| c.expiry.gt(Utc::now()))
            .map_query(|p| p.user)
            .limit(1);
        let user = user_query.run(&state.database).await;
        if let Ok(mut user) = user {
            if let Some(user) = user.pop() {
                matched_user = Some(Arc::new(user));
            }
        }
    }

    request.extensions_mut().insert(matched_user);

    let response = next.run(request).await;
    response
}

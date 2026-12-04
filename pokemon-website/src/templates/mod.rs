use std::sync::Arc;

use askama::Template;
use axum::{
    Extension, Form,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use database_structs::{Session, User};
use serde::Deserialize;
use welds::state::DbState;

use crate::AppState;

pub(crate) struct HtmlTemplate<T>(pub(crate) T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {err}"),
            )
                .into_response(),
        }
    }
}

#[derive(Template)]
#[template(path = "index.html")]
pub(crate) struct IndexTemplate {
    user: Option<Arc<DbState<User>>>,
}

pub(crate) async fn index(
    Extension(user): Extension<Option<Arc<DbState<User>>>>,
) -> impl IntoResponse {
    let template = IndexTemplate { user };
    HtmlTemplate(template)
}

#[derive(Deserialize)]
pub struct LoginForm {
    email: String,
    password: String,
}

pub(crate) async fn login(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Result<(CookieJar, Redirect), StatusCode> {
    let user_query = User::where_col(|p| p.email.equal(form.email.clone()));
    let user = user_query.run(&state.database).await;
    if let Ok(user) = user {
        if let Some(user) = user.first() {
            println!("form password: {}", form.password);
            if User::check_password(user.password.clone(), &form.password, user.salt.clone())
                .is_ok()
            {
                println!("Yippe!!!");
                let mut session = Session::create(user.id, "".to_string());
                let _ = session.save(&state.database).await;
                let cookie = Cookie::build(("id", session.session_id.clone()))
                    .path("/")
                    .same_site(axum_extra::extract::cookie::SameSite::Strict)
                    .build();
                let jar = jar.add(cookie);
                return Ok((jar, Redirect::to("/decks")));
            }
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}

#[derive(Deserialize)]
pub struct RegisterForm {
    email: String,
    password: String,
}

pub(crate) async fn register(
    State(state): State<Arc<AppState>>,
    Form(form): Form<RegisterForm>,
) -> StatusCode {
    let mut user = User::new();
    user.email = form.email;
    let (hash, salt) = User::create_password(&form.password);
    user.password = hash;
    user.salt = salt;
    let _ = user.save(&state.database).await;
    StatusCode::ACCEPTED
}

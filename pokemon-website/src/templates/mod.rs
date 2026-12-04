use std::sync::Arc;

use askama::Template;
use axum::{
    Extension,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use database_structs::User;
use welds::state::DbState;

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

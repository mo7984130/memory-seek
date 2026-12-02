use axum::Router;
use common_web::{controller_router::ControllerRouter, web_domain::WebDomain, web_error::WebError};

use crate::{error::VisualError, state::VisualState};

mod visual;

pub struct Controller;

impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> Router<std::sync::Arc<Self::State>> {
        Router::new().merge(visual::Controller::protected_routes())
    }

    fn public_routes() -> Router<std::sync::Arc<Self::State>> {
        Router::new()
    }
}

pub struct VisualDomain;
impl WebDomain for VisualDomain {
    type State = VisualState;

    type Controller = Controller;
}

impl From<VisualError> for WebError {
    fn from(value: VisualError) -> Self {
        match value {
            VisualError::Internal(error) => error.into(),
            VisualError::VisualNotExist(_) => WebError::not_found(value.to_string()),
        }
    }
}

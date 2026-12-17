use axum::Router;
use common_web::{controller_router::ControllerRouter, web_domain::WebDomain, web_error::WebError};

use crate::{error::VisualError, state::VisualState};

mod collection;
mod visual;
mod visual_like;

pub struct Controller;

impl ControllerRouter for Controller {
    type State = VisualState;

    fn protected_routes() -> Router<std::sync::Arc<Self::State>> {
        Router::new()
            .merge(visual::Controller::protected_routes())
            .nest("/like", visual_like::Controller::protected_routes())
            .nest("/collection", collection::Controller::protected_routes())
    }

    fn public_routes() -> Router<std::sync::Arc<Self::State>> {
        Router::new()
            .merge(visual::Controller::public_routes())
            .nest("/like", visual_like::Controller::public_routes())
            .nest("/collection", collection::Controller::public_routes())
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
            VisualError::UploadBusy => WebError::too_many_requests(value.to_string()),
            VisualError::UnsupportedMeidaType => {
                WebError::unsupported_media_type(value.to_string())
            }
            VisualError::MediaValidateFail(_) => WebError::bad_request(value.to_string()),
            VisualError::FileTooLarge => WebError::payload_too_large(value.to_string()),
            VisualError::FileEmpty => WebError::bad_request(value.to_string()),
            VisualError::VisualExist(_) => WebError::conflict(value.to_string()),
            VisualError::BadVisualTokenStr => WebError::bad_request(value.to_string()),
            VisualError::AlreadyLike(_) => WebError::bad_request(value.to_string()),
            VisualError::NotReadyLike(_) => WebError::bad_request(value.to_string()),
            VisualError::VisualNotOwned(_) => WebError::bad_request(value.to_string()),
            VisualError::CollectionNotFound => WebError::bad_request(value.to_string()),
            VisualError::VisualPartNotExist => WebError::bad_request(value.to_string()),
            VisualError::VisualAlreadyInCollection(_) => WebError::bad_request(value.to_string()),
        }
    }
}

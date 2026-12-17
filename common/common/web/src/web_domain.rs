use std::sync::Arc;

use common_core::{
    contextual::ContextualError,
    type_registry::{FromRegistry, GetDepExt, TypeRegistry},
};
use tracing::{debug, info};

use crate::{app_router::AppRouter, controller_router::ControllerRouter};

pub trait WebDomain: Sized {
    type State: FromRegistry + Send + Sync + 'static;
    type Controller: ControllerRouter<State = Self::State>;

    #[track_caller]
    fn init(
        prefix: &str,
        registry: &TypeRegistry,
        router: &mut AppRouter,
    ) -> Result<(), ContextualError> {
        debug!("初始化{}", prefix);

        let state: Arc<Self::State> = registry.get_dep(prefix, "State")?;
        router.add_with_prefix::<Self::Controller>(prefix, &state);
        info!("初始化{}成功", prefix);
        Ok(())
    }
}

use crate::ApiResult;
use crate::{client::ApiClient, storage::Storage, transport::Transport};
use bytes::Bytes;
use type_auth::{
    GetOtherUserInfoParam, InviterCodeResponse, OtherUserInfo, UpdateNicknameRequest, UserInfo,
};
use type_core::UserId;
use type_core::visual::VisualTokenView;
use validator::Validate;

impl<T: Transport, S: Storage> ApiClient<T, S> {
    pub async fn generate_inviter_code(&self) -> ApiResult<InviterCodeResponse> {
        self.post_empty("/auth/inviter-code").await
    }

    pub async fn get_self_info(&self) -> ApiResult<UserInfo> {
        self.get("/auth/me").await
    }

    pub async fn update_nickname(&self, req: UpdateNicknameRequest) -> ApiResult<()> {
        req.validate()?;
        self.post("/auth/nickname", req).await
    }

    pub async fn upload_avatar(&self, avatar: Bytes) -> ApiResult<VisualTokenView> {
        self.post_raw("/auth/avatar", avatar).await
    }

    pub async fn get_other_user_info(
        &self,
        user_ids: impl Into<Vec<UserId>>,
    ) -> ApiResult<Vec<OtherUserInfo>> {
        let req = GetOtherUserInfoParam {
            user_ids: user_ids.into(),
        };
        req.validate()?;
        self.query("/auth/", req).await
    }
}

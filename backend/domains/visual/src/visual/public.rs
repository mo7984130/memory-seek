use std::{path::Path, sync::Arc};

use crate::{
    error::{VisualError, VisualResult},
    like,
    process::VisualDownloadData,
    transcode::{
        TRANSCODE_TASK_KIND, TranscodeDerivative, TranscodePayload, VideoTranscodeHandler,
    },
    visual::mapper,
};
use audit::{AuditEvent, recorder::AuditRecorder};
use blake3::Hasher;
use bytes::Bytes;
use common_core::{
    contextual::{
        ContextualError,
        ext::{EmitIfErrExt, IntoContextualExt, ResultExt},
    },
    types::CursorPage,
};
use common_db::db_transaction;
use constant::AuditEventTypes;
use dc_task::entity::NewTask;
use futures_util::{Stream, StreamExt};
use media_validator::{MediaKind, MediaValidator};
use serde_json::json;
use tokio::{fs::File, io::AsyncWriteExt};
use type_core::{UserId, VisualId};
use type_visual::{
    entity::viusal::NewVisual,
    model::visual::{ExistsByHashesParam, GetVisualListParam, TimeVisualIdCursor, VisualView},
    visual_kind::VisualKind,
    visual_token::VisualToken,
};

use crate::state::VisualState;

#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id, count = %visual_ids.len())
)]
async fn load_visuals_info(
    state: Arc<VisualState>,
    user_id: UserId,
    visual_ids: &[VisualId],
) -> VisualResult<Vec<VisualView>> {
    let visuals = state
        .visual_repo
        .load_visual_records(&state.db, user_id, visual_ids)
        .await?;
    let is_liked = crate::like::is_liked(&state.db, user_id, visual_ids).await?;
    let views = visuals
        .into_iter()
        .flatten()
        .map(|record| {
            let id = record.id;
            VisualView::from_record(record, user_id, is_liked.contains(&id), &state.token_cipher)
        })
        .collect::<std::result::Result<Vec<_>, ContextualError>>()?;

    Ok(views)
}

/// 获取影像信息
#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id, visual_id = %visual_id)
)]
pub async fn get_visual_info(
    state: Arc<VisualState>,
    user_id: UserId,
    visual_id: VisualId,
) -> VisualResult<VisualView> {
    load_visuals_info(state, user_id, &[visual_id])
        .await?
        .pop()
        .ok_or(VisualError::VisualNotExist(visual_id))
}

/// 上传影像
#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id)
)]
pub async fn upload_visual(
    state: &VisualState,
    user_id: UserId,
    stream: impl Stream<Item = std::result::Result<Bytes, VisualError>>,
) -> VisualResult<VisualView> {
    let stream = std::pin::pin!(stream);
    let mut stream = stream;

    // 并发控制
    let _permit = state
        .upload_semaphore
        .clone()
        .try_acquire_owned()
        .map_err(|_| VisualError::UploadBusy)?;

    // 流式落盘文件
    let file_path = state
        .dirs
        .data
        .join(uuid::Uuid::new_v4().simple().to_string());
    let mut file = File::create(&file_path).await.into_contextual()?;
    // 边写盘边计算Hash
    let mut hasher = Hasher::new();
    let mut total: u64 = 0;
    let mut limit: Option<u64> = None;

    // 用于读取 chunk头, 嗅探文件
    let mut is_first_chunk = true;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;

        if is_first_chunk {
            is_first_chunk = false;
            let kind = MediaValidator::sniff(&chunk).ok_or(VisualError::UnsupportedMeidaType)?;
            limit = Some(kind.limit());
        }

        total += chunk.len() as u64;
        if limit.is_some_and(|limit| total > limit) {
            return Err(VisualError::FileTooLarge);
        }

        hasher.update(&chunk);
        file.write_all(&chunk).await.into_contextual()?;
    }

    if total == 0 {
        return Err(VisualError::FileEmpty);
    }
    let hash = hasher.finalize().to_hex().to_string();

    do_upload(state, user_id, &file_path, hash).await
}

async fn do_upload(
    state: &VisualState,
    user_id: UserId,
    file_path: &Path,
    hash: String,
) -> VisualResult<VisualView> {
    // 效验文件
    let metadata = MediaValidator::validate_file_by_path(file_path)
        .map_err(|err| VisualError::MediaValidateFail(err.to_string()))?;
    // 去重
    if let Some(id) = mapper::exists_by_hash(&state.db, &hash).await? {
        return Err(VisualError::VisualExist(id));
    }
    // 更新数据库
    let file_id = format!("visual/{}", uuid::Uuid::now_v7().simple());
    let new_visual = NewVisual {
        owner_id: user_id,
        size: metadata.size,
        width: metadata.width,
        height: metadata.height,
        kind: match metadata.kind {
            MediaKind::Image(_) => type_visual::visual_kind::VisualKind::Image,
            MediaKind::Video(_) => type_visual::visual_kind::VisualKind::Video,
        },
        format: metadata.kind.format(),
        duration_ms: metadata.duration_ms.unwrap_or(0),
        hash,
        file_id: file_id.clone(),
    };
    let record = db_transaction!(&state.db, |txn| {
        // 插入
        let record = state.visual_repo.insert_visual(txn, new_visual).await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::visual::Upload,
                audit::AuditActor::User(user_id),
                Some(json!({"visual_id": &record.id})),
            ),
        )
        .await?;

        Ok::<_, VisualError>(record)
    })
    .await?;
    // 上传文件
    state
        .s3_client
        .upload_file(file_id.clone(), file_path, metadata.kind.mime_type())
        .await
        .into_contextual()?;

    // 如果是视频的话 发布转码任务
    if matches!(metadata.kind, MediaKind::Video(_)) {
        state
            .task_queue
            .enqueue_many(
                &state.db,
                vec![
                    NewTask::new(
                        TRANSCODE_TASK_KIND,
                        TranscodePayload {
                            derivative: TranscodeDerivative::Thumbnail,
                            visual_id: record.id,
                            file_id: file_id.clone(),
                            ext: metadata.kind.ext().to_string(),
                        },
                    )
                    .contextual_error(
                        common_core::contextual::Reason::SerializeFail,
                        "序列化转码任务负载失败",
                    )?
                    .subject("Visual", record.id.to_string()),
                    NewTask::new(
                        TRANSCODE_TASK_KIND,
                        TranscodePayload {
                            derivative: TranscodeDerivative::Preview,
                            visual_id: record.id,
                            file_id: file_id.clone(),
                            ext: metadata.kind.ext().to_string(),
                        },
                    )
                    .contextual_error(
                        common_core::contextual::Reason::SerializeFail,
                        "序列化转码任务负载失败",
                    )?
                    .subject("Visual", record.id.to_string()),
                ],
            )
            .await
            .contextual_error(common_core::contextual::Reason::DbError, "发布转码任务失败")?;
    }

    // 删除本地文件
    tokio::fs::remove_file(file_path)
        .await
        .into_contextual()
        .emit_if_err();

    Ok(VisualView::from_record(
        record,
        user_id,
        false,
        &state.token_cipher,
    )?)
}

/// 批量查询哈希是否存在
#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id)
)]
pub async fn exists_by_hashes(
    state: &VisualState,
    user_id: UserId,
    req: ExistsByHashesParam,
) -> VisualResult<Vec<bool>> {
    let exists_set = mapper::exists_by_hashes(&state.db, &req.hashes).await?;

    let exists = req
        .hashes
        .into_iter()
        .map(|hash| exists_set.contains(&hash))
        .collect::<Vec<_>>();

    Ok(exists)
}

/// 获取影像列表
#[tracing::instrument(
    skip_all,
    fields(user_id = %user_id)
)]
pub async fn get_visual_list(
    state: &VisualState,
    user_id: UserId,
    req: GetVisualListParam,
) -> VisualResult<CursorPage<VisualView, TimeVisualIdCursor>> {
    let page = if req.is_default() {
        // 当是默认首页时, 使用缓存
        state
            .visual_repo
            .get_default_visual_list(&state.db, req)
            .await?
    } else {
        // 非默认首页时, 使用数据库
        mapper::query_page(&state.db, req.cursor, req.size).await?
    };

    let visual_ids: Vec<VisualId> = page.records.iter().map(|record| record.id).collect();
    let is_liked = like::is_liked(&state.db, user_id, &visual_ids).await?;
    let page = page.try_map_entity(|record| {
        let is_like = is_liked.contains(&record.id);
        VisualView::from_record(record, user_id, is_like, &state.token_cipher)
    })?;

    Ok(page)
}

#[tracing::instrument(skip_all)]
pub async fn download_visual(
    state: &VisualState,
    token_str: &str,
) -> VisualResult<VisualDownloadData> {
    let token = VisualToken::decrypt(&state.token_cipher, token_str)
        .ok_or(VisualError::BadVisualTokenStr)?;

    let data = state
        .visual_process
        .process(&state.s3_client, &token.file_id, token.kind, token.format)
        .await?;

    Ok(data)
}

#[tracing::instrument(skip_all
    , fields(user_id = %user_id))]
pub async fn delete(state: &VisualState, user_id: UserId, visual_id: VisualId) -> VisualResult<()> {
    // 删除数据库记录
    let record = db_transaction!(&state.db, |txn| {
        mapper::ensure_exist(txn, visual_id).await?;
        let record = state.visual_repo.delete(txn, user_id, visual_id).await?;
        like::delete(txn, visual_id).await?;

        AuditRecorder::append(
            txn,
            AuditEvent::new(
                AuditEventTypes::visual::visual::Delete,
                audit::AuditActor::User(user_id),
                Some(json!({"visual_id": record.id})),
            ),
        )
        .await?;

        Ok::<_, VisualError>(record)
    })
    .await?;

    // 删除S3文件
    state
        .s3_client
        .delete(&record.file_id)
        .await
        .into_contextual()?;
    // 如果是视频的话, 删除相关的转码文件
    if matches!(record.kind, VisualKind::Video) {
        VideoTranscodeHandler::delete(&state.s3_client, &record.file_id).await?;
    }

    Ok(())
}

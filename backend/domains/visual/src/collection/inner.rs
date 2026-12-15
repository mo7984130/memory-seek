use std::collections::HashMap;

use sea_orm::DatabaseTransaction;
use type_core::{CollectionId, UserId, VisualId};
use type_visual::entity::viusal::VisualRecord;

use crate::{
    collection::{collection_mapper, collection_visual_mapper},
    error::VisualResult,
    state::VisualState,
    visual,
};

pub async fn delete_by_visual_id(
    state: &VisualState,
    txn: &DatabaseTransaction,
    user_id: UserId,
    visual_id: VisualId,
) -> VisualResult<()> {
    let affected: Vec<(CollectionId, u64)> =
        collection_visual_mapper::delete_by_visual_id(txn, visual_id).await?;
    if affected.is_empty() {
        return Ok(());
    }

    let collection_ids: Vec<CollectionId> = affected.iter().map(|(cid, _)| *cid).collect();

    // 每个 collection 当前最新的 visual（封面候选）
    let covers: HashMap<CollectionId, Option<VisualId>> =
        collection_visual_mapper::query_first_visuals(txn, &collection_ids).await?;

    // 收集所有需要加载的 VisualId（去掉 None）
    let visual_ids: Vec<VisualId> = covers.values().flatten().copied().collect();

    // 一次性加载 VisualRecord
    let records: Vec<VisualRecord> =
        visual::load_visuals_records(state, txn, user_id, &visual_ids).await?;

    // 建索引，方便按 id 找 record
    let record_map: HashMap<VisualId, VisualRecord> =
        records.into_iter().map(|r| (r.id, r)).collect();

    // 组装批量更新参数
    for (collection_id, rows) in affected {
        let delta = -(rows as i64);
        let cover = covers
            .get(&collection_id)
            .and_then(|opt| opt.as_ref())
            .and_then(|vid| record_map.get(vid))
            .cloned();
        collection_mapper::delta_visual_count_and_cover(txn, collection_id, delta, cover).await?;
    }

    Ok(())
}

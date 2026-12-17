use crate::id_type;

id_type!(UserId);
id_type!(AuditId);
id_type!(VisualId);
id_type!(VisualLikeId);
id_type!(CollectionId);
id_type!(CollectionVisualId);

mod admin_id;
pub use admin_id::AdminId;

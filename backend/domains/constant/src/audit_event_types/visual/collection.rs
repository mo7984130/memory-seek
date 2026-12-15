use crate::audit_event_types::macros::audit_event_types;

audit_event_types! {
    Create => "visual.collection.create",
    ChangeInfo => "visual.collection.change_info",
    Delete => "visual.collection.delete",
    Add => "visual.collection.add",
    Remove => "visual.collection.remove"
}

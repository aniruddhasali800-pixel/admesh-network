use uuid::Uuid;
#[derive(Clone, Debug)]
pub struct RequestContext {
    pub request_id: Uuid,
    pub actor_user_id: Option<Uuid>,
    pub organization_id: Option<Uuid>,
}

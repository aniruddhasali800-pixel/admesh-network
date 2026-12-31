use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Permission {
    ReadOrganization,
    ManageCampaigns,
    ManageBilling,
    ReviewModeration,
    PlatformAdmin,
}
pub fn has_permission(grants: &BTreeSet<Permission>, required: Permission) -> bool {
    grants.contains(&required)
}

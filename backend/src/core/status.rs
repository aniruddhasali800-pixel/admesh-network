#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceStatus {
    Pending,
    Active,
    Suspended,
    Rejected,
    Archived,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pagination {
    pub limit: u32,
    pub cursor: Option<String>,
}
impl Pagination {
    pub fn new(limit: u32, cursor: Option<String>) -> Self {
        Self {
            limit: limit.clamp(1, 100),
            cursor,
        }
    }
}

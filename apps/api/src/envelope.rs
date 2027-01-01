use serde::Serialize;

/// The uniform response envelope every API resource answers in.
/// `data` is the payload — the object for single-resource endpoints,
/// the array for collections — and `errors` is always present so the
/// client decode path never branches on shape. `pagination` exists
/// only on endpoints that paginate; absent means the full set.
#[derive(Debug, Serialize)]
pub struct Envelope<T: Serialize> {
    pub data: T,
    pub errors: Vec<EnvelopeError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationMeta>,
}

#[derive(Debug, Serialize)]
pub struct EnvelopeError {
    pub code: String,
    pub message: String,
}

/// Cursor-pagination metadata. Keyset-shaped rather than page-shaped:
/// reordering collections (threads reorder with every sync) make
/// numbered pages drift, and totals are both expensive and meaningless
/// for stream data. `next_cursor` is present iff `has_next`.
#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    pub items: usize,
    pub limit: i64,
    pub has_next: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl<T: Serialize> Envelope<T> {
    pub fn success(data: T) -> Self {
        Self {
            data,
            errors: Vec::new(),
            pagination: None,
        }
    }

    pub fn paginated(data: T, pagination: PaginationMeta) -> Self {
        Self {
            data,
            errors: Vec::new(),
            pagination: Some(pagination),
        }
    }
}

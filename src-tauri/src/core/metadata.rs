//! Metadata values of a media item (data-model.md, `MetadataSet`).
//!
//! Only the data types exist so far. Validation (length limits, year format) is added with
//! the metadata editing story (task T076).

/// One editable metadata field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataField {
    /// Field key from the fixed list: title, artist, album, album artist, genre, year, comment.
    pub key: String,
    /// The value found in the source. Empty means "no value".
    pub original: String,
    /// The value to use; differs from `original` when the user edited it.
    pub value: String,
}

/// The metadata of one media item.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MetadataSet {
    /// The fields, in display order.
    pub fields: Vec<MetadataField>,
}

/// A changed field, passed to the tag rewrite step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataChange {
    /// Field key.
    pub key: String,
    /// New value.
    pub value: String,
}

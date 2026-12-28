//! Byte positions of a structure of arrays. Every operation is checked.

/// A description that cannot be priced. Nothing has been reserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    /// A product or a sum does not fit in 64 bits.
    Overflow,
    /// More rows than a 32-bit device index can address.
    Index,
    /// Zero width, or an alignment that is not a power of two dividing the width.
    Column,
    /// A lifetime that ends before it starts or after the last phase.
    Life,
}

/// One field, stored as a dense array inside its buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    /// Stable field name used by the report.
    pub name: &'static str,
    /// Bytes of one element.
    pub width: u64,
    /// Required alignment of the first element, in bytes.
    pub align: u64,
}

impl Column {
    /// Take both sizes from the fixed-width type of the element.
    #[must_use]
    pub const fn of<T>(name: &'static str) -> Self {
        Self {
            name,
            width: size_of::<T>() as u64,
            align: align_of::<T>() as u64,
        }
    }

    // A width that is not a multiple of the alignment would misalign the
    // second element, even with a correct first offset.
    fn check(self) -> Result<(), Invalid> {
        if self.width == 0
            || !self.align.is_power_of_two()
            || !self.width.is_multiple_of(self.align)
        {
            return Err(Invalid::Column);
        }
        Ok(())
    }
}

/// Position of one column inside its buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Name of the column.
    pub field: &'static str,
    /// Unused bytes between the previous column and this one.
    pub padding: u64,
    /// First byte of the column, from the start of the buffer.
    pub offset: u64,
    /// Bytes of all the elements.
    pub bytes: u64,
}

/// Position of every column of one buffer. The default has no bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// Columns in declaration order.
    pub spans: Vec<Span>,
    /// Unused bytes after the last column, up to the strictest alignment.
    pub tail: u64,
    /// Total bytes, padding and tail included.
    pub bytes: u64,
}

/// Place the columns one after the other, as the device will address them.
///
/// # Errors
///
/// Reject a malformed column, too many rows or a size beyond 64 bits.
pub fn layout(columns: &[Column], rows: u64) -> Result<Layout, Invalid> {
    u32::try_from(rows).map_err(|_| Invalid::Index)?;
    let mut end = 0;
    let mut align = 1;
    let mut spans = Vec::with_capacity(columns.len());
    for column in columns {
        column.check()?;
        let offset = up(end, column.align)?;
        let bytes = rows.checked_mul(column.width).ok_or(Invalid::Overflow)?;
        spans.push(Span {
            field: column.name,
            padding: offset - end,
            offset,
            bytes,
        });
        end = offset.checked_add(bytes).ok_or(Invalid::Overflow)?;
        align = align.max(column.align);
    }
    let bytes = up(end, align)?;
    Ok(Layout {
        spans,
        tail: bytes - end,
        bytes,
    })
}

/// Round up. A zero step has no multiples and is refused like an overflow.
pub(crate) fn up(bytes: u64, step: u64) -> Result<u64, Invalid> {
    bytes
        .checked_next_multiple_of(step)
        .ok_or(Invalid::Overflow)
}

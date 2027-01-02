//! One privileged, immutable query across ordered sections of a single journal.
use super::{Book, Cursor, Error, HistoryPage, LocalGpu, Origin, Query, Row, SocietyError};
use std::collections::BTreeSet;

const REPLY: Error = Error::Device(SocietyError::Reply);

/// Diagnostic results for the trusted coordinator. Keep these rows separate
/// from current memories. They can include names the resident has forgotten.
///
/// Each [Book] holds a different section of annotations for exactly the same
/// journal and branch. Local causes and notices still require a fact in that
/// section. This view does not merge simulation state or private memories.
pub struct DiagnosticPages {
    rows: Vec<Row>,
    limit: usize,
}

fn validate(books: &[Book]) -> Result<Vec<Vec<Origin>>, Error> {
    let first = books.first().ok_or(Error::Scope)?;
    let mut seen = BTreeSet::new();
    let mut previous = None;
    let mut sections = Vec::new();
    for book in books {
        if book.branch != first.branch || book.journal != first.journal {
            return Err(Error::Scope);
        }
        let origins = book.root.origins()?;
        for item in &origins {
            let position = (item.revision, item.sequence);
            if previous >= Some(position) || !seen.insert(item.event) {
                return Err(Error::Scope);
            }
            previous = Some(position);
        }
        sections.push(origins);
    }
    Ok(sections)
}

impl DiagnosticPages {
    /// Run the same [Book::diagnostics] query on all sections in grant order.
    /// The device applies the filter and the time window independently to each.
    /// Publish the combined result only after the last page succeeds.
    ///
    /// # Errors
    /// Rejects an empty list, different journals or branches, repeated events,
    /// unordered grants, invalid page sizes, failed queries and malformed replies.
    pub fn read(gpu: &LocalGpu, books: &[Book], query: Query, block: u32) -> Result<Self, Error> {
        Self::assemble(books, query, |book, after| {
            book.diagnostics(gpu, block).page(query, after)
        })
    }

    /// Read repeatedly in either direction without new submissions or draws.
    pub fn pages(&self) -> std::slice::Chunks<'_, Row> {
        self.rows.chunks(self.limit)
    }

    pub(super) fn assemble(
        books: &[Book],
        query: Query,
        mut read: impl FnMut(&Book, Option<&Cursor>) -> Result<HistoryPage, Error>,
    ) -> Result<Self, Error> {
        if !(1..=64).contains(&query.limit) {
            return Err(Error::Format);
        }
        let mut rows = Vec::new();
        for (book, section) in books.iter().zip(validate(books)?) {
            let mut allowed = section.into_iter();
            let mut after = None;
            loop {
                let page = read(book, after.as_ref())?;
                check_page(&page, &mut allowed)?;
                rows.extend(page.rows);
                after = page.next;
                if after.is_none() {
                    break;
                }
            }
        }
        Ok(Self {
            rows,
            limit: query.limit as usize,
        })
    }
}

// Results must be a subsequence of this section's grants. Never infer which
// facts matched the query or reconstruct a missing field on the host.
fn check_page(page: &HistoryPage, allowed: &mut std::vec::IntoIter<Origin>) -> Result<(), Error> {
    for row in &page.rows {
        let origin = row.origin.ok_or(REPLY)?;
        if !allowed.any(|grant| grant == origin) {
            return Err(REPLY);
        }
    }
    if page.next.is_some() && (page.rows.is_empty() || allowed.len() == 0) {
        return Err(REPLY);
    }
    Ok(())
}

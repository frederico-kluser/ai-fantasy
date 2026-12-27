//! Layouts drawn by hand. Each drawing is the oracle, never the implementation.

use hermeneutic_memory::{Column, Invalid, Layout, Span, layout};

const TAG: Column = Column::of::<u8>("tag");
const LEVEL: Column = Column::of::<u16>("level");
const EPOCH: Column = Column::of::<u64>("epoch");

fn span(field: &'static str, padding: u64, offset: u64, bytes: u64) -> Span {
    Span {
        field,
        padding,
        offset,
        bytes,
    }
}

// byte 0       5     8                      48        58      64
//      | tag×5 | ... |        epoch×5       | level×5 | ......|
#[test]
fn given_three_misaligned_columns_when_drawn_by_hand_then_offsets_padding_and_tail_match() {
    assert_eq!(
        layout(&[TAG, EPOCH, LEVEL], 5),
        Ok(Layout {
            spans: vec![
                span("tag", 0, 0, 5),
                span("epoch", 3, 8, 40),
                span("level", 0, 48, 10),
            ],
            tail: 6,
            bytes: 64,
        })
    );
}

// byte 0       3 4         10      16          40
//      | tag×3 |.| level×3 | ..... |  epoch×3  |
#[test]
fn given_the_same_columns_in_another_order_when_drawn_by_hand_then_the_gaps_move() {
    assert_eq!(
        layout(&[TAG, LEVEL, EPOCH], 3),
        Ok(Layout {
            spans: vec![
                span("tag", 0, 0, 3),
                span("level", 1, 4, 6),
                span("epoch", 6, 16, 24),
            ],
            tail: 0,
            bytes: 40,
        })
    );
}

#[test]
fn given_no_rows_when_placed_then_nothing_is_reserved() {
    assert_eq!(layout(&[TAG, EPOCH, LEVEL], 0).unwrap().bytes, 0);
}

#[test]
fn given_a_product_beyond_the_byte_type_when_placed_then_the_overflow_is_refused() {
    let wide = Column {
        name: "wide",
        width: 1 << 33,
        align: 8,
    };
    assert_eq!(layout(&[wide], 1 << 31), Err(Invalid::Overflow));
}

#[test]
fn given_a_sum_beyond_the_byte_type_when_placed_then_the_overflow_is_refused() {
    let half = Column {
        name: "half",
        width: 1 << 63,
        align: 1,
    };
    assert_eq!(layout(&[half, half], 1), Err(Invalid::Overflow));
}

#[test]
fn given_an_end_that_cannot_be_aligned_when_placed_then_the_overflow_is_refused() {
    let edge = Column {
        name: "edge",
        width: u64::MAX,
        align: 1,
    };
    assert_eq!(layout(&[edge, EPOCH], 1), Err(Invalid::Overflow));
}

#[test]
fn given_more_rows_than_a_device_index_when_placed_then_the_last_index_is_the_limit() {
    let last = u64::from(u32::MAX);

    assert_eq!(layout(&[TAG], last).unwrap().bytes, last);
    assert_eq!(layout(&[TAG], last + 1), Err(Invalid::Index));
}

#[test]
fn given_a_column_that_breaks_its_own_alignment_when_placed_then_it_is_refused() {
    let column = |width, align| Column {
        name: "broken",
        width,
        align,
    };
    for broken in [column(0, 1), column(8, 0), column(6, 3), column(6, 4)] {
        assert_eq!(layout(&[broken], 1), Err(Invalid::Column), "{broken:?}");
    }
}

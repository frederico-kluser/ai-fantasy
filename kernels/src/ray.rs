//! Supercover of the open segment between two cells. Exact corner
//! crossings include both adjacent orthogonal cells in the legacy order.
/// The caller bounds W, H in 1..=48 and both indices in W*H.
pub(crate) fn between(width: u32, from: u32, to: u32, mut visit: impl FnMut(u32)) {
    let nx = (from % width).abs_diff(to % width);
    let ny = (from / width).abs_diff(to / width);
    let sx = if from % width < to % width { 1 } else { -1 };
    let sy = if from / width < to / width {
        width as i32
    } else {
        -(width as i32)
    };
    let (mut cell, mut ix, mut iy) = (from as i32, 0, 0);
    while ix < nx || iy < ny {
        let a = (1 + 2 * ix) * ny;
        let b = (1 + 2 * iy) * nx;
        if a == b {
            visit((cell + sx) as u32);
            visit((cell + sy) as u32);
        }
        if a <= b {
            cell += sx;
            ix += 1
        }
        if a >= b {
            cell += sy;
            iy += 1
        }
        if ix < nx || iy < ny {
            visit(cell as u32)
        }
    }
}
pub(crate) fn distance(width: u32, from: u32, to: u32) -> u32 {
    (from % width)
        .abs_diff(to % width)
        .max((from / width).abs_diff(to / width))
}

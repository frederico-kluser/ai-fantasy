//! Every block owns a grid. Only the reporting lane touches the result.
//! Reading, movement and barrier decisions are uniform across each block.
mod choose;
mod grid;
mod hearing;
mod page;
mod path;
use crate::ray;
#[cfg(feature = "direction")]
pub(crate) use walk::destination;
mod walk;
use crate::rules::{Call, Check, Fault, Rule};
use crate::terrain::Grid;
#[cfg(feature = "march")]
pub(crate) use walk::step;

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    let leader = c.team().lane == 0;
    if code == Rule::Grid {
        return if leader { grid::parse(c) } else { Ok(()) };
    }
    let grid = Grid::read(c)?;
    match code {
        Rule::Sight => {
            if leader {
                hearing::sight(c, grid)
            } else {
                Ok(())
            }
        }
        Rule::Audience => walk::audience(c, grid),
        Rule::Navigate => choose::navigate(c, grid),
        Rule::Movement => walk::motion(c, grid),
        _ => Err(Fault::Unknown),
    }
}

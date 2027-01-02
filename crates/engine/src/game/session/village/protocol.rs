//! Canonical ASCII frames. A response is built only from authorized messages.
use super::{ActionKey, Capabilities, Error, Focus, Result, Village, WalkOutcome, WalkReply};
use crate::game::session::{Cause, Kind, Message};
use std::str::FromStr;

const BAD: Error = Error::Command;

pub(super) enum Command {
    Caps,
    Status,
    Locate(Focus),
    Day,
    Wait,
    Report(WalkReply),
    Next(ActionKey, usize),
}

fn number<T: FromStr>(field: &str) -> Result<T> {
    if field.is_empty()
        || (field != "0" && field.starts_with('0'))
        || !field.as_bytes().iter().all(u8::is_ascii_digit)
    {
        return Err(BAD);
    }
    field.parse().map_err(|_| BAD)
}

fn key(branch: &str, revision: &str, id: &str) -> Result<ActionKey> {
    Ok(ActionKey {
        branch: number(branch)?,
        revision: number(revision)?,
        id: number(id)?,
    })
}

pub(super) fn parse(line: &str) -> Result<Command> {
    if line.len() > 256 || !line.is_ascii() {
        return Err(BAD);
    }
    match line.split(' ').collect::<Vec<_>>().as_slice() {
        ["CAPS"] => Ok(Command::Caps),
        ["STATUS"] => Ok(Command::Status),
        ["DAY"] => Ok(Command::Day),
        ["WAIT"] => Ok(Command::Wait),
        ["LOCATE", player, site] => {
            let active = match *site {
                "none" => None,
                value => Some(number(value)?),
            };
            Ok(Command::Locate(Focus {
                player: number(player)?,
                active,
            }))
        }
        ["REPORT", b, r, i, result, time] => {
            let at = number(time)?;
            let outcome = match *result {
                "arrived" => WalkOutcome::Arrived { at },
                "blocked" => WalkOutcome::Blocked { at },
                _ => return Err(BAD),
            };
            Ok(Command::Report(WalkReply {
                key: key(b, r, i)?,
                outcome,
            }))
        }
        ["NEXT", b, r, i, offset] => Ok(Command::Next(key(b, r, i)?, number(offset)?)),
        _ => Err(BAD),
    }
}

fn list(ids: &[u32]) -> String {
    ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

pub(super) fn caps(c: &Capabilities) -> String {
    format!(
        "CAPS places={} advance={} report={} service={}",
        list(&c.places),
        u8::from(c.advance),
        u8::from(c.report),
        c.service.unwrap_or_default()
    )
}

impl Village {
    pub(super) fn status(&self) -> String {
        let pending = self.pending();
        let now = pending.map_or_else(|| self.midnight(), |walk| walk.departure());
        let active = self
            .focus
            .active
            .map_or_else(|| "none".to_owned(), |id| id.to_string());
        format!(
            "STATUS branch={} day={} now={} player={} active={} pending={}",
            self.branch,
            self.month.days().len(),
            now,
            self.focus.player,
            active,
            u8::from(pending.is_some())
        )
    }
}

pub(super) fn render(message: &Message) -> Result<String> {
    let ActionKey {
        branch,
        revision,
        id,
    } = message.cursor.key;
    let n = &message.notice;
    let key = format!("{branch} {revision} {id}");
    match (n.kind, n.cause, &n.route) {
        (Kind::Departure, None, Some(route)) => Ok(format!(
            "WALK {key} {} {} {} {} {} {}",
            n.actor,
            n.place,
            route.destination,
            n.at,
            route.deadline,
            list(&route.edges)
        )),
        (Kind::Arrival, Some(Cause::Collected), None)
        | (Kind::Stopped, Some(Cause::Obstacle), None) => {
            let outcome = if n.kind == Kind::Arrival {
                "arrived"
            } else {
                "blocked"
            };
            Ok(format!(
                "EVENT {key} {} {outcome} {} {} {}",
                message.cursor.offset, n.actor, n.place, n.at
            ))
        }
        _ => Err(Error::Conflict),
    }
}

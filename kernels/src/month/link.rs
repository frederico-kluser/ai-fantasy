//! Historical E1 fixture. Supply the initial characters, forced history
//! and player labels, never a generated scene or a predetermined response.
//! Both branches start from the exact same opening at the square.
use super::*;
const PROTECTOR: u32 = 1;
const BOHEMIAN: u32 = 15;
const MERCHANT: u32 = 3;
const OLD_FRIENDS: u32 = 5;
const ACQUAINTANCES: u32 = 13;
const VIOLENT_FIGHT: u32 = 12;
const SQUARE: u32 = 4;
const MINUTE: u32 = 630;
const CLEAR: u32 = 0;
const CAST_SEED: u32 = 11;
const SCENE_SEED: u32 = 23;
const SCRIPT: u32 = A + 512;
const LENGTH: u32 = 83;
const TELL: u32 = 3;
const NEUTRAL: u32 = 1;
const EVENT: u32 = 3;
const NORMAL: u32 = 1;
const MANUAL: u32 = 1;
const URGENCY: u32 = 1;

fn tell(w: &mut Tape, deny: bool) -> Check {
    // Take the floor, then tell character 1 about episode 0.
    w.emit([2, 2, 0])?;
    w.emit([
        12,
        5,
        TELL,
        NEUTRAL,
        2,
        EVENT,
        0,
        5000,
        NORMAL,
        u32::from(deny),
        NONE,
        NONE,
        NONE,
    ])
}
impl Month {
    pub(super) fn history(self) -> Check {
        require(
            self.get(GROUP + 6) == 3 && self.get(GROUP + 3) == MEET,
            Fault::Conflict,
        )?;
        let mut c = self.0.command(Rule::Create);
        c.emit([
            CAST_SEED, SCENE_SEED, 0, 1, SQUARE, SQUARE, CLEAR, NONE, MINUTE, NONE, MANUAL, 3,
        ])?;
        for who in [PROTECTOR, BOHEMIAN, MERCHANT] {
            c.emit([who, 0, NONE, NONE, NONE, 0, NONE, NONE, 0])?;
        }
        c.emit([
            2,
            0,
            1,
            OLD_FRIENDS,
            0,
            0,
            0,
            2,
            ACQUAINTANCES,
            0,
            1,
            VIOLENT_FIGHT,
            0,
            NONE,
            0,
        ])?;
        self.0.issue(c)
    }
    fn append(self) -> Tape {
        Tape {
            r: self.0.0,
            at: SCRIPT + self.reg(LENGTH),
            end: B,
        }
    }
    pub(super) fn created(self, mut t: Tape) -> Check {
        let mut w = self.append();
        w.copy(t.table(12)?)?;
        self.set(LENGTH, w.at - SCRIPT);
        let mut c = self.0.command(Rule::Adjourn);
        c.put(CAST_SEED)?;
        c.copy(t.rest())?;
        c.emit([0, 0])?;
        self.0.issue(c)
    }
    pub(super) fn regroup(self, t: Tape) -> Check {
        let mut c = self.0.command(Rule::Recast);
        c.emit([
            SCENE_SEED,
            self.get(GROUP + 6),
            1,
            SQUARE,
            SQUARE,
            CLEAR,
            NONE,
            MINUTE,
            0,
            MANUAL,
        ])?;
        c.emit([0, 3, 1, 0, 4, 1])?;
        for _ in 2..8 {
            c.emit([0, NONE, NONE])?;
        }
        c.copy(t.rest())?;
        self.0.issue(c)
    }
    fn conversation(self, w: &mut Tape, opening: Span, interrupt: bool) -> Check {
        let frame = w.room(1)?;
        let correct = self.flag(2) && !interrupt;
        w.emit([0, if correct { 4 } else { 2 }])?;
        tell(w, true)?;
        if correct {
            tell(w, false)?;
        }
        w.copy(opening)?;
        w.copy(Span::new(GROUP, 10))?;
        w.emit([MEET, 0, 0, 0, MEET, 0, 0, 0, 0, 0, u32::from(interrupt)])?;
        if interrupt {
            w.emit([MEET + 7, 2026, URGENCY, NONE, 0])?;
        }
        w.seal(frame);
        Ok(())
    }
    pub(super) fn ready(self, mut t: Tape) -> Check {
        let mut w = self.append();
        w.copy(t.table(12)?)?;
        w.put(2)?;
        self.conversation(&mut w, t.rest(), false)?;
        self.conversation(&mut w, t.rest(), true)?;
        self.set(LENGTH, w.at - SCRIPT);
        self.done()
    }
    pub(super) fn exchange(self, w: &mut Tape) -> Check {
        if self.reg(MET) == 0 {
            return w.emit([0, 0, 0]);
        }
        require(self.reg(LENGTH) > 0, Fault::Missing)?;
        w.copy(Span::new(SCRIPT, self.reg(LENGTH)))
    }
}

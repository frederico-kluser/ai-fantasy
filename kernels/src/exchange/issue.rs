//! Allocate local receipt and interpretation IDs in resident order.
use super::*;
struct Reading {
    resident: u32,
    source: u32,
    at: u32,
    mode: u32,
    tone: u32,
    signed: bool,
}
impl Reading {
    fn output(&self, c: &mut Call, j: u32) -> Check {
        let id = 5 + 2 * j;
        let content = if matches!(self.mode, 0 | 4) { 2 } else { NONE };
        c.emit([
            id,
            self.resident,
            self.source,
            self.at,
            self.mode,
            id + 1,
            content,
            self.tone,
            u32::from(self.signed),
        ])
    }
}
struct Emission {
    cmd: Decision,
    scene: Scene,
    proof: Source,
    heard: List,
    signed: bool,
}
impl Emission {
    fn tone(&self, reader: u32, mode: u32) -> Check<u32> {
        if reader == self.cmd.resident {
            require(mode == 0, Fault::Conflict)?;
            return Ok(self.cmd.label.tone());
        }
        for i in 0..self.heard.n {
            if self.scene.actor(self.heard.at(i, 0))? != reader {
                continue;
            }
            require(self.heard.at(i, 1) == mode, Fault::Conflict)?;
            if mode != 0 {
                return Ok(NONE);
            }
            let tone = self.heard.at(i, 2);
            require(tone < 6, Fault::Conflict)?;
            return Ok(tone);
        }
        Err(Fault::Conflict)
    }
    fn receipt(&self, i: u32) -> Check<Reading> {
        if self.cmd.actor == NONE {
            return Ok(Reading {
                resident: self.proof.participants.at(i, 0),
                source: NONE,
                at: self.proof.done,
                mode: 4,
                tone: NONE,
                signed: false,
            });
        }
        let t = self.proof.copies;
        let (source, resident, at) = (t.at(i, 0), t.at(i, 1), t.at(i, 2));
        let mode = t.at(i, 5);
        require(
            at == self.cmd.at && resident == t.at(i, 3) && at == t.at(i, 4),
            Fault::Conflict,
        )?;
        let tone = self.tone(resident, mode)?;
        let signed = self.signed && self.scene.sees(self.cmd.actor, resident);
        Ok(Reading {
            resident,
            source,
            at,
            mode,
            tone,
            signed,
        })
    }
    fn receipts(&self, c: &mut Call) -> Check {
        let (t, k) = if self.cmd.actor == NONE {
            (self.proof.participants, 0)
        } else {
            (self.proof.copies, 1)
        };
        c.put(t.n)?;
        let mut last = None;
        for j in 0..t.n {
            let i = (0..t.n)
                .filter(|&i| last.is_none_or(|l| l < t.at(i, k)))
                .min_by_key(|&i| t.at(i, k))
                .ok_or(Fault::Conflict)?;
            let row = self.receipt(i)?;
            row.output(c, j)?;
            last = Some(row.resident)
        }
        Ok(())
    }
}
pub(super) fn emit(c: &mut Call) -> Check {
    let [meeting, fact] = fixed(c)?;
    let intent = Intent(fixed(c)?);
    let signed = c.range(0, 1)? == 1;
    let terms = fixed(c)?;
    let scene = Scene::read(c, meeting)?;
    let cmd = Decision::read(c, &scene, fact)?;
    let heard = cmd.event(c, &scene)?;
    let proof = Source::read(c, &cmd, &scene, fact)?;
    let label = &cmd.label;
    let content = Content::speak(&scene, label, terms, signed)?;
    intent.validate(&cmd, c)?;
    c.emit([
        meeting,
        fact,
        cmd.at,
        cmd.resident,
        label.group,
        label.targets.n,
    ])?;
    for i in 0..label.targets.n {
        c.put(scene.actor(label.targets.at(i, 0))?)?
    }
    c.emit(content.0)?;
    c.emit(intent.0)?;
    c.emit([cmd.legacy, u32::from(signed)])?;
    Emission {
        cmd,
        scene,
        proof,
        heard,
        signed,
    }
    .receipts(c)
}

//! Variable-length edits alternate between two pages in device memory.
use super::*;
impl Scene {
    pub(super) fn publish(&self, s: Script) -> Check {
        let mut w = s.draft();
        w.copy(self.prefix())?;
        w.copy(self.selectors)?;
        self.cast.write(&mut w)?;
        s.swap(w)
    }
}
impl Script {
    #[inline(never)]
    pub fn scene(self) -> Check<Scene> {
        Scene::read(self.section(STATE).read(self.0))
    }
    pub fn draft(self) -> Tape {
        let dest = if self.v(STATE) == A { B } else { A };
        self.reserve(dest, PAGE)
    }
    pub fn swap(self, w: Tape) -> Check {
        let image = w.since(w.end - PAGE);
        require(image.n <= PAGE - 2, Fault::Capacity)?;
        self.keep(STATE, image);
        Ok(())
    }
    pub fn rng(self, m: u32, src: Span) -> Check {
        let mut dest = self.reserve(m + 13, 33);
        dest.copy(src)?;
        dest.close()
    }
    pub fn begin(self, rule: Rule) -> Check<Tape> {
        let mut c = self.command(rule);
        self.transfer(&mut c, self.section(STATE))?;
        Ok(c)
    }
    pub fn action(self, rule: Rule) -> Check<Tape> {
        let mut c = self.begin(rule)?;
        self.label(&mut c)?;
        Ok(c)
    }
    pub fn label(self, w: &mut Tape) -> Check {
        w.put(self.v(SPEAKER))?;
        w.copy(Span::new(LABEL, 11))
    }
    pub fn inactive(self) -> Check<Cast> {
        let mut body = self.section(INACTIVE).read(self.0);
        if body.at == body.end {
            return Ok(Cast::default());
        }
        let cast = Cast::read(&mut body)?;
        body.close()?;
        require(
            [FACTS, DEBTS, BANDS, WALKERS]
                .iter()
                .all(|&i| cast.tables[i].n == 1),
            Fault::Invalid,
        )?;
        Ok(cast)
    }
}

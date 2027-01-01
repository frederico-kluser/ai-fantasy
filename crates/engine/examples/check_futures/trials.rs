//! Post-payment intervention, predeclared seeds and one-axis scale comparisons.
use super::*;

impl door::Input {
    pub(super) fn from_visit(visit: &Census, price: u32) -> Self {
        let buyer = visit.day(7, 15).unwrap();
        Self {
            cash: buyer.accounts()[0],
            seller: visit.day(9, 15).unwrap().accounts()[0],
            hunger: buyer.hunger(),
            price,
        }
    }
}

impl Trial<'_> {
    pub(super) fn door(&self, b: &Path) -> [Vec<u8>; 2] {
        let buyer = b.visit.day(7, 15).unwrap();
        let input = door::Input::from_visit(&b.visit, b.social.quote);
        let original = b.visit.save();
        let f = door::play(self.gpu, self.width, input);
        same(&original, &b.visit.save());
        assert_eq!((f.at, f.paid), (1296409, 3));
        assert_eq!(f.waiting, buyer.hunger());
        assert_eq!(f.waiting.points - f.eaten.points, 1200);
        assert_eq!(f.waiting.remainder, f.eaten.remainder);
        assert_ne!(f.open, f.closed);
        println!(
            "door width={} paid=3 lock=1296408 follow={} deficit_change=1200/0 custody=0/1",
            self.width, f.at
        );
        [f.open, f.closed]
    }

    fn autonomous(&self, seed: u32) -> (Vec<u8>, [u32; 3]) {
        let root = Census::found(self.gpu, Recipe { seed, ..BASE }, self.width).unwrap();
        let c = root
            .propose(self.gpu, Policy::Autonomous, self.width)
            .unwrap();
        let story = self.speak(c);
        let bound = root.bind(receipt(c, &story)).unwrap();
        let month = bound
            .advance(self.gpu, 30, Order::Forward, self.width)
            .unwrap();
        let shop = month.day(9, 15).unwrap();
        assert_eq!(shop.memory(), (c.report(), story.judgment));
        assert_eq!(shop.negotiation().0, story.refused);
        let dismissed = u32::from(!month.day(7, 5).unwrap().employed());
        let reported = u32::from(shop.memory().0);
        let refused = u32::from(story.refused);
        println!(
            "auto width={} seed={seed} dismissal={dismissed} report={reported} refusal={refused}",
            self.width
        );
        (bundle(&month, &story), [dismissed, reported, refused])
    }

    pub(super) fn autonomy(&self) -> Vec<Vec<u8>> {
        let mut output = Vec::new();
        let mut counts = [0; 3];
        for seed in [11, 29, 47, 91] {
            let (file, tallies) = self.autonomous(seed);
            output.push(file);
            for (count, n) in counts.iter_mut().zip(tallies) {
                *count += n;
            }
        }
        assert_eq!(counts, [1, 0, 0]);
        output
    }

    fn scale(&self, s: &social::Social, r: Recipe, until: u32) -> (Census, Vec<u8>) {
        let root = Census::found(self.gpu, r, self.width).unwrap();
        let c = root.propose(self.gpu, Policy::Retain, self.width).unwrap();
        let branch = root.bind(receipt(c, s)).unwrap();
        let world = branch
            .advance(self.gpu, until, Order::Forward, self.width)
            .unwrap();
        let file = world.save();
        (world, file)
    }

    pub(super) fn scales(&self, b: &Path) -> Vec<Vec<u8>> {
        let mut files = Vec::new();
        for (population, fair, days) in [
            (100, false, 30),
            (300, false, 30),
            (100, true, 30),
            (100, false, 15),
        ] {
            let r = Recipe {
                population,
                fair,
                ..BASE
            };
            let (v, file) = sample("scale", || self.scale(&b.social, r, days));
            let events = check(&v, population, days);
            assert_eq!(events, population * days);
            assert_eq!(file.len(), 96 + events as usize * 100);
            let bytes = file.len();
            let crowd = v.day(7, days).unwrap().queue().1;
            println!(
                "scale width={} n={population} fair={fair} days={days} crowd={crowd} events={events} bytes={bytes}",
                self.width
            );
            files.push(file);
        }
        same(&files[0], &b.month.save());
        same(&files[3], &b.visit.save());
        files
    }
}

fn check(v: &Census, population: u32, days: u32) -> u32 {
    let mut events = 0;
    for id in 0..population {
        for day in 1..=days {
            let record = v.day(id, day).unwrap();
            let [stock, made, eaten] = record.pantry();
            assert_eq!(stock + eaten, 1 + made);
            assert_eq!(record.key(), (id, day));
            events += 1;
        }
    }
    events
}

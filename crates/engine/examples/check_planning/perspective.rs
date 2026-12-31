//! Compare otherwise identical personal observations and route costs.
use super::*;

const GAIN: Perception = Perception {
    id: 77,
    recipient: 7,
    source: Some(0),
    subject: 5,
    signal: Signal::Gain,
    importance: 6000,
    fidelity: 10000,
    at: NOW,
};

const THREAT: Perception = Perception {
    id: 78,
    source: None,
    signal: Signal::Threat,
    importance: 4000,
    ..GAIN
};

const ASK: Intent = Intent::AskForFood { person: 0 };

impl Probe {
    pub(super) fn limits(&self, ctx: MealContext<'_>, people: &[Resident]) {
        let width = self.width;
        let plan = |person: &Resident, context: MealContext<'_>| {
            self.gpu.plan_meal(person, context, width)
        };
        let actor = &people[0];
        let missing = Err(RouteError::Refused(Refusal::Missing));
        assert_eq!(plan(&people[2], ctx), missing);
        assert_eq!(plan(actor, MealContext { place: 77, ..ctx }), missing);
        let invalid = Err(RouteError::Transport(Error::Shape));
        assert_eq!(plan(&founder(7, 0), ctx), invalid);
        assert_eq!(
            plan(actor, MealContext { place: 99, ..ctx }),
            Err(RouteError::UnknownPlace(99))
        );
        let mut broken = ctx.occupation.clone();
        broken.homes[0].count = 4;
        broken.homes[0].portions = 4;
        broken.homes[1].first = 4;
        broken.homes[1].count = 6;
        broken.homes[1].portions = 6;
        assert_eq!(plan(actor, village(&broken)), invalid);
        println!(
            "limits width={width} early=Time repeat=Conflict foreign=Denied missing=actor,route host=3"
        );
    }

    pub(super) fn perspective(&self, ctx: MealContext<'_>, now: &Clock, hungry: &Resident) {
        let neutral = self.advance(&[founder(7, 0)], now, &[GAIN]);
        assert_eq!(self.choose(&neutral[0], ctx).intent(), Intent::WalkHome);
        let people = [founder(7, 2000), founder(8, 2000)];
        let social = self.advance(&people, now, &[GAIN]);
        assert_eq!(social[0].memories(), [GAIN]);
        assert!(social[1].memories().is_empty());
        assert_eq!(self.choose(&social[0], ctx).intent(), ASK);
        assert_eq!(self.choose(&social[1], ctx).intent(), Intent::WalkHome);
        let afraid = self.advance(&people[..1], now, &[GAIN, THREAT]);
        assert_eq!(afraid[0].feeling(Emotion::Fear).unwrap().level, 4500);
        assert_eq!(self.choose(&afraid[0], ctx).intent(), Intent::WalkHome);
        let width = self.width;
        println!(
            "private width={width} neutral=WalkHome social=AskForFood(0) witness=WalkHome fear=4500:WalkHome"
        );
        let far = map(&LONG, false);
        let housing = self.populate(far, 10);
        let long = MealContext {
            map: far,
            occupation: &housing,
            ..ctx
        };
        assert_eq!(self.choose(&neutral[0], long).intent(), ASK);
        let shortage = map(&SHORT, true);
        let scarce = self.populate(shortage, 5);
        let crisis = MealContext {
            map: shortage,
            occupation: &scarce,
            ..ctx
        };
        let search = self.choose(hungry, crisis);
        assert!(!search.has_portion());
        assert_eq!(search.intent(), Intent::SeekFood);
        assert_eq!(self.choose(&neutral[0], crisis).intent(), ASK);
        println!(
            "alternatives width={width} long=1500:AskForFood(0) shortage=SeekFood known=AskForFood(0)"
        );
    }
}

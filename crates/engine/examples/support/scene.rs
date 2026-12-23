use super::*;

pub(crate) fn recipe() -> Setup {
    let mut venue = Venue::new(Place::SocialInterior, Weather::Clear, 1200);
    venue.player = Some(0);
    venue.manual = true;
    let people = [
        Archetype::Protector,
        Archetype::Bohemian,
        Archetype::Merchant,
    ];
    let mut setup = Setup::new([11, 23], venue, people.map(Member::new).into());
    setup.bonds = vec![
        Bond::new(0, 1, Relation::OldFriends),
        Bond::new(1, 2, Relation::Acquaintances),
    ];
    setup
}
pub(crate) fn script() -> [Input; 12] {
    let mut greet = Label::new(Act::Greet, Tone::Warm, Topic::SmallTalk);
    greet.intensity = 5000;
    [
        Input::Wait,
        Input::Wait,
        Input::TakeTurn(0),
        Input::Say(greet),
        Input::Wait,
        Input::Force {
            selector: Selector::Purpose(Purpose::ToneMisread, Some(1)),
            outcome: 1,
        },
        Input::Wait,
        Input::Control {
            character: 0,
            manual: false,
        },
        Input::Wait,
        Input::MostLikely(true),
        Input::Wait,
        Input::Wait,
    ]
}

//! A private request on the third day and a new one in earshot on day fifteen.
use super::*;
use hermeneutic_core::{
    scene::{Tone, dialogue::Hearing},
    staging::{Content, Language, Style, View, Viewer},
    stories::{Opportunity, Reply},
    turns::{Agreement, Intention, Proposal},
};

const MARKET: u32 = 15 * DAY;
const PAIR: [Presence; 2] = [person(7, 1), person(9, 1)];
const CROWD: [Presence; 4] = [PAIR[0], PAIR[1], person(3, 1), person(8, 3)];

pub(super) struct Answer {
    pub act: Act,
    pub price: u32,
    pub tone: u32,
    pub listeners: u32,
}

fn view(viewer: Viewer) -> View {
    View {
        viewer,
        version: 1,
        language: Language::PtBr,
        style: Style::Casual,
        deadline: MARKET + 330,
    }
}

impl Run<'_> {
    fn request(&self, at: u32, due: u32, people: &[Presence]) -> (Conversation, Capture) {
        let mut dialogue = self.scene(at, &[7, 9]);
        let proposal = Proposal {
            account: 7,
            good: 10,
            quantity: 1,
            amount: 5,
            due,
        };
        let mut wills = [7, 9].map(Will::idle);
        wills[0].intent = Intention::Request {
            creditor: 9,
            proposal,
        };
        wills[0].urgency = 7200;
        let input = self.input(at, people, &wills);
        let request = Capture::advance(self.gpu, &mut dialogue, input, self.width).unwrap();
        assert_eq!(request.turn().act, Act::Request);
        (dialogue, request)
    }

    pub(super) fn agreement(&self, archive: &mut Vec<u8>) -> Agreement {
        let (mut dialogue, request) = self.request(SALE + 90, DUE, &PAIR);
        let mut wills = [7, 9].map(Will::idle);
        wills[1].resources = 10;
        let reply = dialogue
            .advance(self.gpu, room(&PAIR), &wills, self.width)
            .unwrap();
        proof::talk(archive, request.turn(), &PAIR);
        proof::talk(archive, &reply, &PAIR);
        record(archive, &dialogue.save());
        let pact = reply.agreement().unwrap();
        assert_eq!(pact.origin(), request.turn().id);
        assert_eq!(pact.at(), SALE + 92);
        pact
    }

    fn project(&self, capture: &Capture, viewer: Viewer) -> Option<Content> {
        let packet = capture
            .project(self.gpu, view(viewer), self.width)
            .unwrap()?;
        assert_eq!(packet.key().fact, capture.turn().id);
        assert_eq!(packet.key().scope.branch, self.branch);
        Some(packet.content())
    }

    fn present(&self, capture: &Capture) -> Answer {
        let Some(Content::Line(line)) = self.project(capture, Viewer::Presenter) else {
            panic!("missing original line")
        };
        let heard = [7, 3].map(|id| self.project(capture, Viewer::Witness(id)).unwrap());
        let speech = line.speech;
        let direct = Content::Heard(Hearing::Direct {
            tick: speech.tick,
            fact: speech.fact,
            tone: Some(Tone::Neutral),
        });
        assert_eq!(heard, [direct, direct]);
        assert_eq!(self.project(capture, Viewer::Witness(8)), None);
        assert_eq!((line.speaker, line.target), (9, Some(7)));
        assert_eq!(speech.tone, Tone::Neutral);
        let values = line.values.unwrap();
        assert_eq!((values.amount, values.quantity, values.version), (5, 1, 1));
        assert_eq!(values.due, 16 * DAY);
        Answer {
            act: speech.act,
            price: values.amount,
            tone: speech.tone as u32,
            listeners: u32::try_from(heard.len()).unwrap(),
        }
    }

    pub(super) fn negotiate(&self, news: &Rumors, cash: u32, archive: &mut Vec<u8>) -> Answer {
        let (mut dialogue, request) = self.request(MARKET + 320, 16 * DAY, &CROWD);
        let mut wills = [7, 9].map(Will::idle);
        wills[1].resources = cash;
        let opportunity = Opportunity {
            request: &request,
            news,
            input: self.input(MARKET + 322, &CROWD, &wills),
            slot: 1,
        };
        let reply = Reply::answer(self.gpu, &mut dialogue, opportunity, self.width).unwrap();
        let turn = reply.turn();
        assert_eq!(turn.in_reply_to, Some(request.turn().id));
        assert_eq!(turn.at, MARKET + 322);
        assert!(matches!(turn.act, Act::Refuse | Act::Ask));
        assert_eq!(turn.agreement(), None);
        proof::talk(archive, request.turn(), &CROWD);
        proof::talk(archive, turn, &CROWD);
        assert_eq!(turn.witness(3).unwrap().terms, None);
        assert_eq!(turn.witness(7).unwrap().terms, turn.terms);
        let answer = self.present(reply.capture());
        record(archive, &dialogue.save());
        fields(
            archive,
            &[
                turn.at,
                answer.act as u32,
                answer.price,
                answer.tone,
                answer.listeners,
            ],
        );
        answer
    }
}

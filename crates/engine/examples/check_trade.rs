//! The device sells the last portion to one resident, then consumes and settles separately.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    clock::Clock,
    planning::{Intent, MealContext, MealPlan},
    production::{Worker, Workshop},
    resident::{Activity, Need, Resident},
    trade::{Meal, Order, Terms, Trade, TradeError},
    world_map::Occupation,
};

#[path = "check_trade/batch.rs"]
mod batch;
#[path = "check_trade/village.rs"]
mod village;

const NOW: u64 = 21600;
const DUE: u64 = NOW + 121;

fn need(points: u32, remainder: u32) -> Need {
    Need { points, remainder }
}

struct Market {
    village: Occupation,
    shop: Workshop,
    buyer: Worker,
    clock: Clock,
    people: [Resident; 2],
    plans: [MealPlan; 2],
}

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Probe<'_> {
    fn cash(&self, shop: Workshop, order: Order<'_>) -> Trade {
        let bought = self.gpu.buy(shop, order, self.width).unwrap();
        assert_eq!((bought.buyer.cash, bought.workshop.cash), (240, 270));
        assert_eq!(
            (bought.workshop.revision, bought.workshop.food.portions),
            (5, 0)
        );
        assert_eq!(
            (
                bought.sale.owner(),
                bought.sale.event(),
                bought.sale.price()
            ),
            (7, 12, 10)
        );
        assert_eq!((bought.sale.debt(), bought.sale.paid_at()), (0, Some(NOW)));
        assert_eq!((bought.sale.consumed_at(), bought.sale.due()), (None, None));
        assert_eq!(
            self.gpu.buy(bought.workshop, order, self.width),
            Err(TradeError::Refused(Refusal::Conflict))
        );
        let empty = Workshop {
            food: bought.workshop.food,
            ..shop
        };
        assert_eq!(
            self.gpu.buy(empty, order, self.width),
            Err(TradeError::Refused(Refusal::Missing))
        );
        println!(
            "cash width={} price=10 buyer=240 shop=270 stock=0 held=1 debt=0 stale=Conflict empty=Missing",
            self.width
        );
        bought
    }

    fn credit(&self, shop: Workshop, order: Order<'_>) -> Trade {
        let bid = Order {
            price: 300,
            ..order
        };
        let expired = Order {
            terms: Terms::Credit { due: NOW },
            ..bid
        };
        let buy = |order| self.gpu.buy(shop, order, self.width);
        assert_eq!(buy(bid), Err(TradeError::Refused(Refusal::Funds)));
        assert_eq!(buy(expired), Err(TradeError::Refused(Refusal::Time)));
        let credit = buy(Order {
            terms: Terms::Credit { due: DUE },
            ..bid
        })
        .unwrap();
        assert_eq!(
            (credit.buyer, credit.workshop.cash),
            (order.buyer, shop.cash)
        );
        assert_eq!(
            (credit.sale.bought_at(), credit.sale.due()),
            (NOW, Some(DUE))
        );
        assert_eq!((credit.sale.debt(), credit.sale.paid_at()), (300, None));
        assert_eq!(
            (credit.workshop.food.portions, credit.sale.consumed_at()),
            (0, None)
        );
        println!(
            "credit width={} cash=Funds expired=Time buyer=250 shop=260 stock=0 due=21721 debt=300 paid=0",
            self.width
        );
        credit
    }

    fn eat(&self, trade: Trade, clock: &Clock, m: &Market) -> (Clock, [Resident; 2], Meal) {
        let eat = |sale, person: &Resident| self.gpu.consume(&sale, person, self.width);
        assert_eq!(
            eat(trade.sale, &m.people[1]),
            Err(TradeError::Refused(Refusal::Denied))
        );
        let cut = self.advance(clock, NOW + 1);
        let [buyer, other] = self.update(&m.people, &cut, Activity::Meal);
        assert_eq!(buyer.body().hunger, need(1500, 250));
        let meal = eat(trade.sale, &buyer).unwrap();
        assert_eq!(meal.resident.body().hunger, need(300, 250));
        assert_eq!(other.body().hunger, need(1500, 250));
        assert_eq!(
            (meal.sale.consumed_at(), meal.sale.debt()),
            (Some(cut.now), 300)
        );
        assert_eq!(
            eat(meal.sale, &meal.resident),
            Err(TradeError::Refused(Refusal::Duplicate))
        );
        let people = [meal.resident.clone(), other];
        let plans = self.plans(&people, &m.village);
        assert_eq!(
            plans.each_ref().map(|p| p.intent()),
            [Intent::Wait, Intent::SeekFood]
        );
        println!(
            "eat width={} before=1500+250/3600 buyer=300+250/3600 other=1500+250/3600 plans=Wait,SeekFood wrong=Denied replay=Duplicate",
            self.width
        );
        (cut, people, meal)
    }

    fn pay(&self, clock: Clock, people: &[Resident; 2], debt: Trade) -> Trade {
        let pay = |debt: &Trade, now| self.gpu.repay(debt, now, self.width);
        assert_eq!(
            pay(&debt, clock.now),
            Err(TradeError::Refused(Refusal::Funds))
        );
        let (now, funded) = self.earn(clock, people, debt);
        let paid = pay(&funded, now.now).unwrap();
        assert_eq!((paid.workshop.cash, paid.buyer.cash), (320, 190));
        assert_eq!(
            (paid.workshop.revision, paid.workshop.food.portions),
            (7, 1)
        );
        assert_eq!(
            (paid.sale.paid_at(), paid.sale.due()),
            (Some(DUE + 9), Some(DUE))
        );
        assert_eq!(
            (paid.sale.debt(), paid.sale.consumed_at()),
            (0, Some(NOW + 1))
        );
        assert_eq!(
            pay(&paid, now.now),
            Err(TradeError::Refused(Refusal::Duplicate))
        );
        println!(
            "repay width={} first=Funds wage=240 stock=1 buyer=190 shop=320 paid=300 at=21730 late=9 debt=0 replay=Duplicate",
            self.width
        );
        paid
    }

    fn check(&self) -> (Trade, Meal, Trade) {
        let m = self.open();
        let (clock, [won, lost]) = self.contest(&m.clock);
        let order = Order {
            revision: m.shop.revision,
            buyer: m.buyer,
            plan: &m.plans[0],
            bid: won,
            price: 10,
            terms: Terms::Cash,
        };
        let other = Order {
            buyer: Worker { id: 8, cash: 250 },
            plan: &m.plans[1],
            bid: lost,
            ..order
        };
        let buy = |order| self.gpu.buy(m.shop, order, self.width);
        assert_eq!(buy(other), Err(TradeError::Refused(Refusal::Denied)));
        let mut wrong = order;
        wrong.bid.event.resource = 0;
        assert_eq!(buy(wrong), Err(TradeError::Transport(Error::Shape)));
        println!(
            "contest width={} produced=1 wage=240 bids=2 winner=7 lost=8 denied=Denied permuted=true cursor=3",
            self.width
        );
        let cash = self.cash(m.shop, order);
        let credit = self.credit(m.shop, order);
        assert_eq!(m.people[0].body().hunger, need(1500, 0));
        let (cut, people, meal) = self.eat(credit, &clock, &m);
        let debt = Trade {
            sale: meal.sale,
            ..credit
        };
        let paid = self.pay(cut, &people, debt);
        batch::check(self.gpu, self.width);
        (cash, meal, paid)
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let result = Probe { gpu: &gpu, width }.check();
        assert_eq!(reference.get_or_insert(result.clone()), &result);
    }
}

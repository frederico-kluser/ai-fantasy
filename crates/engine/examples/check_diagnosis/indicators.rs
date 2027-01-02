//! Private measurements on GPU-issued receipts, outside the simulation.
use super::{Day, Issue};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Report {
    periods: Vec<String>,
    incidents: Vec<String>,
}

fn total(day: &Day, get: impl Fn(&super::Receipt) -> u32) -> u64 {
    day.receipts.iter().map(get).map(u64::from).sum()
}

pub(super) fn reconcile(day: &Day, stock: u64) -> u64 {
    day.audit().unwrap();
    let n = day.start / 86400 + 1;
    let cash = total(day, |r| r.cash);
    let food = total(day, |r| r.book.food);
    let consumed = total(day, |r| r.meals.count_ones());
    let lost = total(day, |r| r.lost);
    assert_eq!(day.receipts.len(), 100);
    assert_eq!(total(day, |r| r.quote.produced), 48);
    assert_eq!(day.after.inputs, 4096 - n * 48);
    assert_eq!(cash, u64::from(6039 + n * 2880));
    assert_eq!(cash + u64::from(day.after.cash), 1_006_039);
    assert_eq!(consumed + lost + food, stock + 48);
    assert!(day.receipts.iter().all(|r| r.book.custody.is_none()));
    food
}

fn period(width: u32, seed: u64, day: &Day) -> String {
    let n = day.start / 86400 + 1;
    let people = day.receipts.len();
    let hungry = day
        .receipts
        .iter()
        .filter(|r| r.hunger.points >= 1000)
        .count();
    let ids = day
        .work
        .iter()
        .filter_map(|w| w.production.map(|p| p.worker.id));
    let shifts = ids.clone().count();
    assert_eq!(shifts, 3);
    let employed = ids.collect::<BTreeSet<_>>().len();
    let cash = total(day, |r| r.cash);
    let max = day.receipts.iter().map(|r| r.cash).max().unwrap();
    let food = total(day, |r| r.book.food);
    let inputs = day.after.inputs;
    let bills = day.receipts.iter().filter_map(|r| r.book.debt);
    let debt: u32 = bills.clone().map(|d| d.amount).sum();
    let late: u32 = bills.filter(|d| d.day < day.start).map(|d| d.amount).sum();
    let meals = total(day, |r| r.meals.count_ones());
    let lost = total(day, |r| r.lost);
    let produced = total(day, |r| r.quote.produced);
    let sales = day.receipts.iter().filter(|r| r.delivered).count();
    format!(
        "indicator,{width},{seed},{n},{people},{hungry},{employed},{shifts},{cash},{max},{food},{inputs},{debt},{late},{meals},{lost},{produced},{sales}"
    )
}

impl Report {
    pub(super) fn read(&mut self, width: u32, seed: u64, days: &[Day], issue: Issue) {
        let Issue::Payment {
            buyer,
            seller,
            cash_before,
            cash_after,
            expected,
            observed,
        } = issue
        else {
            panic!("unrecognized payment");
        };
        self.periods
            .extend(days.iter().map(|d| period(width, seed, d)));
        self.incidents.push(format!("incident,{width},{seed},16,{buyer},{seller},{cash_before},{cash_after},{expected},{observed}"));
    }

    pub(super) fn print(self) {
        println!(
            "indicator,largura,semente,dia,moradores,fome,ocupados,turnos,caixa,maior_caixa,estoque,insumos,divida,vencido,refeicoes,perdas,producao,compras"
        );
        for line in self.periods {
            println!("{line}");
        }
        println!(
            "incident,largura,semente,dia,comprador,vendedor,caixa_antes,caixa_depois,pagamento,copia"
        );
        for line in self.incidents {
            println!("{line}");
        }
    }
}

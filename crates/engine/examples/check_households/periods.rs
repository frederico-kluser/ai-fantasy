//! Optional deterministic per-home output. No paths or resident identifiers.
use std::ffi::OsString;

pub const HEADER: &str = "largura,politica,dia,lar,moradores,lances,minimo,maximo,recusas,refeicoes,estoque,vencido,sem_refeicao,com_fome,producao,salarios,caixa,divida,parcelas,perdas,compras";

pub fn requested(args: impl IntoIterator<Item = OsString>) -> Option<bool> {
    let mut args = args.into_iter();
    match args.next() {
        None => Some(false),
        Some(flag) if flag == "--periods" && args.next().is_none() => Some(true),
        _ => None,
    }
}

#[derive(Eq, PartialEq)]
pub struct Period {
    pub home: u32,
    pub start: u32,
    pub people: u32,
    pub bids: u32,
    pub low: Option<u32>,
    pub high: Option<u32>,
    pub refused: u32,
    pub meals: u32,
    pub stock: u32,
    pub delinquent: u32,
    pub foodless: u32,
    pub deficit: u32,
    pub produced: u32,
    pub wages: u32,
    pub coin: u64,
    pub debt: u32,
    pub paid: u32,
    pub lost: u32,
    pub purchases: u32,
}

impl Period {
    pub fn row(&self, width: u32, learned: bool) -> String {
        let policy = if learned { "aprendido" } else { "fixo" };
        let day = self.start / 86400 + 1;
        let minimum = self.low.map(|n| n.to_string()).unwrap_or_default();
        let maximum = self.high.map(|n| n.to_string()).unwrap_or_default();
        format!(
            "{width},{policy},{day},{},{},{},{minimum},{maximum},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.home,
            self.people,
            self.bids,
            self.refused,
            self.meals,
            self.stock,
            self.delinquent,
            self.foodless,
            self.deficit,
            self.produced,
            self.wages,
            self.coin,
            self.debt,
            self.paid,
            self.lost,
            self.purchases
        )
    }
}

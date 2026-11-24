// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use crate::event::Event;
use crate::execution::common::CommonMatcher;
use crate::execution::matcher::{ExecutionMatcher, MatchContext};
use crate::model::Order;

pub struct CryptoMatcher;

impl ExecutionMatcher for CryptoMatcher {
    fn match_order(&self, order: &mut Order, ctx: &MatchContext) -> Option<Event> {
        CommonMatcher::match_order(order, ctx, false)
    }
}

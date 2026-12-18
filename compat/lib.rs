//! Local Rust preview only. Native Rattle enters through src/lib.rt and checks src/fx.rt.
#[path = "../src/rates.rt"]
mod rates;

pub use rates::{CrossQuote, Error, MarginSpec, MarkupReport, SCALE, cross_convert, decompose_markup, pip_and_margin};

mod fx {
    pub fn abs_spread(mid: u64, quoted: u64) -> u64 {
        if mid <= quoted { quoted - mid } else { mid - quoted }
    }

    pub fn margin_required(notional: u64, leverage: u64) -> u64 {
        ((notional as u128 + leverage as u128 - 1) / leverage as u128) as u64
    }
}

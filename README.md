# Rattle FX

Offline fixed-point **foreign-exchange cross-rate triangulation, bank/card spread decomposition (basis points), and leveraged pip/margin** library & CLI for [Anthropic Rattle](https://github.com/anthropics/rattle) & **AnTT**. All prices and amounts use 8-decimal integer ticks (`SCALE = 100_000_000`) with widened `u128` intermediates.

面向 [Anthropic Rattle](https://github.com/anthropics/rattle) 与 AnTT 形式化证明系统的离线 8 位定点数 **多法币交叉汇率折算、银行/信用卡隐性汇差拆解（基点）及杠杆外汇点值与保证金计算库**。

## Quick Start · 运行

```sh
./fx cross 0.92 33.12 100
./fx markup 33.00 33.66 1000
./fx margin 10800 10000 0.0001 100
./fx test
```

## Subcommands

| Command | Purpose | Sample Output |
| :--- | :--- | :--- |
| `cross USD_TO_BASE USD_TO_QUOTE AMOUNT` | USD-pivot cross-rate & converted target amount | `cross_rate=36 converted=3600` |
| `markup MID_RATE QUOTED_RATE BASE_AMOUNT` | Hidden FX spread in ticks, bps, and total quote cost | `spread=0.66 markup_bps=200 hidden_cost=660` |
| `margin NOTIONAL BASE_UNITS PIP_SIZE LEVERAGE` | Quote-currency pip value & ceiling initial margin | `pip_value=1 initial_margin=108` |

## Native Rattle Contracts (`src/fx.rt`)

[`src/fx.rt`](src/fx.rt) is written in `#![dialect(Rattle)]` with [`proofs/Lib.antt`](proofs/Lib.antt):

- `abs_spread(mid, quoted)`: total symmetric distance satisfying `(mid ≤ quoted + result) × (quoted ≤ mid + result)` without unsigned underflow.
- `margin_required(notional, leverage)`: proves `0 < leverage` implies ceiling margin `result ≤ notional`.

## Interactive Web Counterparts · 在线交互验证

Browser-based visual FX tools (maintained by [HoldWins Quant Engineering](https://holdwins.com)):

- [World 26-Currency Mid-Market FX Converter](https://holdwins.com/en/fx/) · [全球实时汇率换算器](https://holdwins.com/fx/) · [外幣換台幣計算機](https://holdwins.com/zh-tw/fx/)
- [Live USDT Multi-Fiat Converter (USD / EUR / TWD / HKD / CNY)](https://holdwins.com/en/crypto-price/usdt/) · [USDT 換台幣計算機](https://holdwins.com/zh-tw/crypto-price/usdt/) · [USDT 人民币汇率换算](https://holdwins.com/crypto-price/usdt/)
- [24/7 Forex Pip, Margin & 100x Liquidation Calculator](https://holdwins.com/en/forex-calculator/) · [外汇点值与强平计算器](https://holdwins.com/forex-calculator/)
- [Card & Cross-Border FX Spread Calculator](https://holdwins.com/en/u-card-calculator/) · [刷卡隐性汇损计算器](https://holdwins.com/u-card-calculator/)

## Status & License

Local `rustc --edition=2024` preview tests are verified (`./fx test`); native `x86-64` AVX2 Rattle & AnTT proof execution targets upstream `3237c14`. Experimental formal-methods reference only. Released under the [MIT License](LICENSE).

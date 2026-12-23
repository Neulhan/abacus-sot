---
title: "지도"
kind: "map"
---

# 지도

비교 항목 = `compare/cases/<접두어>-*` (접두어 `accounts` `balance` `found` `register` 각 40개).

| 원본 모듈 (`src/`) | 옮길 Rust 파일 | 확인할 비교 항목 | 카드 |
|---|---|---|---|
| `main.cc` `global.cc` `option.cc` `session.cc` (옵션·환경·`-f`·종료 코드) | `rust/src/cli.rs` `rust/src/main.rs` | `found-file_eq` `found-argsonly_eval` `found-noargs` `found-version` | D01 D02 D03 D08 O1 |
| `textual*.cc` `pool.cc` (파서·지시어·`P`) | `rust/src/journal.rs` | `found-err_*` `found-errcmd_*` `found-pedantic` `found-include` `found-dup` | D02 D07 |
| `amount.cc` `value.cc` `commodity.cc` `balance.cc` | `rust/src/amount.rs` | `found-eval*` `balance-*` | D13 O2 |
| `expr.cc` `op.cc` `query.cc` `mask.cc` | `rust/src/expr.rs` | `found-eval*` `accounts-pat_*` `balance-badexpr` | D04 D05 D06 |
| `times.cc` | `rust/src/times.rs` | `found-now_date` `found-tz_*` | D09 O3 |
| `report.cc` `filters.cc` `chain.cc` `format.cc` `output.cc` | `rust/src/report.rs` | `balance-*` `register-*` | D10 D11 D12 O2 O3 |
| `accounts` 명령 (`report.cc`) | `rust/src/cmd_accounts.rs` | `accounts-*` | D05 D08 |

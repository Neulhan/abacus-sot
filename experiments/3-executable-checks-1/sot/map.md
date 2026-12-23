---
title: "지도: 원본 모듈, Rust 파일, 검사"
type: "map"
evidence: "src/ 파일 이름과 sot/checks/ 의 각 검사를 원본으로 돌린 결과"
---

# 지도

| 원본 모듈 (`src/`) | 옮길 Rust 파일 (`rust/src/`) | 확인할 검사 (`sot/checks/`) |
|---|---|---|
| `main.cc`, `global.cc`, `option.cc`, `report.cc` | `main.rs`, `cli.rs`, `options.rs` | `global-option-unknown-and-missing-arg`, `parse-multiple-file-options-and-stdin`, `parse-args-only-ignores-init-and-env`, `register-pipe-stdin-and-unknown-account-pattern` |
| `textual*.cc`, `parser.cc`, `journal.cc`, `session.cc` | `parser.rs`, `journal.rs` | `parse-state-code-note-aux-date`, `parse-directive-account-alias-payee`, `parse-directive-define-and-apply`, `parse-directive-year-and-short-dates`, `parse-include-relative-and-missing`, `parse-error-multiple-reports-exit-count`, `parse-error-unbalanced-and-null-amount`, `parse-error-eof-without-newline-and-blank-input`, `parse-crlf-and-tab-separators` |
| `amount.cc`, `value.cc`, `commodity.cc`, `annotate.cc`, `pool.cc`, `history.cc` | `amount.rs`, `value.rs`, `commodity.rs`, `prices.rs` | `amount-commodity-symbol-position-and-thousands`, `amount-display-precision-follows-max-seen`, `amount-half-cent-rounding-boundaries`, `amount-large-precision-no-float-loss`, `amount-price-at-and-double-at`, `amount-price-directive-latest-before-and-same-day`, `amount-default-commodity-and-bare-numbers`, `amount-commodity-directive-format-and-nomarket`, `balance-lots-annotations-price-date-note` |
| `expr.cc`, `op.cc`, `token.cc`, `scope.cc`, `query.cc`, `predicate.h`, `mask.cc` | `expr.rs`, `query.rs` | `eval-right-operand-evaluated-first`, `eval-precedence-and-unary`, `eval-syntax-errors`, `eval-amount-commodity-arithmetic`, `eval-string-and-date-literals`, `accounts-pattern-combinations-and-negation`, `balance-payee-and-meta-queries` |
| `times.cc`, `strptime.cc` | `times.rs` | `eval-date-today-with-now`, `time-zone-affects-today-and-this-month`, `period-expression-forms-in-register`, `period-begin-end-end-exclusive`, `period-grouping-all-interval-options`, `period-grouping-balance-collapse-subtotals`, `register-date-format-and-aux-dates` |
| `report.cc`, `output.cc` (`accounts`) | `cmd_accounts.rs` | `accounts-pattern-combinations-and-negation`, `accounts-option-combinations-depth-tree-flat`, `accounts-unicode-and-long-names` |
| `balance.cc`, `chain.cc`, `filters.cc` (`balance`) | `cmd_balance.rs`, `filters.rs` | `balance-option-stack-flat-depth-sort-total`, `balance-tree-indent-and-parent-omission`, `balance-multi-commodity-lines-and-total-separator`, `balance-converted-chain-prices-and-missing`, `balance-zero-balance-hidden-and-displayed`, `balance-virtual-accounts-real-and-bracket`, `balance-assertions-pass-fail-and-multiple`, `balance-date-filters-and-related`, `balance-format-option-directives`, `balance-budget-and-forecast-periodic` |
| `output.cc`, `format.cc`, `filters.cc` (`register`) | `cmd_register.rs`, `format.rs` | `register-columns-width-boundaries`, `register-running-total-multi-commodity-and-zero`, `register-period-average-and-subtotal-options`, `register-sort-and-head-tail-limits`, `register-format-directives-and-escapes`, `register-related-and-display-filters`, `register-converted-values-per-posting-and-total`, `register-mixed-options-grand-combination`, `register-same-day-ordering-and-file-order` |

---
id: map
type: map
title: 원본 모듈 ↔ Rust 파일 ↔ 비교 항목
note: "Rust 파일 이름은 제안이다(rust/src/ 아래). 비교 항목: S = compare/cases 접두(각 40개), C = sot/cases 이름. 범위 밖: src/py*, src/gpgme.*"
---

| 영역 | 원본 (`src/`) | Rust 파일 | 결정 | 비교 항목 |
|---|---|---|---|---|
| 진입·모드(REPL, 오류 종료 코드) | main.cc, global.cc | main.rs, global.rs | D01 D02 D03 | S found-*; C repl-session, nojournal-*, errcount-three |
| 옵션·환경 변수·초기화 파일 | option.cc, session.cc, global.cc(416-) | option.rs, env.rs | D04 D14 | C env-*, python-*, bogus-option, init-file-missing |
| 장부 파서(거래·지시어) | textual*.cc, parser.cc, token.cc, timelog.cc | parse/*.rs | D03 D07 D13 O03 | S found-*; C unbalanced-message, assert-message, directives-mix, auxdate-* |
| 금액·상품·풀·가격 | amount.cc, commodity.cc, annotate.cc, pool.cc, history.cc, balance.cc | amount.rs, commodity.rs, pool.rs | D07 D08 D09 O04 | S balance-*; C bal-value-latest-price, bal-x-eur, usd-suffix, cmd-prices, cmd-pricedb, cmd-pricemap |
| 값·식 | value.cc, expr.cc, op.cc, scope.cc, lookup.cc, compare.cc | value.rs, expr.rs | D05 D12 | S found-eval*; C eval-*, precmd-no-journal-read |
| 질의어·마스크 | query.cc, mask.cc, predicate.h | query.rs | D06 | C query-* |
| 날짜·기간 | times.cc, strptime.cc | times.rs | D12 | C reg-monthly, reg-weekly, reg-yearly, reg-now-month, cmd-period |
| 필터 체인 | filters.cc, chain.cc, iterators.cc, post.cc, xact.cc, item.cc, account.cc, journal.cc | filters.rs, chain.rs | D10 D12 | C bal-*, reg-* |
| 서식 | format.cc, output.cc, pstream.h, wcwidth.cc | format.rs | D08 D11 D13 | S register-*; C reg-abbrev-columns, reg-format-*, format-badfmt |
| `accounts` `payees` `commodities` `tags` `stats` | report.cc(accounts_report), stats.cc | cmd/list.rs | D10 | S accounts-*; C cmd-payees, cmd-commodities, cmd-tags, cmd-stats-now |
| `balance` `cleared` `budget` | report.cc, balance.cc | cmd/balance.rs | D08 D09 D10 | S balance-*; C bal-*, bal-cleared |
| `register` | report.cc | cmd/register.rs | D11 D12 | S register-*; C reg-* |
| `print` `equity` `csv` `xml` `emacs/lisp` | print.cc, csv.cc, ptree.cc, emacs.cc | cmd/print.rs … | D08 D10 O02 O03 | C cmd-print*, cmd-equity, cmd-csv |
| `xact` `draft` `convert` | draft.cc, convert.cc | cmd/draft.rs | O03 | C cmd-xact, cmd-draft |
| `select` | select.cc | cmd/select.rs | O03 | C cmd-select |
| 진단 전위 명령 | precmd.cc | cmd/precmd.rs | D02 O02 | C cmd-format-precmd, cmd-period, cmd-echo |
| `generate` | generate.cc | cmd/generate.rs | O01 | C cmd-generate-seed |
| `reload` `source` `script` `pricemap` | report.cc, main.cc | cmd/misc.rs | O03 O05 | C cmd-pricemap |

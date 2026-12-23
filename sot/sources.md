---
id: "M-sources"
종류: "자료"
상태: "확정"
title: "근거 위치: 원본 모듈 ↔ Rust 파일 ↔ 비교 항목"
applies_to: ["common"]
checks: []
근거:
  - "src/ 아래 각 파일, doc/abacus3.texi, doc/abacus.1, doc/GLOSSARY.md, doc/grammar.y, compare/run.sh, compare/cases/, compare/baseline-RESULT.md"
기댄 것: []
---

문서: `doc/abacus3.texi`, `doc/abacus.1`, `doc/GLOSSARY.md`, `doc/grammar.y`. 비교 실행: `compare/run.sh`. 비교 항목: `compare/cases/`(S) 와 `sot/cases/`(C). 범위 밖: `src/py*`, `src/gpgme.*`.
Rust 파일 이름은 제안이다 (`rust/src/` 아래). S = compare/cases 접두, C = sot/cases 이름.

| 영역 | 원본 (`src/`) | Rust 파일 | 스펙·결정·사실 | 비교 항목 |
|---|---|---|---|---|
| 진입·모드(REPL, 오류 종료 코드) | main.cc, global.cc | main.rs, global.rs | spec/cli.md, facts/error-count-exit.md | S found-*; C repl-session, nojournal-*, errcount-three |
| 옵션·환경 변수·초기화 파일 | option.cc, session.cc, global.cc(416-) | option.rs, env.rs | spec/cli.md, decisions/D01, D05 | C env-*, python-*, bogus-option, init-file-missing |
| 장부 파서(거래·지시어) | textual*.cc, parser.cc, token.cc, timelog.cc | parse/*.rs | facts/error-*.md, facts/journal-syntax.md, decisions/D06-D08, questions/O03 | S found-*; C unbalanced-message, assert-message, directives-mix, auxdate-* |
| 금액·상품·풀·가격 | amount.cc, commodity.cc, annotate.cc, pool.cc, history.cc, balance.cc | amount.rs, commodity.rs, pool.rs | facts/precision.md, spec/prices.md, questions/O04 | S balance-*; C bal-value-latest-price, bal-x-eur, usd-suffix, cmd-prices, cmd-pricedb, cmd-pricemap |
| 값·식 | value.cc, expr.cc, op.cc, scope.cc, lookup.cc, compare.cc | value.rs, expr.rs | spec/eval.md, decisions/D09 | S found-eval*; C eval-*, precmd-no-journal-read |
| 질의어·마스크 | query.cc, mask.cc, predicate.h | query.rs | facts/query-dollar.md | C query-* |
| 날짜·기간 | times.cc, strptime.cc | times.rs | spec/register.md | C reg-monthly, reg-weekly, reg-yearly, reg-now-month, cmd-period |
| 필터 체인 | filters.cc, chain.cc, iterators.cc, post.cc, xact.cc, item.cc, account.cc, journal.cc | filters.rs, chain.rs | facts/zero-hidden.md, spec/register.md | C bal-*, reg-* |
| 서식 | format.cc, output.cc, pstream.h, wcwidth.cc | format.rs | spec/register.md, facts/error-context.md | S register-*; C reg-abbrev-columns, reg-format-*, format-badfmt |
| `accounts` `payees` `commodities` `tags` `stats` | report.cc(accounts_report), stats.cc | cmd/list.rs | spec/accounts.md, spec/stats.md | S accounts-*; C cmd-payees, cmd-commodities, cmd-tags, cmd-stats-now |
| `balance` `cleared` `budget` | report.cc, balance.cc | cmd/balance.rs | spec/balance.md | S balance-*; C bal-*, bal-cleared |
| `register` | report.cc | cmd/register.rs | spec/register.md | S register-*; C reg-* |
| `print` `equity` `csv` `xml` `emacs/lisp` | print.cc, csv.cc, ptree.cc, emacs.cc | cmd/print.rs … | spec/print.md, spec/equity.md, questions/O02, O03 | C cmd-print*, cmd-equity, cmd-csv |
| `xact` `draft` `convert` | draft.cc, convert.cc | cmd/draft.rs | spec/xact.md, spec/convert.md | C cmd-xact, cmd-draft |
| `select` | select.cc | cmd/select.rs | spec/select.md | C cmd-select |
| 진단 전위 명령 | precmd.cc | cmd/precmd.rs | questions/O02, spec/cli.md | C cmd-format-precmd, cmd-period, cmd-echo |
| `generate` | generate.cc | cmd/generate.rs | spec/generate.md | C cmd-generate-seed |
| `reload` `source` `script` `pricemap` | report.cc, main.cc | cmd/misc.rs | questions/O05, spec/prices.md | C cmd-pricemap |

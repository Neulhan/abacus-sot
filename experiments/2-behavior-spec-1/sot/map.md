---
title: "지도: 원본 모듈, Rust 파일, 명세, 비교 항목"
kind: "map"
---

# 지도

`compare/cases/` 의 항목 이름 묶음(접두어)만 연결했다. 항목 안의 내용은 읽지 않았다. 항목 이름은 번호나 짧은 이름이라 어떤 조항을 확인하는지는 이름에서 추정한 것이다(추정은 "추정" 표시).

| 원본 모듈(`src/`) | 옮길 Rust 파일 | 명세 | 확인할 비교 항목 |
|---|---|---|---|
| `main.cc`, `global.cc`, `option.cc`, `session.cc`(옵션·환경·초기화·모드) | `main.rs`, `cli.rs` | `spec-cli.md` | `found-noargs`, `found-version`, `found-argsonly_eval`, `found-file_eq`, `found-stdin_meta`, `accounts-file_eq`, `accounts-stdin_*`, `balance-argsonly`, `register-argsonly`, `balance-badopt`, `balance-stdin_x`, `register-stdin`, `found-pedantic`(추정) |
| `textual.cc`, `textual_xacts.cc`, `textual_directives.cc`, `journal.cc`, `xact.cc`, `post.cc`, `account.cc`, `item.cc`(장부 파서·거래 균형) | `journal.rs`, `parser.rs` | `spec-journal.md` | `found-comments_only`, `found-empty_file`, `found-no_trailing_nl`, `found-include`, `found-dup`, `found-check`, `found-err_*`, `found-errcmd_*`, `balance-assert`, `accounts-empty_*`, `accounts-plain_state`, `accounts-flat_virt`, `balance-flat_virt`, `found-commod_virt`(추정) |
| `amount.cc`, `commodity.cc`, `pool.cc`, `history.cc`, `annotate.cc`, `balance.cc`(값 형식 `balance_t`), `value.cc`(금액 값) | `amount.rs`, `commodity.rs`, `price.rs` | `spec-amount.md` | `found-commod_auto`, `found-commod_direct`, `found-commod_eur`, `found-commod_multi`, `balance-multi_*`, `register-multi_*`, `register-plain_eur`, `accounts-plain_eur`, `accounts-plain_lots`(추정), `balance-flat_lots`(추정) |
| `expr.cc`, `op.cc`, `token.cc`, `parser.cc`, `scope.cc`, `value.cc`(식 값) | `expr.rs`, `value.rs` | `spec-expr.md` | `found-eval00` … `found-eval23` |
| `times.cc`(날짜·기간), `report.cc`(`--now`·`--period` 해석) | `times.rs` | `spec-time.md` | `found-now_date`, `found-tz_now1`, `found-tz_period`, `found-tz_today0`, `found-tz_today1`, `found-tz_today4`, `found-tz_today5`, `accounts-tz_now` |
| `report.cc`(`accounts` 명령), `output.cc`(`report_accounts`), `query.cc`, `mask.cc`(질의 문법) | `cmd_accounts.rs`, `query.rs` | `spec-accounts.md` | `accounts-*`(40개), `found-payees_*`(범위 밖 명령이라 추정) |
| `balance.cc` 가 아닌 `output.cc`(`format_accounts`), `report.cc`(`balance_format_`), `filters.cc`(합산·깊이·정렬), `format.cc`(서식) | `cmd_balance.rs`, `filters.rs`, `format.rs` | `spec-balance.md` | `balance-*`(40개) |
| `output.cc`(`format_posts`), `filters.cc`(구간·정렬·누계), `format.cc`(열 너비·약어), `report.cc`(`normalize_options`) | `cmd_register.rs`, `filters.rs`, `format.rs` | `spec-register.md` | `register-*`(40개), `accounts-columns`, `balance-columns` |

---
id: O03
type: open
status: open
title: 아직 이상한 동작을 찾지 못한 명령·옵션 (깊이 안 본 곳)
applies_to: [convert, budget, emacs, lisp, xml, reload, source, script, template, draft, xact, select, csv, cleared, equity, stats, accounts, balance, register]
evidence:
  - "./dev 로 한 번씩 돌려 본 결과만 있다 (아래 명령별 한 줄). 소스를 줄 단위로 읽지는 않았다."
  - "./dev abacus -f full.dat budget → 출력 없음, 코드 0 (예산 거래가 없어서인지는 확인 안 함)"
  - "./dev abacus -f full.dat emacs Misc → 출력 없음 (0 금액이라 숨겨졌을 가능성)"
  - "./dev abacus -f ok.dat convert (ok.dat 은 CSV 가 아님) → `While parsing CSV line:` + `Error: CSV line is missing a date field`, 코드 1"
  - "./dev abacus -f full.dat select 'account from posts where amount > 10' → 계정 열이 오른쪽으로 공백 채움 (줄 끝 공백 포함)"
  - "./dev abacus -f full.dat stats --now 2024/03/25 → `Days since last post:        5` (--now 를 따라 결정적); --now 없으면 오늘 날짜에 의존"
  - "./dev abacus -f full.dat cleared → 3열 레이아웃(누계·청산액·날짜·계정)"
  - "./dev abacus -f full.dat equity Savings → `2024/03/05 Opening Balances` (날짜가 마지막 거래 날짜)"
  - "./dev abacus -f full.dat xact 2024/04/01 Test Assets:Bank:Checking 5 Expenses:Misc → 금액이 `$5.000` (D08 의 정밀도)"
checks: [cmd-stats-now, cmd-select, cmd-equity, cmd-xact, cmd-draft, cmd-csv, bal-cleared, payee-semicolon, directives-mix, auxdate-print, auxdate-register]
---

# 모르는 것
위 명령의 옵션 조합과 경계 동작. 장부 지시어(`account` 선언의 하위 줄 `note`, `alias`, `commodity` 의 `format`, `define`, `Y`, 상태 `!`/`*`, 코드, 보조 날짜의 모든 형태)는 `src/textual_directives.cc`, `src/textual_xacts.cc` 를 읽고 구현하되 **원본에서 한 번씩 돌려 확인한 것만** 카드로 승격한다.

# 정해지기 전까지 해도 되는 것
- 소스대로 구현하고, 구현 후 원본과 직접 대조해 달라진 점이 있으면 새 결정 카드로 쓴다.
- 확인한 것: 장부 지시어 `account`/`alias`/`commodity`/`payee`/`define`/`Y` 를 담은 장부가 오류 없이 읽히고 `Y2023` + `1/2` 가 `23-Jan-02` 가 된다; 보조 날짜 `2024/01/01=2024/01/03` 은 print 가 그대로 찍고 `reg --effective` 가 날짜를 `24-Jan-03` 으로 바꾼다 (`auxdate-print`, `auxdate-register`).
- 메모: 거래 첫 줄 `Pay ; memo` 의 `;` 이하는 수취인의 일부로 읽힌다 (`payees` 가 `Pay ; memo` 를 낸다). 코멘트가 아니다.

---
id: "S-register"
종류: "스펙"
상태: "확정"
title: "register — 열 너비, 기간 묶음, 정렬"
applies_to: ["register"]
checks: ["reg-abbrev-columns", "reg-average", "reg-by-payee", "reg-dow", "reg-format-fields", "reg-format-unknownfn", "reg-gain", "reg-head", "reg-monthly", "reg-now-month", "reg-sort-amount", "reg-weekly", "reg-yearly", "reg-zero-hidden", "format-badfmt", "env-columns"]
근거:
  - "src/format.cc:542-610 — account_abbrev_length 로 `:` 구간을 줄이는 로직 (알고리즘은 560-640 을 그대로 옮긴다)"
  - "src/value.cc:1148 — compare_by_commodity"
  - "./dev (이전 세션 기록) abacus -f full.dat reg --average Food → 첫 행 계정 `Expense:Food:Groceries` (원래 `Expenses:Food:Groceries`), 둘째 행 `Expenses:Food:Dining` 은 그대로"
  - "./dev (이전 세션 기록) reg --columns 60 Food → `Ex:Fo:Groceries`, `Exp:Food:Dining`; reg -w --columns 50 Food → `..Groceries`, `..Fo:Dining`"
  - "./dev (이전 세션 기록) reg --format '%-10(account)|%20(payee)\\n' Food → 줄이지 않고 `Expenses:Food:Groceries|              Grocer`"
  - "./dev (이전 세션 기록) reg -M → `24-Jan-01 - 24-Jan-31`, `24-Feb-01 - 24-Feb-29`, 거래 없는 달은 행 없음, 누계는 구간을 넘어 이어짐"
  - "./dev (이전 세션 기록) reg -W → 첫 구간 `23-Dec-31 - 24-Jan-06` (월요일 시작)"
  - "./dev (이전 세션 기록) reg -Y → `24-Jan-01 - 24-Dec-31` 한 구간, 같은 계정은 상품별 합산 한 행"
  - "./dev (이전 세션 기록) reg -D → `24-Jan-01 - 24-Jan-01`"
  - "./dev (이전 세션 기록) reg --dow → `Mondays`(1/1·1/15 합침), `Tuesdays`, `Saturdays` 가 요일 순서, 날짜 열은 묶음의 첫 날짜"
  - "./dev (이전 세션 기록) reg --sort -amount → EUR 행이 먼저, 그 뒤 `$` 행이 큰 순"
  - "./dev (이전 세션 기록) reg -V → 행마다 누계가 환산값, 1/1 행의 EUR 500 은 `$550.000`"
  - "./dev (이전 세션 기록) reg -p 2024/02 -M → 2월 구간 하나만"
기댄 것: ["facts/precision.md", "facts/zero-hidden.md", "facts/error-context.md"]
---

# 열과 서식
- 기본 날짜 서식 `24-Jan-01`, 기본 열 너비 80 (`--columns` 또는 `COLUMNS`).
- 기본 80 에서 계정 열 너비는 22: 23 글자 `Expenses:Food:Groceries` 는 줄고 20 글자 `Expenses:Food:Dining` 은 안 준다. 넘치는 만큼 앞 구간부터 글자를 깎는다. 같은 계정이 `Expenses:…` 로도 `Expense:…` 로도 찍히지만 그대로 살린다.
- 열이 아주 좁으면 앞이 `..` 로 잘린다.
- 사용자 `--format` 은 최소 너비만 적용하고 넘치면 줄이지 않는다.

# 기간 묶음
- 거래가 어느 구간인지는 시작이 아니라 `end_of_duration` 기준이다 (`finish` 로 판단하면 합계가 틀린다).
- 거래가 없는 구간은 행이 없다. 누계는 구간을 넘어 이어진다.
- `-W` 는 월요일 시작, 첫 구간이 거래 날짜 앞으로 확장된다. `-D` 는 시작=끝도 범위로 찍는다.
- `--dow` 는 날짜가 아닌 요일로 묶고 요일 순으로 낸다.

# 정렬·환산
- `--sort amount`: 상품이 같으면 수치, 다르면 `compare_by_commodity`(상품 기호순). 오류로 처리하지 않는다.
- `-V` 는 각 행의 날짜까지의 가장 늦은 가격으로 환산한다 (balance 의 `-V` 는 전체에서 가장 늦은 가격).
- 0 금액 행 숨김은 [facts/zero-hidden.md](../facts/zero-hidden.md).

---
id: D11
type: decision
status: confirmed
title: register 의 계정·수취인 열은 너비에 맞춰 이름을 줄이고, 줄여진 글자까지 맞아야 한다
applies_to: [register, format]
evidence:
  - "src/format.cc:542-610 — account_abbrev_length 로 `:` 구간을 줄이는 로직"
  - "./dev abacus -f full.dat reg --average Food (기본 너비 80) → 첫 행 계정이 `Expense:Food:Groceries` (원래 `Expenses:Food:Groceries`, 둘째 행의 Expenses:Food:Dining 은 그대로)"
  - "./dev abacus -f full.dat reg --columns 60 Food → `Ex:Fo:Groceries`, `Exp:Food:Dining`"
  - "./dev abacus -f full.dat reg -w --columns 50 Food → `..Groceries`, `..Fo:Dining` (열이 좁으면 앞이 `..` 로 잘림)"
  - "./dev abacus -f full.dat reg --format '%-10(account)|%20(payee)\\n' Food → 줄이지 않고 `Expenses:Food:Groceries|              Grocer` (사용자 서식은 min 만 적용, 넘치면 그대로)"
checks: [reg-abbrev-columns, reg-average, reg-format-fields]
---

# 결정
- 기본 register 서식의 계정 열 너비는 `--columns`(또는 `COLUMNS`, 기본 80)에서 계산된다. 기본 80 에서 열 너비는 22 로 보이며(23 글자 `Expenses:Food:Groceries` 만 줄고 20 글자 `Expenses:Food:Dining` 은 안 줄음), 넘치는 만큼 앞 구간부터 글자를 깎는다.
- 같은 계정이 `Expenses:...` 로도 `Expense:...` 로도 찍히는 것이 이상해 보이지만 그대로 살린다.
- 정확한 알고리즘은 `src/format.cc:560-640` 을 그대로 옮기고, `reg-abbrev-columns`·`reg-average`·`reg-dow`·`reg-by-payee` 로 확인한다.

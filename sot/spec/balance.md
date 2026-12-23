---
id: "S-balance"
종류: "스펙"
상태: "확정"
title: "balance (와 cleared)"
applies_to: ["balance", "cleared"]
checks: ["bal-empty-zero", "bal-flat", "bal-lots", "bal-value-latest-price", "bal-x-eur", "bal-percent-multi", "bal-percent-short", "bal-pivot-payee", "bal-sort-amount", "bal-cleared", "query-dollar-escape", "query-paren-missing"]
근거:
  - "src/report.cc:2217-2224 — balance 의 amount 너비 20"
  - "./dev (이전 세션 기록) abacus -f full.dat bal -V → Equity:Open 이 `$-1,575.000` (= EUR -500 × 1.15; 3/5 거래의 `@ $1.15`)"
  - "./dev (이전 세션 기록) abacus -f full.dat bal -X EUR → 모든 `$` 가 EUR 로 (`EUR 630.43` …, 소수 2자리), 합계 `EUR -695.65`, 천 단위 구분 없음"
  - "./dev (이전 세션 기록) abacus -f full.dat bal --lots → 비용 표기 `EUR -100.00 {$1.150} [2024/03/05]` 가 별도 행으로 갈라짐"
  - "./dev build/abacus -f full.dat bal -E → 0 금액 계정이 `$0.000` (재실행 첫 줄까지 확인)"
  - "./dev (이전 세션 기록) bal --percent 에서 여러 상품이면 `Cannot convert a balance with multiple commodities to an amount` (비교 항목 bal-percent-multi)"
  - "./dev (이전 세션 기록) abacus -f full.dat cleared → 3열 레이아웃(누계·청산액·날짜·계정)"
  - "./dev (이전 세션 기록) abacus -f full.dat budget → 출력 없음, 코드 0 (예산 거래가 없어서인지 확인 안 함)"
기댄 것: ["facts/precision.md", "facts/zero-hidden.md"]
---

# 출력
- 합계줄 구분선은 항상 `-` 20 개. 금액 열 너비 20, 계정은 들여쓰기로 트리를 보인다.
- 금액 자릿수와 0 처리는 [facts/precision.md](../facts/precision.md), 0 행 숨김은 [facts/zero-hidden.md](../facts/zero-hidden.md).

# 옵션
- `-V`: 보고 시점에 **가장 늦은 날짜**의 가격으로 환산한다. 거래의 `@` 가격도 가격 기록으로 쓰인다 ([spec/prices.md](prices.md)).
- `-X 상품`: 모든 금액을 그 상품으로 환산. 출력 자릿수는 그 상품의 정밀도. 가격 사슬(`EUR → $`, `EUR → GBP`)은 `pricemap` 이 보여 주는 그래프로 찾는다.
- `--lots`: 비용 표기 금액이 별도 행으로 갈라진다.
- `--percent` 는 **존재하는** 옵션이다 (`--percentage` 는 없음).
- `-E`: 0 금액 행도 보인다.
- 패턴 인자는 [facts/query-dollar.md](../facts/query-dollar.md).
- `cleared`, `budget`: 한 번씩만 돌려 봤다 ([questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md)).

# 추가로 확인한 것 (compare/full/balance, compare/full/cleared)
- `-%`/`--percent`: 각 행은 `percent(scrub(total), scrub(상위 계정의 total))` 이다. 상위는 **실제 상위 계정**이고, 최상위 계정의 상위는 보고 전체 합계다. `100.00%` 모양(소수 2자리, 천 단위 없음). 상위 합계가 0 이면 `0`. 두 값 중 하나가 여러 상품이면 `While converting … to an amount:` / `While calling function 'percent (<#EXPR scrub(total)>, …)':` / `Error: Cannot convert a balance with multiple commodities to an amount` 로 끝나고 종료 코드 1. `--flat` 이면 퍼센트로 바뀌지 않고 금액 그대로. 합계줄은 안 나온다.
- `--pivot 태그`: 모든 게시물이 `태그:값:원래계정` 으로 옮겨져 트리가 새로 만들어진다. 태그가 없거나 값이 비면 이름이 같은 속성(`payee`, `code`, `note`, `a`/`amount`)으로 대신한다. 값이 `:` 로 끝나면(수취인에 `... :tag:` 가 붙은 경우) 옮기지 않고 그대로 둔다. 질의는 옮겨진 이름에 걸린다.
- `cleared`: 열 세 개 `전체`(너비 16), `정산됨`(너비 18, 없으면 `0`), `마지막 정산 날짜`(계정 자신의 게시물 중 정산된 것의 가장 늦은 날짜, 없으면 빈칸). 합계줄 위 구분선은 `----------------  ------------------    ---------`. 여러 상품이면 첫 칸 줄이 먼저 나오고 다음 칸이 이어서 같은 줄에 붙는다(문자열 이어 붙이기).

# 추가로 확인한 것 (compare/full/balance, 이번 세션)
- `--actual`(`-L`): 거래가 균형 때문에 만든 **추가 게시물**(한 거래의 빈 금액 게시물이 두 상품으로 갈라질 때 둘째부터)은 `ITEM_GENERATED` 라서 빠진다. 첫 게시물은 남는다. 그래서 `Equity:Open $-1,000` 만 남고 `EUR -500` 줄이 사라지며 합계도 달라진다.
- `-I`(`--price`): 게시물 금액을 `price` 로 바꾼다. 로트 가격이 달린 매도 `-5 AAPL {$150} @ $165` 는 적은 대로의 비용 `$-825` 이고, 비용 게시물이 없으면 금액 그대로.
- `-n`(`--collapse`): 표시 조건 `post|depth<=1` 을 건다. 최상위 계정만 나오고 합계는 그대로다. `--depth`/`--display` 가 있으면 그쪽이 이긴다.
- `--prepend-format`/`--prepend-width`: 계정 줄마다 앞에 붙는 글. 폭만큼 오른쪽 맞춤. 금액 칸은 첫 줄 폭 `max(amount_width,20)`, 다음 줄 폭 `그 값 + prepend_width` 이다 (그래서 여러 상품 계정의 둘째 줄이 더 밀린다). 구분선 앞에는 `prepend_width` 칸 공백.
- `-d/--display EXPR`: 계정 범위에서 `account`, `amount`, `total`, `depth` 를 쓸 수 있다 (`account=~/Food/`).
- 한 줄에 `/Food/` 같은 비교가 와도 `amount>5` 처럼 여러 상품 잔액은 `Cannot convert a balance with multiple commodities to an amount` 오류 (문맥 줄 `While converting …` 은 아직 못 옮김).
- 로트 가격이 있는 매도(`-5 AAPL {$150.00} @ $165.00`)는 균형을 맞출 때 손익(`로트 기준 비용 - 실제 비용`)을 균형에 더해, 빈 금액 게시물(`Income:Gains`)이 `$-75.00` 이 된다. 손익은 `금액정밀도 + 상품정밀도` 자리로 반올림. 게시물의 비용은 로트 기준 비용으로 바뀐다.

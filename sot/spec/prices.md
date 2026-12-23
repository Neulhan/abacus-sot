---
id: "S-prices"
종류: "스펙"
상태: "확정"
title: "prices, pricedb, pricemap 과 P 지시문"
applies_to: ["prices", "pricedb", "pricemap", "parser"]
checks: ["price-directive-trailing", "price-directive-bad", "cmd-prices", "cmd-pricedb", "cmd-pricemap"]
근거:
  - "src/textual_directives.cc:167 — `Pricing entry failed to parse`"
  - "./dev build/abacus -f full.dat prices → `2024/01/01 EUR            $1.100` … `2024/03/05 EUR            $1.150` (소수 3자리) (재실행)"
  - "./dev (이전 세션 기록) abacus -f pextra.dat prices (`P 2024/01/01 EUR $1.10 extra`) → `2024/01/01 EUR             $1.10`, 코드 0"
  - "./dev (이전 세션 기록) abacus -f pbad.dat prices (줄 3 `P bad`) → `While parsing file \"…\", line 3:` / `Error: Pricing entry failed to parse`, 코드 1"
  - "./dev (이전 세션 기록) abacus -f full.dat pricedb → 4줄 (P 3개 + `@ $1.15` 1개), 가격 단위 상품별로 묶여 날짜순이 아님"
  - "./dev (이전 세션 기록) abacus -f a.dat prices (EUR/$ 3건, BTC, EUR/GBP, GBP/$) → EUR/$ 3줄이 날짜가 섞여도 한 묶음으로 먼저, 그 뒤 BTC, EUR/GBP, GBP/$"
  - "./dev (이전 세션 기록) abacus -f a.dat prices → `2024/03/01 EUR           GBP0.85`"
  - "./dev (이전 세션 기록) pricedb --both-directions → 거꾸로 적힌 가격도 뒤집어 같이 (`P … $ 0.91 EUR`, `P … EUR BTC0`)"
  - "./dev (이전 세션 기록) pricemap → 정점 번호가 5 부터 (`5[label=\"$\"]`), 간선 `6--5` = EUR--$"
  - "./dev (이전 세션 기록) prices --sort amount → `$` 금액 4줄(오름차순), `30000 EUR`, `GBP0.85`"
  - "./dev (이전 세션 기록) prices -s → 상품별 합계, 날짜는 전체에서 가장 이른 날짜"
  - "./dev (이전 세션 기록) -f a.dat -Q prices → stderr `sh: 1: getquote: not found`, stdout 은 그대로; `--getquote /bin/nonexist` → `sh: 1: /bin/nonexist: not found`; 실행 권한 없는 파일이면 `Permission denied`"
기댄 것: ["facts/precision.md", "facts/zero-hidden.md"]
---

# P 지시문 (파서)
- `P 날짜 심볼 가격`: 심볼을 먼저 떼고 **나머지 문자열**에서 금액을 읽는다. 줄 전체에서 금액을 찾지 않는다. 가격 뒤의 여분 글자는 무시한다.
- 못 읽으면 `While parsing file "…", line N:` 와 `Error: Pricing entry failed to parse`, 코드 1.
- 거래의 `@`/`@@` 가격도 그 거래 날짜의 가격 기록이 된다 (`prices`, `pricedb`, `-V` 에 영향).
- P 줄의 금액은 상품 서식을 배우지 않는다 (`GBP 0.85` 가 접두·붙여쓰기 `GBP0.85` 로 찍힘).

# prices
- 줄은 (상품, 가격 상품) 쌍으로 묶는다. 묶음 순서 = 묶음의 첫 가격 날짜(같으면 상품 기호순). 묶음 안은 날짜순.
- 금액은 공백 맞춤 열 (공백 수는 `cmd-prices` 로 확인). 자릿수는 [facts/precision.md](../facts/precision.md).
- `--sort amount`: 다른 상품의 금액은 상품 기호순으로 먼저 가른다. `-s`: 상품별 합계.
- 0 금액 가격(`P … EUR $0`)은 `--empty` 없이는 숨는다.
- `-Q`/`--download`: 원본은 시세 스크립트(기본 `getquote`)를 셸로 띄워 실패하면 stderr 에 `sh: 1: getquote: not found`. 값 환산(`-V`/`-X`) 중에는 상품마다 줄 앞에 `Warning: Price quote script failed for commodity 'X'` 가 붙는다.

# pricedb
- 각 가격을 `P` 줄로 낸다. `--both-directions` 는 뒤집은 값을 함께 내며 P 줄에 적힌 자릿수를 그대로 쓴다.

# pricemap
- 그래프(dot) 출력. 정점 번호는 5 부터 (내장 상품 5개가 앞), 이후는 장부에서 처음 만들어진 순서 (P 줄은 가격의 상품이 먼저). 간선은 가격이 처음 기록된 순서, 왼쪽이 가격이 붙은 상품.

# 비교 항목
- 있는 것은 `cmd-prices`, `cmd-pricedb`, `cmd-pricemap`, `price-directive-*` 뿐이다. 줄 순서·`-Q` 동작·`pricedb --both-directions` 는 비교 항목이 없다 (`sot/cases/` 에 추가).

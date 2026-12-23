---
id: D08
type: decision
status: confirmed
title: 금액 표시 자릿수는 상품별로 장부에서 본 최대 정밀도이고, 0 은 상품 없이 `0` 이다
applies_to: [amount, balance, register, print, prices]
evidence:
  - "./dev abacus -f full.dat bal (장부에 `$1,000.00`, `$42.50`, `$7.505` 가 섞임) → 모든 `$` 가 3자리: `$264.995`, `$-1,000.000`, `$800.000`; EUR 은 2자리 `EUR 400.00`"
  - "./dev abacus -f full.dat bal -E → 0 금액 계정이 `$0.000` 으로 나온다 (상품의 정밀도로, 방문한 상품으로 0 을 채움)"
  - "./dev abacus -f full.dat bal 의 합계줄 구분선은 항상 20 개의 `-` (balance 의 amount 너비 20: src/report.cc:2217-2224)"
  - "./dev abacus -f full.dat reg Misc --empty → 금액 열이 `0` (상품 없는 0), bal 합계가 0 이면 `0`"
  - "./dev abacus -f full.dat print → 입력 `$1,000.00` 이 `$1,000.000` 으로 다시 찍힌다; `print --raw` 는 `$42.50` 처럼 입력 글자 그대로"
  - "./dev abacus -f usd.dat print (`1,000.50 USD` 와 `USD 2.5` 가 섞임) → `1,000.50 USD` / `2.50 USD`: 접미 표기와 `,` 가 상품에 붙고 두 번째 거래의 `USD 2.5` 도 접미로 찍힌다"
checks: [bal-empty-zero, cmd-print, cmd-print-raw, usd-suffix, bal-flat]
---

# 결정
- 정밀도는 상품 하나당 하나. 장부를 다 읽은 뒤의 값이 모든 출력에 적용된다 (거래 `$7.505` 가 파일 앞쪽 `$1,000.00` 의 출력 자릿수까지 바꾼다).
- 기호 위치·구분 문자는 상품의 속성이다 (금액 하나의 속성이 아님). 어느 표기가 이기는지의 규칙은 `usd-suffix` 외에 확인하지 않았다 → [O03](../open/O03-unprobed-commands.md).

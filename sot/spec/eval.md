---
id: "S-eval"
종류: "스펙"
상태: "확정"
title: "eval 과 값 식 엔진"
applies_to: ["eval", "expr"]
checks: ["eval-rightfirst", "eval-cmp-prints-1", "eval-div-int", "eval-div-amount", "eval-mixed-commodity", "eval-ternary-parse", "eval-divzero", "format-badfmt", "precmd-no-journal-read"]
근거:
  - "./dev build/abacus eval 'abc + def' → `While evaluating value expression:` / `  (abc + def)` / `         ^^^` / `Error: Unknown identifier 'def'` (재실행; 왼쪽 abc 가 아니라 def 가 오류)"
  - "./dev build/abacus eval '5 > 3' → `1` (재실행)"
  - "./dev build/abacus eval '10 / 3' → `3.333333` (재실행)"
  - "./dev (이전 세션 기록) eval 'a ? b : c' → 식 표시 `(a ? (b : c))`; eval '10 / 4' → `2.5`; eval '$10 / 3' → `$3`; eval '1 EUR + $1' → 두 줄 `$1` / `1 EUR`"
  - "./dev (이전 세션 기록) eval '1.0 / 0' → `While evaluating value expression:` / `  (1 / 0)` / `  ^^^^^^^` / `Error: Divide by zero`, 코드 1"
  - "./dev (이전 세션 기록) eval '1 +' → `While parsing value expression:` / `  1 +` / (빈 줄) / `Error: + operator not followed by argument`"
  - "./dev (이전 세션 기록) eval '1.23456789012345678901234567890 * 3' → `3.7037036703703703670370370367`"
  - "src/report.cc:1933-2146 — eval 함수 목록"
기댄 것: ["facts/error-context.md"]
---

# 입력·출력
- `eval '식'` 은 저널 없이 돈다. 값 하나를 찍고 코드 0.
- 이항 연산은 **오른쪽 피연산자부터** 평가한다. 오류의 `^^^` 위치와 식 재출력(괄호가 붙음)은 파서가 만든 트리 기준.
- 비교 결과는 `true` 가 아니라 `1`.
- 정수끼리 나눗셈: 유리수를 소수 6자리 반올림으로 찍는다 (`10 / 3` → `3.333333`, `10 / 4` → `2.5`). 금액 나눗셈은 금액 정밀도로 찍는다.
- 내부 계산은 임의 정밀 유리수. 부동소수점으로 대체하지 않는다.
- 상품이 다른 금액의 합은 balance 출력처럼 상품마다 한 줄.
- 파싱 오류의 문맥 뒤에는 빈 줄이 하나 있다. 입력 끝에서의 오류에는 `^` 줄이 없다 ([facts/error-context.md](../facts/error-context.md)).
- 0 나누기는 `Error: Divide by zero` 와 코드 1.

---
id: D05
type: decision
status: confirmed
title: eval — 오른쪽 피연산자를 먼저 평가하고, 값은 원본의 모양으로 찍는다
applies_to: [expr, eval]
evidence:
  - "./dev abacus eval 'abc + def' → stderr `While evaluating value expression:\\n  (abc + def)\\n         ^^^\\nError: Unknown identifier 'def'`, 코드 1 (왼쪽 abc 가 아니라 def 가 오류)"
  - "./dev abacus eval 'a ? b : c' → 식 표시가 `(a ? (b : c))`"
  - "./dev abacus eval '5 > 3' → `1` (true 가 아님)"
  - "./dev abacus eval '10 / 3' → `3.333333`; eval '10 / 4' → `2.5`; eval '$10 / 3' → `$3`"
  - "./dev abacus eval '1 EUR + $1' → 두 줄 `$1` / `1 EUR` (balance 출력)"
  - "./dev abacus eval '1.0 / 0' → `While evaluating value expression:\\n  (1 / 0)\\n  ^^^^^^^\\nError: Divide by zero`, 코드 1"
  - "./dev abacus eval '1 +' → `While parsing value expression:\\n  1 +\\n\\nError: + operator not followed by argument` (문맥 뒤에 빈 줄)"
  - "./dev abacus eval '1.23456789012345678901234567890 * 3' → `3.7037036703703703670370370367` (정밀 십진수, 잘림 없음)"
checks: [eval-rightfirst, eval-cmp-prints-1, eval-div-int, eval-div-amount, eval-mixed-commodity, eval-ternary-parse, eval-divzero, format-badfmt]
---

# 결정
- 이항 연산은 오른쪽부터 평가한다. 오류의 `^^^` 위치와 식 재출력(`(abc + def)`, 괄호가 붙음)은 파서가 만든 트리 기준이다.
- 정수끼리 나누기는 유리수 → 소수 6자리 반올림 출력, 금액 나누기는 금액 정밀도로 출력.
- 내부 계산은 임의 정밀 유리수. 부동소수점으로 대체하지 않는다.

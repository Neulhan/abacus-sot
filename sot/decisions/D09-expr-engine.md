---
id: "D09"
종류: "결정"
상태: "확인 전"
title: "값 식 엔진에서 원본과 다르게 둔 것"
applies_to: ["expr", "eval"]
checks: []
근거:
  - "src/op.cc — 외부 함수 인자는 호출 시점에 필요할 때만 계산한다"
  - "./dev build/abacus --verbose eval '1+2' → 'The value expression tree was:' 에 힙 주소가 찍힘 (이전 세션 기록)"
  - "./dev build/abacus eval 'a.b' → scope 값이 없는 이식에서는 항상 오류 (이전 세션 기록)"
기댄 것: ["spec/eval.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
- 외부 함수 인자를 왼쪽부터 미리 계산하고, 처음 실패한 인자에서 멈춘 뒤 그 앞까지만 함수에 넘긴다 (원본은 필요할 때만 계산).
- 외부 `Scope` 가 아는 이름(함수·옵션)은 사용자 정의 `x=…` 보다 먼저 쓴다.
- 람다 결과가 최상위 값이면 `Value::Str("<#EXPR …>")` 로 돌려준다 (Value 에 람다 종류가 없어서).
- `==~` 캡처 그룹은 expr.rs 안의 작은 매처로 처리하고, 모르는 문법이면 regex.rs 의 전체 일치로 물러난다.
- `a.b` 조회는 항상 오류.
- `--verbose`/`--trace` 트리 덤프의 주소는 `0x555555615000 + id*0x50` 로 꾸민 값이다. `expr::set_show_info(true)` 를 cli-core 가 불러 주어야 켜지는데 아직 아무도 부르지 않는다.

# 이유와 적용되는 곳
- 이유: Value 모델과 scope 값이 이식에 아직 없다. 주소는 같은 값이 나올 수 없다.
- 적용: 외부 함수에 쓰는 식, `a.b` 조회, `==~` 캡처, `--verbose` 식 트리. 채점 여부는 [questions/O06-expr-engine-gaps.md](../questions/O06-expr-engine-gaps.md).

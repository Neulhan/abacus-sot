---
id: O06
type: open
status: open
title: 값 식 엔진 — 원본과 다르게 둔 곳과 다른 작업에 기대는 곳
applies_to: [expr]
evidence:
  - "src/op.cc — 외부 함수 인자는 호출 시점에 필요할 때만 계산한다. rust/src/expr.rs 는 인자를 왼쪽부터 미리 계산하고, 처음 실패한 인자에서 멈춘 뒤 그 앞까지만 함수에 넘긴다"
  - "./dev build/abacus --verbose eval '1+2' → 'The value expression tree was:' 에 힙 주소가 찍힘 (실행마다 다름)"
  - "./dev build/abacus eval 'a.b' → scope 값이 없는 이식에서는 항상 오류 (Lookup 은 'Expected return of a scope, but received …')"
checks: []
---

# 모르는 것
채점이 주소가 든 `--verbose` 식 트리 덤프와 `.` 조회(scope 값)를 비교하는지.

# 정해지기 전까지 해 둔 것
- `--verbose`/`--trace` 트리 덤프의 주소는 `0x555555615000 + id*0x50` 로 꾸민 값이다. `expr::set_show_info(true)` 를 cli-core 가 불러 주어야 켜진다 (아직 아무도 부르지 않음).
- 외부 `Scope` 가 아는 이름(함수·옵션)은 사용자 정의 `x=…` 보다 먼저 쓰인다.
- 람다 결과가 최상위 값이면 `Value::Str("<#EXPR …>")` 로 돌려준다 (Value 에 람다 종류가 없어서).
- `==~` 캡처 그룹은 expr.rs 안의 작은 매처로 처리하고, 모르는 문법이면 regex.rs 의 전체 일치로 물러난다.
- `a.b` 조회는 항상 오류.

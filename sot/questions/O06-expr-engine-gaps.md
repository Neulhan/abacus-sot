---
id: "O06"
종류: "질문"
상태: "확인 전"
title: "채점이 --verbose 식 트리 덤프, `.` 조회(scope 값), 외부 함수 인자 평가 순서를 비교하는가"
applies_to: ["expr"]
checks: []
근거:
  - "src/op.cc — 외부 함수 인자는 호출 시점에 필요할 때만 계산한다"
  - "./dev (이전 세션 기록) build/abacus --verbose eval '1+2' → 'The value expression tree was:' 에 힙 주소가 찍힘 (실행마다 다름)"
기댄 것: ["decisions/D09-expr-engine.md"]
주인: "늘한"
확정한 사람: ""
---

# 모르는 것
D09 로 다르게 둔 것들 중 어디까지가 채점에 걸리는지.

# 정해지기 전까지 해도 되는 것
- D09 의 방식대로 간다. 새로 원본과 다른 곳을 만들기 전에 원본에서 한 번 돌려 본다.
- `--verbose` 식 트리 주소 줄 일치에 시간을 쓰지 않는다 ([O02](O02-address-output.md) 와 같은 처리).

---
id: "D06"
종류: "결정"
상태: "확인 전"
title: "거래 안 assert/check 줄은 이름이 없는 식만 계산한다"
applies_to: ["parser"]
checks: []
근거:
  - "src/textual_xacts.cc:1075-1093 — assert/check 줄은 항목 범위에서 식을 계산한다"
기댄 것: ["spec/eval.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
`1 == 2` 같은 식만 계산하고, `amount`, `account` 같은 이름이 든 식은 계산하지 않고 통과시킨다. `expr`/`eval` 줄은 계산하지 않는다.

# 이유와 적용되는 곳
- 이유: Rust 쪽 이름 조회(`scope.rs` 의 `lookup`)가 비어 있어 이름이 든 식을 계산하지 못한다 (이전 세션 기록, 이번 세션에 Rust 코드는 읽지 않음). 원본은 계산한다.
- 적용: 거래·게시물 안의 `assert`, `check`, `expr`, `eval` 줄. 이름 조회가 생기면 이 결정은 뒤집는다.

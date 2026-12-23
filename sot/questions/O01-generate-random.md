---
id: "O01"
종류: "질문"
상태: "대체됨"
title: "generate 의 난수 — 원본과 같은 바이트를 낼 수 있는가"
applies_to: ["generate"]
checks: ["cmd-generate-seed"]
근거:
  - "./dev build/abacus generate --seed 1 --head 2 → 첫 줄 `2067/12/21=2273/01/04 * (y) ifl9Cw804I4zD2HC4P5kqj`, 같은 시드 두 번 → 같은 md5 (이번 세션 재실행)"
  - "./dev build/abacus generate --head 1 | md5sum 을 2초 간격으로 두 번 → 다른 해시 (이번 세션 재실행)"
기댄 것: ["spec/generate.md"]
주인: "늘한"
확정한 사람: ""
---

# 대체됨
[spec/generate.md](../spec/generate.md) 가 답한다: 난수는 mt19937 + Boost 분포로 재현된다 (이번 세션에 시드 1 의 첫 줄을 다시 확인).
옛 카드의 "시드 없이도 같은 해시 (기본 시드 고정)" 는 틀린 관찰이다. 같은 초 안에서만 같고, 시드 없음은 현재 시각(초)이 시드다.

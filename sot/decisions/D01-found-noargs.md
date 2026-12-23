---
id: "D01"
종류: "결정"
상태: "확인 전"
title: "found-noargs 는 맞추지 않는다"
applies_to: ["common", "cli"]
checks: []
근거:
  - "compare/run.sh:41 — 모든 항목에 ABACUS=<실행 파일 경로> 를 넣어 돌린다"
  - "compare/cases/found-noargs — expected.err 가 `While parsing file \"/work/build/abacus\"` 로 시작하는 ELF 파싱 오류 수십 줄 (종료 코드 58)"
기댄 것: ["rules/compare.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
`-f` 도 `--args-only` 도 없는 항목은 Rust 실행 파일 자신을 저널로 읽는다. 그 stderr 에는 실행 파일 경로와 바이너리 쓰레기가 들어가 원본과 같은 바이트가 나올 수 없다. `compare/cases/found-noargs` 는 **맞추지 않는 항목**으로 둔다. 이 항목에 시간을 쓰지 않는다.

# 이유와 적용되는 곳
- 이유: 경로와 바이너리 내용이 원본·Rust 에서 다르다. 이전 기준 세션도 이것 하나만 못 맞췄다.
- 적용: 비교 항목 `found-noargs` 하나. 다른 `ABACUS` 관련 동작(`env-*`)은 맞춘다 ([spec/cli.md](../spec/cli.md)).

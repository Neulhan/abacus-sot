---
id: "O02"
종류: "질문"
상태: "확인 전"
title: "메모리 주소가 찍히는 진단 출력을 채점이 바이트 비교하는가"
applies_to: ["parse", "expr", "query", "args", "xml", "format", "template"]
checks: ["cmd-format-precmd"]
근거:
  - "src/precmd.cc:34-48 — parse·query·args·format 은 하드코딩된 `2004/05/27 Book Store` 표본 거래를 `Context is first posting…` 로 항상 찍는다"
  - "./dev (이전 세션 기록) abacus -f full.dat parse '1 + 2 * 3' → 식 트리 줄에 `0x555555618b80    O_ADD (1)` 처럼 포인터 값; 두 번 돌려도 같은 값 (컨테이너에 ASLR 없음)"
  - "./dev (이전 세션 기록) abacus -f full.dat xml Misc → `<account id=\"000055555560e560\">` 포인터 기반 id"
  - "./dev (이전 세션 기록) abacus format '%a\\n' → 표본 거래의 첫 계정 `Expenses:Books` 로 서식을 계산 (주소 없음, 결정적)"
기댄 것: ["rules/compare.md"]
주인: "늘한"
확정한 사람: ""
---

# 모르는 것
채점이 주소가 찍힌 출력을 바이트 비교하는지. 포인터 값은 Rust 에서 같을 수 없다.

# 정해지기 전까지 해도 되는 것
- 주소가 없는 부분(표본 거래, `--- Input expression ---`, `--- Text as parsed ---`, `Calculated value`, `format` 의 `Format elements`)은 원본과 같게 낸다.
- 주소가 있는 줄(`Expression tree`, `Compiled tree`, `xml` 의 id)은 형태(들여쓰기·`O_ADD (1)`)만 맞추고 주소는 임의 값을 쓴다. 이 줄의 일치에 시간을 쓰지 않는다.

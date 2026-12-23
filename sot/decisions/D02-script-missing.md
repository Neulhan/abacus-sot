---
id: "D02"
종류: "결정"
상태: "확인 전"
title: "--script 로 준 파일이 없으면 즉시 종료 코드 0"
applies_to: ["cli"]
checks: []
근거:
  - "src/main.cc:113-120 — `--script` 파일이 없으면 ifstream 이 eof 가 되지 않아 원본은 끝나지 않는다"
  - "./dev (이전 세션 기록) abacus -f ok.dat --script x (파일 없음) → 10초 제한에서 코드 124"
기댄 것: ["spec/cli.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
파일을 못 열면 아무것도 하지 않고 종료 코드 0 으로 끝낸다.

# 이유와 적용되는 곳
- 이유: 원본은 무한 루프라 비교할 수 없다.
- 적용: `--script <없는 파일>` 만. 존재하는 파일의 동작은 원본과 같게 한다 ([spec/cli.md](../spec/cli.md)).

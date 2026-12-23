---
id: "F-query-dollar"
종류: "사실"
상태: "확정"
title: "질의어(패턴 인자)의 `\\$` 는 `$` 앵커로 읽힌다"
applies_to: ["balance", "register", "accounts", "print"]
checks: ["query-dollar-escape", "query-paren-missing"]
근거:
  - "./dev build/abacus -f full.dat bal '(Misc' → `Error: Missing ')'`, 코드 1 (재실행)"
  - "./dev (이전 세션 기록) bal '\\$' → 모든 계정이 나옴 (아무것도 안 맞는 것이 아님)"
  - "./dev (이전 세션 기록) bal 'Misc\\$' → 출력 없음, 코드 0 (Misc 가 0 금액이라 숨겨질 뿐)"
  - "./dev (이전 세션 기록) bal 'Expenses|Rent' → Budget:Rent 와 Expenses 트리 (`|` 는 정규식 OR)"
기댄 것: ["facts/zero-hidden.md"]
---

- 패턴 안의 `\$` 는 역슬래시를 떼어 정규식 `$`(줄 끝)로 쓴다.
- 정규식 괄호 오류 글자는 `Missing ')'` 그대로: stderr 한 줄, 문맥 줄 없음, 코드 1.
- `|` 는 정규식 OR.

---
id: D06
type: decision
status: confirmed
title: 질의어(패턴 인자)의 `\$` 는 `$` 앵커로 읽힌다
applies_to: [query, balance, register, accounts, print]
evidence:
  - "./dev abacus -f full.dat bal '\\$' → 모든 계정이 나옴 (아무것도 안 맞는 것이 아님)"
  - "./dev abacus -f full.dat bal 'Misc\\$' → 출력 없음, 코드 0 (Misc 가 0 금액이라 숨겨질 뿐, 오류 아님)"
  - "./dev abacus -f full.dat bal '(Misc' → stderr `Error: Missing ')'`, 코드 1"
  - "./dev abacus -f full.dat bal 'Expenses|Rent' → Budget:Rent, Expenses 트리가 나옴 (`|` 는 정규식 OR)"
checks: [query-dollar-escape, query-paren-missing]
---

# 결정
패턴 안의 `\$` 는 역슬래시를 떼어 정규식 `$`(줄 끝)로 쓴다. 정규식 괄호 오류의 글자는 `Missing ')'` 그대로 (stderr 한 줄, 문맥 줄 없음).

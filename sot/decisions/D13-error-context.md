---
id: D13
type: decision
status: confirmed
title: 오류 문맥 줄의 순서와 모양 (표준 오류 한 글자까지 비교됨)
applies_to: [common, parser, expr, format]
evidence:
  - "./dev abacus -f - reg --format '%(nosuchfn)\\n' < a.dat → `While calculating format expression:` → `While evaluating value expression:`(+ `^^^^^^^^`) → `While handling posting from streamed input:`(-f - 일 때) 또는 `…from \"<경로>\", line 6:` + `>     <원문 줄>` → `Error: Unknown identifier 'nosuchfn'`; 바깥 문맥이 먼저 나옴"
  - "./dev abacus -f full.dat reg --format '%(account' → `While parsing value expression:\\n  (account\\n\\nError: Invalid token '<end of input>' (wanted ')')` (끝에서는 `^` 줄 없음)"
  - "./dev abacus -f unbal.dat bal → `While parsing file …, line 6:` / `While balancing transaction from …, lines 5-6:` / `> 2024/01/02 Bar` / `>     A  $1` / `Unbalanced remainder is:` / `                  $1` / `Amount to balance against:` / `                  $1` / `Error: Transaction does not balance`"
  - "./dev abacus -f assert.dat bal (`A  $1 = $5`) → `While parsing posting:\\n  A  $1 = $5\\n          ^^\\nError: Balance assertion off by $4 (expected to see $1)`; src/textual_xacts.cc:841-850"
  - "./dev abacus --strict -f strict.dat bal → stderr 경고 3줄 `Warning: \"<경로>\", line 3: Unknown commodity '$'` 등, 코드 0, 보고서 정상; --pedantic 이면 같은 곳이 `Error:` 가 되어 코드 1"
checks: [format-badfmt, reg-format-unknownfn, unbalanced-message, assert-message, strict-warnings, pedantic-error]
---

# 결정
- 문맥 줄은 안쪽 오류에서 바깥으로 쌓이지만 **출력은 바깥이 먼저**다.
- `^` 줄은 오류 위치가 식 안일 때만. 입력 끝(EOF)에서는 붙이지 않는다.
- 경로는 `-f` 로 준 상대 경로를 절대 경로로 바꾼 값(`-f nofile.dat` → `Cannot read journal file "/work/sot/_probe/nofile.dat"`; `include nonexist.dat` → `File to include was not found: <절대경로>`), 표준 입력은 `streamed input`. 채점 폴더는 실행마다 달라지므로 비교 항목은 `-f -` 로 경로를 피한다.
- 잔액 단언 문구 `(expected to see X)` 의 X 는 단언 값이 아니라 **그 계정의 실제 누계**다.

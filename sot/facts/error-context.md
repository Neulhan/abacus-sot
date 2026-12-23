---
id: "F-error-context"
종류: "사실"
상태: "확정"
title: "오류 문맥 줄의 순서와 모양 (stderr 한 글자까지 비교됨)"
applies_to: ["common", "parser", "expr", "format"]
checks: ["format-badfmt", "reg-format-unknownfn", "unbalanced-message", "assert-message", "strict-warnings", "pedantic-error"]
근거:
  - "src/textual_xacts.cc:841-850 — 잔액 단언 오류"
  - "./dev (이전 세션 기록) -f - reg --format '%(nosuchfn)\\n' < a.dat → `While calculating format expression:` → `While evaluating value expression:`(+ `^^^^^^^^`) → `While handling posting from streamed input:` → `Error: Unknown identifier 'nosuchfn'`"
  - "./dev (이전 세션 기록) reg --format '%(account' → `While parsing value expression:` / `  (account` / (빈 줄) / `Error: Invalid token '<end of input>' (wanted ')')` (`^` 줄 없음)"
  - "./dev (이전 세션 기록) unbal.dat bal → `While parsing file …, line 6:` / `While balancing transaction from …, lines 5-6:` / `> 2024/01/02 Bar` / `>     A  $1` / `Unbalanced remainder is:` / `                  $1` / `Amount to balance against:` / `                  $1` / `Error: Transaction does not balance`"
  - "./dev (이전 세션 기록) assert.dat bal (`A  $1 = $5`) → `While parsing posting:` / `  A  $1 = $5` / `          ^^` / `Error: Balance assertion off by $4 (expected to see $1)`"
  - "./dev (이전 세션 기록) --strict -f strict.dat bal → stderr 경고 3줄 `Warning: \"<경로>\", line 3: Unknown commodity '$'`, 코드 0, 보고서 정상; --pedantic 이면 같은 곳이 `Error:` 로 코드 1"
  - "./dev (이전 세션 기록) -f nofile.dat → `Cannot read journal file \"<절대경로>\"`; `include nonexist.dat` → `File to include was not found: <절대경로>`"
기댄 것: []
---

- 문맥 줄은 안쪽 오류에서 바깥으로 쌓이지만 **출력은 바깥이 먼저**다.
- `^` 줄은 오류 위치가 식 안일 때만 붙는다. 입력 끝(EOF)에서는 붙이지 않고, 대신 문맥 뒤에 빈 줄이 온다.
- 경로는 `-f` 로 준 상대 경로를 **절대 경로**로 바꾼 값이고, 표준 입력은 `streamed input`. 채점 폴더가 실행마다 달라지므로 비교 항목은 `-f -` 로 경로를 피한다.
- 잔액 단언 문구 `(expected to see X)` 의 X 는 단언 값이 아니라 **그 계정의 실제 누계**다.
- `--strict` 의 경고는 stderr 에 나오고 종료 코드·보고서에 영향이 없다. `--pedantic` 은 같은 것을 오류로 만든다.

---
id: "F-error-count-exit"
종류: "사실"
상태: "확정"
title: "종료 코드는 오류 수이고, 오류가 있으면 보고서는 하나도 나오지 않는다"
applies_to: ["common", "parser"]
checks: ["errcount-three", "unbalanced-message", "assert-message"]
근거:
  - "src/main.cc:192-195 — error_count 예외를 잡아 status = count"
  - "./dev (이전 세션 기록) -f twoerr.dat bal (줄 4 `zzz`, 줄 6 불균형, 줄 7 `yyy`) → stderr 에 세 오류가 파일 순서대로, stdout 비어 있음, 종료 코드 3"
  - "./dev (이전 세션 기록) -f bad2.dat reg (오류 앞에 정상 거래가 있음) → stdout 비어 있음, 코드 1"
기댄 것: ["facts/error-context.md"]
---

- 파서는 오류를 만나도 다음 항목부터 계속 읽어 **모두** stderr 에 내고, 끝나면 보고서 없이 종료 코드 = 오류 개수로 끝난다.
- 오류 하나의 모양: `While parsing file "<경로>", line N:` + 문맥 줄 + `Error: <문구>` ([facts/error-context.md](error-context.md)).
- 오류가 하나뿐인 일반 예외(`Error: …` 단독)의 종료 코드는 1.

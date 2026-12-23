---
id: O05
type: open
status: open
title: --script, --help, -v/--debug — 비결정적이거나 환경 의존인 동작
applies_to: [cli]
evidence:
  - "src/main.cc:107-120 — script_ 모드는 `while (status == 0 && !in.eof())` 로 줄을 읽는다"
  - "./dev abacus -f ok.dat --script x (파일 x 없음) → 10초 제한까지 끝나지 않음 (timeout 코드 124): 없는 파일은 eof 가 되지 않아 무한 루프"
  - "./dev abacus --help → stderr `execlp: man: No such file or directory`, 코드 0 (컨테이너에 man 이 없음; 원본은 `man 1 abacus` 를 실행)"
  - "./dev abacus -f ok.dat -v bal → stderr 에 `    2ms  [INFO]  Abacus starting` 등 경과 시간(ms)이 든 로그 5줄"
  - "./dev abacus -f ok.dat --debug x bal → 출력은 일반 보고서와 같음 (디버그 로그 없음; 이유는 확인 안 함)"
checks: []
---

# 모르는 것
채점이 이 동작들을 비교하는지. 경과 시간 로그는 같은 바이트가 나올 수 없고, `--script` 의 없는 파일은 무한 루프라 비교할 수 없다.

# 정해지기 전까지 해도 되는 것
- `--script <존재하는 파일>`: 줄마다 명령을 실행하고 `#` 줄·빈 줄 건너뜀 (`src/main.cc:113-120`) — 소스대로 구현.
- `--script <없는 파일>`: 무한 루프를 따라 하지 말고 즉시 종료해도 된다 (비교 불가).
- `--help`: `man 1 abacus` 실행 후 종료 코드 0. man 이 없으면 위 stderr 한 줄. 구현 우선순위 낮음.
- `-v`: `[INFO]` 줄의 형식만 맞추고 시간 값은 맞추지 않는다.
- `--debug`/`--trace`/`--verify*`: 인자만 소비하고 아무 일도 하지 않는다 (`--debug x` 에서 로그가 없음을 확인; `--trace`·`--verify` 는 돌려 보지 않음, `src/global.cc` 의 `handle_debug_options` 가 `#if` 로 감쌈).

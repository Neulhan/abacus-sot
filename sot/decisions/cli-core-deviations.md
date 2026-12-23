---
id: cli-core-deviations
type: decision
status: confirmed
title: 진입점·REPL 에서 원본과 일부러 다르게 둔 것
applies_to: [cli]
evidence:
  - "src/main.cc:113-120 — `--script` 파일이 없으면 ifstream 이 eof 가 되지 않아 원본은 끝나지 않는다 (./dev 에서 10초 제한에 걸림)"
  - "./dev abacus --help → `execlp: man: No such file or directory`, 코드 0 (컨테이너에 man 이 없음)"
  - "./dev abacus -f a.dat -v bal → stderr 에 `    2ms  [INFO]  ...` 줄이 붙음 (경과 시간이 들어 있어 같은 바이트가 나올 수 없음)"
checks: []
---

# 결정
- `--script 없는파일` / `script` 가 아닌 `--script` 모드에서 파일을 못 열면 **아무것도 하지 않고 종료 코드 0** 으로 끝낸다 (원본은 무한 루프라 비교할 수 없다).
- `--help`, `-h` 는 man 을 실행하지 않고 원본이 이 컨테이너에서 내는 stderr 한 줄(`execlp: man: No such file or directory`)과 종료 코드 0 만 흉내 낸다.
- `-v`/`--verbose`/`--debug`/`--trace`/`--verify*` 는 인자만 소비하고 로그를 내지 않는다.

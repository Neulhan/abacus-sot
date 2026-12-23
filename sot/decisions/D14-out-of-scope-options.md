---
id: D14
type: decision
status: confirmed
title: 범위 밖(Python·GPG)과 없는 옵션·명령은 원본의 `Illegal option` / `Unrecognized command` 와 같게 거절한다
applies_to: [cli, common]
evidence:
  - "./dev abacus -f ok.dat --python bal → stderr `Error: Illegal option --python`, 코드 1"
  - "./dev abacus -f ok.dat --import x bal → `Error: Illegal option --import`, 코드 1"
  - "./dev abacus -f ok.dat python → `Error: Unrecognized command 'python'`, 코드 1"
  - "./dev abacus --version → 배너 3줄 `… without support for gpg encrypted journals and without Python support`, 코드 0"
  - "./dev abacus -f full.dat accounts --tree → `Error: Illegal option --tree`; --used 도 같음; `reg --width 50` 도 `Illegal option --width` (기준 세션이 존재한다고 착각했던 옵션들)"
  - "./dev abacus -f ok.dat --bogusopt bal → `Error: Illegal option --bogusopt`, 코드 1"
  - "./dev abacus -f ok.dat --init-file nothere bal → stderr `Exception during initialization: Could not find specified init file \"nothere\"`, 코드 1 (`Error:` 접두 없음)"
checks: [accounts-option-illegal, python-option, python-command, init-file-missing, bogus-option]
---

# 결정
- Python 연동·GPG 의 옵션·명령은 **이 빌드에도 없다.** 새로 만들지 말고 `Illegal option --이름` 으로 거절한다 (배너가 이미 "without … support" 라고 말함).
- 옵션 목록의 기준은 `src/*.cc` 의 `lookup_option`(`OPT(...)`)이다. 기준 세션은 `--tree`·`--used`·`--percentage` 를 옵션으로 착각했다. 어떤 옵션이 있는지 의심되면 먼저 원본에서 `Illegal option` 이 나오는지 돌려 본다 (문서와의 차이 여부는 확인하지 않았다).
- `--init-file` 은 `Error:` 가 아닌 `Exception during initialization:` 이다.

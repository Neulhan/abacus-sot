---
id: "D05"
종류: "결정"
상태: "확인 전"
title: "Python 연동과 GPG 는 범위에서 뺀다"
applies_to: ["cli", "common"]
checks: ["python-option", "python-command", "bogus-option"]
근거:
  - "README.md — 범위 밖: Python 연동(`src/py*`), GPG 암호화 지원"
  - "./dev build/abacus -f full.dat --python bal → `Error: Illegal option --python`, 코드 1 (이번 세션 재실행)"
  - "./dev (이전 세션 기록) abacus --version → 배너에 `without support for gpg encrypted journals and without Python support`"
기댄 것: ["spec/cli.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
`src/py*`, `src/gpgme.*` 는 옮기지 않는다. 이 빌드에도 그 옵션·명령이 없으므로 새로 만들지 않고 원본과 같은 `Illegal option --이름` / `Unrecognized command` 로 거절한다.

# 이유와 적용되는 곳
- 이유: 과제가 범위 밖으로 정했고, 원본 빌드가 이미 지원 없이 만들어져 있다.
- 적용: `--python`, `--import`, 명령 `python`. 거절 글자는 [spec/cli.md](../spec/cli.md).

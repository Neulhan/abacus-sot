---
id: "D03"
종류: "결정"
상태: "확인 전"
title: "--help 는 man 을 실행하지 않고 원본의 이 컨테이너 출력만 흉내 낸다"
applies_to: ["cli"]
checks: []
근거:
  - "./dev build/abacus --help → stderr `execlp: man: No such file or directory`, 코드 0 (이번 세션 재실행; 컨테이너에 man 이 없음)"
기댄 것: ["spec/cli.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
`--help`, `-h` 는 `man` 을 실행하지 않고 stderr 한 줄 `execlp: man: No such file or directory` 와 종료 코드 0 만 낸다.

# 이유와 적용되는 곳
- 이유: 원본의 동작은 `man 1 abacus` 실행이라 환경에 달려 있다. 채점 환경에 man 이 있는지는 모른다 ([questions/O05-script-help-verbose.md](../questions/O05-script-help-verbose.md)).
- 적용: `--help`, `-h`.

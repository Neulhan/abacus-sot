---
id: "S-select"
종류: "스펙"
상태: "확정"
title: "select"
applies_to: ["select"]
checks: ["cmd-select"]
근거:
  - "./dev (이전 세션 기록) abacus -f full.dat select 'account from posts where amount > 10' → 계정 열이 오른쪽으로 공백 채움 (줄 끝 공백 포함)"
기댄 것: []
---

- 한 번 돌려 본 것뿐이다. 열은 오른쪽으로 공백을 채우고 **줄 끝 공백도 출력에 포함**된다.
- 옵션 조합·경계는 [questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md).

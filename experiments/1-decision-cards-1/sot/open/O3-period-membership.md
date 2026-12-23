---
id: "O3"
kind: "open"
status: "open"
title: "기간 보고서의 구간 소속 판정"
paths: ["register -M -W -Y", "-p"]
evidence: ["src/times.cc:1697-1720"]
---

# O3 구간 소속

**아는 것** 구간의 끝은 `end_of_duration` (시작 + 길이, `-p` 의 끝으로 잘림, `src/times.cc:1705-1712`)이고 끝 날짜는 포함되지 않는다.
```
abacus -f p.dat reg x -M     # 1/31 $1, 2/1 $2, 2/29 $4
  24-Jan-01 - 24-Jan-31  x   $1   $1
  24-Feb-01 - 24-Feb-29  x   $6   $7
abacus -f p.dat reg x -p "2024/01/31 to 2024/02/01"  -> 1/31 행만
```
제목의 끝 날짜는 마지막 날(끝 - 1일)로 찍힌다.

**모르는 것** `-W`, `-Y`, `--quarterly`, `-p "every …"` 에서 구간 경계 소속과 제목 형식. 이 카드는 `-M` 과 `-p … to …` 만 돌려 봤다. 구간 소속을 `finish` 로 판정해도 되는지는 돌려 보지 않았다.

**정해지기 전까지** 소속은 `end_of_duration` 으로 판정한다. `-M` 외 단위는 `compare/cases/register-*` 가 통과하는 것만 믿고, 안 돌려 본 단위의 제목 형식을 추측해 넣지 않는다.

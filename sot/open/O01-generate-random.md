---
id: O01
type: open
status: open
title: generate 의 난수 — 원본과 같은 바이트를 낼 수 있는지 모른다
applies_to: [generate]
evidence:
  - "./dev abacus -f full.dat generate --seed 1 -n 3 | md5sum 을 두 번 → 같은 해시 2a81f357…; --seed 없이 두 번도 같은 해시 79f55f67… (기본 시드가 고정)"
  - "./dev abacus generate --seed 1 -n 5 → 거래 날짜가 2067 년부터 시작 (현재 날짜가 아닌 값에서 출발), 계정·수취인은 무작위 글자"
checks: [cmd-generate-seed]
---

# 모르는 것
`src/generate.cc` 의 난수원(Boost 분포 사용 여부, mt19937 등)을 Rust 에서 같은 수열로 재현할 수 있는지.

# 정해지기 전까지 해도 되는 것
- 옵션 처리, 날짜·금액 형식 등 난수와 무관한 출력 틀 구현.
- `cmd-generate-seed` 를 통과시키려고 출력을 하드코딩하지 않는다.
- 다른 명령의 우선순위가 먼저다 (이 명령은 마지막).

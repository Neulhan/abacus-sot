---
id: O06
type: open
status: open
title: prices 계열에서 원본과 일부러 다르게 둔 곳
applies_to: [prices, pricedb, pricemap, commodity, pool]
evidence:
  - "./dev build/abacus -f a.dat prices -X EUR → 줄마다 `1 EUR` 로 환산되고 `<Adjustment>`/`<Revalued>` 줄이 끼어든다. Rust 는 -V/-X 를 prices 에서 무시한다 (`prices -V` 는 원본도 평소와 같다)"
  - "./dev build/abacus -f chain.dat -Q --price-exp 0 bal -X $ → stderr 에 상품마다 5번씩 `Warning: … failed` + `sh: 1: getquote: not found`. 줄 수는 환산 함수를 몇 번 부르느냐에 달려 있어 Rust 쪽 balance 구현과 맞추지 못했다 (prefetch 한 줄은 맞다)"
  - "./dev build/abacus -f a.dat prices -b bogus → `While parsing option '-b'` 줄이 먼저 나온다. 짧은 옵션 이름으로만 재현한다 (`--begin` 으로 써도 `-b`)"
  - "D 지시문이 숫자만 있는 경우(`D 1.000,00`): 원본은 천 단위·소수점 쉼표 서식을 숫자만의 상품(null)에 옮긴다. Rust 는 자릿수만 옮긴다 (amount 파서에 해당 옵션이 없다)"
  - "./dev build/abacus -f cd1.dat commodities (commodity DECL 선언만, P 줄에만 나온 PONLY) → 둘 다 안 나온다. 현재 Rust `commodities` 는 선언만 된 DECL 을 낸다 (commodity-pool 작업 범위 밖, cmds.rs)"
checks: [prices-basic, prices-download]
---

# 허용 범위
- `prices -X/-V` 는 줄을 바꾸지 않는다. 쓰기 전에 원본으로 한 번 더 확인한다.
- 시세 스크립트가 실제로 실행 가능한 파일이면 원본은 그것을 돌리지만 Rust 는 아무것도 하지 않는다 (외부 명령 금지).
